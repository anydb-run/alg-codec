# lz4_frame

Adaptiv LZ4-komprimerings- og dekoderingsramme med IEEE CRC-32-integritetskontroll.

Korte nyttelaster og ikkje-komprimerbare data blir sende ut i opphavleg byteformat; komprimeringsrammehovudet og nyttelasta blir berre skrivne når den samla storleiken etter LZ4-komprimering er mindre. For opphavlege nyttelaster som byrjar med rammemagikk, legg prosessoren automatisk til eit ukomprimert rammehovud for å fjerne tvitydighet. Ved udpakking blir magikk, versjon, reserverte bitar, opphavleg lengd, komprimerings- og utvidingsforhold og CRC-32-kontrollsum validerte; data som ikkje er pakka inn, blir lånt og returnerte med nullkopiering.

## Bruksempel

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Lengre komprimerbare nyttelaster blir pakka inn som LZ4-rammer med CRC32.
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

  // Korte nyttelaster blir returnerte direkte som opphavlege bytear, utan ekstra rammehovud.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Opphavlege nyttelaster som byrjar med FRAME_MAGIC, blir alltid pakka inn i ei ramme for å unngå tvitydighet ved udpakking.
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

  // I kritiske køyrestiar blir utdatabufferten og komprimeringsbufferen gjenbrukte.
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

## Grensesnittskildring

- `Frame::pack_adaptive`: Adaptiv innpakking; korte data og ikkje-komprimerbare data blir returnerte uendra, medan data med rammemagikk som prefiks blir tvungne inn i ei ramme.
- `Frame::pack_adaptive_into`: Skriv til ein utdatabuffert som kallaren stiller til rådvelde, og gjenbruk `scratch`-bufferen for å unngå gjenteken allokering og nullstilling av slutten.
- `Frame::unpack`: Validerer og pakkar ut komprimerte rammer; rammer som ikkje er pakka inn eller som er ukomprimerte, blir lånte direkte som inndata-skive, medan LZ4-rammer som er dekompreserte, blir returnerte som bytevektorar med eigarskap.
- `Frame::unpack_with_max`: Utfører udpakking og validering med ein tilpassa øvre grense for dekompresering.
- `Frame::is_frame`: Avgjer om ein byteskive byrjar med `FRAME_MAGIC`.
- `FrameBody`: Enum for udpakkeresultat, med lånte skiver `Borrowed` og verdiar med eigarskap `Owned`.
- `FrameCodec`: Enum for rammehovudkodingsformat (`None` og `Lz4`), med metodane `tag` og `from_tag` for konvertering.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Konstantar for rammemagikk, versjonsnummer, fast hovudlengd, standard maksimal dekompreseringslengd og komprimeringsterskel.
- `Error` og `Result`: Dekkar feil som avskorene rammehovud, ukjend kodingsformat, versjonsmismot, reserverte bitar som ikkje er null, lengd som overskrid grensa og CRC-32-kontrollfeil.

## Avhengnader

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
