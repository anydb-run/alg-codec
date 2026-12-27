# tier_codec

Tek çekirdekli, kilitsiz depolama motorları için katmanlı sıkıştırma ve kod çözme kütüphanesi; yerleşik medya imza bypass'ı, FearlessSIMD entropi hızlı taraması, deşifre bombası koruması ve zaman dilimi tabanlı iş birliğine dayalı devretme içerir.

## Temel Özellikler

- Çekirdek içi durum yeniden kullanımı: LocalTierCodec, iş parçacıkları arası gönderilemeyeceği şekilde açıkça işaretlenmiştir; kalıcı olarak lz4_flex sıkıştırma karma tablosunu ve saf Rust mzstd kodlayıcı/kod çözücüyü yeniden kullanır.
- İmza ve yüksek entropi hızlı taraması: JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD gibi önceden sıkıştırılmış imzaları otomatik tanıyarak doğrudan bypass eder; büyük girdilerde FearlessSIMD ile istatistiksel dağılım örneklemesi yapar, inherited_high_entropy'nin şeffaf aktarımını destekleyerek tekrarlı tespiti önler.
- Fayda ve güvenlik önlemleri: Sıkıştırma oranı yaklaşık %3,125'in altında kaldığında veya girdi çok küçük olduğunda otomatik olarak Raw moduna geri döner; deşifre bombalarını önlemek için deşifre üst limitlerini ve kod çözme penceresini sıkı şekilde doğrular.
- İş birliğine dayalı toplu zamanlama: Sans-I/O asenkron toplu arayüzü sunar; zaman bütçesine göre otomatik olarak coroutine devretmesini tetikler.
- Eski mekanizmaların emeklilik listesi: Mevcut lz4_frame hâlâ worker/deploy, kv/format, sql/exec, sql/trigger tarafından bağımsız olarak kullanılmaktadır; tier_codec'a geçişleri için kendi takvimleri belirlendikten sonra toplu olarak emekli edilecektir.

## Kullanım Örneği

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
