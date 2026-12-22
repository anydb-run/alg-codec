# lz4_frame

Հարմարվողական LZ4 կոմպրեսիայի կադրերի կոդավորիչ-վերծանիչ՝ IEEE CRC-32 ամբողջականության ստուգմամբ։

Կարճ բեռներն ու չկոմպրեսվող տվյալները դուրս են գալիս իրենց սկզբնական բայթային տեսքով․ կոմպրեսված կադրի գլխավոր և բեռնված մասերը գրվում են միայն այն դեպքում, երբ LZ4 կոմպրեսիայից հետո ընդհանուր ծավալը փոքրանում է։ Եթե սկզբնական բեռը սկսվում է կադրի մաջիկով, կոդավորիչ-վերծանիչն ինքնաբերաբար ավելացնում է չկոմպրեսված կադրի գլխավոր մասը՝ երկիմաստությունը վերացնելու համար։ Վերծանման ժամանակ ստուգվում են մաջիկը, տարբերակը, պահվող բիթերը, սկզբնական երկարությունը, կոմպրեսիայի ու աճի հարաբերակցությունը և CRC-32 գումարային ստուգումը, իսկ չփաթեթավորված տվյալները ուղղակի վերադարձվում են զրոյական պատճենմամբ։

## Օգտագործման օրինակ

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Ավելի երկար՝ կոմպրեսվող բեռները փաթեթավորվում են որպես CRC32-ով LZ4 կադրեր։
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

  // Կարճ բեռները վերադարձվում են ուղղակի սկզբնական բայթերի տեսքով՝ առանց լրացուցիչ կադրային գլխավոր մասի։
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC-ով սկսվող սկզբնական բեռները միշտ փաթեթավորվում են որպես կադր՝ վերծանման երկիմաստությունը կանխելու համար։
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

  // Գործարկման հաճախակի ճանապարհներում վերօգտագործվում են ելքի բուֆերը և կոմպրեսիայի ժամանակավոր բուֆերը։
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

## Միջերեսի նկարագրություն

- `Frame::pack_adaptive`․ հարմարվողական փաթեթավորում․ կարճ և չկոմպրեսվող տվյալները վերադարձվում են անփոփոխ, իսկ FRAME_MAGIC-ով սկսվող տվյալներին պարտադիր ավելացվում է կադրի գլխավոր մաս։
- `Frame::pack_adaptive_into`․ գրում է կանչող կողմի տրամադրած ելքի բուֆեր և վերօգտագործում `scratch` ժամանակավոր բուֆերը՝ խուսափելով կրկնակի հատկացումներից և վերջում զրոյացումից։
- `Frame::unpack`․ ստուգում և վերծանում է կոմպրեսված կադրերը․ առանց կադրի կամ չկոմպրեսված կադրերի դեպքում ուղղակի վերցնում է մուտքային սլայսը, իսկ LZ4 կադրերի ապակոմպրեսիայից հետո վերադարձնում է սեփականությունը պահող բայթերի վեկտոր։
- `Frame::unpack_with_max`․ վերծանման ստուգումն իրականացնում է սահմանված ապակոմպրեսիայի առավելագույն սահմանաչափով։
- `Frame::is_frame`․ որոշում է, թե արդյոք բայթերի սլայսը սկսվում է `FRAME_MAGIC`-ով։
- `FrameBody`․ վերծանման արդյունքի համադրություն՝ ներառյալ վերցված սլայսը `Borrowed` և սեփականությունը պահող տարբերակը `Owned`։
- `FrameCodec`․ կադրի գլխավոր մասի կոդավորման ձևաչափի համադրություն (`None` և `Lz4`), որն ապահովում է `tag` և `from_tag` փոխակերպման մեթոդներ։
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`․ կադրի ձևաչափի մաջիկ, տարբերակի համար, գլխավոր մասի հաստատուն երկարություն, ապակոմպրեսիայի լռելյայն առավելագույն երկարություն և կոմպրեսիայի շեմի հաստատուններ։
- `Error` և `Result`․ ծածկում են կադրի գլխավոր մասի կտրվելու, անհայտ կոդավորման, տարբերակների չհամընկնելու, պահվող բիթերի ոչ-զրոյական լինելու, երկարության սահմանաչափից գերազանցման և CRC-32 ստուգման ձախողման սխալները։

## Կախվածություններ

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
