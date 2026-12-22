# lz4_frame

Адаптивни кодер/декодер LZ4 оквира за компресију, са IEEE CRC-32 провером интегритета.

Кратка оптерећења и неккомпресујући подаци излазе у сировом бајтовском облику; заглавље и терет компресованог оквира уписују се само када је укупна величина након LZ4 компресије мања. Ако сирови терет почиње магичним бројем оквира, кодер/декодер аутоматски додаје заглавље некомпресованог оквира како би уклонио двосмисленост. При распакирању проверавају се магични број, верзија, резервисани битови, сирова дужина, однос компресије и проширења, као и CRC-32 збир провере; неспаковани подаци се директно враћају коришћењем нулте копије.

## Пример употребе

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Дужа компресујућа оптерећења спакују се у LZ4 оквире са CRC32.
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

  // Кратка оптерећења враћају се директно као сирови бајтови, без додатног спаковања заглавља оквира.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Сирови терет који почиње са FRAME_MAGIC увек се спакује у оквир како би се избегла двосмисленост при распакирању.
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

  // У критичним путањама поново се користе излазни бафер и привремени бафер за компресију.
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

## Опис интерфејса

- `Frame::pack_adaptive`: Адаптивно спаковање; кратки и неккомпресујући подаци враћају се непромењени, док се подаци са префиксом магичног броја оквира обавезно спакују у оквир.
- `Frame::pack_adaptive_into`: Пише у излазни бафер који је доставио позивалац и поново користи привремени бафер `scratch`, избегавајући поновну алокацију и брисање завршног дела.
- `Frame::unpack`: Проверава и распакује компресоване оквире; оквире без заглавља или некомпресоване оквире директно позајмљује улазни сечак, након деконпресије LZ4 оквира враћа вектор бајтова са сопствеништвом.
- `Frame::unpack_with_max`: Извршава проверу распакирања користећи кориснички задату горњу границу деконпресије.
- `Frame::is_frame`: Проверава да ли сечак бајтова почиње са `FRAME_MAGIC`.
- `FrameBody`: Енумерат резултата распакирања, који обухвата позајмљени сечак `Borrowed` и сопствени вектор `Owned`.
- `FrameCodec`: Енумерат формата кодирања заглавља оквира (`None` и `Lz4`), који пружа методе `tag` и `from_tag` за конверзију.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Константе за магични број формата оквира, број верзије, фиксну дужину заглавља, подразумевану максималну дужину деконпресије и праг компресије.
- `Error` и `Result`: Обухватају грешке као што су одсечено заглавље оквира, непознато кодирање, неусклађена верзија, nenulти резервисани битови, прекорачење дужине и неуспех CRC-32 провере.

## Зависности

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
