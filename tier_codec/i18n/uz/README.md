# tier_codec

Bir yadroli kilitsiz saqlash dvigateli uchun qatlamli siqish-deshifrlash kutubxonasi; media identifikatorlarini chetlab o‘tish, FearlessSIMD orqali entropiyani tezkor saralash, dekompressiya bombalaridan himoya va vaqt bo‘laklariga asoslangan hamkorlikli resursdan voz kechish funksiyalari o‘rnatilgan.

## Asosiy xususiyatlar

- Yadro ichida holatdan qayta foydalanish: LocalTierCodec boshqa trendlarga uzatish mumkin emas deb aniq belgilangan; doimiy ravishda lz4_flex siqish hashtablisasi va sof Rust’dagi mzstd kodyuk-dekodyukdan foydalaniladi.
- Identifikatorlar va yuqori entropiyani tezkor saralash: JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD kabi siqilgan formatlarning identifikatorlarini avtomatik aniqlab bevosita chetlab o‘tadi; katta hajmdagi kirishlar uchun FearlessSIMD yordamida statistika taqsimotini namuna asosida hisoblaydi va takrorli tekshiruvlarning oldini olish uchun inherited_high_entropy holatini uzatishni qo‘llab-quvvatlaydi.
- Natija va xavfsizlik chegaralari: siqish darajasi taxminan 3.125% dan kam yoki kirish hajmi haddan tashqari kichik bo‘lsa, avtomatik ravishda Raw rejimiga qaytadi; dekompressiya bombalarining oldini olish uchun dekompressiya chegarasi va dekodi oynasi qat‘iy tekshiriladi.
- Hamkorlikli to‘plamli ishga tushirish: Sans-I/O asosidagi asinxron to‘plamli interfeysni taqdim etadi va vaqt budjeti asosida korutinalarni avtomatik ravishda resursdan voz kechishga o‘tkazadi.
- Eski mexanizmlarni foydalanishdan chiqarish ro‘yxati: avvalgi lz4_frame hali ham worker/deploy, kv/format, sql/exec va sql/trigger tomonidan mustaqil ishlatiladi; ular tier_codec ga ko‘chirilgach, birgalikda foydalanishdan chiqariladi.

## Foydalanish namoyishi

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
