use blob_pack::{
  CompactionPicker, CompactionPolicy, Error, PackBuilder, PackIndexRef, PackStat, PackTrailer,
  PackView, TRAILER_LEN, crc32c_fast, crc32c_scalar, decode_needle_record,
};

#[test]
fn roundtrip_alignment_and_absent_ids() {
  for align_shift in [6u8, 12u8] {
    let align = 1u64 << align_shift;
    let mut builder = PackBuilder::new(100 + align_shift as u64, align_shift).unwrap();
    let count = 512usize;
    for i in 0..count {
      let id = (i as u64) * 31 + 7;
      let payload = vec![(i % 251) as u8; (i * 17) % 2048];
      builder.push(id, &payload).unwrap();
    }
    let raw = builder.finish().unwrap();
    let view = PackView::from_bytes(&raw).unwrap();
    assert_eq!(view.index().len(), count);
    assert_eq!(view.trailer().align(), align);

    for i in 0..count {
      let id = (i as u64) * 31 + 7;
      let expected = vec![(i % 251) as u8; (i * 17) % 2048];
      let span = view.index().locate(id).unwrap();
      assert_eq!(span.offset % align, 0);
      assert_eq!(view.get(id).unwrap(), Some(expected.as_slice()));
    }

    // Absent IDs must never produce false positives.
    for absent in [0u64, 1, 2, 3, 999_999, u64::MAX] {
      assert_eq!(view.get(absent).unwrap(), None);
    }

    // Verified sequential iterator matches exact write order.
    let seen: Vec<_> = view.iter().map(|r| r.unwrap().0).collect();
    let expected_ids: Vec<_> = (0..count).map(|i| (i as u64) * 31 + 7).collect();
    assert_eq!(seen, expected_ids);
  }
}

#[test]
fn remote_range_read_and_header_mismatch() {
  let mut builder = PackBuilder::new(55, 6).unwrap();
  for i in 0..64u64 {
    builder
      .push(i + 10, format!("payload-{i}").as_bytes())
      .unwrap();
  }
  let raw = builder.finish().unwrap();
  let t_start = raw.len() - TRAILER_LEN;
  let trailer = PackTrailer::decode(&raw[t_start..]).unwrap();
  let idx_start = trailer.index_offset as usize;
  let idx_end = idx_start + trailer.index_len as usize;
  let index = PackIndexRef::from_parts(trailer, &raw[idx_start..idx_end]).unwrap();

  let span = index.locate(42).unwrap();
  let slice = &raw[span.offset as usize..(span.offset as usize + span.record_len as usize)];
  assert_eq!(
    decode_needle_record(slice, 42, span.raw_len).unwrap(),
    b"payload-32"
  );
  assert_eq!(
    decode_needle_record(slice, 43, span.raw_len),
    Err(Error::BlobIdMismatch)
  );
  assert_eq!(
    decode_needle_record(slice, 42, span.raw_len + 1),
    Err(Error::Truncated)
  );
}

#[test]
fn rejects_invalid_inputs_and_corruption() {
  assert!(matches!(
    PackBuilder::new(1, 5),
    Err(Error::InvalidAlignment)
  ));
  assert!(matches!(
    PackBuilder::new(1, 17),
    Err(Error::InvalidAlignment)
  ));
  assert!(matches!(
    PackBuilder::new(1, 6).unwrap().finish(),
    Err(Error::EmptyPack)
  ));

  let mut dup = PackBuilder::new(1, 6).unwrap();
  dup.push(9, b"a").unwrap();
  dup.push(9, b"b").unwrap();
  assert!(matches!(dup.finish(), Err(Error::DuplicateBlobId)));

  let mut builder = PackBuilder::new(9, 6).unwrap();
  builder.push(1, b"first").unwrap();
  builder.push(2, b"second").unwrap();
  let raw = builder.finish().unwrap();

  // Corrupt payload byte.
  let mut bad_body = raw.clone();
  bad_body[16] ^= 0x01;
  assert!(matches!(
    PackView::from_bytes(&bad_body).unwrap().get(1),
    Err(Error::ChecksumMismatch)
  ));

  // Corrupt index byte.
  let mut bad_idx = raw.clone();
  let trailer = PackTrailer::decode(&raw[raw.len() - TRAILER_LEN..]).unwrap();
  bad_idx[trailer.index_offset as usize] ^= 0x01;
  assert!(matches!(
    PackView::from_bytes(&bad_idx),
    Err(Error::ChecksumMismatch)
  ));

  // Corrupt trailer byte.
  let mut bad_tr = raw.clone();
  let last = bad_tr.len() - 1;
  bad_tr[last] ^= 0x01;
  assert!(matches!(
    PackView::from_bytes(&bad_tr),
    Err(Error::ChecksumMismatch)
  ));

  // Truncated pack.
  assert!(matches!(
    PackView::from_bytes(&raw[..10]),
    Err(Error::Truncated)
  ));

  // Bad magic.
  let mut bad_magic = raw.clone();
  let t_start = bad_magic.len() - TRAILER_LEN;
  bad_magic[t_start] = b'X';
  assert!(matches!(
    PackView::from_bytes(&bad_magic),
    Err(Error::InvalidFormat)
  ));
}

#[test]
fn compaction_picker_is_deterministic_and_budgeted() {
  let stat_li = [
    PackStat {
      pack_id: 10,
      total_bytes: 100,
      live_bytes: 20,
    },
    PackStat {
      pack_id: 20,
      total_bytes: 200,
      live_bytes: 40,
    },
    PackStat {
      pack_id: 30,
      total_bytes: 100,
      live_bytes: 20,
    },
    PackStat {
      pack_id: 40,
      total_bytes: 100,
      live_bytes: 90,
    },
    PackStat {
      pack_id: 50,
      total_bytes: 500,
      live_bytes: 50,
    },
  ];
  let policy = CompactionPolicy {
    min_live_ratio_bps: 5_000,
    min_reclaim_bytes: 50,
    max_batch_bytes: 350,
  };
  // Order: pack 50 (10%, skipped > budget), pack 20 (20%, reclaim 160), pack 10 (20%, reclaim 80, id 10), pack 30 (20%, reclaim 80, id 30).
  assert_eq!(CompactionPicker::pick(&stat_li, policy), vec![20, 10]);
}

#[test]
fn crc32c_slicing8_and_locate_batch_parity() {
  // Official Castagnoli CRC32C check value.
  assert_eq!(crc32c_fast(b"123456789"), 0xE306_9283);
  for len in 0..130 {
    let data: Vec<u8> = (0..len).map(|i| ((i * 53 + 17) & 0xFF) as u8).collect();
    assert_eq!(crc32c_fast(&data), crc32c_scalar(&data));
  }

  let mut builder = PackBuilder::new(99, 6).unwrap();
  let mut id_li = Vec::new();
  for i in 0..150u64 {
    let id = i * 19 + 5;
    builder.push(id, format!("v-{i}").as_bytes()).unwrap();
    id_li.push(id);
  }
  let raw = builder.finish().unwrap();
  let view = PackView::from_bytes(&raw).unwrap();
  let mut batch_out = vec![None; id_li.len()];
  view.index().locate_batch(&id_li, &mut batch_out);
  for (i, &id) in id_li.iter().enumerate() {
    assert_eq!(batch_out[i], view.index().locate(id));
  }
}
