# lz4_frame

Adaptiv LZ4-komprimerings- og -dekodningsramme med IEEE CRC-32-integritetskontrol.

Korte nyttelaster og ukomprimerbare data returneres i deres oprindelige byteform; komprimeringsrammehovedet og nyttelasten skrives kun, hvis den samlede størrelse efter LZ4-komprimering er mindre. For oprindelige nyttelaster, der begynder med et rammemagital, tilføjer koderen automatisk et ukomprimeret rammehoved for at eliminere tvetydighed. Ved udpakning verificeres magital, version, reserverede bit, oprindelig længde, komprimeringsforhold samt CRC-32-kontrolsum; data, der ikke er indkapslet, lånes direkte og returneres via zero-copy.

## Eksempel på brug

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Længere komprimerbare nyttelaster indkapsles som LZ4-rammer med CRC32.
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

  // Korte nyttelaster returneres direkte som oprindelige bytes uden yderligere rammehoved.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Oprindelige nyttelaster, der begynder med FRAME_MAGIC, indkapsles altid i en ramme for at undgå tvetydighed ved udpakning.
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

  // Genbrug outputbufferen og komprimeringsbufferen i hot paths.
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

## Grænsefladebeskrivelse

- `Frame::pack_adaptive`: Adaptiv indkapsling; korte data og ukomprimerbare data returneres uændrede, mens data med et rammemagital som præfiks tvinges til at få et rammehoved.
- `Frame::pack_adaptive_into`: Skriver til den outputbuffer, som kalderen stiller til rådighed, og genbruger `scratch`-bufferen for at undgå gentagen allokering og nulstilling af efterfølgende bytes.
- `Frame::unpack`: Verificerer og udpakker komprimerede rammer; data uden rammehoved eller ukomprimerede data lånes direkte fra input-slicen, mens LZ4-rammer returneres som bytevektorer med ejerskab efter dekompresion.
- `Frame::unpack_with_max`: Udfører udpakning og validering med en brugerdefineret øvre grænse for dekompresion.
- `Frame::is_frame`: Afgør, om en byteslice begynder med `FRAME_MAGIC`.
- `FrameBody`: Enum for udpakningsresultater, der omfatter `Borrowed` (lånte slices) og `Owned` (med ejerskab).
- `FrameCodec`: Enum for rammehovedets kodningsformater (`None` og `Lz4`), med metoderne `tag` og `from_tag` til konvertering.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Konstanter for rammformatets magital, versionsnummer, faste hovedlængde, standardmæssige maksimale dekompresionslængde samt komprimeringstærskel.
- `Error` og `Result`: Dækker over fejl såsom afkortning af rammehovedet, ukendt kodning, versionsmismatch, reserverede bit, der ikke er nul, længdeoverskridelse og CRC-32-fejl.

## Afhængigheder

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
