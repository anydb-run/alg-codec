# lz4_frame

Адаптивен кодер/декодер за LZ4-компресирани рамки, со IEEE CRC-32 проверка на интегритет.

Кратките товари и нестисливите податоци се испорачуваат во нивната изворна бајтовска форма; заглавјето и товарот на компресираната рамка се запишуваат само ако вкупниот обем по LZ4-компресијата е помал. За изворни товари што започнуваат со рамковен магичен број, кодерот/декодерот автоматски додава заглавје на нестисната рамка за да ја отстрани двосмисленоста. При распакувањето се проверуваат магичниот број, верзијата, резервираните битови, изворната должина, односот меѓу компресираната и нестиснатата големина и CRC-32-сумата; нерамкираните податоци директно се враќаат преку нула-копирање.

## Пример за употреба

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Подолгите компресирливи товари се спакуваат во LZ4-рамки со CRC32.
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

  // Кратките товари се враќаат директно како изворни бајтови, без дополнително спакување во рамка.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Изворните товари што започнуваат со FRAME_MAGIC секогаш се спакуваат во рамка за да се избегне двосмисленост при распакувањето.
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

  // Во критичните патеки се реупотребуваат излезниот бафер и привремениот бафер за компресија.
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

## Опис на интерфејсот

- `Frame::pack_adaptive`: Адаптивно спакување; кратките и нестисливите податоци се враќаат непроменети, а податоците со префикс на рамковен магичен број задолжително се рамкираат.
- `Frame::pack_adaptive_into`: Запишува во излезниот бафер обезбеден од повикувачот и го реупотребува привремениот бафер `scratch`, избегнувајќи повторна алокација и нулирање на крајот.
- `Frame::unpack`: Ги проверува и распакува компресираните рамки; нерамкираните или некомпресираните рамки директно го позајмуваат влезниот сечок, додека по декомпресирањето на LZ4-рамката се враќа вектор на бајтови со сопственичко право.
- `Frame::unpack_with_max`: Извршува проверка при распакување со користење прилагоден горен лимит за декомпресирање.
- `Frame::is_frame`: Утврдува дали сечокот од бајтови започнува со `FRAME_MAGIC`.
- `FrameBody`: Енумерација на резултатите од распакувањето, што ги опфаќа позајмениот сечок `Borrowed` и сопственичката верзија `Owned`.
- `FrameCodec`: Енумерација на форматите за кодирање на рамковното заглавје (`None` и `Lz4`), со методи за конверзија `tag` и `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Константи за рамковниот магичен број, верзијата, фиксната должина на заглавјето, стандардната максимална должина за декомпресирање и прагот за компресија.
- `Error` и `Result`: Ги опфаќаат грешките како што се скратено рамковно заглавје, непознато кодирање, несовпаѓање на верзијата, ненулести резервирани битови, надминување на должината и неуспешна CRC-32-проверка.

## Зависности

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
