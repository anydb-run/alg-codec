# lz4_frame

ຕົວເຂົ້າລະຫັດ-ແກ້ລະຫັດຟຣຳການບີບອັດ LZ4 ແບບປັບຕົວ, ມາພ້ອມກັບການກວດສອບຄວາມສົມບູນ IEEE CRC-32.

ຂໍ້ມູນທີ່ມີຂະໜາດສັ້ນ ແລະ ຂໍ້ມູນທີ່ບີບອັດບໍ່ໄດ້ຈະຖືກສົ່ງອອກໃນຮູບໄບຕ໌ດັ້ງເດີມ; ຫົວຟຣຳ ແລະ ຂໍ້ມູນພາຍໃນຟຣຳທີ່ຖືກບີບອັດຈະຖືກຂຽນລົງກໍຕໍ່ເມື່ອຂະໜາດລວມຫຼັງບີບອັດ LZ4 ນ້ອຍກວ່າເທົ່ານັ້ນ. ສຳລັບຂໍ້ມູນດັ້ງເດີມທີ່ຂຶ້ນຕົ້ນດ້ວຍໄມ້ຄ້າຟຣຳ, ຕົວເຂົ້າ

## ຕົວຢ່າງການນຳໃຊ້

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // ຂໍ້ມູນບັນທຸກທີ່ສາມາດບີບອັດໄດ້ ແລະ ຍາວກວ່າ ຈະຖືກຫໍ່ເປັນເຟຣມ LZ4 ທີ່ມີ CRC32.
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

  // ຂໍ້ມູນບັນທຸກສັ້ນ ຈະຖືກສົ່ງຄືນເປັນໄບຕ໌ຕົ້ນສະບັບໂດຍກົງ ໂດຍບໍ່ເພີ່ມການຫໍ່ຫົວເຟຣມ.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // ຂໍ້ມູນບັນທຸກຕົ້ນສະບັບທີ່ເລີ່ມດ້ວຍ FRAME_MAGIC ຈະຖືກຫໍ່ເປັນເຟຣມສະເໝີ ເພື່ອປ້ອງກັນຄວາມກຳກວມໃນການແກ້ຫໍ່.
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

  // ໃນເສັ້ນທາງຫຼັກ ຈົ່ງນຳບັບຟເຕີຜົນລັບ ແລະ ບັບຟເຕີຊົ່ວຄາວການບີບອັດມາໃຊ້ຄືນ.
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

## ຄຳອະທິບາຍອິນເຕີເຟສ

- `Frame::pack_adaptive`：ການຫໍ່ແບບປັບຕົວ, ຂໍ້ມູນສັ້ນ ແລະ ຂໍ້ມູນທີ່ບີບອັດບໍ່ໄດ້ ຈະຖືກສົ່ງຄືນຕາມເດີມ, ຂໍ້ມູນທີ່ມີຄຳນຳໜ້າເປັນ magic ຂອງເຟຣມ ຈະຖືກບັງຄັບໃຫ້ໃສ່ເຟຣມ.
- `Frame::pack_adaptive_into`：ຂຽນໃສ່ບັບຟເຕີຜົນລັບທີ່ຜູ້ເອີ້ນສະໜອງໃຫ້ ແລະ ນຳ `scratch` ບັບຟເຕີຊົ່ວຄາວມາໃຊ້ຄືນ ເພື່ອຫຼີກລ່ຽງການຈັດສັນຊ້ຳ ແລະ ການລ້າງຄ່າທາງທ້າຍເປັນສູນ.
- `Frame::unpack`：ກວດສອບ ແລະ ແກ້ຫໍ່ເຟຣມທີ່ບີບອັດ, ເຟຣມທີ່ບໍ່ໄດ້ຫໍ່ ຫຼື ເຟຣມທີ່ບໍ່ໄດ້ບີບອັດ ຈະຢືມ slice ຂອງອິນພຸດໂດຍກົງ, ຫຼັງຈາກແກ້ບີບອັດເຟຣມ LZ4 ແລ້ວ ຈະສົ່ງຄືນ vector ໄບຕ໌ທີ່ມີສິດເປັນເຈົ້າຂອງ.
- `Frame::unpack_with_max`：ໃຊ້ຂີດຈຳກັດການແກ້ບີບອັດແບບກຳນົດເອງ ເພື່ອດຳເນີນການກວດສອບການແກ້ຫໍ່.
- `Frame::is_frame`：ກວດສອບວ່າ byte slice ເລີ່ມດ້ວຍ `FRAME_MAGIC` ຫຼືບໍ່.
- `FrameBody`：enum ຜົນຂອງການແກ້ຫໍ່ ເຊິ່ງປະກອບມີ `Borrowed` ທີ່ຢືມ slice ແລະ `Owned` ທີ່ມີສິດເປັນເຈົ້າຂອງ.
- `FrameCodec`：enum ຮູບແບບການເຂົ້າລະຫັດຫົວເຟຣມ (`None` ແລະ `Lz4`) ເຊິ່ງມີວິທີແປງ `tag` ແລະ `from_tag`.
- `FRAME_MAGIC`、`FRAME_VERSION`、`FRAME_HEADER_LEN`、`FRAME_RAW_MAX`、`COMPRESS_MIN`：ຄ່າຄົງທີ່ magic ຂອງຮູບແບບເຟຣມ、ໝາຍເລກເວີຊັນ、ຄວາມຍາວຫົວຄົງທີ່、ຄວາມຍາວສູງສຸດໃນການແກ້ບີບອັດເລີ່ມຕົ້ນ ແລະ ຂີດຈຳກັດການບີບອັດ.
- `Error` ແລະ `Result`：ຄອບຄຸມຂໍ້ຜິດພາດ ເຊັ່ນ ຫົວເຟຣມຖືກຕັດ、ການເຂົ້າລະຫັດທີ່ບໍ່ຮູ້ຈັກ、ເວີຊັນບໍ່ກົງກັນ、ບິດສະຫງວນບໍ່ເປັນສູນ、ຄວາມຍາວເກີນຂີດຈຳກັດ ແລະ ການກວດສອບ CRC-32 ລົ້ມເຫຼວ ແລະ ອື່ນໆ.

## ການພຶ່ງພາ

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
