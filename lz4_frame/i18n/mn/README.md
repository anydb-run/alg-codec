# lz4_frame

Засуулан тохируулах LZ4 суулгасан frame кодлох-булдах код, IEEE CRC-32 бүрэн нийлүүлэх шалгалттай.

Богино ачаалал болон суулгах боломжгүй өгөгдөл эзэн байтын хэлбэрээр гаргах; зөвхөн LZ4 суулгасны дараа нийт хэмжээ багасдаг үед султай frame толгой ба ачааллыг бичнэ. FRAME_MAGIC-ээр эхлэх эзэн ачааллын хувьд, кодлох-булдах код автоматаар суулгаагүй frame толгойг нэмж давхар утгатай байдлыг арилгаана. Булгах үед магис, хувилбар, холбох бит, эзэн урт, суулгалт/задралтын харьцаа болон CRC-32 шалгалтын нийлбэрийг баталгаажуулж, frame-лэгдээгүй өгөгдөл нь зөвхөн zero-copy-гээр буцааж өгнө.

## Ашиглалтын жишээ

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Урт, суулгах боломжтой ачаалал CRC32-тэй LZ4 frame хэлбэрээр бүрэлдэнэ.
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

  // Богино ачаалалыг эзэн байт хэлбэрээр шууд буцааж, нэмэлт frame толгой бүрэлдэхүүн хийхгүй.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC-ээр эхлэх эзэн ачаалал үргэлж frame хэлбэрээр бүрэлдэнэ, булгахдаа давхар утга учруулахаас сэргийлнэ.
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

  // Халуун замаар гаралтын буфер болон суулгалтын түр хадгалах буферыг дахин ашиглах.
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

## Интерфэсний тайлбар

- `Frame::pack_adaptive`: Засуулан тохируулах бүрэлдэхүүн, богино болон суулгах боломжгүй өгөгдөлийг эзэн хэлбэрээр буцааж, frame магис урсгалт өгөгдөлд хүчтэй frame толгой нэмнэ.
- `Frame::pack_adaptive_into`: Идэвхжүүлэгчийийн өгсөн гаралтын буферд бичиж `scratch` түр хадгалах буферыг дахин ашиглах, давхар хуваах болон сүүлийн тэгжүүлэхээс зайлсхийх.
- `Frame::unpack`: Султай frame-ийг баталгаажуулж булгах, frame-лэгдээгүй эсвэл суулгаагүй frame-ийг оролцох slice-ээс шууд зээлж, LZ4 frame-ийг султалт эзэн байтын вектор угтах.
- `Frame::unpack_with_max`: Хувьсагдсан султалтын дээд хязгаарыг ашиглан булгах шалгалтыг гүйцэтгэнэ.
- `Frame::is_frame`: Байтын slice `FRAME_MAGIC`-ээр эхлэж байгаа эсэхийг тодорхойлно.
- `FrameBody`: Булгалтын үр дүн enum, зээлэгдсэн slice `Borrowed` болон эзэн `Owned` агуулна.
- `FrameCodec`: Frame толгойн кодлох формат enum (`None` ба `Lz4`), `tag` болон `from_tag` хөрвүүлэх аргаар дамжуулна.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Frame форматын магис, хувилбарын дугаар, тогтсон толгойн урт, үндсэн дээд султалтын урт болон суулгалтын ирмэг тогтмол утгууд.
- `Error` ба `Result`: Таслагдсан frame толгой, мэдэгдээгүй кодлох, хувилбар тохирохгүй, холбох бит тэг бус, урт ирмэглэх болон CRC-32 шалгалт амжилтгүй гэх мэт алдааг хамарна.

## Хадгалах зүйл

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
