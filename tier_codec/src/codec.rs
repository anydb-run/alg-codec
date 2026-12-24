//! Single-core `!Send` tiered compressor/decompressor reusing LZ4 and Zstd state.

use core::{future::Future, marker::PhantomData, time::Duration};
use std::time::Instant;

use lz4_flex::block::{CompressTable, decompress as lz4_decompress};
use mzstd::{Compressor, Decompressor};

use crate::{
  backend::{
    CompressSpec, DecodeDict, PreparedDict, build_decode_cfg, compress_into_buf, decode_into_buf,
    decode_lz4_or_raw, decompress_zstd_into, get_or_init_decomp, max_compressed_bound,
    select_codec_or_bypass, trim_scratch,
  },
  error::CodecError,
  policy::{
    CodecKind, CodecPolicy, DEFAULT_MAX_FRAME_RAW_BYTES, DEFAULT_MAX_WINDOW_LOG,
    DEFAULT_SCRATCH_RETAIN_BYTES, DefaultCodecPolicy, TierProfile,
  },
};

/// Borrowed output produced by [`LocalTierCodec::encode_ref`] with zero payload allocation.
///
/// On bypass paths (`Raw`, magic header, high entropy, or insufficient savings), `payload`
/// borrows directly from the caller input slice with zero copy. Otherwise it borrows from
/// `LocalTierCodec`'s reusable scratch buffer until the next mutable call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodedRef<'a> {
  /// Actual codec selected after entropy screening and savings fallback.
  pub codec: CodecKind,
  /// Encoded payload bytes (borrows caller input on `Raw` bypass, else internal scratch).
  pub payload: &'a [u8],
  /// Original uncompressed byte length.
  pub raw_len: usize,
  /// Whether entropy probing or upstream inheritance marked this payload incompressible.
  pub high_entropy_hint: bool,
  /// Shared dictionary id used (`0` when standalone).
  pub dict_id: u32,
}

/// Owned output produced by [`LocalTierCodec::encode`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedFrame {
  /// Actual codec selected after entropy screening and savings fallback.
  pub codec: CodecKind,
  /// Encoded payload bytes (raw bytes when `codec == CodecKind::Raw`).
  pub payload: Vec<u8>,
  /// Original uncompressed byte length.
  pub raw_len: usize,
  /// Whether entropy probing or upstream inheritance marked this payload incompressible.
  pub high_entropy_hint: bool,
  /// Shared dictionary id used (`0` when standalone).
  pub dict_id: u32,
}

/// Metadata returned when encoding directly into a caller-provided slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodedSlice {
  /// Actual codec selected after entropy screening and savings fallback.
  pub codec: CodecKind,
  /// Number of bytes written into the destination slice.
  pub stored_len: usize,
  /// Whether entropy probing or upstream inheritance marked this payload incompressible.
  pub high_entropy_hint: bool,
  /// Shared dictionary id used (`0` when standalone).
  pub dict_id: u32,
}

/// Per-core `!Send` tiered codec lazily allocating heavy Zstd and large-LZ4 tables,
/// with bounded scratch retention to cap steady-state RAM per core.
pub struct LocalTierCodec {
  lz4_small: CompressTable,
  lz4_large: Option<CompressTable>,
  zstd_comp: Option<Compressor>,
  zstd_decomp: Option<Decompressor>,
  zstd_level: i32,
  scratch: Vec<u8>,
  decode_scratch: Vec<u8>,
  scratch_retain_bytes: usize,
  max_frame_raw_bytes: usize,
  max_window_log: u8,
  _not_send: PhantomData<*const ()>,
}

impl LocalTierCodec {
  /// Creates a per-core codec context with default safety bounds (64 MiB frame, 16 MiB window).
  pub fn new() -> Result<Self, CodecError> {
    Self::with_limits(DEFAULT_MAX_FRAME_RAW_BYTES, DEFAULT_MAX_WINDOW_LOG)
  }

  /// Creates a per-core codec context enforcing explicit decompression bomb limits without
  /// eagerly allocating Zstd or large-LZ4 working tables.
  pub fn with_limits(max_frame_raw_bytes: usize, max_window_log: u8) -> Result<Self, CodecError> {
    let _ = build_decode_cfg(max_frame_raw_bytes, max_window_log)?;
    Ok(Self {
      lz4_small: CompressTable::small(),
      lz4_large: None,
      zstd_comp: None,
      zstd_decomp: None,
      zstd_level: 3,
      scratch: Vec::new(),
      decode_scratch: Vec::new(),
      scratch_retain_bytes: DEFAULT_SCRATCH_RETAIN_BYTES,
      max_frame_raw_bytes,
      max_window_log,
      _not_send: PhantomData,
    })
  }

  /// Maximum uncompressed payload length permitted by this decoder.
  #[inline]
  pub const fn max_frame_raw_bytes(&self) -> usize {
    self.max_frame_raw_bytes
  }

  /// Maximum Zstandard window log enforced by this decoder.
  #[inline]
  pub const fn max_window_log(&self) -> u8 {
    self.max_window_log
  }

  /// Steady-state byte cap retained by each internal scratch buffer.
  #[inline]
  pub const fn scratch_retain_bytes(&self) -> usize {
    self.scratch_retain_bytes
  }

  /// Updates the steady-state scratch retention cap and trims oversized buffers immediately.
  pub fn set_scratch_retain_bytes(&mut self, bytes: usize) {
    self.scratch_retain_bytes = bytes;
    trim_scratch(&mut self.scratch, bytes);
    trim_scratch(&mut self.decode_scratch, bytes);
  }

  /// Releases both internal scratch buffers immediately for idle or memory-pressure hooks.
  pub fn shrink_scratch(&mut self) {
    self.scratch.clear();
    self.scratch.shrink_to_fit();
    self.decode_scratch.clear();
    self.decode_scratch.shrink_to_fit();
  }

  /// Reconfigures decompression bomb limits in place without allocating unused decoders.
  pub fn set_limits(
    &mut self,
    max_frame_raw_bytes: usize,
    max_window_log: u8,
  ) -> Result<(), CodecError> {
    let cfg = build_decode_cfg(max_frame_raw_bytes, max_window_log)?;
    if let Some(dec) = self.zstd_decomp.as_mut() {
      dec.reconfigure(cfg);
    }
    self.max_frame_raw_bytes = max_frame_raw_bytes;
    self.max_window_log = max_window_log;
    Ok(())
  }

  /// Encodes `data` under `tier` using [`DefaultCodecPolicy`], borrowing the output payload.
  pub fn encode_ref<'a>(
    &'a mut self,
    data: &'a [u8],
    tier: TierProfile,
    inherited_high_entropy: bool,
  ) -> Result<EncodedRef<'a>, CodecError> {
    let policy = DefaultCodecPolicy::new();
    self.encode_ref_with_policy(data, tier, inherited_high_entropy, &policy, None)
  }

  /// Encodes `data` under a caller-supplied [`CodecPolicy`] and optional shared dictionary,
  /// returning a borrowed slice into either `data` (on bypass) or reusable scratch memory.
  pub fn encode_ref_with_policy<'a, P: CodecPolicy>(
    &'a mut self,
    data: &'a [u8],
    tier: TierProfile,
    inherited_high_entropy: bool,
    policy: &P,
    dict: Option<&PreparedDict>,
  ) -> Result<EncodedRef<'a>, CodecError> {
    let raw_len = data.len();
    let target = match select_codec_or_bypass(data, tier, inherited_high_entropy, policy) {
      Ok(target) => target,
      Err(high_entropy_hint) => {
        return Ok(EncodedRef {
          codec: CodecKind::Raw,
          payload: data,
          raw_len,
          high_entropy_hint,
          dict_id: 0,
        });
      }
    };

    let max_stored = raw_len.saturating_sub(raw_len >> policy.savings_shift());
    let dict_id = dict.map_or(0, PreparedDict::dict_id);
    let bound = max_compressed_bound(target, raw_len);
    if bound <= self.scratch_retain_bytes {
      trim_scratch(&mut self.scratch, self.scratch_retain_bytes);
    }
    if self.scratch.len() < bound {
      self.scratch.resize(bound, 0);
    }

    let spec = CompressSpec {
      target,
      zstd_level: policy.zstd_level(tier),
      dict,
      missing_dict_id: policy.dict_id(tier),
    };
    let lz4_table = if raw_len < usize::from(u16::MAX) {
      &mut self.lz4_small
    } else {
      self.lz4_large.get_or_insert_with(CompressTable::large)
    };
    let written = compress_into_buf(
      lz4_table,
      &mut self.zstd_comp,
      &mut self.zstd_level,
      data,
      &mut self.scratch[..bound],
      spec,
    )?;

    if written >= max_stored {
      return Ok(EncodedRef {
        codec: CodecKind::Raw,
        payload: data,
        raw_len,
        high_entropy_hint: false,
        dict_id: 0,
      });
    }

    Ok(EncodedRef {
      codec: target,
      payload: &self.scratch[..written],
      raw_len,
      high_entropy_hint: false,
      dict_id: if target == CodecKind::MzstdSolidSubBlock || dict.is_some() {
        dict_id
      } else {
        0
      },
    })
  }

  /// Encodes `data` under `tier` using [`DefaultCodecPolicy`].
  pub fn encode(
    &mut self,
    data: &[u8],
    tier: TierProfile,
    inherited_high_entropy: bool,
  ) -> Result<EncodedFrame, CodecError> {
    let policy = DefaultCodecPolicy::new();
    self.encode_with_policy(data, tier, inherited_high_entropy, &policy, None)
  }

  /// Encodes `data` under a caller-supplied [`CodecPolicy`] and optional shared dictionary.
  pub fn encode_with_policy<P: CodecPolicy>(
    &mut self,
    data: &[u8],
    tier: TierProfile,
    inherited_high_entropy: bool,
    policy: &P,
    dict: Option<&PreparedDict>,
  ) -> Result<EncodedFrame, CodecError> {
    let encoded = self.encode_ref_with_policy(data, tier, inherited_high_entropy, policy, dict)?;
    let out = EncodedFrame {
      codec: encoded.codec,
      payload: encoded.payload.to_vec(),
      raw_len: encoded.raw_len,
      high_entropy_hint: encoded.high_entropy_hint,
      dict_id: encoded.dict_id,
    };
    trim_scratch(&mut self.scratch, self.scratch_retain_bytes);
    Ok(out)
  }

  /// Encodes `data` directly into caller-owned `dst` when `dst` covers the worst-case bound,
  /// or via reusable scratch memory with a single copy when `dst` is tight (`>= data.len()`).
  pub fn encode_into<P: CodecPolicy>(
    &mut self,
    data: &[u8],
    dst: &mut [u8],
    tier: TierProfile,
    inherited_high_entropy: bool,
    policy: &P,
    dict: Option<&PreparedDict>,
  ) -> Result<EncodedSlice, CodecError> {
    let raw_len = data.len();
    if dst.len() < raw_len {
      return Err(CodecError::OutputTooSmall);
    }
    let target = match select_codec_or_bypass(data, tier, inherited_high_entropy, policy) {
      Ok(target) => target,
      Err(high_entropy_hint) => {
        dst[..raw_len].copy_from_slice(data);
        return Ok(EncodedSlice {
          codec: CodecKind::Raw,
          stored_len: raw_len,
          high_entropy_hint,
          dict_id: 0,
        });
      }
    };

    let max_stored = raw_len.saturating_sub(raw_len >> policy.savings_shift());
    let dict_id = dict.map_or(0, PreparedDict::dict_id);
    let bound = max_compressed_bound(target, raw_len);
    let spec = CompressSpec {
      target,
      zstd_level: policy.zstd_level(tier),
      dict,
      missing_dict_id: policy.dict_id(tier),
    };

    let lz4_table = if raw_len < usize::from(u16::MAX) {
      &mut self.lz4_small
    } else {
      self.lz4_large.get_or_insert_with(CompressTable::large)
    };
    let used_direct = dst.len() >= bound;
    let out_buf = if used_direct {
      &mut dst[..bound]
    } else {
      if self.scratch.len() < bound {
        self.scratch.resize(bound, 0);
      }
      &mut self.scratch[..bound]
    };
    let written = compress_into_buf(
      lz4_table,
      &mut self.zstd_comp,
      &mut self.zstd_level,
      data,
      out_buf,
      spec,
    )?;

    if written >= max_stored {
      dst[..raw_len].copy_from_slice(data);
      if !used_direct {
        trim_scratch(&mut self.scratch, self.scratch_retain_bytes);
      }
      return Ok(EncodedSlice {
        codec: CodecKind::Raw,
        stored_len: raw_len,
        high_entropy_hint: false,
        dict_id: 0,
      });
    }
    if !used_direct {
      dst[..written].copy_from_slice(&self.scratch[..written]);
      trim_scratch(&mut self.scratch, self.scratch_retain_bytes);
    }
    Ok(EncodedSlice {
      codec: target,
      stored_len: written,
      high_entropy_hint: false,
      dict_id: if target == CodecKind::MzstdSolidSubBlock || dict.is_some() {
        dict_id
      } else {
        0
      },
    })
  }

  /// Decodes `src` expecting exact `raw_len` bytes, borrowing `src` on `Raw` or reusable
  /// scratch storage otherwise.
  pub fn decode_ref<'a>(
    &'a mut self,
    codec: CodecKind,
    src: &'a [u8],
    raw_len: usize,
  ) -> Result<&'a [u8], CodecError> {
    self.decode_ref_with_dict(codec, src, raw_len, None)
  }

  /// Decodes `src` with an optional shared dictionary, returning a borrowed slice without
  /// per-call allocation or redundant zero-fill after warmup.
  pub fn decode_ref_with_dict<'a>(
    &'a mut self,
    codec: CodecKind,
    src: &'a [u8],
    raw_len: usize,
    dict: Option<&DecodeDict>,
  ) -> Result<&'a [u8], CodecError> {
    if raw_len > self.max_frame_raw_bytes {
      return Err(CodecError::RawLenExceeded {
        raw_len,
        max_raw_bytes: self.max_frame_raw_bytes,
      });
    }
    if codec == CodecKind::Raw {
      if src.len() != raw_len {
        return Err(CodecError::DecompressLenMismatch {
          expected: raw_len,
          actual: src.len(),
        });
      }
      return Ok(src);
    }
    if raw_len <= self.scratch_retain_bytes {
      trim_scratch(&mut self.decode_scratch, self.scratch_retain_bytes);
    }
    if self.decode_scratch.len() < raw_len {
      self.decode_scratch.resize(raw_len, 0);
    }
    if matches!(codec, CodecKind::MzstdFrame | CodecKind::MzstdSolidSubBlock) {
      let _ = get_or_init_decomp(
        &mut self.zstd_decomp,
        self.max_frame_raw_bytes,
        self.max_window_log,
      )?;
    }
    if let Some(dec) = self.zstd_decomp.as_mut() {
      decode_into_buf(
        dec,
        codec,
        src,
        raw_len,
        &mut self.decode_scratch[..raw_len],
        dict,
      )?;
    } else {
      decode_lz4_or_raw(codec, src, raw_len, &mut self.decode_scratch[..raw_len])?;
    }
    Ok(&self.decode_scratch[..raw_len])
  }

  /// Decodes `src` expecting exact `raw_len` bytes, enforcing decompression bomb limits.
  pub fn decode(
    &mut self,
    codec: CodecKind,
    src: &[u8],
    raw_len: usize,
  ) -> Result<Vec<u8>, CodecError> {
    self.decode_with_dict(codec, src, raw_len, None)
  }

  /// Decodes `src` with an optional shared dictionary, avoiding redundant zero-fill on `Raw`,
  /// `Mzstd`, and unchecked `Lz4Fast` paths.
  pub fn decode_with_dict(
    &mut self,
    codec: CodecKind,
    src: &[u8],
    raw_len: usize,
    dict: Option<&DecodeDict>,
  ) -> Result<Vec<u8>, CodecError> {
    if raw_len > self.max_frame_raw_bytes {
      return Err(CodecError::RawLenExceeded {
        raw_len,
        max_raw_bytes: self.max_frame_raw_bytes,
      });
    }
    match codec {
      CodecKind::Raw => {
        if src.len() != raw_len {
          return Err(CodecError::DecompressLenMismatch {
            expected: raw_len,
            actual: src.len(),
          });
        }
        Ok(src.to_vec())
      }
      CodecKind::Lz4Fast => {
        let out = lz4_decompress(src, raw_len).map_err(|_| CodecError::CorruptInput)?;
        if out.len() != raw_len {
          return Err(CodecError::DecompressLenMismatch {
            expected: raw_len,
            actual: out.len(),
          });
        }
        Ok(out)
      }
      CodecKind::MzstdFrame | CodecKind::MzstdSolidSubBlock => {
        let dec = get_or_init_decomp(
          &mut self.zstd_decomp,
          self.max_frame_raw_bytes,
          self.max_window_log,
        )?;
        let mut out = Vec::new();
        decompress_zstd_into(dec, codec, src, raw_len, &mut out, dict)?;
        Ok(out)
      }
    }
  }

  /// Decodes `src` into caller-owned reusable `out`, clearing existing contents first.
  pub fn decode_to_vec(
    &mut self,
    codec: CodecKind,
    src: &[u8],
    raw_len: usize,
    out: &mut Vec<u8>,
  ) -> Result<(), CodecError> {
    self.decode_with_dict_to_vec(codec, src, raw_len, out, None)
  }

  /// Decodes `src` with an optional shared dictionary into caller-owned reusable `out`,
  /// avoiding zero-fill for `Raw` and `Mzstd` paths.
  pub fn decode_with_dict_to_vec(
    &mut self,
    codec: CodecKind,
    src: &[u8],
    raw_len: usize,
    out: &mut Vec<u8>,
    dict: Option<&DecodeDict>,
  ) -> Result<(), CodecError> {
    if raw_len > self.max_frame_raw_bytes {
      return Err(CodecError::RawLenExceeded {
        raw_len,
        max_raw_bytes: self.max_frame_raw_bytes,
      });
    }
    match codec {
      CodecKind::Raw => {
        if src.len() != raw_len {
          return Err(CodecError::DecompressLenMismatch {
            expected: raw_len,
            actual: src.len(),
          });
        }
        out.clear();
        out.extend_from_slice(src);
        Ok(())
      }
      CodecKind::Lz4Fast => {
        if out.len() < raw_len {
          out.resize(raw_len, 0);
        } else {
          out.truncate(raw_len);
        }
        self.decode_into(codec, src, raw_len, out, None)
      }
      CodecKind::MzstdFrame | CodecKind::MzstdSolidSubBlock => {
        let dec = get_or_init_decomp(
          &mut self.zstd_decomp,
          self.max_frame_raw_bytes,
          self.max_window_log,
        )?;
        out.clear();
        decompress_zstd_into(dec, codec, src, raw_len, out, dict)
      }
    }
  }

  /// Decodes `src` into caller-provided `out` slice of length `raw_len`.
  pub fn decode_into(
    &mut self,
    codec: CodecKind,
    src: &[u8],
    raw_len: usize,
    out: &mut [u8],
    dict: Option<&DecodeDict>,
  ) -> Result<(), CodecError> {
    if raw_len > self.max_frame_raw_bytes {
      return Err(CodecError::RawLenExceeded {
        raw_len,
        max_raw_bytes: self.max_frame_raw_bytes,
      });
    }
    if matches!(codec, CodecKind::MzstdFrame | CodecKind::MzstdSolidSubBlock) {
      let dec = get_or_init_decomp(
        &mut self.zstd_decomp,
        self.max_frame_raw_bytes,
        self.max_window_log,
      )?;
      return decode_into_buf(dec, codec, src, raw_len, out, dict);
    }
    decode_lz4_or_raw(codec, src, raw_len, out)
  }

  /// Cooperatively encodes a batch of payloads, yielding via `yield_fn` whenever
  /// elapsed execution exceeds `policy.time_budget()`.
  pub async fn encode_batch_coop<'a, P, F, Fut>(
    &'a mut self,
    items: &'a [(&'a [u8], TierProfile, bool)],
    policy: &'a P,
    mut yield_fn: F,
  ) -> Result<Vec<EncodedFrame>, CodecError>
  where
    P: CodecPolicy,
    F: FnMut() -> Fut + 'a,
    Fut: Future<Output = ()> + 'a,
  {
    let budget = policy.time_budget();
    let mut slice_start = Instant::now();
    let mut out = Vec::with_capacity(items.len());
    for &(data, tier, inherited) in items {
      out.push(self.encode_with_policy(data, tier, inherited, policy, None)?);
      if !budget.is_zero() && slice_start.elapsed() >= budget {
        yield_fn().await;
        slice_start = Instant::now();
      }
    }
    Ok(out)
  }

  /// Cooperatively decodes a batch of frames, yielding via `yield_fn` whenever
  /// elapsed execution exceeds `time_budget`.
  pub async fn decode_batch_coop<'a, F, Fut>(
    &'a mut self,
    items: &'a [(CodecKind, &'a [u8], usize)],
    time_budget: Duration,
    mut yield_fn: F,
  ) -> Result<Vec<Vec<u8>>, CodecError>
  where
    F: FnMut() -> Fut + 'a,
    Fut: Future<Output = ()> + 'a,
  {
    let mut slice_start = Instant::now();
    let mut out = Vec::with_capacity(items.len());
    for &(codec, src, raw_len) in items {
      out.push(self.decode(codec, src, raw_len)?);
      if !time_budget.is_zero() && slice_start.elapsed() >= time_budget {
        yield_fn().await;
        slice_start = Instant::now();
      }
    }
    Ok(out)
  }
}
