# lz4_frame

Adaptiewe LZ4-kompressieraam-kodeer/dekodeerder, met IEEE CRC-32-integriteitskontrole.

Kort ladinge en onkomprimeerbare data word in hul oorspronklike bytesvorm uitgevoer; die kompressieraamkop en -lading word slegs geskryf wanneer die totale grootte ná LZ4-kompressie kleiner is. Vir oorspronklike ladinge wat met 'n raammagiese getal begin, voeg die kodeer/dekodeerder outomaties 'n onkomprimeerde raamkop by om dubbelsinnigheid uit te skakel. Tydens ontpakking word die magiese getal, weergawe, gereserveerde bits, oorspronklike lengte, kompressie-uitbreidingsverhouding en CRC-32-kontrolesom gevalideer; ongepakete data word direk met nul-kopie geleen.

## Gebruiksvoorbeeld

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Langer komprimeerbare ladinge word as LZ4-rame met CRC32 ingepak.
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

  // Kort ladinge word direk as oorspronklike bytes teruggesit, sonder om 'n raamkop by te voeg.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Oorspronklike ladinge wat met FRAME_MAGIC begin, word altyd as 'n raam ingepak om ontpakkingsdubbelsinnigheid te voorkom.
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

  // Hergebruik die uitvoerbuffer en kompressietussentydse buffer in die hot-pad.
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

## Koppelvlakopsomming

- `Frame::pack_adaptive`: Adaptiewe inpakking; kort data en onkomprimeerbare data word oorspronklik teruggesit, terwyl data met 'n raammagiese-getal as voorvoegsel verpligtend met 'n raam ingepak word.
- `Frame::pack_adaptive_into`: Skryf na die uitvoerbuffer wat deur die aanroeper verskaf word en hergebruik die `scratch`-tussentydse buffer om herhaalde toewysing en agterkant-nulstelling te vermy.
- `Frame::unpack`: Valideer en ontpak kompressierame; ongepakete of onkomprimeerde rame leen direk die invoerskyf, terwyl LZ4-rame ná dekompresie 'n bytevektor met eienaarskap teruggee.
- `Frame::unpack_with_max`: Voer ontpakkingsvalidering uit met 'n pasgemaakte maksimum-dekompresielengte.
- `Frame::is_frame`: Bepaal of 'n byteskyf met `FRAME_MAGIC` begin.
- `FrameBody`: Ontpakkingsresultaat-enum wat 'n geleende skyf `Borrowed` en 'n eienaarskap-hawende `Owned` insluit.
- `FrameCodec`: Raamkop-koderingsformaat-enum (`None` en `Lz4`), met `tag`- en `from_tag`-oortappingsmetodes.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Konstantes vir die raamformaat se magiese getal, weergawe, vaste koplengte, standaard maksimum-dekompresielengte en kompressiedrempel.
- `Error` en `Result`: Dek foute soos afgesnyde raamkop, onbekende kodering, weergawemismatch, nie-nul gereserveerde bits, lengte-oorskryding en CRC-32-kontrolefaling.

## Afhanklikhede

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
