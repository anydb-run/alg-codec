# lz4_frame

Uyğunlaşan LZ4 sıxılma çərçivələri üçün kodlayıcı-kod açıcı, IEEE CRC-32 bütövlük yoxlaması ilə.

Qısa yüklər və sıxılmayan məlumatlar ilkin bayt formasında çıxışda saxlanılır; yalnız LZ4 ilə sıxıldıqdan sonra ümumi həcm kiçildikdə sıxılmış çərçivə başlığı və yükü yazılır. Çərçivə maqik simvol ardıcıllığı ilə başlayan ilkin yüklər üçün kodlayıcı-kod açıcı ikimənalılığı aradan qaldırmaq üçün avtomatik olaraq sıxılmamış çərçivə başlığı əlavə edir. Paketdən çıxarılma zamanı maqik simvol ardıcıllığı, versiya, ehtiyat bitlər, ilkin uzunluq, sıxılma və genişlənmə nisbəti, eləcə də CRC-32 yoxlama cəmi yoxlanılır; qablaşdırılmamış məlumatlar isə sıfır kopyalama vasitəsilə birbaşa geri qaytarılır.

## İstifadə nümunəsi

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Daha uzun, sıxıla bilən yüklər CRC32 ilə təchiz olunmuş LZ4 çərçivələri şəklində qablaşdırılır.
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

  // Qısa yüklər əlavə çərçivə başlığı olmadan birbaşa ilkin baytlar şəklində geri qaytarılır.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC ilə başlayan ilkin yüklər paketdən çıxarılma zamanı ikimənalılığın qarşısını almaq üçün həmişə çərçivəyə qablaşdırılır.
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

  // İsti yollarda çıxış buferi və sıxılma üçün müvəqqəti bufer yenidən istifadə olunur.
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

## Arayüz izahı

- `Frame::pack_adaptive`: Uyğunlaşan qablaşdırma; qısa məlumatlar və sıxılmayan məlumatlar olduğu kimi qaytarılır, çərçivə maqik simvol ardıcıllığı ilə başlayan məlumatlar isə məcburi çərçivəyə salınır.
- `Frame::pack_adaptive_into`: Çağıran tərəfin təqdim etdiyi çıxış buferinə yazır və `scratch` müvəqqəti buferini yenidən istifadə edərək təkrar ayırma və son sıfırlamadan qaçır.
- `Frame::unpack`: Sıxılmış çərçivəni yoxlayır və paketdən çıxarır; çərçivəsiz və ya sıxılmamış çərçivələr üçün giriş dilimini birbaşa borc götürür, LZ4 çərçivəsi açıldıqdan sonra isə mülkiyyətə malik bayt vektoru qaytarır.
- `Frame::unpack_with_max`: Paketdən çıxarma yoxlamasını fərdi açma limiti ilə həyata keçirir.
- `Frame::is_frame`: Bayt diliminin `FRAME_MAGIC` ilə başlayıb-startmadığını müəyyənləşdirir.
- `FrameBody`: Paketdən çıxarma nəticəsi enumu; borc götürülmüş dilim `Borrowed` və mülkiyyətə malik `Owned` variantlarını ehtiva edir.
- `FrameCodec`: Çərçivə başlığının kodlaşdırma formatı enumu (`None` və `Lz4`); `tag` və `from_tag` çevirmə metodlarını təqdim edir.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Çərçivə formatının maqik simvol ardıcıllığı, versiya nömrəsi, sabit başlıq uzunluğu, standart maksimum açma uzunluğu və sıxılma həddi sabitləri.
- `Error` və `Result`: Kəsilmiş çərçivə başlığı, naməlum kodlaşdırma, versiya uyğunsuzluğu, ehtiyat bitlərin sıfırdan fərqli olması, uzunluq həddinin aşılması və CRC-32 yoxlamasının uğursuz olması kimi səhvləri əhatə edir.

## Asılılıqlar

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
