//! Immutable pack volume builder using `ptr_mph`, `eliasfano`, and bit-packed tables.

use alloc::{vec, vec::Vec};

use crc32c_simd::{Crc32cHasher, crc32c};
use eliasfano::EliasFano;
use ptr_mph::PtrMph;

use crate::{
  error::Error,
  format::{
    INDEX_HDR_LEN, MAX_ALIGN_SHIFT, MIN_ALIGN_SHIFT, NEEDLE_HDR_LEN, PackTrailer, TRAILER_LEN,
    VERSION, align_up, append_packed_u32, bits_for_max, packed_table_bytes, slot_bits,
  },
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
    let _ = self
      .id_li
      .len()
      .checked_add(1)
      .and_then(|n| u32::try_from(n).ok())
      .ok_or(Error::LimitExceeded)?;

    let align = 1u64 << self.align_shift;
    let offset = self.body.len() as u64;
    let unit = offset >> self.align_shift;
    let unpadded = (NEEDLE_HDR_LEN as u64)
      .checked_add(raw_len as u64)
      .ok_or(Error::LimitExceeded)?;
    let padded = align_up(unpadded, align).ok_or(Error::LimitExceeded)?;
    let pad_len = (padded - unpadded) as usize;
    let mut hasher = Crc32cHasher::new();
    hasher.update(&blob_id.to_le_bytes());
    hasher.update(&raw_len.to_le_bytes());
    hasher.update(payload);
    let checksum = hasher.finalize();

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
    let Some(&first_len) = self.raw_len_li.first() else {
      return Err(Error::EmptyPack);
    };
    let entry_n_u32 = u32::try_from(entry_n).map_err(|_| Error::LimitExceeded)?;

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

    let (min_raw_len, max_raw_len) = self
      .raw_len_li
      .iter()
      .copied()
      .fold((first_len, first_len), |(lo, hi), len| {
        (lo.min(len), hi.max(len))
      });
    let len_bits = bits_for_max(max_raw_len - min_raw_len);
    let phys_bits = slot_bits(entry_n);

    let slot_tab_len = packed_table_bytes(entry_n, phys_bits).ok_or(Error::LimitExceeded)?;
    let raw_tab_len = packed_table_bytes(entry_n, len_bits).ok_or(Error::LimitExceeded)?;
    let index_cap = INDEX_HDR_LEN
      .checked_add(mph_byte.len())
      .and_then(|n| n.checked_add(ef_byte.len()))
      .and_then(|n| n.checked_add(slot_tab_len))
      .and_then(|n| n.checked_add(raw_tab_len))
      .ok_or(Error::LimitExceeded)?;
    let reserve_total = index_cap
      .checked_add(TRAILER_LEN)
      .ok_or(Error::LimitExceeded)?;

    let index_offset = self.body.len();
    self.body.reserve(reserve_total);
    self.body.extend_from_slice(&mph_len_u32.to_le_bytes());
    self.body.extend_from_slice(&ef_len_u32.to_le_bytes());
    self.body.extend_from_slice(&min_raw_len.to_le_bytes());
    self.body.push(len_bits);
    self.body.extend_from_slice(&mph_byte);
    self.body.extend_from_slice(&ef_byte);
    append_packed_u32(&mut self.body, slot_to_phys.into_iter(), phys_bits);
    append_packed_u32(
      &mut self.body,
      self.raw_len_li.iter().map(|&len| len - min_raw_len),
      len_bits,
    );

    let index_crc32c = crc32c(&self.body[index_offset..]);
    let trailer = PackTrailer {
      version: VERSION,
      align_shift: self.align_shift,
      flags: 0,
      pack_id: self.pack_id,
      entry_n: entry_n_u32,
      index_offset: index_offset as u64,
      index_crc32c,
    };

    self.body.extend_from_slice(&trailer.encode());
    Ok(self.body)
  }
}
