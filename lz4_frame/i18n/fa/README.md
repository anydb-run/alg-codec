# lz4_frame

کدگذار/کدگشای تطبیقی فریم‌های فشرده‌سازی LZ4، همراه با اعتبارسنجی یکپارچگی IEEE CRC-32.

بارهای کوتاه و داده‌های غیرقابل فشرده‌سازی به‌صورت بایت‌های خام خروجی داده می‌شوند؛ تنها زمانی که حجم کلی پس از فشرده‌سازی LZ4 کمتر شود، سرآیند و بار مفید فریم فشرده‌شده نوشته می‌شوند. برای بارهای خامی که با عدد جادویی فریم آغاز می‌شوند، کدگذار/کدگشا به‌طور خودکار سرآیند فریمِ بدون فشرده‌سازی را اضافه می‌کند تا ابهام برطرف شود. هنگام بازپک، عدد جادویی، نسخه، بیت‌های ذخیره‌شده، طول خام، نسبت فشرده‌سازی و مجموع کنترل CRC-32 اعتبارسنجی می‌شوند؛ داده‌های بدون بسته‌بندی نیز مستقیماً با استفاده از انتقال بدون کپی بازگردانده می‌شوند.

## مثال استفاده

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // بارهای طولانی‌تر و قابل فشرده‌سازی در قالب فریم‌های LZ4 همراه با CRC32 بسته‌بندی می‌شوند.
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

  // بارهای کوتاه بدون افزودن سرآیند فریم، مستقیماً به‌صورت بایت‌های خام بازگردانده می‌شوند.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // بارهای خامی که با FRAME_MAGIC آغاز می‌شوند، همواره در قالب فریم بسته‌بندی می‌شوند تا از ابهام در بازپک جلوگیری شود.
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

  // در مسیرهای داغ، بافر خروجی و بافر موقت فشرده‌سازی دوباره استفاده می‌شوند.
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

## توضیحات رابط

- `Frame::pack_adaptive`: بسته‌بندی تطبیقی؛ داده‌های کوتاه و غیرقابل فشرده‌سازی بدون تغییر بازگردانده می‌شوند و داده‌های دارای پیشوند عدد جادویی فریم نیز اجباراً در فریم قرار می‌گیرند.
- `Frame::pack_adaptive_into`: داده‌ها را در بافر خروجی ارائه‌شده توسط فراخواننده می‌نویسد و بافر موقت `scratch` را دوباره استفاده می‌کند تا از تخصیص‌های مکرر و پاک‌سازی انتهای بافر جلوگیری شود.
- `Frame::unpack`: فریم‌های فشرده‌شده را اعتبارسنجی و بازپک می‌کند؛ داده‌های بدون فریم یا بدون فشرده‌سازی را مستقیماً به‌صورت برشی از ورودی بازمی‌گرداند و داده‌های بازفشرده‌شده از فریم‌های LZ4 را در قالب برداری از بایت‌ها با مالکیت کامل بازمی‌گرداند.
- `Frame::unpack_with_max`: اعتبارسنجی بازپک را با استفاده از سقف سفارشی بازفشرده‌سازی انجام می‌دهد.
- `Frame::is_frame`: بررسی می‌کند که آیا برشی از بایت‌ها با `FRAME_MAGIC` آغاز می‌شود یا خیر.
- `FrameBody`: شمارشی نتیجه بازپک، شامل برش قرض‌گرفته‌شده `Borrowed` و داده دارای مالکیت `Owned`.
- `FrameCodec`: شمارشی قالب کدگذاری سرآیند فریم (`None` و `Lz4`) که روش‌های تبدیل `tag` و `from_tag` را ارائه می‌دهد.
- `FRAME_MAGIC`، `FRAME_VERSION`، `FRAME_HEADER_LEN`، `FRAME_RAW_MAX`، `COMPRESS_MIN`: ثابت‌های عدد جادویی قالب فریم، شماره نسخه، طول ثابت سرآیند، حداکثر طول پیش‌فرض بازفشرده‌سازی و آستانه فشرده‌سازی.
- `Error` و `Result`: خطاهایی مانند بریده‌شدن سرآیند فریم، کدگذاری ناشناخته، ناهمخوانی نسخه، بیت‌های ذخیره‌شده غیرصفر، تجاوز از حد طول و شکست اعتبارسنجی CRC-32 را پوشش می‌دهند.

## وابستگی‌ها

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
