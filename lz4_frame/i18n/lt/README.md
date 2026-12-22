# lz4_frame

Adaptyvusis LZ4 kompresijos kadrų koduotuvas ir dekoduotuvas su IEEE CRC-32 vientisumo patikra.

Trumpos apkrovos ir nekompresuojami duomenys išvestyje paliekami originalios baitų formos; tik kai po LZ4 kompresijos bendras dydis yra mažesnis, įrašomos kompresijos kadro antraštė ir naudingoji apkrova. Jei originalioji apkrova prasideda kadro magiškuoju skaičiumi, koduotuvas automatiškai prideda nekompresuoto kadro antraštę, kad pašalintų dviprasomybę. Dekoduojant tikrinami magiškasis skaičius, versija, rezervuoti bitai, originalusis ilgis, kompresijos ir dekompresijos santykis bei CRC-32 kontrolinė suma; neįpakavę duomenys tiesiog pasiskolinami nulinio kopijavimo būdu ir grąžinami.

## Naudojimo pavyzdys

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Ilgesnė kompresuojama apkrova įpakavama į LZ4 kadrą su CRC32.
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

  // Trumpa apkrova grąžinama tiesiogiai originaliais baitais, nepridedant kadro antraštės.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Originalios apkrovos, prasidedančios FRAME_MAGIC, visada įpakovamos į kadrą, kad išvengti dekoduojant kylančios dviprasomybės.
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

  // Dažnai vykdomuose keliuose pakartotinai naudojamas išvesties buferis ir kompresijos laikinas buferis.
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

## Sąsajos aprašymas

- `Frame::pack_adaptive`: adaptyvusis pakavimas – trumpi ir nekompresuojami duomenys grąžinami nepakitę, o duomenys, turintys kadro magiškojo skaičiaus prefiksą, privalomai įpakovami į kadrą.
- `Frame::pack_adaptive_into`: duomenys įrašomi į kviečiančiojo kodo pateiktą išvesties buferį, pakartotinai naudojant `scratch` laikinąjį buferį, kad būtų išvengta pakartotinio atminties skyrimo ir galinių baitų išvaldymo.
- `Frame::unpack`: patikrina ir dekoduoja kompresuotą kadrą; jei kadro antraštė nepridėta arba duomenys nekompresuoti, tiesiog pasiskolinama įvesties skiltis, o po LZ4 dekompresijos grąžinamas savininkavimo teisę turintis baitų vektorius.
- `Frame::unpack_with_max`: dekoduojant ir tikrinant naudoja pasirinktinį dekompresijos dydžio apribojimą.
- `Frame::is_frame`: nustato, ar baitų skiltis prasideda `FRAME_MAGIC`.
- `FrameBody`: dekodavimo rezultatų perimamas, apimantis pasiskolintą skiltį `Borrowed` ir savininkavimo teisę turintį `Owned`.
- `FrameCodec`: kadro antraštės kodavimo formato išvardijimas (`None` ir `Lz4`), siūlantis `tag` ir `from_tag` konvertavimo metodus.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: kadro formato magiškasis skaičius, versijos numeris, fiksuotos antraštės ilgis, numatytasis didžiausias išskleidimo ilgis ir suspaudimo slenksčio konstantos.
- `Error` ir `Result`: apima tokias klaidas kaip nukirpta kadro antraštė, nežinomas kodavimas, versijos nesutapimas, nenuliniai rezervuoti bitai, ilgio viršijimas ir CRC-32 kontrolinės sumos patikros nepavykimas.

## Priklausomybės

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
