# tier_codec

ไลบรารีการบีบอัดและถอดรหัสแบบหลายชั้นสำหรับเอนจินจัดเก็บข้อมูล single-core lock-free มาพร้อมการข้าม magic number ของสื่อในตัว, การคัดกรองเอนโทรปีอย่างรวดเร็วด้วย FearlessSIMD, การป้องกันการโจมตีแบบ decompression bomb และการปล่อย time slice แบบร่วมมือกัน

## คุณสมบัติหลัก

- สถานะนำกลับมาใช้ใหม่ภายในเคอร์เนล: LocalTierCodec ถูกระบุอย่างชัดเจนว่าไม่สามารถส่งข้ามเธรดได้ โดยนำตารางแฮชการบีบอัดของ lz4_flex และตัวบีบอัด-ถอดรหัส mzstd ของ Rust ล้วนกลับมาใช้ใหม่แบบ resident
- Magic number และการคัดกรองเอนโทรปีสูง: ระบุ magic number ของข้อมูลที่บีบอัดแล้ว เช่น JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD โดยอัตโนมัติและข้ามการประมวลผลไปเลย สำหรับข้อมูลนำเข้าขนาดใหญ่จะสุ่มตัวอย่างใช้ FearlessSIMD วิเคราะห์การกระจายตัวทางสถิติ และรองรับการส่งต่อ inherited_high_entropy เพื่อหลีกเลี่ยงการตรวจสอบซ้ำ
- ผลตอบแทนและมาตรการป้องกัน: หากอัตราการบีบอัดต่ำกว่าประมาณ 3.125% หรือข้อมูลนำเข้ามีขนาดเล็กเกินไป จะกลับไปใช้ Raw โดยอัตโนมัติ พร้อมตรวจสอบขีดจำกัดการคลายการบีบอัดและหน้าต่างการถอดรหัสอย่างเข้มงวดเพื่อป้องกันการโจมตีแบบ decompression bomb
- การจัดตารางงานแบบกลุ่มที่ร่วมมือกัน: มีอินเทอร์เฟซแบบ asynchronous สำหรับการประมวลผลเป็นชุด Sans-I/O ซึ่งจะกระตุ้นการปล่อยตัว coroutine โดยอัตโนมัติตามงบประมาณเวลา
- รายการกลไกเก่าที่จะเลิกใช้: lz4_frame เดิมยังคงถูกใช้งานแยกต่างหากโดย worker/deploy, kv/format, sql/exec และ sql/trigger โดยจะรอการจัดสรรเวลาให้แต่ละส่วนย้ายเข้า tier_codec ก่อนจึงจะเลิกใช้งานอย่างเป็นทางการ

## ตัวอย่างการใช้งาน

```rust
use tier_codec::{LocalTierCodec, TierProfile};

fn main() {
  let mut codec = LocalTierCodec::new().unwrap();
  let input = b"example-structured-object-payload-for-tier-codec-".repeat(16);
  let enc = codec.encode(&input, TierProfile::Hot, false).unwrap();
  let dec = codec.decode(enc.codec, &enc.payload, enc.raw_len).unwrap();
  assert_eq!(dec, input);
}
```
