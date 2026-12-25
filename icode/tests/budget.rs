use icode::{
  Buffer, DEFAULT_LIMIT, Decode, Encode, Error, Result, decode, decode_with_budget, encode,
};

#[test]
fn reject_13_byte_nested_option_array_oom_frame() {
  // Outer len = 1 (1B) | Inner len = 1<<24 (0xFF + 8B u64 LE) | Option tag CONST 0 (2B) | meta = 0 (1B)
  let mut frame = Vec::with_capacity(13);
  frame.push(1);
  frame.push(u8::MAX);
  frame.extend_from_slice(&(1u64 << 24).to_le_bytes());
  frame.extend_from_slice(&[1, 0, 0]);
  assert_eq!(frame.len(), 13);

  assert_eq!(
    decode::<Vec<Vec<Option<[u128; 16]>>>>(&frame),
    Err(Error::Len)
  );
  let mut buf = Buffer::new();
  assert_eq!(
    buf.decode::<Vec<Vec<Option<[u128; 16]>>>>(&frame),
    Err(Error::Len)
  );
}

#[test]
fn reject_12_byte_empty_inner_vec_oom_frame() {
  // Outer len = 1<<24 (0xFF + 8B u64 LE) | Inner len CONST 0 (2B) | meta = 0 (1B)
  let mut frame = Vec::with_capacity(12);
  frame.push(u8::MAX);
  frame.extend_from_slice(&(1u64 << 24).to_le_bytes());
  frame.extend_from_slice(&[1, 0, 0]);
  assert_eq!(frame.len(), 12);

  assert_eq!(decode::<Vec<Vec<u8>>>(&frame), Err(Error::Len));
  let mut buf = Buffer::new();
  assert_eq!(buf.decode::<Vec<Vec<u8>>>(&frame), Err(Error::Len));
}

#[test]
fn short_prim_vec_no_16x_allocation_amplification() -> Result<()> {
  let data: Vec<Vec<u8>> = (0..100_000u32).map(|i| vec![(i & 0xff) as u8]).collect();
  let raw = encode(&data);
  let decoded: Vec<Vec<u8>> = decode(&raw)?;
  assert_eq!(decoded, data);

  let total_cap: usize = decoded.iter().map(Vec::capacity).sum();
  assert!(
    total_cap <= 125_000,
    "expected total Vec<u8> capacity <= 125_000 (1.25x), got {total_cap}"
  );
  Ok(())
}

#[test]
fn decode_budget_bounds_option_vec_string_and_array() -> Result<()> {
  // 1. Vec<Option<[u128; 2]>>
  let opt_data: Vec<Option<[u128; 2]>> = (0..512)
    .map(|i| {
      if i % 4 == 0 {
        Some([i as u128, 1])
      } else {
        None
      }
    })
    .collect();
  let opt_raw = encode(&opt_data);
  let opt_min_bytes =
    size_of::<Vec<Option<[u128; 2]>>>() + opt_data.len() * size_of::<Option<[u128; 2]>>();
  assert_eq!(
    decode_with_budget::<Vec<Option<[u128; 2]>>>(&opt_raw, DEFAULT_LIMIT, opt_min_bytes - 1),
    Err(Error::Len)
  );
  // Include ~5.1 KiB for BoolDec bit unpacking + IntDec<u128> planar scratch buffers.
  let decoded_opt: Vec<Option<[u128; 2]>> =
    decode_with_budget(&opt_raw, DEFAULT_LIMIT, opt_min_bytes + 8192)?;
  assert_eq!(decoded_opt, opt_data);

  // 2. Vec<Vec<u8>>
  let vec_data: Vec<Vec<u8>> = (0..256).map(|i| vec![(i & 0xff) as u8; 64]).collect();
  let vec_raw = encode(&vec_data);
  assert_eq!(
    decode_with_budget::<Vec<Vec<u8>>>(&vec_raw, DEFAULT_LIMIT, 1024),
    Err(Error::Len)
  );
  let decoded_vec: Vec<Vec<u8>> = decode_with_budget(&vec_raw, DEFAULT_LIMIT, 64 * 1024)?;
  assert_eq!(decoded_vec, vec_data);

  // 3. Vec<String> dictionary expansion (Single & Dict modes) vs borrowed Vec<&str>
  let single_str_data = vec!["x".repeat(256); 256];
  let single_str_raw = encode(&single_str_data);
  // Expanded String bytes alone are 256 * 256 = 65_536 bytes.
  assert_eq!(
    decode_with_budget::<Vec<String>>(&single_str_raw, DEFAULT_LIMIT, 64 * 1024),
    Err(Error::Len)
  );
  let mut buf = Buffer::new();
  let decoded_str: Vec<String> =
    buf.decode_with_budget(&single_str_raw, DEFAULT_LIMIT, 128 * 1024)?;
  assert_eq!(decoded_str, single_str_data);
  // Borrowed &str does not allocate heap bodies for the repeated string.
  let borrowed: Vec<&str> = decode_with_budget(&single_str_raw, DEFAULT_LIMIT, 16 * 1024)?;
  assert_eq!(borrowed.len(), 256);

  let dict_str_data: Vec<String> = (0..400)
    .map(|i| format!("dict-entry-{:02}-{}", i % 8, "z".repeat(120)))
    .collect();
  let dict_str_raw = encode(&dict_str_data);
  assert_eq!(
    decode_with_budget::<Vec<String>>(&dict_str_raw, DEFAULT_LIMIT, 32 * 1024),
    Err(Error::Len)
  );
  let decoded_dict: Vec<String> = decode_with_budget(&dict_str_raw, DEFAULT_LIMIT, 128 * 1024)?;
  assert_eq!(decoded_dict, dict_str_data);

  // 4. Large fixed-size array [T; N] (root and Vec<[T; N]>)
  let arr_data = vec![[7u128; 16]; 128];
  let arr_raw = encode(&arr_data);
  assert_eq!(
    decode_with_budget::<Vec<[u128; 16]>>(&arr_raw, DEFAULT_LIMIT, 16 * 1024),
    Err(Error::Len)
  );
  let decoded_arr: Vec<[u128; 16]> = decode_with_budget(&arr_raw, DEFAULT_LIMIT, 128 * 1024)?;
  assert_eq!(decoded_arr, arr_data);

  let root_arr = [9u128; 1024];
  let root_arr_raw = encode(&root_arr);
  assert_eq!(
    decode_with_budget::<[u128; 1024]>(&root_arr_raw, DEFAULT_LIMIT, size_of::<[u128; 1024]>() - 1),
    Err(Error::Len)
  );
  let decoded_root_arr: [u128; 1024] = decode_with_budget(
    &root_arr_raw,
    DEFAULT_LIMIT,
    size_of::<[u128; 1024]>() + 64 * 1024,
  )?;
  assert_eq!(decoded_root_arr, root_arr);

  // 5. Shared budget across sibling struct fields
  #[derive(Encode, Decode, Debug, PartialEq)]
  struct TwoVecs {
    a: Vec<u64>,
    b: Vec<u64>,
  }
  let pair = TwoVecs {
    a: vec![1; 500],
    b: vec![2; 500],
  };
  let pair_raw = encode(&pair);
  // Each field is 4000B, combined is > 8000B.
  assert_eq!(
    decode_with_budget::<TwoVecs>(&pair_raw, DEFAULT_LIMIT, 6000),
    Err(Error::Len)
  );
  assert_eq!(
    decode_with_budget::<TwoVecs>(&pair_raw, DEFAULT_LIMIT, 32 * 1024)?,
    pair
  );
  Ok(())
}
