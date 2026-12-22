# lz4_frame

Adaptív LZ4 tömörített keret kódoló-kódfejtője IEEE CRC-32 integritás-ellenőrzéssel.

A rövid terhek és a nem tömöríthető adatok eredeti bájtként kerülnek visszaadásra; a tömörített keretfejet és -terhet csak akkor írjuk ki, ha az LZ4-tömörítés után a teljes méret kisebb. Ha az eredeti teher a keret magic number-ével kezdődik, a kódoló automatikusan hozzáad egy tömörítetlen keretfejet a kétértelműség kiküszöbölésére. A kicsomagolás során ellenőrizzük a magic number-t, a verziót, a fenntartott biteket, az eredeti hosszúságot, a tömörítési arányt és a CRC-32 ellenőrzőösszeget; a nem csomagolt adatokat közvetlenül, nullamásolással adjuk vissza.

## Használati példa

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // A hosszabb, tömöríthető terheket CRC32-vel ellátott LZ4-keretekbe csomagoljuk.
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

  // A rövid terheket keretfej nélkül, közvetlenül az eredeti bájtként adjuk vissza.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // A FRAME_MAGIC-gal kezdődő eredeti terheket mindig keretbe csomagoljuk a kicsomagolási kétértelműség elkerülésére.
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

  // A forró útvonalakon újrahasznosítjuk a kimeneti pufferet és a tömörítéshez használt átmeneti pufferet.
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

## Felületi ismertető

- `Frame::pack_adaptive`: Adaptív csomagolás – a rövid és nem tömöríthető adatok változatlanul kerülnek visszaadásra, míg a magic number prefixszel kezdődő adatokhoz kötelezően keretfejet adunk.
- `Frame::pack_adaptive_into`: A hívó által biztosított kimeneti pufferbe ír, és újrahasznosítja a `scratch` átmeneti pufferét, elkerülve az ismételt allokációt és a végkiürítést.
- `Frame::unpack`: Ellenőrzi és kicsomagolja a tömörített kereteket; a keret nélküli vagy tömörítetlen adatok esetén közvetlenül visszaadja a bemeneti szeletet, míg az LZ4-keret kicsomagolása után tulajdonjoggal rendelkező bájtvectort ad vissza.
- `Frame::unpack_with_max`: Egyéni kicsomagolási korlát használatával végzi el a kicsomagolási ellenőrzést.
- `Frame::is_frame`: Meghatározza, hogy a bájtszelet `FRAME_MAGIC`-cal kezdődik-e.
- `FrameBody`: A kicsomagolás eredményét reprezentáló enum, amely tartalmazza a kölcsönzött szeletet (`Borrowed`) és a tulajdonjoggal rendelkező értéket (`Owned`).
- `FrameCodec`: A keretfej kódolási formátumát reprezentáló enum (`None` és `Lz4`), amely `tag` és `from_tag` konverziós metódusokat kínál.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: a keretformátum magic number-e, verziószáma, rögzített fejhossza, alapértelmezett maximális kicsomagolási hossza és tömörítési küszöbértéke.
- `Error` és `Result`: a levágott keretfej, ismeretlen kódolás, verzióeltérés, nem nulla fenntartott bit, hosszúságtúllépés és CRC-32 ellenőrzési hiba esetén jelentkező hibák.

## Függőségek

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
