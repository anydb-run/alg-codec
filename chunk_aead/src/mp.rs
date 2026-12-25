//! Packed multipart container header (`CHKMP001`) and CRC32C trailing index (`CHKIDX01`).

use crc32c_simd::crc32c;

use crate::error::Error;

/// Magic bytes identifying a packed multipart container header.
pub const MP_MAGIC: &[u8; 8] = b"CHKMP001";

/// Magic bytes identifying the trailing multipart directory footer.
pub const IDX_MAGIC: &[u8; 8] = b"CHKIDX01";

/// Minimum header length in bytes (`magic(8) || tag_len(2) || part_cnt(4)`).
pub const MP_MIN_HDR_LEN: usize = 14;

/// Fixed byte width of each [`PartSpan`] entry in the trailing index (`40` bytes).
pub const MP_ENTRY_LEN: usize = 40;

/// Fixed byte width of the trailing footer (`index_off(8) || part_cnt(4) || crc(4) || magic(8)`).
pub const MP_TRAILER_LEN: usize = 24;

/// Fixed-width (`40B`) directory entry locating one encrypted part inside a packed container.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartSpan {
  /// Caller-assigned strictly increasing 1-based part number (`>= 1`).
  pub part_num: u32,
  /// Plaintext chunk granularity of this part (`0` for unchunked legacy parts).
  pub chunk_plain_len: u32,
  /// Byte offset of the part payload inside the packed container.
  pub data_off: u64,
  /// Byte length of the stored sealed part payload.
  pub stored_len: u64,
  /// Cumulative plaintext byte offset of this part in the assembled object.
  pub plain_off: u64,
  /// Plaintext byte length of this part.
  pub plain_len: u64,
}

/// Decoded 24-byte trailing directory pointer and integrity checksum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MpTrailer {
  /// Byte offset where the serialized [`PartSpan`] table begins.
  pub index_off: u64,
  /// Number of [`PartSpan`] entries in the index table.
  pub part_cnt: u32,
  /// Castagnoli CRC32C across the serialized [`PartSpan`] index table bytes.
  pub index_crc: u32,
}

fn read_u32_be(slice: &[u8], off: usize) -> Result<u32, Error> {
  let bytes: [u8; 4] = slice
    .get(off..off + 4)
    .and_then(|s| s.try_into().ok())
    .ok_or(Error::Truncated)?;
  Ok(u32::from_be_bytes(bytes))
}

fn read_u64_be(slice: &[u8], off: usize) -> Result<u64, Error> {
  let bytes: [u8; 8] = slice
    .get(off..off + 8)
    .and_then(|s| s.try_into().ok())
    .ok_or(Error::Truncated)?;
  Ok(u64::from_be_bytes(bytes))
}

/// Encodes the variable-length multipart container header (`magic || tag_len || tag || part_cnt`).
pub fn encode_mp_header(tag: &[u8], part_cnt: u32) -> Result<Vec<u8>, Error> {
  let tag_len = u16::try_from(tag.len()).map_err(|_| Error::TagTooLong)?;
  let mut hdr = Vec::with_capacity(MP_MIN_HDR_LEN + usize::from(tag_len));
  hdr.extend_from_slice(MP_MAGIC);
  hdr.extend_from_slice(&tag_len.to_be_bytes());
  hdr.extend_from_slice(tag);
  hdr.extend_from_slice(&part_cnt.to_be_bytes());
  Ok(hdr)
}

/// Computes the full byte length of a multipart header from a `>= 10`-byte prefix.
pub fn mp_header_len(prefix: &[u8]) -> Result<usize, Error> {
  if prefix.len() < 10 {
    return Err(Error::Truncated);
  }
  if prefix.get(..8) != Some(MP_MAGIC.as_slice()) {
    return Err(Error::InvalidHeader);
  }
  let tag_len_bytes: [u8; 2] = prefix[8..10].try_into().map_err(|_| Error::Truncated)?;
  let tag_len = usize::from(u16::from_be_bytes(tag_len_bytes));
  MP_MIN_HDR_LEN
    .checked_add(tag_len)
    .ok_or(Error::ArithmeticOverflow)
}

/// Decodes a multipart header, borrowing `(tag, part_cnt, hdr_len)` from `raw`.
pub fn decode_mp_header(raw: &[u8]) -> Result<(&[u8], u32, usize), Error> {
  let hdr_len = mp_header_len(raw)?;
  if raw.len() < hdr_len {
    return Err(Error::Truncated);
  }
  let tag_end = hdr_len - 4;
  let tag = &raw[10..tag_end];
  let part_cnt = read_u32_be(raw, tag_end)?;
  Ok((tag, part_cnt, hdr_len))
}

/// Serializes the trailing [`PartSpan`] directory table followed by the 24-byte CRC32C trailer.
pub fn encode_mp_index_trailer(entries: &[PartSpan], index_off: u64) -> Result<Vec<u8>, Error> {
  let part_cnt = u32::try_from(entries.len()).map_err(|_| Error::ArithmeticOverflow)?;
  let idx_bytes_len = entries
    .len()
    .checked_mul(MP_ENTRY_LEN)
    .ok_or(Error::ArithmeticOverflow)?;
  let total_len = idx_bytes_len
    .checked_add(MP_TRAILER_LEN)
    .ok_or(Error::ArithmeticOverflow)?;
  let mut out = Vec::with_capacity(total_len);
  for e in entries {
    out.extend_from_slice(&e.part_num.to_be_bytes());
    out.extend_from_slice(&e.chunk_plain_len.to_be_bytes());
    out.extend_from_slice(&e.data_off.to_be_bytes());
    out.extend_from_slice(&e.stored_len.to_be_bytes());
    out.extend_from_slice(&e.plain_off.to_be_bytes());
    out.extend_from_slice(&e.plain_len.to_be_bytes());
  }
  let index_crc = crc32c(&out);
  out.extend_from_slice(&index_off.to_be_bytes());
  out.extend_from_slice(&part_cnt.to_be_bytes());
  out.extend_from_slice(&index_crc.to_be_bytes());
  out.extend_from_slice(IDX_MAGIC);
  Ok(out)
}

/// Validates and decodes the 24-byte trailing footer against container bounds and `max_parts`.
pub fn decode_mp_trailer(
  trailer: &[u8],
  total_blob_len: u64,
  min_index_off: u64,
  max_parts: u32,
) -> Result<MpTrailer, Error> {
  if trailer.len() != MP_TRAILER_LEN || trailer.get(16..24) != Some(IDX_MAGIC.as_slice()) {
    return Err(Error::InvalidTrailer);
  }
  let index_off = read_u64_be(trailer, 0)?;
  let part_cnt = read_u32_be(trailer, 8)?;
  let index_crc = read_u32_be(trailer, 12)?;
  if part_cnt > max_parts {
    return Err(Error::TooManyParts {
      count: part_cnt,
      max_parts,
    });
  }
  let index_bytes_len = u64::from(part_cnt)
    .checked_mul(MP_ENTRY_LEN as u64)
    .ok_or(Error::ArithmeticOverflow)?;
  let expect_total = index_off
    .checked_add(index_bytes_len)
    .and_then(|v| v.checked_add(MP_TRAILER_LEN as u64))
    .ok_or(Error::ArithmeticOverflow)?;
  if index_off < min_index_off || expect_total != total_blob_len {
    return Err(Error::InvalidTrailer);
  }
  Ok(MpTrailer {
    index_off,
    part_cnt,
    index_crc,
  })
}

/// Verifies the CRC32C and decodes `part_cnt` non-overlapping, strictly ordered [`PartSpan`] records.
pub fn decode_mp_index(
  index_bytes: &[u8],
  part_cnt: u32,
  expected_crc: u32,
  hdr_end: u64,
  index_off: u64,
) -> Result<Vec<PartSpan>, Error> {
  let expect_len = (part_cnt as usize)
    .checked_mul(MP_ENTRY_LEN)
    .ok_or(Error::ArithmeticOverflow)?;
  if index_bytes.len() != expect_len || crc32c(index_bytes) != expected_crc {
    return Err(Error::CorruptIndex);
  }
  let mut entries = Vec::with_capacity(part_cnt as usize);
  let mut expected_plain_off = 0u64;
  let mut prev_part_num = 0u32;
  let mut prev_data_end = hdr_end;
  for i in 0..part_cnt as usize {
    let base = i * MP_ENTRY_LEN;
    let part_num = read_u32_be(index_bytes, base)?;
    let chunk_plain_len = read_u32_be(index_bytes, base + 4)?;
    let data_off = read_u64_be(index_bytes, base + 8)?;
    let stored_len = read_u64_be(index_bytes, base + 16)?;
    let plain_off = read_u64_be(index_bytes, base + 24)?;
    let plain_len = read_u64_be(index_bytes, base + 32)?;
    let data_end = data_off
      .checked_add(stored_len)
      .ok_or(Error::ArithmeticOverflow)?;
    if part_num <= prev_part_num
      || data_off < prev_data_end
      || data_end > index_off
      || plain_off != expected_plain_off
    {
      return Err(Error::CorruptIndex);
    }
    prev_part_num = part_num;
    prev_data_end = data_end;
    expected_plain_off = plain_off
      .checked_add(plain_len)
      .ok_or(Error::ArithmeticOverflow)?;
    entries.push(PartSpan {
      part_num,
      chunk_plain_len,
      data_off,
      stored_len,
      plain_off,
      plain_len,
    });
  }
  Ok(entries)
}
