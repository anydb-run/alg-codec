//! Chunked AEAD primitives, container headers, and random-access range slicing.

use ring::{
  aead::{AES_256_GCM, Aad, Algorithm, CHACHA20_POLY1305, LessSafeKey, Nonce, Tag, UnboundKey},
  rand::{SecureRandom, SystemRandom},
};
use zeroize::Zeroize;

use crate::error::Error;

/// Magic bytes identifying a `chunk_aead` v1 chunked stream header.
pub const CHUNK_MAGIC: &[u8; 8] = b"CHKAEAD1";

/// Fixed byte length of an encoded [`ChunkHeader`].
pub const CHUNK_HDR_LEN: usize = 24;

/// AEAD nonce length in bytes (`96`-bit nonce for AES-256-GCM and ChaCha20-Poly1305).
pub const CHUNK_NONCE_LEN: usize = 12;

/// AEAD authentication tag length in bytes (`128`-bit tag).
pub const CHUNK_TAG_LEN: usize = 16;

/// Per-chunk AEAD overhead in bytes (`nonce(12) + tag(16)`).
pub const CHUNK_OVERHEAD: usize = CHUNK_NONCE_LEN + CHUNK_TAG_LEN;

/// Default plaintext chunk granularity (`64 KiB`).
pub const DEFAULT_CHUNK_PLAIN_LEN: u32 = 64 * 1024;

/// Stack threshold for zero-allocation `base_aad || chunk_idx` assembly.
const STACK_AAD_LIMIT: usize = 248;

/// Supported authenticated encryption algorithms with 256-bit keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum AeadAlg {
  /// AES-256-GCM (hardware AES-NI / ARMv8 Crypto accelerated).
  #[default]
  Aes256Gcm = 1,
  /// ChaCha20-Poly1305 (SIMD accelerated).
  ChaCha20Poly1305 = 2,
}

impl AeadAlg {
  /// Decodes an algorithm from its wire byte tag.
  pub const fn from_tag(tag: u8) -> Result<Self, Error> {
    match tag {
      1 => Ok(Self::Aes256Gcm),
      2 => Ok(Self::ChaCha20Poly1305),
      _ => Err(Error::UnknownAlgorithm(tag)),
    }
  }

  /// Returns the wire byte tag for this algorithm.
  #[must_use]
  pub const fn tag(self) -> u8 {
    self as u8
  }

  /// Returns the per-chunk wire overhead (`nonce + tag`) in bytes.
  #[must_use]
  pub const fn overhead(self) -> usize {
    CHUNK_OVERHEAD
  }

  #[inline]
  const fn ring_alg(self) -> &'static Algorithm {
    match self {
      Self::Aes256Gcm => &AES_256_GCM,
      Self::ChaCha20Poly1305 => &CHACHA20_POLY1305,
    }
  }
}

/// Pre-expanded 256-bit AEAD key avoiding repeated key-schedule expansion across chunks.
#[derive(Clone)]
pub struct AeadKey {
  alg: AeadAlg,
  inner: LessSafeKey,
}

impl core::fmt::Debug for AeadKey {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("AeadKey")
      .field("alg", &self.alg)
      .finish_non_exhaustive()
  }
}

impl AeadKey {
  /// Expands a 256-bit raw key for the specified AEAD algorithm.
  pub fn new(alg: AeadAlg, key: &[u8; 32]) -> Result<Self, Error> {
    let unbound = UnboundKey::new(alg.ring_alg(), key).map_err(|_| Error::CryptoFailed)?;
    Ok(Self {
      alg,
      inner: LessSafeKey::new(unbound),
    })
  }

  /// Returns the algorithm bound to this expanded key.
  #[must_use]
  pub const fn alg(&self) -> AeadAlg {
    self.alg
  }

  /// Seals `plain` for `chunk_idx` directly into `out`, appending `nonce(12) || ct || tag(16)`.
  pub fn seal_chunk_into(
    &self,
    base_aad: &[u8],
    chunk_idx: u64,
    plain: &[u8],
    out: &mut Vec<u8>,
  ) -> Result<(), Error> {
    let mut nonce_bytes = [0u8; CHUNK_NONCE_LEN];
    fill_random(&mut nonce_bytes)?;
    self.seal_with_nonce_into(nonce_bytes, base_aad, chunk_idx, plain, out)
  }

  /// Opens a sealed chunk (`nonce(12) || ct || tag(16)`) for `chunk_idx` directly into `out`.
  ///
  /// Zeroizes and truncates any unauthenticated bytes written to `out` if verification fails.
  pub fn open_chunk_into(
    &self,
    base_aad: &[u8],
    chunk_idx: u64,
    sealed: &[u8],
    out: &mut Vec<u8>,
  ) -> Result<(), Error> {
    let min_len = CHUNK_OVERHEAD;
    if sealed.len() < min_len {
      return Err(Error::Truncated);
    }
    let nonce_arr: [u8; CHUNK_NONCE_LEN] = sealed[..CHUNK_NONCE_LEN]
      .try_into()
      .map_err(|_| Error::Truncated)?;
    let ct_end = sealed.len() - CHUNK_TAG_LEN;
    let tag_arr: [u8; CHUNK_TAG_LEN] = sealed[ct_end..]
      .try_into()
      .map_err(|_| Error::CorruptFrame)?;
    let ct = &sealed[CHUNK_NONCE_LEN..ct_end];

    let out_start = out.len();
    out.extend_from_slice(ct);
    let nonce = Nonce::assume_unique_for_key(nonce_arr);
    let tag = Tag::from(tag_arr);

    let res = with_chunk_aad(base_aad, chunk_idx, |aad| {
      self
        .inner
        .open_in_place_separate_tag(nonce, Aad::from(aad), tag, &mut out[out_start..], 0..)
        .map(|_| ())
    });

    if res.is_err() {
      out[out_start..].zeroize();
      out.truncate(out_start);
      return Err(Error::AuthFailed);
    }
    Ok(())
  }

  #[inline]
  pub(crate) fn seal_raw_into(
    &self,
    aad: &[u8],
    plain: &[u8],
    out: &mut Vec<u8>,
  ) -> Result<(), Error> {
    let mut nonce_bytes = [0u8; CHUNK_NONCE_LEN];
    fill_random(&mut nonce_bytes)?;
    let need = CHUNK_OVERHEAD
      .checked_add(plain.len())
      .ok_or(Error::ArithmeticOverflow)?;
    out.reserve(need);
    out.extend_from_slice(&nonce_bytes);
    let ct_start = out.len();
    out.extend_from_slice(plain);
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);
    let tag = self
      .inner
      .seal_in_place_separate_tag(nonce, Aad::from(aad), &mut out[ct_start..])
      .map_err(|_| {
        out[ct_start..].zeroize();
        out.truncate(ct_start.saturating_sub(CHUNK_NONCE_LEN));
        Error::CryptoFailed
      })?;
    out.extend_from_slice(tag.as_ref());
    Ok(())
  }

  #[inline]
  pub(crate) fn open_raw_exact(
    &self,
    aad: &[u8],
    sealed: &[u8],
    plain_dst: &mut [u8],
  ) -> Result<(), Error> {
    let expect_len = CHUNK_OVERHEAD
      .checked_add(plain_dst.len())
      .ok_or(Error::ArithmeticOverflow)?;
    if sealed.len() != expect_len {
      return Err(Error::InvalidEnvelope);
    }
    let nonce_arr: [u8; CHUNK_NONCE_LEN] = sealed[..CHUNK_NONCE_LEN]
      .try_into()
      .map_err(|_| Error::InvalidEnvelope)?;
    let ct_end = sealed.len() - CHUNK_TAG_LEN;
    let tag_arr: [u8; CHUNK_TAG_LEN] = sealed[ct_end..]
      .try_into()
      .map_err(|_| Error::InvalidEnvelope)?;
    plain_dst.copy_from_slice(&sealed[CHUNK_NONCE_LEN..ct_end]);
    let res = self.inner.open_in_place_separate_tag(
      Nonce::assume_unique_for_key(nonce_arr),
      Aad::from(aad),
      Tag::from(tag_arr),
      plain_dst,
      0..,
    );
    if res.is_err() {
      plain_dst.zeroize();
      return Err(Error::AuthFailed);
    }
    Ok(())
  }

  fn seal_with_nonce_into(
    &self,
    nonce_bytes: [u8; CHUNK_NONCE_LEN],
    base_aad: &[u8],
    chunk_idx: u64,
    plain: &[u8],
    out: &mut Vec<u8>,
  ) -> Result<(), Error> {
    let need = CHUNK_OVERHEAD
      .checked_add(plain.len())
      .ok_or(Error::ArithmeticOverflow)?;
    out.reserve(need);
    out.extend_from_slice(&nonce_bytes);
    let ct_start = out.len();
    out.extend_from_slice(plain);
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);

    let tag_res = with_chunk_aad(base_aad, chunk_idx, |aad| {
      self
        .inner
        .seal_in_place_separate_tag(nonce, Aad::from(aad), &mut out[ct_start..])
    });

    match tag_res {
      Ok(tag) => {
        out.extend_from_slice(tag.as_ref());
        Ok(())
      }
      Err(_) => {
        out[ct_start..].zeroize();
        out.truncate(ct_start.saturating_sub(CHUNK_NONCE_LEN));
        Err(Error::CryptoFailed)
      }
    }
  }
}

/// Fixed 24-byte container header for chunked AEAD payloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkHeader {
  /// AEAD algorithm used for every chunk in the container.
  pub alg: AeadAlg,
  /// Plaintext byte granularity of all non-final chunks (`> 0`).
  pub chunk_plain_len: u32,
  /// Total plaintext byte length of the protected payload.
  pub plain_len: u64,
}

/// Sealed byte span corresponding to an inclusive plaintext range `[start, end]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RangeSpan {
  /// Zero-based index of the first chunk overlapping the range.
  pub first_chunk: u64,
  /// Zero-based index of the last chunk overlapping the range.
  pub last_chunk: u64,
  /// Byte offset in the sealed container where `first_chunk` starts.
  pub sealed_off: u64,
  /// Total sealed byte length covering `first_chunk..=last_chunk`.
  pub sealed_len: u64,
}

/// Slice decryption request describing a pre-fetched sealed chunk span.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SliceReq {
  /// AEAD algorithm from [`ChunkHeader::alg`].
  pub alg: AeadAlg,
  /// Plaintext chunk granularity from [`ChunkHeader::chunk_plain_len`].
  pub chunk_plain_len: u32,
  /// Total plaintext payload length from [`ChunkHeader::plain_len`].
  pub plain_len: u64,
  /// Index of the first chunk present at the start of `sealed_slice`.
  pub first_chunk: u64,
  /// Inclusive starting plaintext byte offset.
  pub start: u64,
  /// Inclusive ending plaintext byte offset.
  pub end: u64,
}

impl ChunkHeader {
  /// Constructs and validates a chunked AEAD container header.
  pub const fn new(alg: AeadAlg, chunk_plain_len: u32, plain_len: u64) -> Result<Self, Error> {
    if chunk_plain_len == 0 {
      return Err(Error::InvalidChunkSize);
    }
    Ok(Self {
      alg,
      chunk_plain_len,
      plain_len,
    })
  }

  /// Serializes this header into its 24-byte wire representation.
  #[must_use]
  pub fn encode(&self) -> [u8; CHUNK_HDR_LEN] {
    let mut hdr = [0u8; CHUNK_HDR_LEN];
    hdr[0..8].copy_from_slice(CHUNK_MAGIC);
    hdr[8] = self.alg.tag();
    hdr[12..16].copy_from_slice(&self.chunk_plain_len.to_be_bytes());
    hdr[16..24].copy_from_slice(&self.plain_len.to_be_bytes());
    hdr
  }

  /// Decodes and validates a 24-byte chunked AEAD header prefix.
  pub fn decode(raw: &[u8]) -> Result<Self, Error> {
    if raw.len() < CHUNK_HDR_LEN {
      return Err(Error::Truncated);
    }
    if &raw[..8] != CHUNK_MAGIC || raw[9..12] != [0, 0, 0] {
      return Err(Error::InvalidHeader);
    }
    let alg = AeadAlg::from_tag(raw[8])?;
    let chunk_plain_len = u32::from_be_bytes([raw[12], raw[13], raw[14], raw[15]]);
    if chunk_plain_len == 0 {
      return Err(Error::InvalidChunkSize);
    }
    let plain_len = u64::from_be_bytes([
      raw[16], raw[17], raw[18], raw[19], raw[20], raw[21], raw[22], raw[23],
    ]);
    Ok(Self {
      alg,
      chunk_plain_len,
      plain_len,
    })
  }

  /// Computes the exact total sealed byte length (`header + chunks`), failing on overflow.
  pub fn total_sealed_len(&self) -> Result<u64, Error> {
    if self.chunk_plain_len == 0 {
      return Err(Error::InvalidChunkSize);
    }
    let chunk_cnt = if self.plain_len == 0 {
      0u64
    } else {
      self.plain_len.div_ceil(u64::from(self.chunk_plain_len))
    };
    let overhead = chunk_cnt
      .checked_mul(CHUNK_OVERHEAD as u64)
      .ok_or(Error::ArithmeticOverflow)?;
    (CHUNK_HDR_LEN as u64)
      .checked_add(self.plain_len)
      .and_then(|v| v.checked_add(overhead))
      .ok_or(Error::ArithmeticOverflow)
  }

  /// Maps an inclusive plaintext range `[start, end]` to the sealed container byte span.
  pub fn range_span(&self, start: u64, end: u64) -> Result<RangeSpan, Error> {
    if self.chunk_plain_len == 0 {
      return Err(Error::InvalidChunkSize);
    }
    if self.plain_len == 0 || start > end || end >= self.plain_len {
      return Err(Error::InvalidRange);
    }
    let c = u64::from(self.chunk_plain_len);
    let stride = (CHUNK_OVERHEAD as u64)
      .checked_add(c)
      .ok_or(Error::ArithmeticOverflow)?;
    let first_chunk = start / c;
    let last_chunk = end / c;
    let first_off = first_chunk
      .checked_mul(stride)
      .ok_or(Error::ArithmeticOverflow)?;
    let sealed_off = (CHUNK_HDR_LEN as u64)
      .checked_add(first_off)
      .ok_or(Error::ArithmeticOverflow)?;

    let last_base = last_chunk.checked_mul(c).ok_or(Error::ArithmeticOverflow)?;
    let last_plain_len = (self.plain_len - last_base).min(c);
    let last_off = last_chunk
      .checked_mul(stride)
      .ok_or(Error::ArithmeticOverflow)?;
    let sealed_end = (CHUNK_HDR_LEN as u64)
      .checked_add(last_off)
      .and_then(|v| v.checked_add(CHUNK_OVERHEAD as u64))
      .and_then(|v| v.checked_add(last_plain_len))
      .ok_or(Error::ArithmeticOverflow)?;
    let sealed_len = sealed_end
      .checked_sub(sealed_off)
      .ok_or(Error::ArithmeticOverflow)?;

    Ok(RangeSpan {
      first_chunk,
      last_chunk,
      sealed_off,
      sealed_len,
    })
  }
}

/// Seals a single chunk `plain` for `chunk_idx` directly into `out`.
pub fn seal_chunk_into(
  alg: AeadAlg,
  key: &[u8; 32],
  base_aad: &[u8],
  chunk_idx: u64,
  plain: &[u8],
  out: &mut Vec<u8>,
) -> Result<(), Error> {
  AeadKey::new(alg, key)?.seal_chunk_into(base_aad, chunk_idx, plain, out)
}

/// Opens a single sealed chunk for `chunk_idx` directly into `out`.
pub fn open_chunk_into(
  alg: AeadAlg,
  key: &[u8; 32],
  base_aad: &[u8],
  chunk_idx: u64,
  sealed: &[u8],
  out: &mut Vec<u8>,
) -> Result<(), Error> {
  AeadKey::new(alg, key)?.open_chunk_into(base_aad, chunk_idx, sealed, out)
}

/// Seals an entire plaintext slice into a `ChunkHeader` + chunked AEAD stream appended to `out`.
pub fn seal_chunked_into(
  alg: AeadAlg,
  chunk_plain_len: u32,
  key: &[u8; 32],
  base_aad: &[u8],
  plain: &[u8],
  out: &mut Vec<u8>,
) -> Result<(), Error> {
  let hdr = ChunkHeader::new(alg, chunk_plain_len, plain.len() as u64)?;
  let total = usize::try_from(hdr.total_sealed_len()?).map_err(|_| Error::ArithmeticOverflow)?;
  out.reserve(total);
  out.extend_from_slice(&hdr.encode());
  let aead_key = AeadKey::new(alg, key)?;
  for (idx, chunk) in plain.chunks(chunk_plain_len as usize).enumerate() {
    aead_key.seal_chunk_into(base_aad, idx as u64, chunk, out)?;
  }
  Ok(())
}

/// Decrypts a contiguous span of sealed chunks covering `[span.start, span.end]` into `out`.
///
/// Full chunks are decrypted directly into `out` without intermediate scratch copies; at most
/// one reusable scratch buffer is used when the first or last chunk is partially sliced.
pub fn open_chunked_slice(
  key: &[u8; 32],
  base_aad: &[u8],
  span: SliceReq,
  sealed_slice: &[u8],
  out: &mut Vec<u8>,
) -> Result<(), Error> {
  if span.chunk_plain_len == 0 {
    return Err(Error::InvalidChunkSize);
  }
  if span.plain_len == 0 || span.start > span.end || span.end >= span.plain_len {
    return Err(Error::InvalidRange);
  }
  let c = u64::from(span.chunk_plain_len);
  let expect_first = span.start / c;
  if span.first_chunk != expect_first {
    return Err(Error::InvalidRange);
  }
  let last_chunk = span.end / c;

  let hdr = ChunkHeader::new(span.alg, span.chunk_plain_len, span.plain_len)?;
  let range_span = hdr.range_span(span.start, span.end)?;
  let expect_slice_len =
    usize::try_from(range_span.sealed_len).map_err(|_| Error::ArithmeticOverflow)?;
  if sealed_slice.len() < expect_slice_len {
    return Err(Error::Truncated);
  }
  if sealed_slice.len() > expect_slice_len {
    return Err(Error::CorruptFrame);
  }

  let out_cap =
    usize::try_from(span.end - span.start + 1).map_err(|_| Error::ArithmeticOverflow)?;
  out.reserve(out_cap);
  let initial_out_len = out.len();

  let aead_key = AeadKey::new(span.alg, key)?;
  let mut scratch = Vec::new();
  let mut off = 0usize;
  let mut idx = span.first_chunk;
  while idx <= last_chunk {
    let chunk_base = idx.checked_mul(c).ok_or(Error::ArithmeticOverflow)?;
    let expect_plain = (span.plain_len - chunk_base).min(c) as usize;
    let need = CHUNK_OVERHEAD
      .checked_add(expect_plain)
      .ok_or(Error::ArithmeticOverflow)?;
    let end_off = off.checked_add(need).ok_or(Error::ArithmeticOverflow)?;
    let sealed_chunk = sealed_slice.get(off..end_off).ok_or(Error::Truncated)?;

    let lo = span.start.saturating_sub(chunk_base) as usize;
    let hi = (span.end + 1)
      .saturating_sub(chunk_base)
      .min(expect_plain as u64) as usize;

    let step_res = if lo == 0 && hi == expect_plain {
      aead_key.open_chunk_into(base_aad, idx, sealed_chunk, out)
    } else {
      scratch.clear();
      let res = aead_key.open_chunk_into(base_aad, idx, sealed_chunk, &mut scratch);
      if res.is_ok() && lo < hi {
        out.extend_from_slice(&scratch[lo..hi]);
      }
      res
    };

    if let Err(err) = step_res {
      scratch.zeroize();
      out[initial_out_len..].zeroize();
      out.truncate(initial_out_len);
      return Err(err);
    }

    off = end_off;
    idx += 1;
  }
  scratch.zeroize();
  Ok(())
}

/// Validates a full chunked AEAD container (`header + chunks`) and decrypts it into `out`.
pub fn open_chunked_all(
  key: &[u8; 32],
  base_aad: &[u8],
  raw: &[u8],
  out: &mut Vec<u8>,
) -> Result<(), Error> {
  let hdr = ChunkHeader::decode(raw)?;
  let expected_len = hdr.total_sealed_len()?;
  if raw.len() as u64 != expected_len {
    return Err(Error::CorruptFrame);
  }
  if hdr.plain_len == 0 {
    return Ok(());
  }
  open_chunked_slice(
    key,
    base_aad,
    SliceReq {
      alg: hdr.alg,
      chunk_plain_len: hdr.chunk_plain_len,
      plain_len: hdr.plain_len,
      first_chunk: 0,
      start: 0,
      end: hdr.plain_len - 1,
    },
    &raw[CHUNK_HDR_LEN..],
    out,
  )
}

#[inline]
pub(crate) fn fill_random(dst: &mut [u8]) -> Result<(), Error> {
  SystemRandom::new().fill(dst).map_err(|_| Error::RngFailed)
}

#[inline]
fn with_chunk_aad<R>(base_aad: &[u8], chunk_idx: u64, f: impl FnOnce(&[u8]) -> R) -> R {
  let idx_bytes = chunk_idx.to_be_bytes();
  if base_aad.len() <= STACK_AAD_LIMIT {
    let total = base_aad.len() + 8;
    let mut stack = [0u8; STACK_AAD_LIMIT + 8];
    stack[..base_aad.len()].copy_from_slice(base_aad);
    stack[base_aad.len()..total].copy_from_slice(&idx_bytes);
    return f(&stack[..total]);
  }
  let mut heap = Vec::with_capacity(base_aad.len() + 8);
  heap.extend_from_slice(base_aad);
  heap.extend_from_slice(&idx_bytes);
  f(&heap)
}
