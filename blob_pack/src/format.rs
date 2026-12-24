//! Canonical binary layout constants, needle span descriptor, and trailer codec.

use crc32c_simd::crc32c;

use crate::error::Error;

/// Canonical magic bytes at the start of every `PackTrailer`.
pub const MAGIC: [u8; 4] = *b"BLPK";

/// Current canonical pack volume format version.
pub const VERSION: u16 = 1;

/// Minimum supported alignment exponent (`1 << 6 = 64` bytes).
pub const MIN_ALIGN_SHIFT: u8 = 6;

/// Maximum supported alignment exponent (`1 << 16 = 65536` bytes).
pub const MAX_ALIGN_SHIFT: u8 = 16;

/// Fixed needle header width (`blob_id: u64`, `raw_len: u32`, `crc32c: u32`).
pub const NEEDLE_HDR_LEN: usize = 16;

/// Fixed trailer width appended at the end of every immutable pack volume.
pub const TRAILER_LEN: usize = 48;

/// Sub-header length preceding the embedded `ptr_mph` and `eliasfano` sections.
pub(crate) const INDEX_HDR_LEN: usize = 8;

/// Physical byte span of one needle inside an immutable pack volume.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NeedleSpan {
  /// Byte offset of the needle header from the start of the pack volume.
  pub offset: u64,
  /// Unpadded payload length in bytes.
  pub raw_len: u32,
  /// Header plus payload length (`NEEDLE_HDR_LEN + raw_len`) to fetch in one range read.
  pub record_len: u32,
}

/// Validated metadata extracted from the trailing 48 bytes of a pack volume.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackTrailer {
  /// Format version (`VERSION`).
  pub version: u16,
  /// Power-of-two alignment exponent (`align = 1 << align_shift`).
  pub align_shift: u8,
  /// Immutable volume identifier.
  pub pack_id: u64,
  /// Number of distinct needles stored in the volume.
  pub entry_n: u32,
  /// Byte offset where the serialized index section begins.
  pub index_offset: u64,
  /// Byte length of the serialized index section.
  pub index_len: u64,
  /// CRC32C checksum covering the serialized index section.
  pub index_crc32c: u32,
}

impl PackTrailer {
  /// Returns the byte alignment (`1 << align_shift`).
  #[inline]
  pub const fn align(&self) -> u64 {
    1u64 << self.align_shift
  }

  /// Encodes the trailer into a fixed 48-byte canonical representation.
  pub fn encode(&self) -> [u8; TRAILER_LEN] {
    let mut out = [0u8; TRAILER_LEN];
    out[0..4].copy_from_slice(&MAGIC);
    out[4..6].copy_from_slice(&self.version.to_le_bytes());
    out[6] = self.align_shift;
    out[7] = 0;
    out[8..16].copy_from_slice(&self.pack_id.to_le_bytes());
    out[16..20].copy_from_slice(&self.entry_n.to_le_bytes());
    out[20..24].copy_from_slice(&0u32.to_le_bytes());
    out[24..32].copy_from_slice(&self.index_offset.to_le_bytes());
    out[32..40].copy_from_slice(&self.index_len.to_le_bytes());
    out[40..44].copy_from_slice(&self.index_crc32c.to_le_bytes());
    let tcrc = crc32c(&out[0..44]);
    out[44..48].copy_from_slice(&tcrc.to_le_bytes());
    out
  }

  /// Strictly validates magic, version, reserved bytes, alignment, and trailer CRC32C.
  pub fn decode(raw: &[u8]) -> Result<Self, Error> {
    if raw.len() != TRAILER_LEN {
      return Err(Error::Truncated);
    }
    if raw[0..4] != MAGIC {
      return Err(Error::InvalidFormat);
    }
    let expected_crc = read_u32_le(raw, 44);
    if crc32c(&raw[0..44]) != expected_crc {
      return Err(Error::ChecksumMismatch);
    }
    let version = read_u16_le(raw, 4);
    if version != VERSION {
      return Err(Error::UnsupportedVersion);
    }
    let align_shift = raw[6];
    if !(MIN_ALIGN_SHIFT..=MAX_ALIGN_SHIFT).contains(&align_shift) {
      return Err(Error::InvalidAlignment);
    }
    if raw[7] != 0 || read_u32_le(raw, 20) != 0 {
      return Err(Error::InvalidFormat);
    }
    let entry_n = read_u32_le(raw, 16);
    if entry_n == 0 {
      return Err(Error::InvalidLayout);
    }
    Ok(Self {
      version,
      align_shift,
      pack_id: read_u64_le(raw, 8),
      entry_n,
      index_offset: read_u64_le(raw, 24),
      index_len: read_u64_le(raw, 32),
      index_crc32c: read_u32_le(raw, 40),
    })
  }
}

#[inline]
pub(crate) fn align_up(value: u64, align: u64) -> Option<u64> {
  let mask = align - 1;
  value.checked_add(mask).map(|v| v & !mask)
}

#[inline]
pub(crate) fn read_u16_le(buf: &[u8], offset: usize) -> u16 {
  u16::from_le_bytes([buf[offset], buf[offset + 1]])
}

#[inline]
pub(crate) fn read_u32_le(buf: &[u8], offset: usize) -> u32 {
  u32::from_le_bytes([
    buf[offset],
    buf[offset + 1],
    buf[offset + 2],
    buf[offset + 3],
  ])
}

#[inline]
pub(crate) fn read_u64_le(buf: &[u8], offset: usize) -> u64 {
  u64::from_le_bytes([
    buf[offset],
    buf[offset + 1],
    buf[offset + 2],
    buf[offset + 3],
    buf[offset + 4],
    buf[offset + 5],
    buf[offset + 6],
    buf[offset + 7],
  ])
}
