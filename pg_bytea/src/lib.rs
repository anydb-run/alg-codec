//! PostgreSQL bytea text and strict contiguous hexadecimal conversion.
//! No whitespace is skipped. Raw binary protocol values require no conversion.

pub mod error;

use std::io;

use error::Error;
use memchr::memchr;

const PREFIX: &[u8] = br"\x";
const INVALID: u8 = 0xff;
const DIGIT: [u8; 256] = {
  let mut table = [INVALID; 256];
  let mut i = 0;
  while i < 16 {
    if i < 10 {
      table[b'0' as usize + i] = i as u8;
    } else {
      table[b'a' as usize + i - 10] = i as u8;
      table[b'A' as usize + i - 10] = i as u8;
    }
    i += 1;
  }
  table
};

const PAIR: [[u8; 2]; 256] = {
  let alphabet = b"0123456789abcdef";
  let mut table = [[0; 2]; 256];
  let mut i = 0;
  while i < 256 {
    table[i] = [alphabet[i >> 4], alphabet[i & 15]];
    i += 1;
  }
  table
};

/// Append lowercase hexadecimal digits without a prefix.
#[inline]
pub fn write_hex(raw: &[u8], out: &mut Vec<u8>) {
  out.reserve(raw.len() * 2);
  let (block, tail) = raw.as_chunks::<8>();
  for chunk in block {
    out.extend_from_slice(chunk.map(|byte| PAIR[byte as usize]).as_flattened());
  }
  for &byte in tail {
    out.extend_from_slice(&PAIR[byte as usize]);
  }
}

/// Append lowercase hexadecimal digits to a string without a prefix.
#[inline]
pub fn append_hex(raw: &[u8], out: &mut String) {
  // SAFETY: write_hex only appends complete ASCII pairs, including on unwind.
  unsafe { write_hex(raw, out.as_mut_vec()) }
}

/// Append a lowercase hexadecimal bytea field including its backslash-x prefix.
#[inline]
pub fn write(raw: &[u8], out: &mut Vec<u8>) {
  out.reserve(raw.len().saturating_mul(2).saturating_add(2));
  out.extend_from_slice(PREFIX);
  write_hex(raw, out);
}

/// Return a lowercase hexadecimal bytea field including the prefix.
pub fn encode(raw: &[u8]) -> String {
  let mut out = Vec::new();
  write(raw, &mut out);
  // SAFETY: write emits only the ASCII prefix and ASCII digit pairs.
  unsafe { String::from_utf8_unchecked(out) }
}

/// Return lowercase hexadecimal digits without a prefix.
pub fn encode_hex(raw: &[u8]) -> String {
  let mut out = Vec::new();
  write_hex(raw, &mut out);
  // SAFETY: every encoded pair comes from the ASCII alphabet above.
  unsafe { String::from_utf8_unchecked(out) }
}

fn hex_into(raw: &[u8], out: &mut Vec<u8>) -> Result<(), Error> {
  let (pair, tail) = raw.as_chunks::<2>();
  if !tail.is_empty() {
    return Err(Error::OddLength);
  }
  out.reserve(pair.len());
  for &[a, b] in pair {
    let hi = DIGIT[a as usize];
    let lo = DIGIT[b as usize];
    if hi | lo == INVALID {
      out.clear();
      return Err(Error::Digit);
    }
    out.push((hi << 4) | lo);
  }
  Ok(())
}

/// Decode a contiguous sequence of hex pairs without a prefix.
pub fn decode_hex(raw: &[u8]) -> Result<Vec<u8>, Error> {
  let mut out = Vec::new();
  hex_into(raw, &mut out)?;
  Ok(out)
}

// Return true if the result occupies the scratch buffer.
fn decode_into(raw: &[u8], out: &mut Vec<u8>) -> Result<bool, Error> {
  out.clear();
  if let [b'\\', b'x' | b'X', body @ ..] = raw {
    hex_into(body, out)?;
    return Ok(true);
  }
  let Some(pos) = memchr(b'\\', raw) else {
    return Ok(false);
  };
  out.reserve(raw.len());
  out.extend_from_slice(&raw[..pos]);
  let mut tail = &raw[pos..];
  loop {
    tail = match &tail[1..] {
      [b'\\', rest @ ..] => {
        out.push(b'\\');
        rest
      }
      [a @ b'0'..=b'3', b @ b'0'..=b'7', c @ b'0'..=b'7', rest @ ..] => {
        out.push(((a - b'0') << 6) | ((b - b'0') << 3) | (c - b'0'));
        rest
      }
      _ => {
        out.clear();
        return Err(Error::Escape);
      }
    };
    if tail.first() == Some(&b'\\') {
      continue;
    }
    let Some(next) = memchr(b'\\', tail) else {
      break;
    };
    out.extend_from_slice(&tail[..next]);
    tail = &tail[next..];
  }
  out.extend_from_slice(tail);
  Ok(true)
}

/// Decode hex (lowercase or uppercase marker), doubled backslashes and
/// three-digit octal escapes. Plain input is borrowed directly. Scratch is
/// cleared on entry and on error. Its capacity is retained for reuse.
pub fn decode<'a>(raw: &'a [u8], scratch: &'a mut Vec<u8>) -> Result<&'a [u8], Error> {
  Ok(if decode_into(raw, scratch)? {
    scratch
  } else {
    raw
  })
}

/// Decode the same text format into an owned byte vector.
pub fn decode_owned(raw: &[u8]) -> Result<Vec<u8>, Error> {
  let mut out = Vec::new();
  Ok(if decode_into(raw, &mut out)? {
    out
  } else {
    raw.to_vec()
  })
}

/// Decode one ASCII hexadecimal digit, accepting either case.
#[inline]
pub const fn hex_digit(byte: u8) -> Option<u8> {
  match DIGIT[byte as usize] {
    INVALID => None,
    digit => Some(digit),
  }
}

/// Stream lowercase hex without a prefix, allocating no heap buffer.
pub fn write_hex_to<W: io::Write + ?Sized>(raw: &[u8], out: &mut W) -> io::Result<()> {
  let mut buf = [[0; 2]; 256];
  for chunk in raw.chunks(buf.len()) {
    let block = &mut buf[..chunk.len()];
    for (slot, &byte) in block.iter_mut().zip(chunk) {
      *slot = PAIR[byte as usize];
    }
    out.write_all(block.as_flattened())?;
  }
  Ok(())
}
