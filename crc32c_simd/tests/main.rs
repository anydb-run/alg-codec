use crc32c_simd::{Crc32cHasher, crc32c, crc32c_append, crc32c_scalar, crc32c_slicing8};

#[test]
fn rfc3720_iscsi_vectors() {
  assert_eq!(crc32c(b""), 0x0000_0000);
  assert_eq!(crc32c(b"123456789"), 0xe306_9283);

  let zeros = [0_u8; 32];
  assert_eq!(crc32c(&zeros), 0x8a91_36aa);

  let ones = [0xff_u8; 32];
  assert_eq!(crc32c(&ones), 0x62a8_ab43);

  let inc: Vec<u8> = (0_u8..32).collect();
  assert_eq!(crc32c(&inc), 0x46dd_794e);

  let dec: Vec<u8> = (0_u8..32).rev().collect();
  assert_eq!(crc32c(&dec), 0x113f_db5c);
}

#[test]
fn parity_across_unaligned_offsets_and_lengths_up_to_4mib() {
  let max_len = 4 * 1024 * 1024 + 19;
  let buf: Vec<u8> = (0_usize..max_len)
    .map(|i| ((i.wrapping_mul(131) ^ (i >> 5) ^ 0x5A) & 0xff) as u8)
    .collect();

  // Check boundaries around 0, 1..64, 1024, 3072, 6144, 64K, 1M, 4M with unaligned starts.
  let len_li = [
    0,
    1,
    2,
    3,
    4,
    5,
    7,
    8,
    9,
    15,
    16,
    31,
    63,
    64,
    127,
    511,
    512,
    513,
    1023,
    1024,
    1025,
    1535,
    1536,
    1537,
    2047,
    2048,
    3071,
    3072,
    3073,
    4095,
    4096,
    6144,
    65535,
    65536,
    131073,
    1048579,
    4 * 1024 * 1024 + 7,
  ];
  for start_off in 0..8_usize {
    for &len in &len_li {
      if start_off + len > buf.len() {
        continue;
      }
      let slice = &buf[start_off..start_off + len];
      let hw = crc32c(slice);
      let s8 = crc32c_slicing8(0, slice);
      assert_eq!(hw, s8, "mismatch at start={start_off} len={len}");
      if len <= 65536 {
        assert_eq!(hw, crc32c_scalar(slice), "scalar mismatch at len={len}");
      }
    }
  }
}

#[test]
fn streaming_hasher_and_append_match_oneshot() {
  let data: Vec<u8> = (0..200_000_usize)
    .map(|i| ((i.wrapping_mul(73) + 17) & 0xff) as u8)
    .collect();
  let expected = crc32c(&data);

  for chunk_size in [1_usize, 7, 64, 1024, 3072, 4099] {
    let mut h = Crc32cHasher::new();
    let mut running = 0_u32;
    for chunk in data.chunks(chunk_size) {
      h.update(chunk);
      running = crc32c_append(running, chunk);
    }
    assert_eq!(h.finalize(), expected, "hasher chunk_size={chunk_size}");
    assert_eq!(running, expected, "append chunk_size={chunk_size}");
    assert_eq!(
      Crc32cHasher::from_crc(0).finalize(),
      0,
      "empty resume must match"
    );
  }
}
