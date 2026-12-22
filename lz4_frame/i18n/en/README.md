# lz4_frame

Adaptive LZ4 compressed-frame codec with IEEE CRC-32 integrity check.

Short payloads and incompressible data are emitted in raw byte form; a compressed frame header and payload are written only when the total size after LZ4 compression is smaller. For raw payloads beginning with the frame magic, the codec automatically prepends an uncompressed frame header to eliminate ambiguity. On unpack, the magic number, version, reserved bits, original length, compression expansion ratio, and CRC-32 checksum are verified; unframed data is returned directly via zero-copy borrow.

## Usage example

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Longer compressible payloads are framed as an LZ4 frame with CRC32.
  let raw = vec![7u8; 64 * 1024];
  let packed = Frame::pack_adaptive(&raw)?;
  println!(
    "compressible: raw={} B, packed={} B, framed={}",
    raw.len(),
    packed.len(),
    Frame::is_frame(&packed)
  );

  match Frame::unpack(&packed)? {
    FrameBody::Owned(decoded) => println!("unpacked owned len={}", decoded.len()),
    FrameBody::Borrowed(slice) => println!("unpacked borrowed len={}", slice.len()),
  }

  // Short payloads are returned as raw bytes without an extra frame header.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Raw payloads starting with FRAME_MAGIC are always framed to prevent unpacking ambiguity.
  let mut prefixed = FRAME_MAGIC.to_vec();
  prefixed.extend_from_slice(b"-raw-body");
  let prefixed_packed = Frame::pack_adaptive(&prefixed)?;
  let body = Frame::unpack(&prefixed_packed)?;
  println!(
    "magic-prefixed: raw={} B, packed={} B, match={}",
    prefixed.len(),
    prefixed_packed.len(),
    body.as_ref() == prefixed.as_slice()
  );

  // Reuse the output and compression scratch buffers on hot paths.
  let mut out = Vec::new();
  let mut scratch = Vec::new();
  for byte in [1u8, 2, 3] {
    let batch = vec![byte; 4096];
    Frame::pack_adaptive_into(&batch, &mut out, &mut scratch)?;
    let unpacked = Frame::unpack(&out)?;
    println!(
      "reused batch={byte}: packed={} B, decoded={} B",
      out.len(),
      unpacked.as_ref().len()
    );
  }

  Ok(())
}
```

## API reference

- `Frame::pack_adaptive`: Adaptive framing; short and incompressible data are returned as-is, and data prefixed with the frame magic is always framed.
- `Frame::pack_adaptive_into`: Writes into a caller-provided output buffer and reuses the `scratch` buffer, avoiding repeated allocations and trailing zero-fills.
- `Frame::unpack`: Validates and unpacks a compressed frame; unframed or uncompressed frames are returned as borrowed input slices, and LZ4 frames are decompressed into an owned byte vector.
- `Frame::unpack_with_max`: Limits the length by the post-unpack byte count; unframed raw input is likewise subject to the limit. The frame header is excluded from the limit. The raw input carries no checksum; callers requiring integrity guarantees must perform validation separately.
- `Frame::is_frame`: Checks whether a byte slice starts with `FRAME_MAGIC`.
- `FrameBody`: Unpack result enum with a borrowed-slice `Borrowed` and an owned `Owned` variant.
- `FrameCodec`: Frame-header codec format enum (`None` and `Lz4`), providing `tag` and `from_tag` conversion methods.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Constants for the frame magic number, version, fixed header length, default maximum decompressed size, and compression threshold.
- `Error` and `Result`: Covers errors such as truncated frame headers, unknown codec, version mismatch, non-zero reserved bits, length overflow, and CRC-32 checksum failure.

## Dependencies

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
