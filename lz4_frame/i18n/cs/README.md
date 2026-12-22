# lz4_frame

Adaptivní kompresní a dekompresní kodek rámů LZ4 s integritní kontrolou IEEE CRC-32.

Krátká zatížení a nekompresovatelná data jsou výstupována v původní podobě bajtů; kompresní hlavička a užitečná data jsou zapsány pouze tehdy, když je celková velikost po kompresi LZ4 menší. U původního zatížení začínajícího magickým číslem rámů kodek automaticky přidá nekomprimovanou hlavičku rámů, aby odstranil nejednoznačnost. Při rozbalování se ověřuje magické číslo, verze, rezervované bity, původní délka, poměr komprese a dekomprese a kontrolní součet CRC-32; nezabalená data jsou přímo vrácena pomocí zero-copy.

## Příklady použití

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Delší kompresovatelná zatížení jsou zabalená do rámů LZ4 s CRC32.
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

  // Krátká zatížení jsou vrácena přímo jako původní bajty, bez dodatečného zabalení do hlavičky rámů.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Původní zatížení začínající FRAME_MAGIC je vždy zabalené do rámů, aby se zabránilo nejednoznačnosti při rozbalování.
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

  // V kritických cestách se znovu používají výstupní vyrovnávací paměti a kompresní dočasné vyrovnávací paměti.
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

## Popis rozhraní

- `Frame::pack_adaptive`: Adaptivní zabalení; krátká data a nekompresovatelná data jsou vrácena beze změny, zatímco data s předponou magického čísla rámů jsou povinně zabalená.
- `Frame::pack_adaptive_into`: Zapisuje do výstupní vyrovnávací paměti poskytnuté volajícím a znovu používá dočasnou vyrovnávací paměť `scratch`, čímž se vyhýbá opakovanému alokování a vynulování koncové části.
- `Frame::unpack`: Ověřuje a rozbaluje komprimované rámy; u rámů bez hlavičky nebo nekomprimovaných rámů přímo půjčuje vstupní řez, zatímco po dekompresi rámů LZ4 vrací vektor bajtů s vlastnictvím.
- `Frame::unpack_with_max`: Provádí ověření rozbalování s uživatelsky nastaveným limitem dekomprese.
- `Frame::is_frame`: Zjišťuje, zda řez bajtů začíná `FRAME_MAGIC`.
- `FrameBody`: Výčtový typ výsledku rozbalování, který obsahuje půjčený řez `Borrowed` a vlastní řez `Owned`.
- `FrameCodec`: Výčtový typ formátu kódování hlavičky rámů (`None` a `Lz4`), poskytující metody `tag` a `from_tag` pro převod.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Konstanty pro magické číslo formátu rámů, verzi, pevnou délku hlavičky, výchozí maximální délku dekomprese a práh komprese.
- `Error` a `Result`: Pokrývají chyby, jako jsou oříznutí hlavičky rámů, neznámé kódování, nesoulad verzí, nenulové rezervované bity, překročení délky a selhání kontroly CRC-32.

## Závislosti

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
