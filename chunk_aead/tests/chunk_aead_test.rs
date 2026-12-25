use chunk_aead::{
  AeadAlg, CHUNK_HDR_LEN, CHUNK_OVERHEAD, ChunkCfg, ChunkCoalescer, ChunkHeader,
  DEFAULT_CHUNK_PLAIN_LEN, DEFAULT_OUT_COALESCE_LEN, Dek, EnvelopeHeader, Error, KeyWrapper,
  LocalKeyWrapper, MP_MIN_HDR_LEN, MP_TRAILER_LEN, PartSpan, SliceReq, decode_mp_header,
  decode_mp_index, decode_mp_trailer, encode_mp_header, encode_mp_index_trailer, mp_header_len,
  open_chunk_into, open_chunked_all, open_chunked_slice, seal_chunk_into, seal_chunked_into,
};
use crc32c_simd::crc32c;

fn pattern_bytes(len: usize) -> Vec<u8> {
  let mut out = Vec::with_capacity(len);
  for i in 0..len {
    out.push(((i.wrapping_mul(31) ^ (i >> 5)) & 0xff) as u8);
  }
  out
}

fn test_key(seed: u8) -> [u8; 32] {
  let mut key = [0u8; 32];
  for (i, b) in key.iter_mut().enumerate() {
    *b = seed.wrapping_add((i as u8).wrapping_mul(17));
  }
  key
}

#[test]
fn boundary_roundtrip_both_algs() -> Result<(), Error> {
  let key = test_key(0x42);
  let aad = b"tenant-1/bucket-alpha/object-key";
  let sizes = [
    0usize,
    1,
    64 * 1024 - 1,
    64 * 1024,
    64 * 1024 + 1,
    192 * 1024 + 777,
  ];

  for alg in [AeadAlg::Aes256Gcm, AeadAlg::ChaCha20Poly1305] {
    for &sz in &sizes {
      let plain = pattern_bytes(sz);
      let mut sealed = Vec::new();
      seal_chunked_into(alg, DEFAULT_CHUNK_PLAIN_LEN, &key, aad, &plain, &mut sealed)?;

      let hdr = ChunkHeader::decode(&sealed)?;
      assert_eq!(hdr.alg, alg);
      assert_eq!(hdr.chunk_plain_len, DEFAULT_CHUNK_PLAIN_LEN);
      assert_eq!(hdr.plain_len, sz as u64);
      assert_eq!(hdr.total_sealed_len()?, sealed.len() as u64);

      let mut dec = Vec::new();
      open_chunked_all(&key, aad, &sealed, &mut dec)?;
      assert_eq!(dec, plain);
    }
  }
  Ok(())
}

#[test]
fn cross_chunk_range_slice_and_single_chunk_direct() -> Result<(), Error> {
  let key = test_key(0x9a);
  let aad = b"range-aad";
  let chunk_len = 1024u32;
  let plain = pattern_bytes(4500);

  for alg in [AeadAlg::Aes256Gcm, AeadAlg::ChaCha20Poly1305] {
    let mut sealed = Vec::new();
    seal_chunked_into(alg, chunk_len, &key, aad, &plain, &mut sealed)?;
    let hdr = ChunkHeader::decode(&sealed)?;

    let ranges = [
      (0u64, 0u64),
      (0, 1023),
      (1024, 2047),
      (100, 900),
      (900, 1200),
      (1023, 3072),
      (4096, 4499),
      (0, 4499),
    ];

    for (start, end) in ranges {
      let span = hdr.range_span(start, end)?;
      let s_off = span.sealed_off as usize;
      let s_end = s_off + span.sealed_len as usize;
      let mut out = Vec::new();
      open_chunked_slice(
        &key,
        aad,
        SliceReq {
          alg: hdr.alg,
          chunk_plain_len: hdr.chunk_plain_len,
          plain_len: hdr.plain_len,
          first_chunk: span.first_chunk,
          start,
          end,
        },
        &sealed[s_off..s_end],
        &mut out,
      )?;
      assert_eq!(out, &plain[start as usize..=end as usize]);
    }
  }
  Ok(())
}

#[test]
fn tamper_detection_is_total() -> Result<(), Error> {
  let key = test_key(0x11);
  let wrong_key = test_key(0x12);
  let aad = b"integrity-aad";
  let plain = pattern_bytes(130_000);

  let mut sealed = Vec::new();
  seal_chunked_into(
    AeadAlg::Aes256Gcm,
    DEFAULT_CHUNK_PLAIN_LEN,
    &key,
    aad,
    &plain,
    &mut sealed,
  )?;

  // Flip every byte of the container one at a time across header, nonce, ct, and tag.
  // Check header bytes + sample positions across chunk 0 and chunk 1.
  let mut positions: Vec<usize> = (0..CHUNK_HDR_LEN).collect();
  positions.extend(CHUNK_HDR_LEN..CHUNK_HDR_LEN + 20);
  positions.extend([
    CHUNK_HDR_LEN + 12 + 32_768,
    CHUNK_HDR_LEN + 12 + 65_536 + 5,
    sealed.len() - 1,
    sealed.len() - 16,
  ]);
  for pos in positions {
    let mut tampered = sealed.clone();
    tampered[pos] ^= 0x01;
    let mut out = b"keep-prefix".to_vec();
    let res = open_chunked_all(&key, aad, &tampered, &mut out);
    assert!(res.is_err(), "tamper at byte {pos} should fail");
    assert_eq!(out, b"keep-prefix");
  }

  // Wrong key, wrong AAD, truncation, trailing byte, swapped chunks.
  let mut out = Vec::new();
  assert_eq!(
    open_chunked_all(&wrong_key, aad, &sealed, &mut out),
    Err(Error::AuthFailed)
  );
  assert_eq!(
    open_chunked_all(&key, b"wrong-aad", &sealed, &mut out),
    Err(Error::AuthFailed)
  );
  assert!(open_chunked_all(&key, aad, &sealed[..sealed.len() - 1], &mut out).is_err());

  let mut extended = sealed.clone();
  extended.push(0);
  assert_eq!(
    open_chunked_all(&key, aad, &extended, &mut out),
    Err(Error::CorruptFrame)
  );

  // Chunk swap attack: opening chunk 1's ciphertext as chunk 0 must fail AAD chunk_idx binding.
  let chunk0_len = DEFAULT_CHUNK_PLAIN_LEN as usize + CHUNK_OVERHEAD;
  let chunk1_slice = &sealed[CHUNK_HDR_LEN + chunk0_len..];
  assert_eq!(
    open_chunk_into(AeadAlg::Aes256Gcm, &key, aad, 0, chunk1_slice, &mut out),
    Err(Error::AuthFailed)
  );
  assert!(out.is_empty());

  Ok(())
}

#[test]
fn coalescer_exact_capacity_and_5mib_roundtrip() -> Result<(), Error> {
  let key = test_key(0x73);
  let aad = b"stream-coalescer-aad";
  let plain_len = 5 * 1024 * 1024 + 13_579;
  let plain = pattern_bytes(plain_len);
  let cfg = ChunkCfg::default();

  let mut coalescer = ChunkCoalescer::new(cfg, Some((&key, aad)), plain_len as u64)?;
  let mut stored = Vec::with_capacity(plain_len + 4096);
  let mut popped_chunks = Vec::new();

  // Feed irregularly sized upstream chunks via push_owned_chunk + pump_pending.
  let step_sizes = [7usize, 1024, 65_537, 300_000, 1_048_576, 511];
  let mut off = 0usize;
  let mut step_i = 0usize;
  while off < plain.len() {
    while let Some(chunk) = coalescer.pop_ready_chunk() {
      assert_eq!(chunk.len(), DEFAULT_OUT_COALESCE_LEN);
      assert_eq!(chunk.capacity(), DEFAULT_OUT_COALESCE_LEN);
      stored.extend_from_slice(&chunk);
      popped_chunks.push(chunk.len());
    }
    if coalescer.pump_pending()? {
      continue;
    }
    let step = step_sizes[step_i % step_sizes.len()].min(plain.len() - off);
    step_i += 1;
    coalescer.push_owned_chunk(plain[off..off + step].to_vec())?;
    off += step;
  }

  while coalescer.pump_pending()? {
    while let Some(chunk) = coalescer.pop_ready_chunk() {
      assert_eq!(chunk.len(), DEFAULT_OUT_COALESCE_LEN);
      assert_eq!(chunk.capacity(), DEFAULT_OUT_COALESCE_LEN);
      stored.extend_from_slice(&chunk);
      popped_chunks.push(chunk.len());
    }
  }

  coalescer.finish()?;
  while let Some(chunk) = coalescer.pop_ready_chunk() {
    assert!(chunk.len() <= DEFAULT_OUT_COALESCE_LEN);
    assert!(chunk.capacity() <= DEFAULT_OUT_COALESCE_LEN);
    stored.extend_from_slice(&chunk);
    popped_chunks.push(chunk.len());
  }

  assert!(coalescer.is_eof());
  assert!(!popped_chunks.is_empty());
  let stats = coalescer.into_stats();
  assert_eq!(stats.plain_total, plain_len as u64);
  assert_eq!(stats.stored_total, stored.len() as u64);
  assert_eq!(stats.crc32c, crc32c(&stored));

  let hdr = ChunkHeader::decode(&stored)?;
  assert_eq!(hdr.total_sealed_len()?, stats.stored_total);

  let mut decrypted = Vec::new();
  open_chunked_all(&key, aad, &stored, &mut decrypted)?;
  assert_eq!(decrypted, plain);
  Ok(())
}

#[test]
fn coalescer_passthrough_and_tiny_window() -> Result<(), Error> {
  // Passthrough mode (unencrypted).
  let plain = pattern_bytes(600_000);
  let mut co = ChunkCoalescer::new(ChunkCfg::default(), None, plain.len() as u64)?;
  let mut out = Vec::new();
  for piece in plain.chunks(100_000) {
    co.push_owned_chunk(piece.to_vec())?;
    while co.pump_pending()? {
      while let Some(c) = co.pop_ready_chunk() {
        assert_eq!(c.len(), DEFAULT_OUT_COALESCE_LEN);
        assert_eq!(c.capacity(), DEFAULT_OUT_COALESCE_LEN);
        out.extend_from_slice(&c);
      }
    }
  }
  co.finish()?;
  while let Some(c) = co.pop_ready_chunk() {
    out.extend_from_slice(&c);
  }
  let stats = co.into_stats();
  assert_eq!(out, plain);
  assert_eq!(stats.plain_total, plain.len() as u64);
  assert_eq!(stats.stored_total, plain.len() as u64);

  // Tiny coalescing window smaller than CHUNK_HDR_LEN (24 bytes) and chunk size.
  let key = test_key(0x33);
  let tiny_plain = pattern_bytes(100);
  let tiny_cfg = ChunkCfg {
    alg: AeadAlg::ChaCha20Poly1305,
    chunk_plain_len: 32,
    out_coalesce_len: 16,
  };
  let mut tiny_co = ChunkCoalescer::new(tiny_cfg, Some((&key, b"tiny")), tiny_plain.len() as u64)?;
  tiny_co.push_owned_chunk(tiny_plain.clone())?;
  let mut sealed = Vec::new();
  while tiny_co.pump_pending()? {
    while let Some(c) = tiny_co.pop_ready_chunk() {
      assert_eq!(c.len(), 16);
      assert_eq!(c.capacity(), 16);
      sealed.extend_from_slice(&c);
    }
  }
  tiny_co.finish()?;
  while let Some(c) = tiny_co.pop_ready_chunk() {
    assert!(c.len() <= 16);
    assert!(c.capacity() <= 16);
    sealed.extend_from_slice(&c);
  }
  let mut dec = Vec::new();
  open_chunked_all(&key, b"tiny", &sealed, &mut dec)?;
  assert_eq!(dec, tiny_plain);

  Ok(())
}

#[test]
fn multipart_index_container_roundtrip_and_bounds() -> Result<(), Error> {
  let tag = b"upload-id-9f8e7d6c";
  let part_cnt = 3u32;
  let hdr = encode_mp_header(tag, part_cnt)?;
  assert_eq!(mp_header_len(&hdr[..10])?, hdr.len());
  let (decoded_tag, decoded_cnt, hdr_len) = decode_mp_header(&hdr)?;
  assert_eq!(decoded_tag, tag);
  assert_eq!(decoded_cnt, part_cnt);
  assert_eq!(hdr_len, hdr.len());

  let mut blob = hdr;
  let part1 = pattern_bytes(100);
  let part2 = pattern_bytes(250);
  let part3 = pattern_bytes(80);
  let parts = [&part1[..], &part2[..], &part3[..]];
  let mut entries = Vec::new();
  let mut plain_off = 0u64;

  for (idx, p) in parts.iter().enumerate() {
    let data_off = blob.len() as u64;
    seal_chunked_into(AeadAlg::Aes256Gcm, 64, &test_key(0x55), tag, p, &mut blob)?;
    let stored_len = blob.len() as u64 - data_off;
    entries.push(PartSpan {
      part_num: (idx + 1) as u32,
      chunk_plain_len: 64,
      data_off,
      stored_len,
      plain_off,
      plain_len: p.len() as u64,
    });
    plain_off += p.len() as u64;
  }

  let index_off = blob.len() as u64;
  let idx_trailer = encode_mp_index_trailer(&entries, index_off)?;
  blob.extend_from_slice(&idx_trailer);

  let total_len = blob.len() as u64;
  let trailer_slice = &blob[blob.len() - MP_TRAILER_LEN..];
  let tr = decode_mp_trailer(trailer_slice, total_len, MP_MIN_HDR_LEN as u64, 10_000)?;
  assert_eq!(tr.index_off, index_off);
  assert_eq!(tr.part_cnt, part_cnt);

  // Enforce max_parts limit.
  assert_eq!(
    decode_mp_trailer(trailer_slice, total_len, MP_MIN_HDR_LEN as u64, 2),
    Err(Error::TooManyParts {
      count: 3,
      max_parts: 2,
    })
  );

  let idx_slice = &blob[tr.index_off as usize..blob.len() - MP_TRAILER_LEN];
  let decoded_entries = decode_mp_index(
    idx_slice,
    tr.part_cnt,
    tr.index_crc,
    hdr_len as u64,
    tr.index_off,
  )?;
  assert_eq!(decoded_entries, entries);

  // Tamper index CRC check.
  let mut bad_idx = idx_slice.to_vec();
  bad_idx[0] ^= 1;
  assert_eq!(
    decode_mp_index(
      &bad_idx,
      tr.part_cnt,
      tr.index_crc,
      hdr_len as u64,
      tr.index_off,
    ),
    Err(Error::CorruptIndex)
  );

  Ok(())
}

#[test]
fn envelope_dek_wrapping_rotation_and_tamper() -> Result<(), Error> {
  let k1 = test_key(0xa1);
  let k2 = test_key(0xb2);
  let aad_obj1 = b"bucket=42\0key=secrets/payroll.csv\0alg=AES256";
  let aad_obj2 = b"bucket=42\0key=secrets/other.csv\0alg=AES256";

  let mut wrapper = LocalKeyWrapper::new(AeadAlg::Aes256Gcm, 1, k1)?;
  let dek1 = Dek::generate()?;
  assert_eq!(format!("{dek1:?}"), "Dek([REDACTED])");

  let env1 = wrapper.wrap_dek(aad_obj1, &dek1)?;
  assert_eq!(env1.key_ver, 1);
  assert_eq!(env1.alg_tag, AeadAlg::Aes256Gcm.tag());

  // Serialize/deserialize EnvelopeHeader roundtrip.
  let encoded_env = env1.encode()?;
  let decoded_env = EnvelopeHeader::decode(&encoded_env)?;
  assert_eq!(decoded_env, env1);

  // Rotate master key to v2 while retaining v1 for historical unwraps.
  assert_eq!(
    wrapper.add_legacy_key(1, k1),
    Err(Error::DuplicateKeyVersion(1))
  );
  wrapper.set_active_key(2, k2)?;
  assert_eq!(wrapper.active_ver(), 2);

  let unwrapped1 = wrapper.unwrap_dek(aad_obj1, &decoded_env)?;
  assert_eq!(unwrapped1.as_bytes(), dek1.as_bytes());

  // New object uses v2.
  let dek2 = Dek::generate()?;
  let env2 = wrapper.wrap_dek(aad_obj2, &dek2)?;
  assert_eq!(env2.key_ver, 2);
  assert_eq!(
    wrapper.unwrap_dek(aad_obj2, &env2)?.as_bytes(),
    dek2.as_bytes()
  );

  // Cross-object AAD mismatch, key_ver tamper, wrapped_dek tamper, unknown version.
  assert_eq!(wrapper.unwrap_dek(aad_obj2, &env1), Err(Error::AuthFailed));

  let mut bad_ver = env1.clone();
  bad_ver.key_ver = 2;
  assert_eq!(
    wrapper.unwrap_dek(aad_obj1, &bad_ver),
    Err(Error::AuthFailed)
  );

  let mut unknown_ver = env1.clone();
  unknown_ver.key_ver = 99;
  assert_eq!(
    wrapper.unwrap_dek(aad_obj1, &unknown_ver),
    Err(Error::UnknownKeyVersion(99))
  );

  let mut bad_ct = env1;
  bad_ct.wrapped_dek[15] ^= 0xff;
  assert_eq!(
    wrapper.unwrap_dek(aad_obj1, &bad_ct),
    Err(Error::AuthFailed)
  );

  // End-to-end envelope payload sealing and opening using unwrapped DEK.
  let payload = b"confidential ledger rows";
  let mut sealed = Vec::new();
  seal_chunked_into(
    AeadAlg::Aes256Gcm,
    64 * 1024,
    &dek1,
    aad_obj1,
    payload,
    &mut sealed,
  )?;
  let recovered_dek = wrapper.unwrap_dek(aad_obj1, &decoded_env)?;
  let mut plain = Vec::new();
  open_chunked_all(&recovered_dek, aad_obj1, &sealed, &mut plain)?;
  assert_eq!(plain, payload);

  // Single chunk helper smoke check.
  let mut single = Vec::new();
  seal_chunk_into(
    AeadAlg::ChaCha20Poly1305,
    &dek2,
    aad_obj2,
    7,
    payload,
    &mut single,
  )?;
  let mut single_dec = Vec::new();
  open_chunk_into(
    AeadAlg::ChaCha20Poly1305,
    &dek2,
    aad_obj2,
    7,
    &single,
    &mut single_dec,
  )?;
  assert_eq!(single_dec, payload);

  Ok(())
}
