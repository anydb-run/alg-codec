จากชุดข้อมูลสี่ชุดของ [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata`, `mk48` โดยดูโค้ดการวัดผลได้ที่ [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)) ผลลัพธ์ค่าเฉลี่ยเรขาคณิตจากการเปรียบเทียบกับ `bitcode 0.6.9` บนสองแพลตฟอร์ม Apple M2 Max และ AMD EPYC: ขนาดข้อมูลเข้ารหัสดิบลดลง 33.2% (`zlib` ลดลง 13.4%, `zstd` ลดลง 9.2%), การดีซีเรียลไลซ์เร็วขึ้น 1.25x, การบีบอัดซ้ำด้วย `zstd` เร็วขึ้น 2.15x, รายละเอียดครบถ้วนแยกตามสถานการณ์ดูได้ที่ «รายละเอียดการประเมินประสิทธิภาพ» ท้ายบทความ

![เปรียบเทียบความเร็วในการซีเรียลไลซ์ การดีซีเรียลไลซ์ และการบีบอัดด้วย zstd ข้ามแพลตฟอร์ม](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![เปรียบเทียบขนาดการเข้ารหัสกับขนาดหลังการบีบอัดซ้ำ](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

อัตราเร่งค่าเฉลี่ยเรขาคณิตบนทั้งสองแพลตฟอร์ม (`bitcode / icode` ค่าที่มากกว่า `1.00x` หมายถึง `icode` เร็วกว่า):

| แพลตฟอร์ม | การเข้ารหัส | การอ่านข้อมูลกลับ | การถอดรหัสแบบยืม | การบีบอัดด้วย zstd |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
