# lz4_frame

ตัวเข้ารหัส/ถอดรหัสเฟรมการบีบอัด LZ4 แบบปรับอัตโนมัติ พร้อมการตรวจสอบความสมบูรณ์ด้วย IEEE CRC-32

ข้อมูลขนาดสั้นและข้อมูลที่บีบอัดไม่ได้จะส่งออกในรูปแบบไบต์ดั้งเดิม จะเขียนส่วนหัวและข้อมูลของเฟรมที่บีบอัดก็ต่อเมื่อขนาดรวมหลังการบีบอัดด้วย LZ4 เล็กกว่าเท่านั้น สำหรับข้อมูลดั้งเดิมที่ขึ้นต้นด้วยค่ามหัศจรรย์ของเฟรม ตัวเข้ารหัส/ถอดรหัสจะเพิ่มส่วนหัวเฟรมแบบไม่บีบอัดโดยอัตโนมัติเพื่อขจัดความกำกวม ในระหว่างการแยกเฟรมจะตรวจสอบค่ามหัศจรรย์, เวอร์ชัน, บิตสำรอง, ความยาวดั้งเดิม, อัตราส่วนการขยายตัวของการบีบอัด และผลรวมตรวจสอบ CRC-32 ส่วนข้อมูลที่ไม่ได้ห่อเฟรมจะถูกส่งคืนโดยตรงผ่าน zero-copy

## ตัวอย่างการใช้งาน

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // ข้อมูลขนาดยาวที่บีบอัดได้จะถูกห่อเป็นเฟรม LZ4 พร้อม CRC32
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

  // ข้อมูลขนาดสั้นจะส่งคืนเป็นไบต์ดั้งเดิมโดยตรง โดยไม่เพิ่มส่วนหัวเฟรม
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // ข้อมูลดั้งเดิมที่ขึ้นต้นด้วย FRAME_MAGIC จะถูกห่อเป็นเฟรมเสมอ เพื่อป้องกันความกำกวมในการแยกเฟรม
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

  // ใน hot path จะนำบัฟเฟอร์เอาต์พุตและบัฟเฟอร์ชั่วคราวสำหรับการบีบอัดกลับมาใช้ใหม่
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

## คำอธิบายอินเทอร์เฟซ

- `Frame::pack_adaptive`: ห่อเฟรมแบบปรับอัตโนมัติ ข้อมูลขนาดสั้นและข้อมูลที่บีบอัดไม่ได้จะถูกส่งคืนตามเดิม ส่วนข้อมูลที่ขึ้นต้นด้วยค่ามหัศจรรย์ของเฟรมจะถูกบังคับให้เพิ่มเฟรม
- `Frame::pack_adaptive_into`: เขียนลงในบัฟเฟอร์เอาต์พุตที่ผู้เรียกใช้จัดหา และนำบัฟเฟอร์ชั่วคราว `scratch` กลับมาใช้ใหม่ เพื่อหลีกเลี่ยงการจัดสรรซ้ำซ้อนและการล้างค่าส่วนท้าย
- `Frame::unpack`: ตรวจสอบและแยกเฟรมที่บีบอัด สำหรับเฟรมที่ไม่ได้เพิ่มส่วนหัวหรือเฟรมแบบไม่บีบอัดจะนำสไลซ์อินพุตกลับมาใช้โดยตรง ส่วนเฟรม LZ4 หลังคลายการบีบอัดจะส่งคืนเวกเตอร์ไบต์ที่ถือกรรมสิทธิ์
- `Frame::unpack_with_max`: ดำเนินการตรวจสอบการแยกเฟรมโดยใช้ขีดจำกัดการคลายการบีบอัดที่กำหนดเอง
- `Frame::is_frame`: ตรวจสอบว่าสไลซ์ไบต์ขึ้นต้นด้วย `FRAME_MAGIC` หรือไม่
- `FrameBody`: enum ผลลัพธ์การแยกเฟรม ประกอบด้วยสไลซ์แบบยืม `Borrowed` และข้อมูลที่ถือกรรมสิทธิ์ `Owned`
- `FrameCodec`: enum รูปแบบการเข้ารหัสส่วนหัวเฟรม (`None` และ `Lz4`) พร้อมเมธอดแปลง `tag` และ `from_tag`
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: ค่าคงที่สำหรับค่ามหัศจรรย์ของรูปแบบเฟรม, หมายเลขเวอร์ชัน, ความยาวส่วนหัวคงที่, ความยาวสูงสุดในการคลายการบีบอัดค่าเริ่มต้น และเกณฑ์การบีบอัด
- `Error` และ `Result`: ครอบคลุมข้อผิดพลาดต่างๆ เช่น ส่วนหัวเฟรมถูกตัด, รูปแบบการเข้ารหัสไม่รู้จัก, เวอร์ชันไม่ตรงกัน, บิตสำรองไม่ใช่ศูนย์, ความยาวเกินขีดจำกัด และการตรวจสอบ CRC-32 ล้มเหลว

## สิ่งที่ต้องพึ่งพา

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
