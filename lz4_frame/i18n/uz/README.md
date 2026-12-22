# lz4_frame

Adaptiv LZ4 siqilish kadrlari kodlash-dekodlash vositasi, IEEE CRC-32 yaxlitlik tekshiruvi bilan.

Qisqa yuklamalar va siqib bo'lmaydigan ma'lumotlar xom bayt ko'rinishida chiqariladi; faqat LZ4 orqali siqilgandan keyin umumiy hajmi kichraygan taqdirdagina siqilgan kadr boshlig'i va yuklama yoziladi. Kadr sehirli soni bilan boshlanadigan xom yuklamalar uchun kodlash-dekodlash vositasi ikki ma'nochalikni bartaraf etish maqsadida avtomatik ravishda siqilmagan kadr boshlig'ini qo'shadigan bo'ladi. Paketni ochishda sehirli son, versiya, zaxira bitlari, xom uzunlik, siqilish va kengayish nisbati hamda CRC-32 yig'indisi tekshiriladi; qadoqlanmagan ma'lumotlar esa to'g'ridan-to'g'ri nol nusxalash usulida qaytariladi.

## Ishlatish misoli

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Uzunroq siqiladigan yuklamalar CRC32 bilan ta'minlangan LZ4 kadrlariga qadoqlanadi.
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

  // Qisqa yuklamalar xom baytlar ko'rinishida qaytariladi, qo'shimcha kadr boshlig'i qo'shilmaydi.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC bilan boshlanadigan xom yuklamalar paketni ochishda ikki ma'nochalikning oldini olish uchun doimo kadr ko'rinishiga qadoqlanadi.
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

  // Eng ko'p ishlatiladigan yo'llarda chiqish buferi va siqish uchun vaqtinchalik bufer qayta ishlatiladi.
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

## Interfeys tavsifi

- `Frame::pack_adaptive`: Adaptiv qadoqlash; qisqa ma'lumotlar va siqib bo'lmaydigan ma'lumotlar o'z ko'rinishida qaytariladi, kadr sehirli soni prefiksi bilan boshlanadigan ma'lumotlarga esa majburiy ravishda kadr boshlig'i qo'shiladi.
- `Frame::pack_adaptive_into`: Chaqiruvchi tomonidan taqdim etilgan chiqish buferiga yozadi va `scratch` vaqtinchalik buferidan qayta foydalanadi, shu tariqa takroriy xotira ajratish va oxirni nolga tozalashdan qochadi.
- `Frame::unpack`: Siqilgan kadrni tekshirib ochadi; kadr qo'shilmagan yoki siqilmagan bo'lsa, kirish kesimidan to'g'ridan-to'g'ri foydalanadi, LZ4 kadr dekodlangach, egalik huquqiga ega bayt vektorini qaytaradi.
- `Frame::unpack_with_max`: Maxsus belgilangan dekodlash chegarasidan foydalanib paketni ochish va tekshirishni bajaradi.
- `Frame::is_frame`: Bayt kesimi `FRAME_MAGIC` bilan boshlanishini aniqlaydi.
- `FrameBody`: Paket ochilishi natijasini ifodalovchi enum; `Borrowed` (qarzga olingan kesim) va `Owned` (egalik huquqiga ega) variantlarini o'z ichiga oladi.
- `FrameCodec`: Kadr boshlig'i kodlash formatini ifodalovchi enum (`None` va `Lz4`); `tag` va `from_tag` o'zgartirish usullarini taqdim etadi.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Kadr formatining sehirli soni, versiya raqami, o'zgarmas boshliq uzunligi, dekodlashning standart maksimal uzunligi va siqish chegarasi doimiylari.
- `Error` va `Result`: Qisqartirilgan kadr boshlig'i, noma'lum kodlash, versiya mos kelmasligi, zaxira bitlarning noldan farqli bo'lishi, uzunlik chegarasidan oshish va CRC-32 tekshiruvi muvaffaqiyatsizligi kabi xatolarni qamrab oladi.

## Bog'liqliklar

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
