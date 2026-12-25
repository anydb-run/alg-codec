//! Canonical unsigned LEB128 and zigzag signed 64-bit varint primitives.
//!
//! Rejects truncated inputs, 64-bit overflows (`> 10` bytes or 10th byte `> 1`),
//! and non-canonical multi-byte encodings with a redundant zero terminating byte
//! (`shift > 0 && byte == 0`, such as `[0x80, 0x00]` or `[0x81, 0x80, 0x00]`).

use crate::{Error, Result};

/// Maximum encoded byte length of a canonical 64-bit LEB128 varint.
pub const MAX_VARINT_LEN: usize = 10;

/// Returns the canonical LEB128 encoded byte length of `v` (`1..=10`).
#[inline]
pub const fn varint_len(v: u64) -> usize {
  ((v | 1).ilog2() as usize) / 7 + 1
}

/// Maps signed `i64` onto unsigned `u64` via TiKV/Protobuf zigzag encoding.
#[inline]
pub const fn zigzag_encode(v: i64) -> u64 {
  ((v as u64) << 1) ^ ((v >> 63) as u64)
}

/// Reverses [`zigzag_encode`] back to signed `i64`.
#[inline]
pub const fn zigzag_decode(raw: u64) -> i64 {
  ((raw >> 1) as i64) ^ (-((raw & 1) as i64))
}

/// Encodes `v` as canonical unsigned LEB128 into `buf` without heap allocation,
/// returning the initialized prefix slice (`1..=10` bytes).
#[inline]
pub fn encode_var_u64(mut v: u64, buf: &mut [u8; MAX_VARINT_LEN]) -> &[u8] {
  let mut idx = 0usize;
  while v >= 0x80 {
    buf[idx] = (v as u8) | 0x80;
    v >>= 7;
    idx += 1;
  }
  buf[idx] = v as u8;
  &buf[..=idx]
}

/// Encodes signed `v` using zigzag + canonical unsigned LEB128 into `buf`
/// without heap allocation, returning the initialized prefix slice.
#[inline]
pub fn encode_var_i64(v: i64, buf: &mut [u8; MAX_VARINT_LEN]) -> &[u8] {
  encode_var_u64(zigzag_encode(v), buf)
}

/// Writes canonical unsigned LEB128 `v` into `out`, returning bytes written or [`Error::Eof`].
#[inline]
pub fn write_var_u64(v: u64, out: &mut [u8]) -> Result<usize> {
  let mut buf = [0u8; MAX_VARINT_LEN];
  let encoded = encode_var_u64(v, &mut buf);
  let dst = out.get_mut(..encoded.len()).ok_or(Error::Eof)?;
  dst.copy_from_slice(encoded);
  Ok(encoded.len())
}

/// Writes zigzag-encoded signed `v` into `out`, returning bytes written or [`Error::Eof`].
#[inline]
pub fn write_var_i64(v: i64, out: &mut [u8]) -> Result<usize> {
  write_var_u64(zigzag_encode(v), out)
}

/// Appends canonical unsigned LEB128 `v` onto `out`.
#[inline]
pub fn push_var_u64(out: &mut Vec<u8>, v: u64) {
  let mut buf = [0u8; MAX_VARINT_LEN];
  out.extend_from_slice(encode_var_u64(v, &mut buf));
}

/// Appends zigzag-encoded signed `v` onto `out`.
#[inline]
pub fn push_var_i64(out: &mut Vec<u8>, v: i64) {
  push_var_u64(out, zigzag_encode(v));
}

/// Decodes one canonical unsigned LEB128 varint from `raw`, returning `(value, bytes_read)`.
///
/// Returns [`Error::Eof`] on truncated input and [`Error::BitPattern`] on 64-bit
/// overflow or redundant multi-byte trailing zero (`[0x80, 0x00]`, `[0x81, 0x80, 0x00]`).
#[inline]
pub fn decode_var_u64(raw: &[u8]) -> Result<(u64, usize)> {
  let mut cur = raw;
  decode_var_u64_dir::<false>(&mut cur, Error::Eof, Error::BitPattern)
}

/// Decodes one canonical signed zigzag LEB128 varint from `raw`, returning `(value, bytes_read)`.
#[inline]
pub fn decode_var_i64(raw: &[u8]) -> Result<(i64, usize)> {
  let (raw_u, used) = decode_var_u64(raw)?;
  Ok((zigzag_decode(raw_u), used))
}

/// Canonical unsigned LEB128 decoder reading from either end of `inp` with caller-supplied errors.
#[inline]
pub(crate) fn decode_var_u64_dir<const REV: bool>(
  inp: &mut &[u8],
  eof_err: Error,
  bad_err: Error,
) -> Result<(u64, usize)> {
  let mut v = 0u64;
  for (idx, shift) in (0..64).step_by(7).enumerate() {
    let b = if REV {
      *inp.split_off_last().ok_or(eof_err)?
    } else {
      *inp.split_off_first().ok_or(eof_err)?
    };
    if (shift == 63 && b > 1) || (shift != 0 && b == 0) {
      return Err(bad_err);
    }
    v |= u64::from(b & 0x7F) << shift;
    if b < 0x80 {
      return Ok((v, idx + 1));
    }
  }
  Err(bad_err)
}
