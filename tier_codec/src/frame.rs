//! Thread-local codec reuse and CRC-verified framed encoding/decoding.

use core::cell::RefCell;

use crate::{
  codec::LocalTierCodec,
  error::CodecError,
  policy::{CodecKind, TierProfile},
};

thread_local! {
  static LOCAL_TIER_CODEC: RefCell<Option<LocalTierCodec>> = const { RefCell::new(None) };
}

/// Runs `f` with a thread-local [`LocalTierCodec`], falling back to a fresh
/// codec instance if the thread-local cell is already borrowed or unavailable.
pub fn with_local_tier_codec<R>(
  f: impl FnOnce(&mut LocalTierCodec) -> Result<R, CodecError>,
) -> Result<R, CodecError> {
  let mut func = Some(f);
  if let Ok(Some(res)) = LOCAL_TIER_CODEC.try_with(|cell| {
    let Ok(mut slot) = cell.try_borrow_mut() else {
      return None;
    };
    if slot.is_none() {
      match LocalTierCodec::new() {
        Ok(codec) => *slot = Some(codec),
        Err(err) => return Some(Err(err)),
      }
    }
    let codec = slot.as_mut()?;
    let op = func.take()?;
    Some(op(codec))
  }) {
    return res;
  }
  let mut codec = LocalTierCodec::new()?;
  let op = func.take().ok_or(CodecError::CorruptInput)?;
  op(&mut codec)
}

/// Encodes `payload` with a thread-local [`LocalTierCodec`] into the framed
/// layout `magic || codec_tag(1B) || raw_len_le(4B) || body || crc_le(4B)`.
pub fn pack_crc_frame<C>(
  magic: &[u8],
  profile: TierProfile,
  payload: &[u8],
  max_raw_bytes: usize,
  crc: C,
) -> Result<Vec<u8>, CodecError>
where
  C: FnOnce(&[u8]) -> u32,
{
  if payload.len() > max_raw_bytes {
    return Err(CodecError::RawLenExceeded {
      raw_len: payload.len(),
      max_raw_bytes,
    });
  }
  let raw_len = u32::try_from(payload.len()).map_err(|_| CodecError::RawLenExceeded {
    raw_len: payload.len(),
    max_raw_bytes,
  })?;
  with_local_tier_codec(|codec| {
    let encoded = codec.encode_ref(payload, profile, false)?;
    let total_len = magic
      .len()
      .checked_add(5)
      .and_then(|n| n.checked_add(encoded.payload.len()))
      .and_then(|n| n.checked_add(4))
      .ok_or(CodecError::OutputTooSmall)?;
    let mut out = Vec::with_capacity(total_len);
    out.extend_from_slice(magic);
    out.push(encoded.codec.tag());
    out.extend_from_slice(&raw_len.to_le_bytes());
    out.extend_from_slice(encoded.payload);
    let sum = crc(&out);
    out.extend_from_slice(&sum.to_le_bytes());
    Ok(out)
  })
}

/// Verifies `magic`, the trailing 32-bit CRC, and declared bounds before
/// decoding one frame written by [`pack_crc_frame`].
pub fn unpack_crc_frame<C>(
  magic: &[u8],
  raw: &[u8],
  max_raw_bytes: usize,
  crc: C,
) -> Result<Vec<u8>, CodecError>
where
  C: FnOnce(&[u8]) -> u32,
{
  let header_len = magic.len().checked_add(5).ok_or(CodecError::CorruptInput)?;
  let overhead = header_len.checked_add(4).ok_or(CodecError::CorruptInput)?;
  if raw.len() < overhead || !raw.starts_with(magic) {
    return Err(CodecError::CorruptInput);
  }
  let body_end = raw.len() - 4;
  let expected_crc = u32::from_le_bytes([
    raw[body_end],
    raw[body_end + 1],
    raw[body_end + 2],
    raw[body_end + 3],
  ]);
  if crc(&raw[..body_end]) != expected_crc {
    return Err(CodecError::CorruptInput);
  }
  let kind = CodecKind::from_tag(raw[magic.len()])?;
  let len_off = magic.len() + 1;
  let raw_len = u32::from_le_bytes([
    raw[len_off],
    raw[len_off + 1],
    raw[len_off + 2],
    raw[len_off + 3],
  ]) as usize;
  if raw_len > max_raw_bytes {
    return Err(CodecError::RawLenExceeded {
      raw_len,
      max_raw_bytes,
    });
  }
  let payload = &raw[header_len..body_end];
  if kind == CodecKind::Raw && raw_len != payload.len() {
    return Err(CodecError::DecompressLenMismatch {
      expected: raw_len,
      actual: payload.len(),
    });
  }
  with_local_tier_codec(|codec| codec.decode(kind, payload, raw_len))
}
