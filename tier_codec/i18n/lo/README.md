# tier_codec

ຫໍ້ນ້ຳການບີບອັດແກະລະຫັດແບບຫຼາຍຊັ້ນສຳລັບເອນຈິນຈັດເກັບຂໍ້ມູນ single-core ແບບ lock-free, ມີການຂ້າມ media magic number ໃນຕົວ, ກວດຫາ entropy ໄວດ້ວຍ FearlessSIMD, ປ້ອງກັນ decompression bomb ແລະ ປ່ຽນຄິວຕາມ time slice ແບບຮ່ວມມື.

## ຄຸນສົມບັດຫຼັກ

- ສະຖານະນຳໃຊ້ຊ້ຳໃນ core: LocalTierCodec ຖືກກຳນົດຢ່າງຊັດເຈນວ່າບໍ່ສາມາດສົ່ງຂ້າມ thread, ນຳໃຊ້ຊ້ຳ hash table ບີບອັດຂອງ lz4_flex ແລະ ໂຕແກະລະຫັດ mzstd ຂອງ Rust ບໍລິສຸດຢ່າງຕະຫຼອດ.
- ການກວດຫາ magic number ແລະ ເອນໂທຣປີສູງ: ຈຳນອງ magic number ຂອງຂໍ້ມູນທີ່ຖືກບີບອັດແລ້ວເຊັ່ນ JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD ໂດຍອັດຕະໂນມັດ ແລະ ຂ້າມໂດຍກົງ, ສຳລັບຂໍ້ມູນອິນພຸດຂະໜາດໃຫຍ່ ຈະສຸ່ມຕົວຢ່າງເພື່ອວິເຄາະ entropy ໂດຍໃຊ້ FearlessSIMD, ຮອງຮັບການສົ່ງຕໍ່ inherited_high_entropy ເພື່ອຫຼີກລ່ຽງການກວດຫາຊ້ຳ.
- ຜົນປະໂຫຍດ ແລະ ການປ້ອງກັນຄວາມປອດໄພ: ວ່າອັດຕາການບີບອັດໜ້ອຍກວ່າປະມານ 3.125% ຫຼື ຂໍ້ມູນອິນພຸດມີຂະໜາດນ້ອຍ ຈະກັບຄືນໃຊ້ Raw ໂດຍອັດຕະໂນມັດ; ກວດສອບຂອບເຂດສູງສຸດຂອງການແກະລະຫັດ ແລະ ໜ້າຕ່າງການແກະລະຫັດຢ່າງເຂັ້ມງວດເພື່ອປ້ອງກັນ decompression bomb.
- ການຈັດສັນເປັນກຸ່ມແບບຮ່ວມມື: ສະໜອງ Sans-I/O ອິນເຕີເຟດແບບ asynchronous ສຳລັບການຈັດສັນເປັນກຸ່ມ, ສ້າງ coroutine ໃຫ້ປ່ຽນຄິວໂດຍອັດຕະໂນມັດຕາມງົບປະມານເວລາ.
- ລາຍການກົນໄກເກົ່າທີ່ຈະຍົກເລີກ: lz4_frame ເດີມຍັງຄົງຖືກໃຊ້ແຍກຕ່າງຫາກໂດຍ worker/deploy, kv/format, sql/exec ແລະ sql/trigger, ຫຼັງຈາກທີ່ແຕ່ລະສ່ວນໄດ້ຈັດຕາຕະລາງຍ້າຍໄປໃຊ້ tier_codec ແລ້ວ ຈະຖືກຍົກເລີກຢ່າງເປັນເອກະພາບ.

## ຕົວຢ່າງການໃຊ້ງານ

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
