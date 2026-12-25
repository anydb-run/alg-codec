//! Bijective, prefix-free, order-preserving variable-length byte encoding.
//!
//! Ascending format:
//! - Every byte `b != 0x00` is emitted verbatim as `[b]`.
//! - Every `0x00` byte is escaped as `[0x00, 0xFF]`.
//! - The field terminates with `[0x00, 0x00]`.
//!
//! Overhead is exactly 2 bytes for inputs without NUL bytes, and strictly
//! preserves lexicographical byte order while preventing any encoded value
//! from being a prefix of another.
//!
//! Descending format is the exact bitwise complement of the ascending format:
//! - Every byte `b != 0x00` is emitted as `[!b]`.
//! - Every `0x00` byte is escaped as `[0xFF, 0x00]`.
//! - The field terminates with `[0xFF, 0xFF]`.

use alloc::{borrow::Cow, vec::Vec};

use crate::{
  error::Error,
  simd::{first_byte, first_zero, invert_copy},
  sink::KeySink,
};

pub(crate) const ESC_BYTE: u8 = 0x00;
pub(crate) const ESC_DATA: u8 = 0xFF;
pub(crate) const ESC_TERM: u8 = 0x00;

pub(crate) const DESC_ESC_BYTE: u8 = 0xFF;
pub(crate) const DESC_ESC_DATA: u8 = 0x00;
pub(crate) const DESC_ESC_TERM: u8 = 0xFF;

const INV_CHUNK: usize = 64;

#[inline]
fn extend_inverted(mut run: &[u8], buf: &mut [u8; INV_CHUNK], out: &mut impl KeySink) {
  while !run.is_empty() {
    let take = run.len().min(INV_CHUNK);
    invert_copy(&run[..take], &mut buf[..take]);
    out.extend_from_slice(&buf[..take]);
    run = &run[take..];
  }
}

/// Appends the unterminated zero-escaped ascending representation of `src`.
///
/// Suitable for constructing prefix lower bounds passed into `prefix_bounds`.
pub fn encode_bytes_prefix(src: &[u8], out: &mut impl KeySink) {
  out.reserve(src.len());
  let mut rem = src;
  while let Some(pos) = first_zero(rem) {
    out.extend_from_slice(&rem[..pos]);
    out.extend_from_slice(&[ESC_BYTE, ESC_DATA]);
    rem = &rem[pos + 1..];
  }
  out.extend_from_slice(rem);
}

/// Appends a terminated, prefix-free, order-preserving encoding of `src`.
pub fn encode_bytes(src: &[u8], out: &mut impl KeySink) {
  out.reserve(src.len() + 2);
  encode_bytes_prefix(src, out);
  out.extend_from_slice(&[ESC_BYTE, ESC_TERM]);
}

/// Appends the unterminated bitwise-complement representation of `src`.
pub fn encode_bytes_desc_prefix(src: &[u8], out: &mut impl KeySink) {
  out.reserve(src.len());
  let mut rem = src;
  let mut buf = [0u8; INV_CHUNK];
  while let Some(pos) = first_zero(rem) {
    extend_inverted(&rem[..pos], &mut buf, out);
    out.extend_from_slice(&[DESC_ESC_BYTE, DESC_ESC_DATA]);
    rem = &rem[pos + 1..];
  }
  extend_inverted(rem, &mut buf, out);
}

/// Appends a terminated, prefix-free, strictly order-reversing encoding of `src`.
pub fn encode_bytes_desc(src: &[u8], out: &mut impl KeySink) {
  out.reserve(src.len() + 2);
  encode_bytes_desc_prefix(src, out);
  out.extend_from_slice(&[DESC_ESC_BYTE, DESC_ESC_TERM]);
}

fn decode_bytes_tail_into(
  raw: &[u8],
  mut offset: usize,
  out: &mut Vec<u8>,
) -> Result<usize, Error> {
  loop {
    let Some(rem) = raw.get(offset..) else {
      out.clear();
      return Err(Error::Truncated);
    };
    let Some(pos) = first_zero(rem) else {
      out.clear();
      return Err(Error::Truncated);
    };
    out.extend_from_slice(&rem[..pos]);
    let esc_pos = offset + pos;
    let Some(&next) = raw.get(esc_pos + 1) else {
      out.clear();
      return Err(Error::Truncated);
    };
    match next {
      ESC_TERM => return Ok(esc_pos + 2),
      ESC_DATA => {
        out.push(0x00);
        offset = esc_pos + 2;
      }
      _ => {
        out.clear();
        return Err(Error::InvalidEscape);
      }
    }
  }
}

/// Strictly decodes one ascending byte field from the start of `raw` into `out`,
/// clearing `out` first.
///
/// Returns `bytes_consumed` and clears `out` on error while preserving its capacity.
pub fn decode_bytes_into(raw: &[u8], out: &mut Vec<u8>) -> Result<usize, Error> {
  out.clear();
  decode_bytes_tail_into(raw, 0, out)
}

/// Strictly decodes one ascending byte field from the start of `raw`, borrowing
/// zero-copy when the payload contains no escaped `0x00` bytes.
///
/// Returns `(decoded_bytes, bytes_consumed)`. Rejects truncated sequences and
/// any non-canonical escape byte other than `0x00` or `0xFF`.
pub fn decode_bytes_cow(raw: &[u8]) -> Result<(Cow<'_, [u8]>, usize), Error> {
  let pos = first_zero(raw).ok_or(Error::Truncated)?;
  let next = *raw.get(pos + 1).ok_or(Error::Truncated)?;
  match next {
    ESC_TERM => Ok((Cow::Borrowed(&raw[..pos]), pos + 2)),
    ESC_DATA => {
      let mut out = Vec::with_capacity(pos + 16);
      out.extend_from_slice(&raw[..pos]);
      out.push(0x00);
      let consumed = decode_bytes_tail_into(raw, pos + 2, &mut out)?;
      Ok((Cow::Owned(out), consumed))
    }
    _ => Err(Error::InvalidEscape),
  }
}

/// Strictly decodes one ascending byte field from the start of `raw`.
///
/// Returns `(decoded_bytes, bytes_consumed)`. Rejects truncated sequences and
/// any non-canonical escape byte other than `0x00` or `0xFF`.
pub fn decode_bytes(raw: &[u8]) -> Result<(Vec<u8>, usize), Error> {
  let mut out = Vec::new();
  let consumed = decode_bytes_into(raw, &mut out)?;
  Ok((out, consumed))
}

/// Strictly decodes one descending byte field from the start of `raw` into `out`,
/// clearing `out` first.
///
/// Returns `bytes_consumed` and clears `out` on error while preserving its capacity.
pub fn decode_bytes_desc_into(raw: &[u8], out: &mut Vec<u8>) -> Result<usize, Error> {
  out.clear();
  let mut offset = 0usize;
  let mut buf = [0u8; INV_CHUNK];
  loop {
    let Some(rem) = raw.get(offset..) else {
      out.clear();
      return Err(Error::Truncated);
    };
    let Some(pos) = first_byte(rem, DESC_ESC_BYTE) else {
      out.clear();
      return Err(Error::Truncated);
    };
    extend_inverted(&rem[..pos], &mut buf, out);
    let esc_pos = offset + pos;
    let Some(&next) = raw.get(esc_pos + 1) else {
      out.clear();
      return Err(Error::Truncated);
    };
    match next {
      DESC_ESC_TERM => return Ok(esc_pos + 2),
      DESC_ESC_DATA => {
        out.push(0x00);
        offset = esc_pos + 2;
      }
      _ => {
        out.clear();
        return Err(Error::InvalidEscape);
      }
    }
  }
}

/// Strictly decodes one descending byte field from the start of `raw`.
///
/// Returns `(decoded_bytes, bytes_consumed)`. Rejects truncated sequences and
/// any non-canonical escape byte other than `0xFF` or `0x00`.
pub fn decode_bytes_desc(raw: &[u8]) -> Result<(Vec<u8>, usize), Error> {
  let mut out = Vec::new();
  let consumed = decode_bytes_desc_into(raw, &mut out)?;
  Ok((out, consumed))
}
