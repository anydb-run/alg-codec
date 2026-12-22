# lz4_frame

کۆدکەر و دیکۆدکەری فریمی پەستاندنی LZ4 بە شێوەی خۆگونجاو، لەگەڵ پشکنینی تەواوی IEEE CRC-32.

باری کورت و داتای ناپەستاندراو بە شێوەی ڕەسەنی بایتەکان دەردەچن؛ تەنها کاتێک دوای پەستاندنی LZ4 قەبارەی گشتی بچووکتر بێت، سەری فریمی پەستاندراو و بارەکە دەنووسرێن. بۆ بارە ڕەسەنەکانی کە بە جادووی فریم دەست پێ دەکەن، کۆدکەر و دیکۆدکەرەکە بە شێوەی خۆکار سەری فریمی ناپەستاندراو زیاد دەکات بۆ لابردنی دووئەوتەمانی. لە کاتی دیکۆدکردندا، جادووەکە، وەشان، بیتە ڕزگارکراوەکان، درێژیی ڕەسەن، ڕێژەی پەستاندن و فراوانبوون و کۆی پشکنینی CRC-32 دەپشکنرێن؛ داتای ناپێچراوش بە شێوەی zero-copy ڕاستەوخۆ دەگەڕێندرێتەوە.

## نموونەی بەکارهێنان

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // بارە درێژە پەستاندراوەکان بە فریمی LZ4 لەگەڵ CRC32 دەپێچرێنەوە.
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

  // بارە کورتەکان بە بایتە ڕەسەنەکانیانەوە ڕاستەوخۆ دەگەڕێنەوە، بەبێ زیادکردنی سەری فریم.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // بارە ڕەسەنەکانی کە بە FRAME_MAGIC دەست پێ دەکەن هەمیشە بە فریم دەپێچرێنەوە، بۆ ڕێگرتن لە دووئەوتەمانی لە دیکۆدکردندا.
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

  // لە ڕێڕەوی گەرمدا، بافەری دەرچوون و بافەری کاتی پەستاندن دووبارە بەکاربهێنە.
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

## ڕوونکردنەوەی ڕووکارەکان

- `Frame::pack_adaptive`: پێچانەوەی خۆگونجاو؛ داتای کورت و داتای ناپەستاندراو بە شێوەی ڕەسەن دەگەڕێنەوە، و داتای پێشەکی بە جادووی فریم بە زۆر فریم کراو دەبێت.
- `Frame::pack_adaptive_into`: دەنووسێتە ناو بافەری دەرچوونی دابینکراو لەلایەن بانگکەرەوە و بافەری کاتی `scratch` دووبارە بەکاردهێنێت، بۆ ڕێگرتن لە دابەشکردنی دووبارە و پاککردنەوەی کۆتایی.
- `Frame::unpack`: فریمی پەستاندراو دەپشکنێت و دیکۆد دەکات؛ فریمی ناپێچراو یان ناپەستاندراو بە شێوەی sliceی هاتوو ڕاستەوخۆ قەرز دەکرێت، و دوای دەرپەستاندنی فریمی LZ4 ڤێکتەری بایتی خاوەندارێتی دەگەڕێنرێتەوە.
- `Frame::unpack_with_max`: پشکنینی دیکۆدکردن بە بەکارهێنانی سنووری دەرپەستاندنی دیاریکراو ئەنجام دەدات.
- `Frame::is_frame`: دیاری دەکات sliceی بایتەکان بە `FRAME_MAGIC` دەست پێ دەکات یان نا.
- `FrameBody`: ئەنۆمێنی ئەنجامی دیکۆدکردن، کە `Borrowed` (sliceی قەرزکراو) و `Owned` (خاوەندارێتی) لەخۆ دەگرێت.
- `FrameCodec`: ئەنۆمێنی شێوازی کۆدکردنی سەری فریم (`None` و `Lz4`)، کە ڕێگای `tag` و `from_tag` بۆ گۆڕانکاری دابین دەکات.
- `FRAME_MAGIC`، `FRAME_VERSION`، `FRAME_HEADER_LEN`، `FRAME_RAW_MAX`، `COMPRESS_MIN`: جادووی شێوازی فریم، ژمارەی وەشان، درێژیی جێگیری سەر، درێژیی زۆرینەی دەرپەستاندنی بنەڕەتی و ئاستی پەستاندن.
- `Error` و `Result`: هەڵەکانی وەک پچڕانی سەری فریم، کۆدکردنی نەناسراو، ناکۆکیی وەشان، بیتە ڕزگارکراوەکانی ناصفر، تێپەڕاندنی سنووری درێژی و شکستی پشکنینی CRC-32 لەخۆ دەگرن.

## پشتبەستنەکان

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
