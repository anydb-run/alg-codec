# lz4_frame

Adaptiv LZ4-komprimeringsram-kodek med IEEE CRC-32-integritetskontroll.

Kort nyttolast och okomprimerbar data returneras i ursprunglig byteform; komprimerat ramhuvud och nyttolast skrivs endast när den totala storleken efter LZ4-komprimering är mindre. För ursprunglig nyttolast som börjar med ramens magic-nummer lägger kodeken automatiskt till ett okomprimerat ramhuvud för att eliminera tvetydighet. Vid uppackning verifieras magic-nummer, version, reserverade bitar, ursprunglig längd, komprimerings-expansionsförhållande och CRC-32-kontrollsumma; data som inte är inkapslad returneras direkt via zero-copy-lån.

## Användningsexempel

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Längre komprimerbar nyttolast inkapslas i en LZ4-ram med CRC32.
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

  // Kort nyttolast returneras direkt som ursprungliga bytes, utan extra ramhuvud.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Ursprunglig nyttolast som börjar med FRAME_MAGIC inkapslas alltid i en ram för att förhindra tvetydighet vid uppackning.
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

  // Återanvänd utdata- och komprimeringsbuffertar i heta kodvägar.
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

## Gränssnittsbeskrivning

- `Frame::pack_adaptive`: Adaptiv inkapsling; kort data och okomprimerbar data returneras som den är, medan data med ram-magic-prefix tvingas få ett ramhuvud.
- `Frame::pack_adaptive_into`: Skriver till utdatabufferten som anroparen tillhandahåller och återanvänder `scratch`-tillfällighetsbufferten för att undvika upprepade allokeringar och nollställning av slutet.
- `Frame::unpack`: Verifierar och packar upp komprimerade ramar; ramar utan ramhuvud eller okomprimerade ramar lånar direkt indataslicen, medan LZ4-ramar efter dekomprimering returnerar en ägd bytevektor.
- `Frame::unpack_with_max`: Utför uppacknings- och verifieringskontroll med en anpassad övre gräns för dekomprimering.
- `Frame::is_frame`: Avgör om en byteslice börjar med `FRAME_MAGIC`.
- `FrameBody`: Enum för uppackningsresultat, innehåller den lånade slicen `Borrowed` och den ägda `Owned`.
- `FrameCodec`: Enum för ramhuvudets kodningsformat (`None` och `Lz4`), tillhandahåller konverteringsmetoderna `tag` och `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Konstanter för ramformatets magic-nummer, versionsnummer, fasta huvudlängd, standardmässiga maximala dekomprimeringslängd samt komprimeringströskel.
- `Error` och `Result`: Täcker fel som trunkerat ramhuvud, okänd kodning, versionsmissmatchning, icke-nollställda reserverade bitar, överskriden längd och misslyckad CRC-32-kontroll.

## Beroenden

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
