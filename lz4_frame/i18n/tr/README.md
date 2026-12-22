# lz4_frame

Uyarlanabilir LZ4 sıkıştırma çerçeve kodlayıcısı ve kod çözücüsü, IEEE CRC-32 bütünlük denetimi ile birlikte.

Kısa yükler ve sıkıştırılamayan veriler orijinal bayt biçiminde çıktı olarak verilir; LZ4 ile sıkıştırıldıktan sonraki toplam boyut daha küçük olduğunda yalnızca sıkıştırılmış çerçeve başlığı ve yükü yazılır. Çerçeve sihirli sayısı ile başlayan orijinal yükler için kodlayıcı, belirsizliği ortadan kaldırmak amacıyla otomatik olarak sıkıştırılmamış bir çerçeve başlığı ekler. Çözümleme sırasında sihirli sayı, sürüm, ayrılmış bitler, orijinal uzunluk, sıkıştırma oranı ve CRC-32 sağlama toplamı doğrulanır; kapsüllenmemiş veriler ise sıfır kopyalama ile doğrudan ödünç alınarak geri döndürülür.

## Kullanım örneği

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Daha uzun ve sıkıştırılabilir yükler, CRC32'li LZ4 çerçeveleri olarak kapsüllenir.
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

  // Kısa yükler, ek çerçeve başlığı olmaksızın doğrudan orijinal baytlar olarak geri döndürülür.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC ile başlayan orijinal yükler, çözümleme belirsizliğini önlemek için her zaman bir çerçeveye kapsüllenir.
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

  // Yoğun yollarda çıktı arabelleği ve sıkıştırma geçici arabelleği yeniden kullanılır.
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

## Arayüz açıklaması

- `Frame::pack_adaptive`：Uyarlanabilir kapsülleme; kısa veriler ve sıkıştırılamayan veriler olduğu gibi geri döndürülür, çerçeve sihirli sayısı öneki olan veriler zorunlu olarak çerçeveye eklenir.
- `Frame::pack_adaptive_into`：Çağırıcının sağladığı çıktı arabelleğine yazar ve `scratch` geçici arabelleğini yeniden kullanarak tekrarlanan bellek tahsisi ile son sıfırlamadan kaçınır.
- `Frame::unpack`：Sıkıştırılmış çerçeveleri doğrular ve çözer; çerçeve eklenmemiş veya sıkıştırılmamış olanlar için girdi dilimini doğrudan ödünç alır, LZ4 çerçevesi çözüldükten sonra sahiplik sahibi bayt vektörü döndürür.
- `Frame::unpack_with_max`：Özelleştirilmiş çözümleme üst sınırını kullanarak çözümleme doğrulaması gerçekleştirir.
- `Frame::is_frame`：Bayt diliminin `FRAME_MAGIC` ile başlayıp başlamadığını belirler.
- `FrameBody`：Çözümleme sonucu enum'ı; ödünç alınan dilim `Borrowed` ve sahiplik sahibi `Owned` içerir.
- `FrameCodec`：Çerçeve başlığı kodlama biçimi enum'ı (`None` ve `Lz4`); `tag` ve `from_tag` dönüşüm yöntemleri sunar.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`：Çerçeve formatı sihirli sayısı, sürüm numarası, sabit başlık uzunluğu, varsayılan maksimum çözümleme uzunluğu ve sıkıştırma eşiği sabitleri.
- `Error` ve `Result`：Kırpılmış çerçeve başlığı, bilinmeyen kodlama, sürüm uyuşmazlığı, ayrılmış bitlerin sıfır olmaması, uzunluk sınırı aşımı ve CRC-32 doğrulama hatası gibi hataları kapsar.

## Bağımlılıklar

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
