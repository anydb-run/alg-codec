# lz4_frame

Адаптивдүү LZ4 кысуу кадрларын коддоочу жана декоддоочу, IEEE CRC-32 бүтүндүк текшерүүсү менен.

Кыска жүктөмдөр жана кысылбаган маалыматтар түпнуска байт форматында чыгарылат; LZ4 кыскандан кийин жалпы көлөмү азайганда гана кысылган кадр башы жана жүгү жазылат. Кадрдын магиялык саны менен башталган түпнуска жүктөмдөр үчүн коддоочу-декоддоочу эки маанилүүлүктү жоюу максатында автоматтык түрдө кысылбаган кадр башын кошот. Кадрдан чыгарууда магиялык сан, версия, сакталган биттер, түпнуска узундук, кысуу-кеңейүү катышы жана CRC-32 контролдук суммасы текшерилет; ал эми кадр менен жайгаштырылмаган маалыматтар нөл көчүрүү ыкмасы менен түздөн-түз карызга алып кайтарылат.

## Колдонуу мисалы

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Узун жана кысылуучу жүктөмдөр CRC32 менен коштолгон LZ4 кадрларына жайгаштырылат.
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

  // Кыска жүктөмдөр кошумча кадр башы жайгаштырбай туруп, түпнуска байттар түрүндө түздөн-түз кайтарылат.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC менен башталган түпнуска жүктөмдөр кадрдан чыгаруудагы амбиваленттүүлүктү алдын алуу үчүн ар дайым кадрга жайгаштырылат.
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

  // Ыкчам жолдордо чыгаруу буферин жана кысуу үчүн убактылуу буферди кайра колдонуу.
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

## Интерфейс боюнча түшүндүрмө

- `Frame::pack_adaptive`: Адаптивдүү кадрга жайгаштыруу; кыска жана кысылбаган маалыматтар түпнуска түрүндө кайтарылат, ал эми кадр магиялык саны менен башталган маалыматтарга кадр сөзсүз кошулат.
- `Frame::pack_adaptive_into`: Чакыруучу тараптан берилген чыгаруу буферине жазуу жана `scratch` убактылуу буферин кайра колдонуу; бул кайталанма бөлүштүрүүнү жана акыркы бөлүктү нөлгө коюуну болтурбайт.
- `Frame::unpack`: Кысылган кадрды текшерип, кадрдан чыгаруу; кадр кошулмаган же кысылбаган учурда киргизүү слайсы түздөн-түз карызга алынат, ал эми LZ4 кадр декомпрессиялангандан кийин ээлүүлүгү берилген байт вектору кайтарылат.
- `Frame::unpack_with_max`: Өзүнчө белгиленген декомпрессия чегин колдонуу менен кадрдан чыгарууну текшерүү.
- `Frame::is_frame`: Байт слайсы `FRAME_MAGIC` менен башталабы же жокпу аныктоо.
- `FrameBody`: Кадрдан чыгаруу натыйжасынын enum түрү; карызга алынган слайс `Borrowed` жана ээлүүлүгү берилген маалымат `Owned` варианттарын камтыйт.
- `FrameCodec`: Кадр башынын коддоо форматынын enum түрү (`None` жана `Lz4`); `tag` жана `from_tag` өткөрүү ыкмаларын камтыйт.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Кадр форматынын магиялык саны, версия номери, туруктуу баш узундугу, дефолттуу максималдуу декомпрессия узундугу жана кысуу босогосу боюнча туруктуу маанилер.
- `Error` жана `Result`: Кадр башынын кыскарышы, белгисиз коддоо, версиялардын дал келбештиги, сакталган биттердин нөлдөн айырмалуулугу, узундуктун чектен ашышы жана CRC-32 текшерүүсүнүн ийгиликсиздиги сыяктуу каталарды камтыйт.

## Көз карандылыктар

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
