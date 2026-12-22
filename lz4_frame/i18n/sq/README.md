# lz4_frame

Kodues-dekodues adaptiv i kuadrove kompresimi LZ4, me verifikim integriteti IEEE CRC-32.

Ngarkesat e shkurtra dhe të dhënat e pakompresueshme dalin në formën origjinale të byte-ave; koka dhe ngarkesa e kuadrit të kompresuar shkruhen vetëm kur madhësia totale pas kompresimit LZ4 është më e vogël. Për ngarkesat origjinale që fillojnë me magjikun e kuadrit, koduesi-dekoduesi shton automatikisht kokën e një kuadri të pakompresuar për të eliminuar paqartësinë. Gjatë çpaketimit, verifikohen magjiku, versioni, bitat e rezervuara, gjatësia origjinale, raporti i fryrjes së kompresimit dhe shuma kontrolluese CRC-32; të dhënat e pafshitura kthehen drejtpërdrejt me huazim zero-copy.

## Shembull përdorimi

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Ngarkesat më të gjata të kompresueshme paketohen si kuadro LZ4 me CRC32.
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

  // Ngarkesat e shkurtra kthehen drejtpërdrejt si byte-ë origjinale, pa kokë shtesë kuadri.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Ngarkesat origjinale që fillojnë me FRAME_MAGIC paketohen gjithmonë në kuadër, për të shmangur paqartësinë gjatë çpaketimit.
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

  // Në rrugët e nxehta, ripërdoren tamponi i daljes dhe tamponi i përkohshëm i kompresimit.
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

## Përshkrimi i ndërfaqes

- `Frame::pack_adaptive`: Paketim adaptiv; të dhënat e shkurtra dhe të pakt kompresueshme kthehen siç janë, ndërsa të dhënat me pararendësin e magjikut të kuadrit forcen të paketohen në kuadër.
- `Frame::pack_adaptive_into`: Shkruan në tamponin e daljes të siguruar nga thirrësi dhe ripërdor tamponin e përkohshëm `scratch`, duke shmangur alokimet e përsëritura dhe pastrimin e fundit me zero.
- `Frame::unpack`: Verifikon dhe çpaketon kuadratet e kompresuara; kuadratet pa kokë ose të pakompresuara përdorin drejtpërdrejt feli hyrës me huazim, ndërsa pas dekompresimit të kuadrit LZ4 kthehet një vektor byte-ësh me pronësi.
- `Frame::unpack_with_max`: Kryen verifikimin e çpaketimit duke përdorur një kufi të personalizuar të dekompresimit.
- `Frame::is_frame`: Përcakton nëse një feli byte-ash fillon me `FRAME_MAGIC`.
- `FrameBody`: Enum i rezultateve të çpaketimit, që përfshin feli të huazuar `Borrowed` dhe të pronësisë `Owned`.
- `FrameCodec`: Enum i formateve të kodimit të kokës së kuadrit (`None` dhe `Lz4`), me metodat `tag` dhe `from_tag` për konvertim.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Konstantet e magjikut të formatit të kuadrit, numrit të versionit, gjatësisë fikse të kokës, gjatësisë maksimale parazgjedhëse të dekompresimit dhe pragut të kompresimit.
- `Error` dhe `Result`: Mbulojnë gabime si koka e kuturuar e kuadrit, kodimi i panjohur, versioni i papërputhur, bitat e rezervuara jozero, tejkalimi i gjatësisë dhe dështimi i verifikimit CRC-32.

## Varësitë

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
