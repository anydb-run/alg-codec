//! Immutable pack volume builder using `ptr_mph` and `eliasfano`.

use alloc::{vec, vec::Vec};

use eliasfano::EliasFano;
use ptr_mph::PtrMph;

use crate::{
  crc32c::{crc32c, needle_crc32c},
  error::Error,
  format::{MAX_ALIGN_SHIFT, MIN_ALIGN_SHIFT, NEEDLE_HDR_LEN, PackTrailer, VERSION, align_up},
};

/// Builder producing an aligned, checksummed, immutable small-file pack volume.
#[derive(Debug, Clone)]
pub struct PackBuilder {
  pack_id: u64,
  align_shift: u8,
  body: Vec<u8>,
  id_li: Vec<u64>,
  unit_li: Vec<u64>,
  raw_len_li: Vec<u32>,
}

impl PackBuilder {
  /// Starts a new immutable pack volume aligned to `1 << align_shift` bytes.
  pub fn new(pack_id: u64, align_shift: u8) -> Result<Self, Error> {
    if !(MIN_ALIGN_SHIFT..=MAX_ALIGN_SHIFT).contains(&align_shift) {
      return Err(Error::InvalidAlignment);
    }
    Ok(Self {
      pack_id,
      align_shift,
      body: Vec::new(),
      id_li: Vec::new(),
      unit_li: Vec::new(),
      raw_len_li: Vec::new(),
    })
  }

  /// Appends one `(blob_id, payload)` needle into the aligned body buffer.
  pub fn push(&mut self, blob_id: u64, payload: &[u8]) -> Result<(), Error> {
    let raw_len = u32::try_from(payload.len()).map_err(|_| Error::LimitExceeded)?;
    let _ = u32::try_from(self.id_li.len() + 1).map_err(|_| Error::LimitExceeded)?;

    let align = 1u64 << self.align_shift;
    let offset = self.body.len() as u64;
    let unit = offset >> self.align_shift;
    let unpadded = (NEEDLE_HDR_LEN as u64)
      .checked_add(raw_len as u64)
      .ok_or(Error::LimitExceeded)?;
    let padded = align_up(unpadded, align).ok_or(Error::LimitExceeded)?;
    let pad_len = (padded - unpadded) as usize;
    let checksum = needle_crc32c(blob_id, raw_len, payload);

    self.body.reserve(padded as usize);
    self.body.extend_from_slice(&blob_id.to_le_bytes());
    self.body.extend_from_slice(&raw_len.to_le_bytes());
    self.body.extend_from_slice(&checksum.to_le_bytes());
    self.body.extend_from_slice(payload);
    self.body.resize(self.body.len() + pad_len, 0);

    self.id_li.push(blob_id);
    self.unit_li.push(unit);
    self.raw_len_li.push(raw_len);
    Ok(())
  }

  /// Returns the number of needles appended so far.
  #[inline]
  pub fn len(&self) -> usize {
    self.id_li.len()
  }

  /// Returns `true` if no needles have been appended.
  #[inline]
  pub fn is_empty(&self) -> bool {
    self.id_li.is_empty()
  }

  /// Returns the current aligned body size in bytes before index and trailer.
  #[inline]
  pub fn body_bytes(&self) -> usize {
    self.body.len()
  }

  /// Finalizes the pack into immutable bytes containing aligned body, index, and trailer.
  pub fn finish(mut self) -> Result<Vec<u8>, Error> {
    let entry_n = self.id_li.len();
    if entry_n == 0 {
      return Err(Error::EmptyPack);
    }
    let entry_n_u32 = u32::try_from(entry_n).map_err(|_| Error::LimitExceeded)?;

    // Reject duplicate blob IDs before constructing the minimal perfect hash table.
    let mut sorted_id_li = self.id_li.clone();
    sorted_id_li.sort_unstable();
    if sorted_id_li.windows(2).any(|w| w[0] == w[1]) {
      return Err(Error::DuplicateBlobId);
    }

    let mph = PtrMph::from_hashes(&self.id_li).map_err(|err| match err {
      ptr_mph::Error::DuplicateKey => Error::DuplicateBlobId,
      _ => Error::InvalidLayout,
    })?;
    let mph_byte = mph.to_bytes();
    let mph_len_u32 = u32::try_from(mph_byte.len()).map_err(|_| Error::LimitExceeded)?;

    let ef = EliasFano::from_sorted(&self.unit_li).map_err(|_| Error::InvalidLayout)?;
    let ef_byte = ef.to_bytes();
    let ef_len_u32 = u32::try_from(ef_byte.len()).map_err(|_| Error::LimitExceeded)?;

    let mut slot_to_phys = vec![0u32; entry_n];
    for (phys_idx, &blob_id) in self.id_li.iter().enumerate() {
      let slot = mph.index_hash(blob_id);
      if slot >= entry_n {
        return Err(Error::InvalidLayout);
      }
      slot_to_phys[slot] = phys_idx as u32;
    }

    let index_cap = 8 + mph_byte.len() + ef_byte.len() + entry_n * 8;
    let mut index_buf = Vec::with_capacity(index_cap);
    index_buf.extend_from_slice(&mph_len_u32.to_le_bytes());
    index_buf.extend_from_slice(&ef_len_u32.to_le_bytes());
    index_buf.extend_from_slice(&mph_byte);
    index_buf.extend_from_slice(&ef_byte);
    for &phys_idx in &slot_to_phys {
      index_buf.extend_from_slice(&phys_idx.to_le_bytes());
    }
    for &raw_len in &self.raw_len_li {
      index_buf.extend_from_slice(&raw_len.to_le_bytes());
    }

    let index_offset = self.body.len() as u64;
    let index_len = index_buf.len() as u64;
    let index_crc32c = crc32c(&index_buf);

    let trailer = PackTrailer {
      version: VERSION,
      align_shift: self.align_shift,
      pack_id: self.pack_id,
      entry_n: entry_n_u32,
      index_offset,
      index_len,
      index_crc32c,
    };

    self
      .body
      .reserve(index_buf.len() + crate::format::TRAILER_LEN);
    self.body.extend_from_slice(&index_buf);
    self.body.extend_from_slice(&trailer.encode());
    Ok(self.body)
  }
}
