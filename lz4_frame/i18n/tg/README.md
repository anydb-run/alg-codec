# lz4_frame

Кодунокунанда-декодунокунандаи ҷадвалҳои фишурдаи LZ4-и беногӣ, бо санҷиши пуррагии IEEE CRC-32.

Борҳои кӯтоҳ ва маълумоти ғайрифишурдашаванда ба шакли байтҳои аслӣ хориҷ мешаванд; сарлавҳа ва бори ҷадвали фишурдашуда танҳо ҳангоме навишта мешаванд, ки ҳаҷми умумӣ пас аз фишурдани LZ4 хурдтар бошад. Барои борҳои аслие, ки бо рақами ҷодуии ҷадвал оғоз мешаванд, кодунокунанда-декодунокунанда сарлавҳаи ҷадвали ғайрифишударо худкор илова мекунад, то дурунӣ бартараф гардад. Ҳангоми бозкунӣ рақами ҷодуӣ, версия, битҳои захирашуда, дарозии аслӣ, нисбати васеъшавӣ ва ҷамъи санҷишии CRC-32 тафтиш карда мешаванд; маълумоти бепечшуда бевосита бо бидуни нусхабардорӣ баргардонда мешавад.

## Мисоли истифода

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Борҳои дарозтари фишурдашаванда ба ҷадвали LZ4 бо CRC32 печонда мешаванд.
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

  // Борҳои кӯтоҳ бевосита ҳамчун байтҳои аслӣ баргардонда мешаванд ва сарлавҳаи иловагии ҷадвал надоранд.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Борҳои аслие, ки бо FRAME_MAGIC оғоз мешаванд, ҳамеша ба ҷадвал печонда мешаванд, то дурунии бозкунӣ пешгирӣ гардад.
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

  // Дар роҳҳои гарм буфери баромад ва буфери муваққатии фишурдан аз нав истифода мешаванд.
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

## Шарҳи интерфейсҳо

- `Frame::pack_adaptive`: печондани беногӣ; маълумоти кӯтоҳ ва ғайрифишурдашаванда ба шакли аслӣ баргардонда мешаванд, маълумоти дорои префикси рақами ҷодуии ҷадвал бо маҷбуркунӣ ба ҷадвал печонда мешавад.
- `Frame::pack_adaptive_into`: ба буфери баромади пешниҳодкардаи тарафи даъваткунанда менависад ва буфери муваққатии `scratch`-ро аз нав истифода мебарад, то тақсимоти такрорӣ ва сифр кардани қисми охириро пешгирӣ намояд.
- `Frame::unpack`: тафтиш ва бозкунии ҷадвалҳои фишурдашударо анҷом медиҳад; ҷадвалҳои бепечшуда ё ғайрифишурдашуда тавассути слайси вуруди мавҷудбуда бевосита истифода мешаванд, ҷадвали LZ4 пас аз дефишурдан вектори байтҳои дорои ҳуқуқи моликиятро бармегардонад.
- `Frame::unpack_with_max`: бозкунӣ ва санҷишро бо истифода аз ҳадди максималии муайянкунидашудаи дефишурдан анҷом медиҳад.
- `Frame::is_frame`: муайян мекунад, ки оё слайси байтҳо бо `FRAME_MAGIC` оғоз мешавад.
- `FrameBody`: энами натиҷаи бозкунӣ, ки слайси истифодашавандаи `Borrowed` ва дорои ҳуқуқи моликияти `Owned`-ро дар бар мегирад.
- `FrameCodec`: энами шакли рамзгузории сарлавҳаи ҷадвал (`None` ва `Lz4`), ки усулҳои табдили `tag` ва `from_tag`-ро пешниҳод мекунад.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: рақами ҷодуии шакли ҷадвал, рақами версия, дарозии собити сарлавҳа, ҳадди максималии фарзиягӣ барои дефишурдан ва константаҳои остонаи фишурдан.
- `Error` ва `Result`: хатоҳое чун бурида шудани сарлавҳаи ҷадвал, рамзгузории номаълум, номувофиқати версия, битҳои захирашудаи ғайрисифр, гузаштан аз ҳадди дарозӣ ва нокомии санҷиши CRC-32-ро фаро мегиранд.

## Вобаст

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
