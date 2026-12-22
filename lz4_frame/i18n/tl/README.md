# lz4_frame

Adaptive na LZ4 compression frame encoder/decoder, na may kasamang IEEE CRC-32 integrity check.

Pinapanatili sa orihinal na anyong byte ang mga short payload at hindi ma-compress na data; isinusulat lamang ang compressed frame header at payload kapag mas maliit ang kabuuang sukat pagkatapos ng LZ4 compression. Para sa mga orihinal na payload na nagsisimula sa frame magic number, awtomatikong nagdaragdag ang encoder/decoder ng uncompressed frame header upang alisin ang anumang kalituhan. Sa pag-decode, binibigyang-prioridad ang pag-verify ng magic number, bersyon, reserved bits, orihinal na haba, compression-to-expansion ratio, at CRC-32 checksum; ang hindi naka-encapsulate na data naman ay direktang ibinabalik gamit ang zero-copy.

## Halimbawa ng paggamit

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Ang mas mahahabang ma-compress na payload ay i-encapsulate bilang mga LZ4 frame na may CRC32.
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

  // Ang mga short payload ay direktang ibinabalik bilang orihinal na byte, nang walang karagdagang frame header.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Ang mga orihinal na payload na nagsisimula sa FRAME_MAGIC ay palaging i-encapsulate bilang frame upang maiwasan ang kalituhan sa pag-decode.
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

  // Sa mga hot path, muling ginagamit ang output buffer at ang compression scratch buffer.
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

## Paglalarawan ng interface

- `Frame::pack_adaptive`: Adaptive na pag-e-encapsulate; ang maikling data at hindi ma-compress na data ay ibinabalik nang walang pagbabago, habang ang data na may prefix na frame magic number ay sapilitang dinadagdagan ng frame.
- `Frame::pack_adaptive_into`: Isinusulat sa output buffer na ibinigay ng tumatawag at muling ginagamit ang `scratch` scratch buffer upang maiwasan ang paulit-ulit na allocation at pag-clear sa dulo.
- `Frame::unpack`: Bine-verify at dine-decode ang mga compressed frame; para sa mga frame na walang header o hindi naka-compress, direktang hinihiram ang input slice, habang ang LZ4 frame na na-decompress ay nagbabalik ng byte vector na may pagmamay-ari.
- `Frame::unpack_with_max`: Nagsasagawa ng pag-decode at pag-verify gamit ang custom na limitasyon sa decompression.
- `Frame::is_frame`: Tinutukoy kung ang isang byte slice ay nagsisimula sa `FRAME_MAGIC`.
- `FrameBody`: Isang enum para sa resulta ng pag-decode, na naglalaman ng `Borrowed` (hinihiram na slice) at `Owned` (may pagmamay-ari).
- `FrameCodec`: Isang enum para sa format ng frame header (`None` at `Lz4`), na nagbibigay ng mga paraan para sa pag-convert ng `tag` at `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Mga constant para sa frame format magic number, bersyon, fixed header length, default na maximum decompression length, at compression threshold.
- `Error` at `Result`: Sakop nito ang mga error tulad ng truncated frame header, hindi kilalang encoding, hindi tugmang bersyon, non-zero na reserved bits, labis na haba, at pagkabigo sa CRC-32 check.

## Mga dependency

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
