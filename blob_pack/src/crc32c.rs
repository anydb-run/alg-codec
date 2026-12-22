//! Pure safe `no_std` Castagnoli CRC32C (`0x82F63B78`) using compile-time slicing-by-8 tables.

const POLY: u32 = 0x82F6_3B78;

const fn build_tables() -> [[u32; 256]; 8] {
  let mut table = [[0u32; 256]; 8];
  let mut i = 0usize;
  while i < 256 {
    let mut crc = i as u32;
    let mut bit = 0;
    while bit < 8 {
      if (crc & 1) != 0 {
        crc = (crc >> 1) ^ POLY;
      } else {
        crc >>= 1;
      }
      bit += 1;
    }
    table[0][i] = crc;
    i += 1;
  }

  let mut t = 1usize;
  while t < 8 {
    let mut j = 0usize;
    while j < 256 {
      let prev = table[t - 1][j];
      table[t][j] = (prev >> 8) ^ table[0][(prev & 0xFF) as usize];
      j += 1;
    }
    t += 1;
  }
  table
}

const TABLES: [[u32; 256]; 8] = build_tables();

/// Incremental slicing-by-8 CRC32C hasher.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Crc32c(u32);

impl Crc32c {
  #[inline]
  pub(crate) const fn new() -> Self {
    Self(u32::MAX)
  }

  #[inline]
  pub(crate) fn update(&mut self, data: &[u8]) {
    let mut crc = self.0;
    let (chunk_li, rem) = data.as_chunks::<8>();
    for chunk in chunk_li {
      let lo = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) ^ crc;
      let hi = u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
      crc = TABLES[7][(lo & 0xFF) as usize]
        ^ TABLES[6][((lo >> 8) & 0xFF) as usize]
        ^ TABLES[5][((lo >> 16) & 0xFF) as usize]
        ^ TABLES[4][((lo >> 24) & 0xFF) as usize]
        ^ TABLES[3][(hi & 0xFF) as usize]
        ^ TABLES[2][((hi >> 8) & 0xFF) as usize]
        ^ TABLES[1][((hi >> 16) & 0xFF) as usize]
        ^ TABLES[0][((hi >> 24) & 0xFF) as usize];
    }
    for &b in rem {
      let idx = ((crc ^ (b as u32)) & 0xFF) as usize;
      crc = (crc >> 8) ^ TABLES[0][idx];
    }
    self.0 = crc;
  }

  #[inline]
  pub(crate) const fn finalize(self) -> u32 {
    !self.0
  }
}

/// Computes the CRC32C digest of a single byte slice using slicing-by-8.
#[inline]
pub(crate) fn crc32c(data: &[u8]) -> u32 {
  let mut hasher = Crc32c::new();
  hasher.update(data);
  hasher.finalize()
}

/// Exposes slicing-by-8 CRC32C for parity checks and benchmarks.
#[doc(hidden)]
#[inline]
pub fn crc32c_fast(data: &[u8]) -> u32 {
  crc32c(data)
}

/// Byte-at-a-time scalar CRC32C reference for parity checks and benchmarks.
#[doc(hidden)]
#[inline]
pub fn crc32c_scalar(data: &[u8]) -> u32 {
  let mut crc = u32::MAX;
  for &b in data {
    let idx = ((crc ^ (b as u32)) & 0xFF) as usize;
    crc = (crc >> 8) ^ TABLES[0][idx];
  }
  !crc
}

/// Computes the CRC32C digest of a needle header prefix (`blob_id || raw_len`) and payload.
#[inline]
pub(crate) fn needle_crc32c(blob_id: u64, raw_len: u32, payload: &[u8]) -> u32 {
  let mut hasher = Crc32c::new();
  hasher.update(&blob_id.to_le_bytes());
  hasher.update(&raw_len.to_le_bytes());
  hasher.update(payload);
  hasher.finalize()
}
