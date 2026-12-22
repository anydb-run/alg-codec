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

use alloc::vec::Vec;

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
    let mut run = &rem[..pos];
    while !run.is_empty() {
      let take = run.len().min(INV_CHUNK);
      invert_copy(&run[..take], &mut buf[..take]);
      out.extend_from_slice(&buf[..take]);
      run = &run[take..];
    }
    out.extend_from_slice(&[DESC_ESC_BYTE, DESC_ESC_DATA]);
    rem = &rem[pos + 1..];
  }
  while !rem.is_empty() {
    let take = rem.len().min(INV_CHUNK);
    invert_copy(&rem[..take], &mut buf[..take]);
    out.extend_from_slice(&buf[..take]);
    rem = &rem[take..];
  }
}

/// Appends a terminated, prefix-free, strictly order-reversing encoding of `src`.
pub fn encode_bytes_desc(src: &[u8], out: &mut impl KeySink) {
  out.reserve(src.len() + 2);
  encode_bytes_desc_prefix(src, out);
  out.extend_from_slice(&[DESC_ESC_BYTE, DESC_ESC_TERM]);
}

/// Strictly decodes one ascending byte field from the start of `raw`.
///
/// Returns `(decoded_bytes, bytes_consumed)`. Rejects truncated sequences and
/// any non-canonical escape byte other than `0x00` or `0xFF`.
pub fn decode_bytes(raw: &[u8]) -> Result<(Vec<u8>, usize), Error> {
  let mut out = Vec::new();
  let mut offset = 0usize;
  loop {
    let rem = raw.get(offset..).ok_or(Error::Truncated)?;
    let Some(pos) = first_zero(rem) else {
      return Err(Error::Truncated);
    };
    out.extend_from_slice(&rem[..pos]);
    let esc_pos = offset + pos;
    let next = *raw.get(esc_pos + 1).ok_or(Error::Truncated)?;
    match next {
      ESC_TERM => return Ok((out, esc_pos + 2)),
      ESC_DATA => {
        out.push(0x00);
        offset = esc_pos + 2;
      }
      _ => return Err(Error::InvalidEscape),
    }
  }
}

/// Strictly decodes one descending byte field from the start of `raw`.
///
/// Returns `(decoded_bytes, bytes_consumed)`. Rejects truncated sequences and
/// any non-canonical escape byte other than `0xFF` or `0x00`.
pub fn decode_bytes_desc(raw: &[u8]) -> Result<(Vec<u8>, usize), Error> {
  let mut out = Vec::new();
  let mut offset = 0usize;
  let mut buf = [0u8; INV_CHUNK];
  loop {
    let rem = raw.get(offset..).ok_or(Error::Truncated)?;
    let Some(pos) = first_byte(rem, DESC_ESC_BYTE) else {
      return Err(Error::Truncated);
    };
    let mut run = &rem[..pos];
    while !run.is_empty() {
      let take = run.len().min(INV_CHUNK);
      invert_copy(&run[..take], &mut buf[..take]);
      out.extend_from_slice(&buf[..take]);
      run = &run[take..];
    }
    let esc_pos = offset + pos;
    let next = *raw.get(esc_pos + 1).ok_or(Error::Truncated)?;
    match next {
      DESC_ESC_TERM => return Ok((out, esc_pos + 2)),
      DESC_ESC_DATA => {
        out.push(0x00);
        offset = esc_pos + 2;
      }
      _ => return Err(Error::InvalidEscape),
    }
  }
}
