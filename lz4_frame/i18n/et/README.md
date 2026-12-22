# lz4_frame

Adaptiivne LZ4-kompressiooniraamistiku kodeerija ja dekodeerija koos IEEE CRC-32 terviklikkuse kontrolliga.

Lühikesed koormused ja mittekomprimeeritavad andmed väljastatakse algupäraste baitidena; kompressiooniraami päis ja kasulik koormus kirjutatakse ainult siis, kui LZ4-kompressiooni järel on kogumaht väiksem. Algupäraste koormuste puhul, mis algavad raami magic-numbriga, lisab kodeerija ja dekodeerija automaatselt komprimeerimata raamipäise, et kõrvaldada mitmetähenduslikkus. Dekodeerimisel kontrollitakse magic-numbrit, versiooni, reserveeritud bitte, algupärast pikkust, kompressiooni paisumissuhet ja CRC-32 kontrollsummat; pakendamata andmed tagastatakse otse nullkoopia meetodil.

## Kasutusnäide

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Pikemad komprimeeritavad koormused pakendatakse CRC32-ga LZ4-raamidesse.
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

  // Lühikesed koormused tagastatakse otse algupäraste baitidena, ilma täiendava raamipäiseta.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Algupärased koormused, mis algavad FRAME_MAGIC-uga, pakendatakse alati raamidesse, et vältida dekodeerimise mitmetähenduslikkust.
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

  // Kuumadel teedel taaskasutatakse väljundpuhvrit ja kompressiooni ajutist puhvrit.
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

## Liidese kirjeldus

- `Frame::pack_adaptive`: adaptiivne pakendamine; lühikesed andmed ja mittekomprimeeritavad andmed tagastatakse muutmata kujul, raami magic-numbriga algavad andmed pakendatakse kohustuslikult raamidesse.
- `Frame::pack_adaptive_into`: kirjutab kutsuja pakutud väljundpuhvrisse ja taaskasutab `scratch` ajutist puhvrit, vältides korduvat eraldamist ja lõpuosa nullimist.
- `Frame::unpack`: kontrollib ja dekodeerib kompressiooniraame; raamimata või komprimeerimata raamid laenavad sisendviilu otse, LZ4-raami dekompressiooni järel tagastatakse omandusõigusega baitide vektor.
- `Frame::unpack_with_max`: teostab dekodeerimise kontrolli kohandatud dekompressiooni ülempiiriga.
- `Frame::is_frame`: määrab, kas baitide viil algab `FRAME_MAGIC`-uga.
- `FrameBody`: dekodeerimistulemuse loend, mis sisaldab laenatud viilu `Borrowed` ja omandusõigusega väärtust `Owned`.
- `FrameCodec`: raamipäise kodeerimisvormingu loend (`None` ja `Lz4`), mis pakub teisendusmeetodeid `tag` ja `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: raamivormingu magic-number, versiooninumber, fikseeritud päise pikkus, vaikimisi maksimaalne dekompressioonipikkus ja kompressiooni lävend.
- `Error` ja `Result`: hõlmavad selliseid vigu nagu katkestatud raamipäis, tundmatu kodeering, versiooni mittevastavus, reserveeritud bitid, mis ei ole nullid, pikkuse ületamine ja CRC-32 kontrollsumma ebaõnnestumine.

## Sõltuvused

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
