# lz4_frame

Adaptívny enkódér a dekódér kompresných rámikov LZ4 s integritnou kontrolou IEEE CRC-32.

Kratke náklady a nekompresovateľné údaje sa vydávajú v pôvodnej bajtovej podobe; hlavička a náklad kompresného rámika sa zapíšu iba vtedy, keď je celková veľkosť po kompresii LZ4 menšia. Ak pôvodný náklad začína magickým číslom rámika, enkódér automaticky pridá hlavičku nekomprimovaného rámika, aby odstránil nejednoznačnosť. Pri odbalení sa overuje magické číslo, verzia, rezervované bity, pôvodná dĺžka, pomer rozbaľenia a kontrolný súčet CRC-32; nezabalené údaje sa vracajú priamo ako požičaná referencia bez kopírovania.

## Príklad použitia

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Dlhší kompresovateľný náklad sa zabalí do rámika LZ4 s CRC32.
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

  // Krátky náklad sa vracia priamo ako pôvodné bajty bez dodatočného zabalenia do rámika.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Pôvodný náklad začínajúci FRAME_MAGIC sa vždy zabalí do rámika, aby sa zabránilo nejednoznačnosti pri odbalení.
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

  // V horúcich cestách sa opätovne využívajú výstupný vyrovnávací buffer a dočasný buffer na kompresiu.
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

## Popis rozhrania

- `Frame::pack_adaptive`: adaptívne zabalenie; krátky a nekompresovateľný údaj sa vracia bez zmeny, údaje s predponou magického čísla rámika sa povinne zabalia do rámika.
- `Frame::pack_adaptive_into`: zapisuje do výstupného vyrovnávacieho buffera poskytnutého volajúcim a opätovne využíva dočasný buffer `scratch`, čím sa predchádza opakovanému prideľovaniu a nulovaniu konca buffera.
- `Frame::unpack`: overuje a odbalí kompresné rámiky; rámik bez hlavičky alebo nekomprimovaný rámik sa vracia ako požičaná referencia na vstupný rezeň, po dekompresii rámika LZ4 sa vracia vlastniaci vektor bajtov.
- `Frame::unpack_with_max`: vykoná odbalenie a overenie s vlastným limitom dekompresie.
- `Frame::is_frame`: určuje, či rezeň bajtov začína `FRAME_MAGIC`.
- `FrameBody`: výčet výsledkov odbalenia, ktorý obsahuje požičaný rezeň `Borrowed` a vlastniacu hodnotu `Owned`.
- `FrameCodec`: výčet kódovacích formátov hlavičiek rámikov (`None` a `Lz4`), ktorý poskytuje metódy `tag` a `from_tag` na prevod.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: konštanty pre magické číslo formátu rámika, verziu, pevnú dĺžku hlavičky, predvolenú maximálnu dĺžku dekompresie a prah kompresie.
- `Error` a `Result`: pokrývajú chyby ako orezaná hlavička rámika, neznáme kódovanie, nezodpovedajúca verzia, nenulové rezervované bity, prekročenie dĺžky a zlyhanie kontroly CRC-32.

## Závislosti

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
