# lz4_frame

Адаптыўны кодэрак-дэкодэрак камправаваных LZ4-рамаў з праверкай цэласнасці IEEE CRC-32.

Кароткія нагрузкі і нясціскальныя дадзеныя выводзяцца ў выглядзе сырых байтоў; галоўка і нагрузка сціснутага рама запісваюцца толькі тады, калі агульны аб'ём пасля кампрацыі LZ4 меншы. Для сырых нагрузак, якія пачынаюцца з магічнага ліку рамы, кодэрак-дэкодэрак аўтаматычна дадае галоўку несціснутага рама, каб пазбегнуць двухсэннёсці. Пры разпакоўцы праверваюцца магічны лік, версія, захаваныя біты, першапачатковая даўжыня, каэфіцыент пашырэння кампрацыі і кантрольная сума CRC-32; дадзеныя без афармлення вяртаюцца безпрама ў рэжыме без копіявання.

## Прыклад выкарыстання

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Даўжэйшыя сціскальныя нагрузкі афармліваюцца ў LZ4-рамку з CRC32.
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

  // Кароткія нагрузкі вяртаюцца як сырыя байты без дадатковай галоўкі рамы.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Сырыя нагрузкі, якія пачынаюцца з FRAME_MAGIC, заўсёды афармліваюцца ў рамку, каб пазбегнуць двухсэннёсці пры разпакоўцы.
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

  // На гарачым шляху пераўжываюцца буфер выніку і часовы буфер кампрацыі.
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

## Апісанне інтэрфейсу

- `Frame::pack_adaptive`: адаптыўнае афармленне — кароткія і нясціскальныя дадзеныя вяртаюцца без змен, дадзеныя з пярэдніком магічнага ліку рамы заўсёды афармліваюцца ў рамку.
- `Frame::pack_adaptive_into`：запісвае ў прадстаўлены выклікаючым бокам выходны буфер і паўторна выкарыстоўвае часовы буфер `scratch`, пазбягаючы паўторнага выдзялення і анулявання хваста.
- `Frame::unpack`：правярае і распакоўвае сціснуты кадр; кадры без загалоўка або несціснутыя кадры пазычаюць уваходны зрэз, а пасля распакоўвання кадра LZ4 вяртаецца вектар байтаў ва ўласнасці.
- `Frame::unpack_with_max`：выконвае праверку распакоўвання з карыстальніцкай верхняй мяжой распакоўвання.
- `Frame::is_frame`：вызначае, ці пачынаецца зрэз байтаў з `FRAME_MAGIC`.
- пералічэнне вынікаў распакоўвання, якое ўтрымлівае пазычаны зрэз `Borrowed` і ўласныя даныя `Owned`.
- пералічэнне фарматаў кадавання загалоўка кадра (`None` і `Lz4`), якое прадастаўляе метады пераўтварэння `tag` і `from_tag`.
- `FRAME_MAGIC`、`FRAME_VERSION`、`FRAME_HEADER_LEN`、`FRAME_RAW_MAX`、`COMPRESS_MIN`：канстанты магічнага ліку фармату кадра, нумара версіі, даўжыні фіксаванага загалоўка, максімальнай даўжыні распакоўвання па змаўчанні і парога сціскання.
- пакрываюць такія памылкі, як абрэзаны загаловак кадра, невядомае кадаванне, неадпаведнасць версіі, ненулявыя захаваныя біты, перавышэнне даўжыні і памылка праверкі CRC-32.

## Залежнасці

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
