use aok::{OK, Void};
use log::info;
use lz4_frame::{
  COMPRESS_MIN, Error, FRAME_HEADER_LEN, FRAME_MAGIC, FRAME_RAW_MAX, FRAME_VERSION, Frame,
  FrameBody, FrameCodec,
};

#[ctor::ctor(unsafe)]
fn _log_init() {
  log_init::init();
}

fn payload(size: usize) -> Vec<u8> {
  (0..size).map(|index| (index % 251) as u8).collect()
}

fn xorshift_bytes(size: usize) -> Vec<u8> {
  let mut state = 0x1234_5678_9abc_def0u64;
  (0..size)
    .map(|_| {
      state ^= state << 13;
      state ^= state >> 7;
      state ^= state << 17;
      state as u8
    })
    .collect()
}

fn craft(codec: u8, raw_len: u32, crc: u32, body: &[u8]) -> Vec<u8> {
  let mut out = Vec::with_capacity(FRAME_HEADER_LEN + body.len());
  out.extend_from_slice(&FRAME_MAGIC);
  out.push(FRAME_VERSION);
  out.push(codec);
  out.extend_from_slice(&[0, 0]);
  out.extend_from_slice(&raw_len.to_le_bytes());
  out.extend_from_slice(&crc.to_le_bytes());
  out.extend_from_slice(body);
  out
}

#[test]
fn empty_and_short_payload_skip_framing() -> Void {
  let empty_packed = Frame::pack_adaptive(b"")?;
  assert!(empty_packed.is_empty());
  assert_eq!(Frame::unpack(&empty_packed)?, FrameBody::Borrowed(b""));

  let raw = payload(COMPRESS_MIN - 1);
  let packed = Frame::pack_adaptive(&raw)?;
  assert_eq!(packed, raw);
  assert!(!Frame::is_frame(&packed));
  assert_eq!(Frame::unpack(&packed)?.as_ref(), raw.as_slice());
  OK
}

#[test]
fn compressible_payload_uses_lz4() -> Void {
  let raw = vec![7u8; 256 * 1024];
  let packed = Frame::pack_adaptive(&raw)?;
  assert!(Frame::is_frame(&packed));
  assert!(packed.len() < raw.len());
  match Frame::unpack(&packed)? {
    FrameBody::Owned(decoded) => assert_eq!(decoded, raw),
    FrameBody::Borrowed(_) => panic!("lz4 frame must be owned"),
  }

  let threshold = vec![5u8; COMPRESS_MIN];
  let threshold_packed = Frame::pack_adaptive(&threshold)?;
  assert!(Frame::is_frame(&threshold_packed));
  assert!(threshold_packed.len() < threshold.len());
  assert_eq!(
    Frame::unpack(&threshold_packed)?.as_ref(),
    threshold.as_slice()
  );
  OK
}

#[test]
fn pack_adaptive_into_reuses_buffers() -> Void {
  let raw = vec![7u8; 256 * 1024];
  let mut out = Vec::new();
  let mut scratch = Vec::new();
  Frame::pack_adaptive_into(&raw, &mut out, &mut scratch)?;
  let cap = scratch.capacity();
  let len = scratch.len();
  assert!(len >= raw.len());
  let packed = out.clone();

  Frame::pack_adaptive_into(&raw, &mut out, &mut scratch)?;
  assert_eq!(scratch.capacity(), cap);
  assert_eq!(scratch.len(), len);
  assert_eq!(out, packed);

  // Subsequent smaller or incompressible payloads still produce clean output.
  let small = b"small";
  Frame::pack_adaptive_into(small, &mut out, &mut scratch)?;
  assert_eq!(out, small);
  assert_eq!(scratch.capacity(), cap);
  assert_eq!(scratch.len(), len);
  OK
}

#[test]
fn incompressible_payload_stays_raw() -> Void {
  // A xorshift stream is genuinely incompressible, unlike a periodic input.
  let raw = xorshift_bytes(4096);
  let packed = Frame::pack_adaptive(&raw)?;
  assert_eq!(packed, raw);
  assert!(!Frame::is_frame(&packed));
  assert_eq!(
    Frame::unpack(&packed)?,
    FrameBody::Borrowed(packed.as_slice())
  );
  OK
}

#[test]
fn frame_magic_prefix_is_always_framed() -> Void {
  // Short magic-prefixed payload -> raw frame (Borrowed on unpack).
  let mut raw_short = FRAME_MAGIC.to_vec();
  raw_short.extend_from_slice(&[7, 8, 9]);
  let packed_short = Frame::pack_adaptive(&raw_short)?;
  assert!(Frame::is_frame(&packed_short));
  assert_eq!(packed_short.len(), FRAME_HEADER_LEN + raw_short.len());
  assert_eq!(
    Frame::unpack(&packed_short)?,
    FrameBody::Borrowed(raw_short.as_slice())
  );

  // Large incompressible magic-prefixed payload -> raw frame.
  let mut raw_incomp = xorshift_bytes(4096);
  raw_incomp[..FRAME_MAGIC.len()].copy_from_slice(&FRAME_MAGIC);
  let packed_incomp = Frame::pack_adaptive(&raw_incomp)?;
  assert!(Frame::is_frame(&packed_incomp));
  assert_eq!(packed_incomp.len(), FRAME_HEADER_LEN + raw_incomp.len());
  assert_eq!(
    Frame::unpack(&packed_incomp)?,
    FrameBody::Borrowed(raw_incomp.as_slice())
  );

  // Large compressible magic-prefixed payload -> LZ4 frame.
  let mut raw_comp = vec![42u8; 4096];
  raw_comp[..FRAME_MAGIC.len()].copy_from_slice(&FRAME_MAGIC);
  let packed_comp = Frame::pack_adaptive(&raw_comp)?;
  assert!(Frame::is_frame(&packed_comp));
  assert!(packed_comp.len() < raw_comp.len());
  assert_eq!(Frame::unpack(&packed_comp)?, FrameBody::Owned(raw_comp));
  OK
}

#[test]
fn frame_checksum_rejects_corruption() -> Void {
  let raw = vec![3u8; 4096];
  let mut packed = Frame::pack_adaptive(&raw)?;
  let last = packed.len() - 1;
  packed[last] ^= 0xff;
  assert!(Frame::unpack(&packed).is_err());

  let mut raw_frame = FRAME_MAGIC.to_vec();
  raw_frame.extend_from_slice(b"raw");
  raw_frame.extend_from_slice(&[1, 2, 3]);
  let mut packed = Frame::pack_adaptive(&raw_frame)?;
  let last = packed.len() - 1;
  packed[last] ^= 0xff;
  assert!(Frame::unpack(&packed).is_err());

  // Flip a bit in the CRC field of an LZ4 frame.
  let mut lz4_packed = Frame::pack_adaptive(&vec![9u8; 4096])?;
  lz4_packed[12] ^= 0xff;
  assert!(Frame::unpack(&lz4_packed).is_err());
  OK
}

#[test]
fn frame_header_and_payload_validation() -> Void {
  let body = [0u8; 4];
  let mut truncated_hdr = craft(0, body.len() as u32, 0, &body);
  truncated_hdr.truncate(FRAME_HEADER_LEN - 1);
  assert!(Frame::unpack(&truncated_hdr).is_err());

  let mut wrong_version = craft(0, body.len() as u32, 0, &body);
  wrong_version[4] = FRAME_VERSION + 1;
  assert!(Frame::unpack(&wrong_version).is_err());

  let mut reserved = craft(0, body.len() as u32, 0, &body);
  reserved[6] = 1;
  assert!(Frame::unpack(&reserved).is_err());

  assert!(Frame::unpack(&craft(9, body.len() as u32, 0, &body)).is_err());
  assert!(Frame::unpack(&craft(0, FRAME_RAW_MAX + 1, 0, &body)).is_err());

  // Raw frame with truncated or mismatched payload length.
  assert!(Frame::unpack(&craft(0, 2, 0, &[1, 2])).is_err());
  assert!(Frame::unpack(&craft(0, 3, 0, &[1, 2])).is_err());

  // LZ4 frame with implausible ratio or truncated/corrupt compressed payload.
  assert!(Frame::unpack(&craft(1, 1 << 20, 0, &[0, 1, 2, 3])).is_err());
  assert!(Frame::unpack(&craft(1, 8, 0, &[0xff; 4])).is_err());

  let raw = vec![11u8; 2048];
  let packed = Frame::pack_adaptive(&raw)?;
  let mut truncated_lz4 = packed.clone();
  truncated_lz4.truncate(FRAME_HEADER_LEN + 2);
  assert!(Frame::unpack(&truncated_lz4).is_err());

  assert!(Frame::unpack_with_max(&packed, 1024).is_err());
  assert_eq!(
    Frame::unpack_with_max(&packed, 2048)?.as_ref(),
    raw.as_slice()
  );

  assert_eq!(FrameCodec::None.tag(), 0);
  assert_eq!(FrameCodec::Lz4.tag(), 1);
  assert_eq!(FrameCodec::from_tag(0)?, FrameCodec::None);
  assert_eq!(FrameCodec::from_tag(1)?, FrameCodec::Lz4);
  assert!(matches!(FrameCodec::from_tag(2), Err(Error::Frame(_))));
  info!("> frame validation tests passed");
  OK
}

#[test]
fn limit_applies_to_borrowed_body_not_header() -> Void {
  for raw in [b"".as_slice(), b"x", b"PFRA", b"PFRA123"] {
    let packed = Frame::pack_adaptive(raw)?;
    assert_eq!(
      Frame::unpack_with_max(&packed, raw.len())?,
      FrameBody::Borrowed(raw)
    );
    if let Some(limit) = raw.len().checked_sub(1) {
      assert!(Frame::unpack_with_max(&packed, limit).is_err());
    }
  }
  OK
}
