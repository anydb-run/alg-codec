# lz4_frame

ئۆزلۈكىدىن ماسلىشىدىغان LZ4 سىقىش رامكىسى كودلاش-كود بۇزۇش قورالى، IEEE CRC-32 پۈتۈنلۈك تەكشۈرۈشى بىلەن تەمىنلەنگەن.

قىسقا يۈكلەر ۋە سىقىشقا بولمايدىغان سانلىق مەلۇماتلار ئەسلى بايت شەكلىدە چىقىرىلىدۇ؛ پەقەت LZ4 بىلەن سىقىلغاندىن كېيىن ئومۇمىي ھەجىمى كىچىك بولغاندىلا سىقىلغان رامكا باشلىقى ۋە يۈكى يېزىلىدۇ. رامكا سېھىرلىك سانى بىلەن باشلىنىدىغان ئەسلى يۈكلەرگە كودلاش-كود بۇزۇش قورالى ئاپتوماتىك ھالدا سىقىلمىغان رامكا باشلىقى قوشۇپ، ئىككى مەنىلىكلىكنى يوقىتىدۇ. قاپنى ئېچىش جەريانىدا سېھىرلىك سان، نەشر، ساقلىنىدىغان بەلگە، ئەسلى ئۇزۇنلۇق، سىقىش-كېڭىيىش نىسبىتى ۋە CRC-32 تەكشۈرۈش جەملىمىسى تەكشۈرۈلىدۇ؛ قاپلانمىغان سانلىق مەلۇماتلار بولسا بىۋاسىتە نۆل كۆچۈرۈش ئۇسۇلىدا قايتۇرۇلىدۇ.

## ئىشلىتىش مىسالى

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // ئۇزۇنراق سىقىشقا بولىدىغان يۈكلەر CRC32 بار LZ4 رامكىسى قىلىپ قاپلىنىدۇ.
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

  // قىسقا يۈكلەر قوشۇمچە رامكا باشلىقى قاپلانماي، ئەسلى بايت شەكلىدە قايتۇرۇلىدۇ.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC بىلەن باشلىنىدىغان ئەسلى يۈكلەر ھەمىشە رامكا قىلىپ قاپلىنىدۇ، بۇ قاپنى ئېچىشتىكى ئىككى مەنىلىكلىكنىڭ ئالدىنى ئالىدۇ.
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

  // قىزىق يوللاردا چىقىرىش بوفېرى ۋە سىقىش ۋاقىتلىق بوفېرى قايتا ئىشلىتىلىدۇ.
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

## ئارايۈز چۈشەندۈرۈشى

- `Frame::pack_adaptive`：ئۆزلۈكىدىن ماسلىشىدىغان قاپلاش؛ قىسقا سانلىق مەلۇماتلار ۋە سىقىشقا بولمايدىغان سانلىق مەلۇماتلار ئەسلى ھالىتىدە قايتۇرۇلىدۇ، رامكا سېھىرلىك سانى بىلەن باشلىنىدىغان سانلىق مەلۇماتلارغا مەجبۇرىي ھالدا رامكا قوشۇلىدۇ.
- `Frame::pack_adaptive_into`：چاقىرغۇچى تەمىنلىگەن چىقىرىش بوفېرىغا يېزىپ، `scratch` ۋاقىتلىق بوفېرىنى قايتا ئىشلىتىدۇ، بۇ ئارقىلىق قايتا ئاجرىتىش ۋە ئاخىرقى قىسمىنى نۆلگە تەڭشەشتىن ساقلىنىدۇ.
- `Frame::unpack`：سىقىلغان رامكىنى تەكشۈرۈپ قاپنى ئېچىدۇ؛ رامكا قوشۇلمىغان ياكى سىقىلمىغان رامكىلاردا كىرگۈزۈش كېسىمى بىۋاسىتە قەرز ئېلىنىدۇ، LZ4 رامكىسى بۇزۇلغاندىن كېيىن بولسا ئىگىدارچىلىقىغا ئىگە بايت ۋېكتورى قايتۇرۇلىدۇ.
- `Frame::unpack_with_max`：ئۆزگەرتىلگەن بۇزۇش چەك قىممىتىنى ئىشلىتىپ قاپنى ئېچىش ۋە تەكشۈرۈشنى ئەمەلگە ئاشۇرىدۇ.
- `Frame::is_frame`：بايت كېسىمىنىڭ `FRAME_MAGIC` بىلەن باشلىنىدىغان-باشلانمايدىغانلىقىنى بەلگىلەيدۇ.
- `FrameBody`：قاپنى ئېچىش نەتىجىسى ئېنۇمېراتورى، قەرز ئېلىنغان كېسىم `Borrowed` ۋە ئىگىلىك ھوقۇقىغا ئىگە `Owned` نى ئۆز ئىچىگە ئالىدۇ。
- `FrameCodec`：رامكا باش قىسمىنى كودلاش فورماتى ئېنۇمېراتورى（`None` ۋە `Lz4`），`tag` ۋە `from_tag` ئالماشتۇرۇش ئۇسۇللىرىنى تەمىنلەيدۇ。
- `FRAME_MAGIC`、`FRAME_VERSION`、`FRAME_HEADER_LEN`、`FRAME_RAW_MAX`、`COMPRESS_MIN`：رامكا فورماتى سېھىرلىك سانى، نۇسخا نومۇرى، مۇقىم باش ئۇزۇنلۇقى، كۆڭۈلدىكى ئەڭ چوڭ ئېچىش ئۇزۇنلۇقى ۋە سىقىش چېكى تۇراقلىق قىممەتلىرى。
- `Error` ۋە `Result`：قىسقارتىلغان رامكا باش قىسمى، نامەلۇم كودلاش، نۇسخا ماس كەلمەسلىك، ساقلانغان بىتلارنىڭ نۆل بولماسلىقى، ئۇزۇنلۇقنىڭ چەكتىن ئېشىپ كېتىشى ۋە CRC-32 تەكشۈرۈشىنىڭ مەغلۇب بولۇشى قاتارلىق خاتالىقلارنى قاپلايدۇ。

## تايىنىشلار

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
