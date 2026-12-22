# lz4_frame

Adaptiv LZ4-komprimerings- og -dekoderingsramme med IEEE CRC-32-integritetskontroll.

Kort last og ukomprimerbare data sendes ut i opprinnelig byteform; komprimert rammehode og last skrives kun når den totale størrelsen etter LZ4-komprimering er mindre. For opprinnelig last som begynner med rammemagien, legger kodekeren automatisk til et ukomprimert rammehode for å fjerne tvetydighet. Ved udpakking valideres magien, versjon, reserverte biter, opprinnelig lengde, komprimerings-/utvidelsesforhold og CRC-32-kontrollsum; data uten rammepakking lånes direkte og returneres ved nullkopiering.

## Bruksempel

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Lenger komprimerbar last pakkes inn som en LZ4-ramme med CRC32.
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

  // Kort last returneres direkte som opprinnelige byte, uten ekstra rammehode.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Opprinnelig last som begynner med FRAME_MAGIC pakkes alltid inn i en ramme for å unngå tvetydighet ved udpakking.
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

  // Gjenbruk utdatabuffere og komprimeringsbuffer i hettepunktsbaner.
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

## Grensesnittbeskrivelse

- `Frame::pack_adaptive`: Adaptiv innpakking; kort data og ukomprimerbare data returneres uendret, data med rammemagien som prefiks pakkes tvungent inn i en ramme.
- `Frame::pack_adaptive_into`: Skriver til utdatabuffere gitt av kalleren og gjenbruker `scratch`-bufferen for å unngå gjentatte allokeringer og nulling av slutten.
- `Frame::unpack`: Validerer og pakker ut komprimerte rammer; data uten ramme eller ukomprimerte rammer lånes direkte fra inndata-snittet, LZ4-rammer returneres som en bytevektor med eierskap etter dekompresjon.
- `Frame::unpack_with_max`: Utfører udpakking og validering med en tilpasset øvre grense for dekompresjon.
- `Frame::is_frame`: Avgjør om et bytesnitt begynner med `FRAME_MAGIC`.
- `FrameBody`: Enum for udpakkingsresultater med lånt snitt `Borrowed` og eierskap `Owned`.
- `FrameCodec`: Enum for rammehodekodekformat (`None` og `Lz4`), med `tag` og `from_tag`-konverteringsmetoder.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Konstanter for rammemagien, versjonsnummer, fast hodelengde, standard maksimal dekomprimeringslengde og komprimeringsterskel.
- `Error` og `Result`: Dekker feil som avkortet rammehode, ukjent kodek, versjonsmismatch, reserverte biter som ikke er null, lengdeoverskridelse og CRC-32-kontrollfeil.

## Avhengigheter

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
