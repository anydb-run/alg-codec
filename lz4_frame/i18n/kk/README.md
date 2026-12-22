# lz4_frame

IEEE CRC-32 тұтастық тексеруі қосымша болатын бейімделгіш LZ4 компрессиялық кадр кодтаушы-декодері.

Қысқа жүктемелер мен сығылмайтын деректер бастапқы байт түрінде шығарылады; LZ4 арқылы сығылғаннан кейін жалпы көлем ғана азайған жағдайда сығылған кадр басшылығы мен жүктемесі жазылады. Кадр магиясынан басталатын бастапқы жүктемелер үшін кодтаушы-декодер екіұштылықты жою үшін сығылмаған кадр басшылығын автоматты түрде қосады. Ашу кезінде магия, нұсқа, сақталған биттер, бастапқы ұзындық, сығу-кеңею қатынасы және CRC-32 бақылау қосындысы тексеріледі, ал қапталмаған деректер нөлдік көшірме арқылы тікелей қайтарылады.

## Қолдану мысалы

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Ұзағырақ сығылатын жүктеме CRC32 қосылған LZ4 кадрына қапталады.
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

  // Қысқа жүктеме бастапқы байттарымен тікелей қайтарылады, қосымша кадр басшылығы қапталмайды.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC-тен басталатын бастапқы жүктеме ашудағы екіұштылықты болдырмау үшін әрқашан кадрға қапталады.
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

  // Ыстық жолдарда шығыс буфері мен сығуға арналған уақытша буфер қайта пайдаланылады.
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

## Интерфейс сипаттамасы

- `Frame::pack_adaptive`: Бейімделгіш қаптау; қысқа деректер мен сығылмайтын деректер өзгеріссіз қайтарылады, кадр магиясы префиксі бар деректер міндетті түрде кадрға қосылады.
- `Frame::pack_adaptive_into`: Шақырушы ұсынған шығыс буферіне жазады және `scratch` уақытша буферін қайта пайдаланады, қайта бөлу мен соңын нөлдеуден аулақ болдырады.
- `Frame::unpack`: Сығылған кадрды тексереді және ашады, кадрға қапталмаған немесе сығылмаған кадр кіріс слайсын тікелей қарызға алады, LZ4 кадры ашылғаннан кейін меншік құқығы бар байт векторын қайтарады.
- `Frame::unpack_with_max`: Ашу тексеруін пайдаланушы анықтаған ашу шегімен орындайды.
- `Frame::is_frame`: Байт слайсының `FRAME_MAGIC`-тен басталатынын анықтайды.
- `FrameBody`: Ашу нәтижесінің энумі, қарызға алынған слайс `Borrowed` және меншік құқығы бар `Owned` нұсқаларын қамтиды.
- `FrameCodec`: Кадр басшылығының кодтау форматының энумі (`None` және `Lz4`), `tag` және `from_tag` түрлендіру әдістерін ұсынады.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Кадр форматының магиясы, нұсқа нөмірі, тұрақты басшылық ұзындығы, әдепкі ең үлкен ашу ұзындығы және сығу шектік мәндерінің константалары.
- `Error` және `Result`: Кесілген кадр басшылығы, белгісіз кодтау, нұсқаның сәйкес келмеуі, сақталған биттердің нөл емес болуы, ұзындықтың шектен асуы және CRC-32 тексеруінің сәтсіздігі сияқты қателерді қамтиды.

## Тәуелділіктер

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
