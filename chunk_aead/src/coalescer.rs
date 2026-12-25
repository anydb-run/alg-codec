//! Bounded-memory streaming AEAD chunk coalescer with exact-capacity output blocks.

use core::mem;

use crc32c_simd::Crc32cHasher;
use zeroize::Zeroizing;

use crate::{
  aead::{AeadAlg, AeadKey, CHUNK_OVERHEAD, ChunkHeader, DEFAULT_CHUNK_PLAIN_LEN},
  error::Error,
};

/// Default coalesced stream output chunk size (`256 KiB`).
pub const DEFAULT_OUT_COALESCE_LEN: usize = 256 * 1024;

/// Configuration for [`ChunkCoalescer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkCfg {
  /// AEAD algorithm used when sealing chunks.
  pub alg: AeadAlg,
  /// Plaintext chunk granularity in bytes (`> 0`).
  pub chunk_plain_len: u32,
  /// Exact byte target for each non-final coalesced output block (`> 0`).
  pub out_coalesce_len: usize,
}

impl Default for ChunkCfg {
  fn default() -> Self {
    Self {
      alg: AeadAlg::Aes256Gcm,
      chunk_plain_len: DEFAULT_CHUNK_PLAIN_LEN,
      out_coalesce_len: DEFAULT_OUT_COALESCE_LEN,
    }
  }
}

impl ChunkCfg {
  /// Validates configuration parameters.
  pub const fn validate(&self) -> Result<(), Error> {
    if self.chunk_plain_len == 0 || self.out_coalesce_len == 0 {
      return Err(Error::InvalidChunkSize);
    }
    Ok(())
  }
}

/// Summary statistics returned by [`ChunkCoalescer::into_stats`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoalescerStats {
  /// Castagnoli CRC32C across all emitted stored chunks.
  pub crc32c: u32,
  /// Total plaintext bytes accepted.
  pub plain_total: u64,
  /// Total sealed (or passthrough) stored bytes popped.
  pub stored_total: u64,
}

/// Synchronous chunked AEAD sealer and exact-capacity stream output coalescer.
///
/// Every non-final chunk yielded by [`ChunkCoalescer::pop_ready_chunk`] has both
/// `len() == cfg.out_coalesce_len` and `capacity() == cfg.out_coalesce_len`, avoiding
/// over-allocated staging buffers on downstream streaming queues.
pub struct ChunkCoalescer {
  cfg: ChunkCfg,
  cipher: Option<(AeadKey, Vec<u8>)>,
  plain_buf: Zeroizing<Vec<u8>>,
  out_buf: Vec<u8>,
  carry: Vec<u8>,
  carry_off: usize,
  pending_input: (Zeroizing<Vec<u8>>, usize),
  chunk_idx: u64,
  eof: bool,
  plain_total: u64,
  stored_total: u64,
  crc: Crc32cHasher,
}

impl ChunkCoalescer {
  /// Creates a new stream coalescer.
  ///
  /// When `key_and_aad` is `Some((key, base_aad))`, the 24-byte [`ChunkHeader`] is staged
  /// immediately and incoming plaintext is encrypted in `cfg.chunk_plain_len` chunks.
  /// When `None`, plaintext passes through unencrypted in `cfg.out_coalesce_len` blocks.
  pub fn new(
    cfg: ChunkCfg,
    key_and_aad: Option<(&[u8; 32], &[u8])>,
    expected_plain_len: u64,
  ) -> Result<Self, Error> {
    cfg.validate()?;
    let out_buf = Vec::with_capacity(cfg.out_coalesce_len);
    let mut carry = Vec::new();
    let (cipher, plain_buf) = match key_and_aad {
      Some((raw_key, base_aad)) => {
        let aead_key = AeadKey::new(cfg.alg, raw_key)?;
        let hdr = ChunkHeader::new(cfg.alg, cfg.chunk_plain_len, expected_plain_len)?;
        carry.extend_from_slice(&hdr.encode());
        (
          Some((aead_key, base_aad.to_vec())),
          Zeroizing::new(Vec::with_capacity(cfg.chunk_plain_len as usize)),
        )
      }
      None => (None, Zeroizing::new(Vec::new())),
    };

    let mut coalescer = Self {
      cfg,
      cipher,
      plain_buf,
      out_buf,
      carry,
      carry_off: 0,
      pending_input: (Zeroizing::new(Vec::new()), 0),
      chunk_idx: 0,
      eof: false,
      plain_total: 0,
      stored_total: 0,
      crc: Crc32cHasher::new(),
    };
    coalescer.fill_out_from_carry();
    Ok(coalescer)
  }

  /// Returns `true` once [`ChunkCoalescer::finish`] has been called.
  #[must_use]
  pub const fn is_eof(&self) -> bool {
    self.eof
  }

  /// Returns total plaintext bytes consumed into the sealer so far.
  #[must_use]
  pub const fn plain_total(&self) -> u64 {
    self.plain_total
  }

  /// Returns total plaintext bytes consumed plus any buffered unconsumed `pending_input`.
  #[must_use]
  pub fn queued_plain_total(&self) -> u64 {
    let rem = self
      .pending_input
      .0
      .len()
      .saturating_sub(self.pending_input.1) as u64;
    self.plain_total.saturating_add(rem)
  }

  /// Returns `true` when an owned chunk pushed via [`ChunkCoalescer::push_owned_chunk`]
  /// still has unconsumed trailing bytes.
  #[must_use]
  pub fn has_pending_input(&self) -> bool {
    self.pending_input.1 < self.pending_input.0.len()
  }

  /// Consumes a bounded prefix of `bytes` without exceeding the configured output window,
  /// returning how many input bytes were accepted.
  pub fn push_plain_step(&mut self, bytes: &[u8]) -> Result<usize, Error> {
    if bytes.is_empty() || self.eof {
      return Ok(0);
    }
    self.fill_out_from_carry();
    if self.out_buf.len() >= self.cfg.out_coalesce_len || self.carry_off < self.carry.len() {
      return Ok(0);
    }

    if self.cipher.is_none() {
      let room = self.cfg.out_coalesce_len - self.out_buf.len();
      let take = bytes.len().min(room);
      self.out_buf.extend_from_slice(&bytes[..take]);
      self.plain_total = self
        .plain_total
        .checked_add(take as u64)
        .ok_or(Error::ArithmeticOverflow)?;
      return Ok(take);
    }

    let c = self.cfg.chunk_plain_len as usize;
    let mut consumed = 0usize;
    while consumed < bytes.len()
      && self.out_buf.len() < self.cfg.out_coalesce_len
      && self.carry_off == self.carry.len()
    {
      let rem = &bytes[consumed..];
      if self.plain_buf.is_empty() && rem.len() >= c {
        self.emit_sealed_chunk(&rem[..c])?;
        self.plain_total = self
          .plain_total
          .checked_add(c as u64)
          .ok_or(Error::ArithmeticOverflow)?;
        consumed += c;
      } else {
        let need = c - self.plain_buf.len();
        let take = rem.len().min(need);
        self.plain_buf.extend_from_slice(&rem[..take]);
        self.plain_total = self
          .plain_total
          .checked_add(take as u64)
          .ok_or(Error::ArithmeticOverflow)?;
        consumed += take;
        if self.plain_buf.len() == c {
          self.emit_sealed_plain_buf()?;
        }
      }
    }
    Ok(consumed)
  }

  /// Accepts an owned upstream plaintext chunk, retaining any unconsumed tail internally
  /// until pumped through [`ChunkCoalescer::pump_pending`].
  pub fn push_owned_chunk(&mut self, chunk: Vec<u8>) -> Result<(), Error> {
    if self.eof {
      return Err(Error::AlreadyFinished);
    }
    if self.has_pending_input() {
      return Err(Error::PendingInputNotDrained);
    }
    if chunk.is_empty() {
      return Ok(());
    }
    let n = self.push_plain_step(&chunk)?;
    if n < chunk.len() {
      self.pending_input = (Zeroizing::new(chunk), n);
    }
    Ok(())
  }

  /// Advances any internally buffered `pending_input` and carry state.
  ///
  /// Returns `Ok(true)` if an output block is ready to pop or pending input still remains,
  /// or `Ok(false)` when all pending input is drained and more upstream bytes are needed.
  pub fn pump_pending(&mut self) -> Result<bool, Error> {
    self.fill_out_from_carry();
    if self.has_pending_input() {
      let (buf, mut off) = mem::take(&mut self.pending_input);
      let n = self.push_plain_step(&buf[off..])?;
      off += n;
      if off < buf.len() {
        self.pending_input = (buf, off);
      }
    }
    Ok(self.out_buf.len() >= self.cfg.out_coalesce_len || self.has_pending_input())
  }

  /// Marks end of input and seals any remaining trailing plaintext (`< chunk_plain_len`).
  pub fn finish(&mut self) -> Result<(), Error> {
    if self.has_pending_input() {
      return Err(Error::PendingInputNotDrained);
    }
    if self.eof {
      return Ok(());
    }
    self.eof = true;
    if self.cipher.is_some() && !self.plain_buf.is_empty() {
      if self.carry_off > 0 {
        let rem = self.carry.len() - self.carry_off;
        self.carry.copy_within(self.carry_off.., 0);
        self.carry.truncate(rem);
        self.carry_off = 0;
      }
      if let Some((aead_key, base_aad)) = &self.cipher {
        let idx = self.chunk_idx;
        self.chunk_idx += 1;
        aead_key.seal_chunk_into(base_aad, idx, &self.plain_buf, &mut self.carry)?;
      }
      self.plain_buf.clear();
      self.fill_out_from_carry();
    }
    Ok(())
  }

  /// Pops the next ready output chunk of exact capacity `out_coalesce_len` (or final tail).
  pub fn pop_ready_chunk(&mut self) -> Option<Vec<u8>> {
    self.fill_out_from_carry();
    let avail = self.out_buf.len();
    if avail >= self.cfg.out_coalesce_len || (avail > 0 && self.eof) {
      let next = if !self.eof || self.carry_off < self.carry.len() {
        Vec::with_capacity(self.cfg.out_coalesce_len)
      } else {
        Vec::new()
      };
      let chunk = mem::replace(&mut self.out_buf, next);
      self.fill_out_from_carry();
      self.crc.update(&chunk);
      self.stored_total = self.stored_total.saturating_add(chunk.len() as u64);
      Some(chunk)
    } else {
      None
    }
  }

  /// Consumes the coalescer and returns `(crc32c, plain_total, stored_total)`.
  #[must_use]
  pub fn into_stats(self) -> CoalescerStats {
    CoalescerStats {
      crc32c: self.crc.finalize(),
      plain_total: self.plain_total,
      stored_total: self.stored_total,
    }
  }

  fn fill_out_from_carry(&mut self) {
    if self.carry_off < self.carry.len() && self.out_buf.len() < self.cfg.out_coalesce_len {
      let avail = self.carry.len() - self.carry_off;
      let room = self.cfg.out_coalesce_len - self.out_buf.len();
      let take = avail.min(room);
      self
        .out_buf
        .extend_from_slice(&self.carry[self.carry_off..self.carry_off + take]);
      self.carry_off += take;
      if self.carry_off == self.carry.len() {
        self.carry.clear();
        self.carry_off = 0;
      }
    }
  }

  fn emit_sealed_chunk(&mut self, plain_chunk: &[u8]) -> Result<(), Error> {
    let Some((aead_key, base_aad)) = &self.cipher else {
      return Ok(());
    };
    let sealed_len = plain_chunk
      .len()
      .checked_add(CHUNK_OVERHEAD)
      .ok_or(Error::ArithmeticOverflow)?;
    let room = self.cfg.out_coalesce_len - self.out_buf.len();
    let idx = self.chunk_idx;
    self.chunk_idx += 1;

    if sealed_len <= room {
      aead_key.seal_chunk_into(base_aad, idx, plain_chunk, &mut self.out_buf)?;
    } else {
      self.carry.clear();
      self.carry_off = 0;
      aead_key.seal_chunk_into(base_aad, idx, plain_chunk, &mut self.carry)?;
      self.fill_out_from_carry();
    }
    Ok(())
  }

  fn emit_sealed_plain_buf(&mut self) -> Result<(), Error> {
    let Some((aead_key, base_aad)) = &self.cipher else {
      return Ok(());
    };
    let sealed_len = self
      .plain_buf
      .len()
      .checked_add(CHUNK_OVERHEAD)
      .ok_or(Error::ArithmeticOverflow)?;
    let room = self.cfg.out_coalesce_len - self.out_buf.len();
    let idx = self.chunk_idx;
    self.chunk_idx += 1;

    if sealed_len <= room {
      aead_key.seal_chunk_into(base_aad, idx, &self.plain_buf, &mut self.out_buf)?;
    } else {
      self.carry.clear();
      self.carry_off = 0;
      aead_key.seal_chunk_into(base_aad, idx, &self.plain_buf, &mut self.carry)?;
      self.fill_out_from_carry();
    }
    self.plain_buf.clear();
    Ok(())
  }
}
