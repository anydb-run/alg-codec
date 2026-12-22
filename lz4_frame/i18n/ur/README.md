# lz4_frame

IEEE CRC-32 سالمیت چیک کے ساتھ موافق LZ4 کمپریشن فریم انکوڈر/ڈیکوڈر۔

چھوٹے لوڈ اور غیر کمپریسبل ڈیٹا اصل بائٹس کی صورت میں آؤٹ پٹ کیے جاتے ہیں؛ کمپریسڈ فریم ہیڈر اور پیلوڈ صرف اس صورت میں لکھے جاتے ہیں جب LZ4 کمپریشن کے بعد مجموعی حجم کم ہو۔ اگر اصل لوڈ فریم میجک سے شروع ہوتا ہے تو انکوڈر/ڈیکوڈر خودکار طور پر غیر کمپریسڈ فریم ہیڈر شامل کر کے ابہام دور کرتا ہے۔ انپیک کرتے وقت میجک، ورژن، محفوظ بٹس، اصل لمبائی، کمپریشن/ایکسپینشن تناسب اور CRC-32 چیک سم کی تصدیق کی جاتی ہے؛ بغیر پیکیجنگ والے ڈیٹا کو زیرو کاپی کے ذریعے براہِ راست واپس کیا جاتا ہے۔

## استعمال کی مثال

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // طویل کمپریسبل لوڈ کو CRC32 کے ساتھ LZ4 فریم میں پیکیج کیا جاتا ہے۔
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

  // چھوٹے لوڈ کو بغیر اضافی فریم ہیڈر کے اصل بائٹس کی صورت میں واپس کیا جاتا ہے۔
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC سے شروع ہونے والے اصل لوڈ کو ہمیشہ فریم میں پیکیج کیا جاتا ہے تاکہ انپیکنگ کے ابہام سے بچا جا سکے۔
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

  // ہاٹ پاتھ میں آؤٹ پٹ بفر اور کمپریشن اسکرچ بفر کو دوبارہ استعمال کیا جاتا ہے۔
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

## انٹرفیس کی وضاحت

- `Frame::pack_adaptive`: موافق پیکیجنگ؛ چھوٹا ڈیٹا اور غیر کمپریسبل ڈیٹا جوں کے توں واپس کیے جاتے ہیں، جبکہ فریم میجک سے شروع ہونے والے ڈیٹا پر لازماً فریم شامل کیا جاتا ہے۔
- `Frame::pack_adaptive_into`: کال کرنے والے کے فراہم کردہ آؤٹ پٹ بفر میں لکھتا ہے اور `scratch` اسکرچ بفر کو دوبارہ استعمال کرتا ہے، تاکہ بار بار الوکیشن اور آخری حصے کو صفر کرنے سے بچا جا سکے۔
- `Frame::unpack`: کمپریسڈ فریم کی تصدیق اور انپیکنگ کرتا ہے؛ بغیر فریم والے یا غیر کمپریسڈ فریمز کے لیے ان پٹ سلائس کو براہِ راست استعمال کیا جاتا ہے، جبکہ LZ4 فریم کو ڈی کمپریس کرنے کے بعد مالکیت رکھنے والی بائٹس ویکٹر واپس کی جاتی ہے۔
- `Frame::unpack_with_max`: مقررہ ڈی کمپریشن حد استعمال کرتے ہوئے انپیکنگ اور تصدیق انجام دیتا ہے۔
- `Frame::is_frame`: جانچتا ہے کہ آیا بائٹس سلائس `FRAME_MAGIC` سے شروع ہوتا ہے۔
- `FrameBody`: انپیکنگ کے نتائج کا انوم؛ اس میں قرض پر لیے گئے سلائس `Borrowed` اور مالکیت رکھنے والے `Owned` شامل ہیں۔
- `FrameCodec`: فریم ہیڈر کی انکوڈنگ فارمیٹ کا انوم (`None` اور `Lz4`)، جو `tag` اور `from_tag` ٹرانسفورمیشن میتھڈز فراہم کرتا ہے۔
- `FRAME_MAGIC`، `FRAME_VERSION`، `FRAME_HEADER_LEN`، `FRAME_RAW_MAX`، `COMPRESS_MIN`: فریم فارمیٹ میجک، ورژن نمبر، مستقل ہیڈر لمبائی، ڈیفالٹ زیادہ سے زیادہ ڈی کمپریشن لمبائی اور کمپریشن تھری شولڈ کے مستقلات۔
- `Error` اور `Result`: کاٹے گئے فریم ہیڈر، نامعلوم انکوڈنگ، ورژن عدم مطابقت، محفوظ بٹس کا غیر صفر ہونا، لمبائی کی حد سے تجاوز اور CRC-32 چیک ناکامی جیسے ایررز کو کور کرتے ہیں۔

## انحصارات

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
