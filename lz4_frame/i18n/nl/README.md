# lz4_frame

Adaptieve LZ4-compressieframe-codec, voorzien van IEEE CRC-32-integriteitscontrole.

Korte ladingen en niet-comprimeerbare gegevens worden in hun oorspronkelijke bytevorm uitgevoerd; de compressieframeheader en -payload worden alleen geschreven als de totale omvang na LZ4-compressie kleiner is. Voor oorspronkelijke ladingen die beginnen met een framemagic voegt de codec automatisch een oncomprimeerde frameheader toe om ambiguïteit te voorkomen. Bij het unpacken worden de magic, versie, gereserveerde bits, oorspronkelijke lengte, compressie- en decompressieratio en de CRC-32-checksum geverifieerd; niet-geëncapsuleerde gegevens worden rechtstreeks via zero-copy geretourneerd.

## Voorbeeldgebruik

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Langere compresserbare ladingen worden verpakt als LZ4-frames met CRC32.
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

  // Korte ladingen worden direct als oorspronkelijke bytes geretourneerd, zonder extra frameheader.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Oorspronkelijke ladingen die beginnen met FRAME_MAGIC worden altijd als frame verpakt om ambiguïteit bij het unpacken te voorkomen.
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

  // In hot paths worden de outputbuffer en de tijdelijke compressiebuffer hergebruikt.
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

## Interfacebeschrijving

- `Frame::pack_adaptive`: Adaptief verpakken; korte en niet-comprimeerbare gegevens worden ongewijzigd geretourneerd, terwijl gegevens met een framemagic-prefix verplicht van een frame worden voorzien.
- `Frame::pack_adaptive_into`: Schrijft naar een door de aanroeper meegegeven outputbuffer en hergebruikt de `scratch`-tijdelijke buffer, waardoor herhaalde allocaties en het wissen van de bufferuiteinde worden vermeden.
- `Frame::unpack`: Verifieert en unpackt compressieframes; frames zonder header of oncomprimeerde frames worden direct als input-slice geleend, terwijl na LZ4-decompressie een bytevector met eigenaarschap wordt geretourneerd.
- `Frame::unpack_with_max`: Voert de unpack- en verificatieoperatie uit met een aangepaste maximale decompressielengte.
- `Frame::is_frame`: Controleert of een byteslice begint met `FRAME_MAGIC`.
- `FrameBody`: Enum voor unpackresultaten, met `Borrowed` (geleende slice) en `Owned` (met eigenaarschap).
- `FrameCodec`: Enum voor frameheader-encoderingsformaten (`None` en `Lz4`), met `tag` en `from_tag` voor conversie.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Constanten voor de framemagic, versienummer, vaste headerlengte, standaard maximale decompressielengte en compressiedrempel.
- `Error` en `Result`: Behandelen fouten zoals afgeknotte frameheaders, onbekende coderingen, versie-mismatches, niet-nul gereserveerde bits, lengteoverschrijdingen en mislukte CRC-32-controles.

## Afhankelijkheden

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
