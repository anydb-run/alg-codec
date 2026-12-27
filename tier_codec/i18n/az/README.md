# tier_codec

Tək nüvəli, kilidsiz yaddaş mühərrikləri üçün təbəqəli sıxılma və kodlaşdırma-kitabxanası; daxili olaraq media siqnaturlarının birbaşa keçilməsi, FearlessSIMD əsaslı entropiya sürətli yoxlaması, dekompressiya bombalarına qarşı qorunma və zaman dilimi əsasında əməkdaşlıqla resursların geri verilməsi funksiyaları daxildir.

## Əsas xüsusiyyətlər

- Çəker daxilində vəziyyətin təkrar istifadəsi: LocalTierCodec aşkar şəkildə iplər arasında ötürülməsinin qadağan olunduğu kimi işarələnir və daimi olaraq lz4_flex sıxılma haş cədvəli ilə sırf Rust dilində yazılmış mzstd kodlaşdırma-dekodlaşdırma alətlərini təkrar istifadə edir.
- Siqnaturlar və yüksək entropiya sürətli yoxlaması: JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD və digər sıxılmış media siqnaturlarını avtomatik müəyyən edib birbaşa keçir; böyük miqdarda giriş məlumatları üçün FearlessSIMD vasitəsilə statistik paylanma nümunələməsi aparır və təkrar axtarışdan yayınmaq üçün inherited_high_entropy parametrinin birbaşa ötürülməsinə dəstək verir.
- Fayda və təhlükəsizlik qoruyucuları: sıxılma dərəcəsi təxminən 3.125% səviyyəsindən aşağı olduqda və ya giriş çox kiçik olduqda avtomatik olaraq Raw-a qayıdır; dekompressiya bombasının qarşısını almaq üçün dekompressiya limiti və dekodlaşdırma pəncərəsi ciddi şəkildə yoxlanılır.
- Əməkdaşlıqlı toplu planlaşdırma: Sans-I/O asinxron toplu interfeys təqdim edir və zaman büdcəsinə uyğun olaraq korutinlərin resursları geri verməsini avtomatik başladır.
- Köhnə mexanizmlərin istifadədən çıxarılması siyahısı: Mövcud lz4_frame hələ də worker/deploy, kv/format, sql/exec və sql/trigger tərəfindən ayrıca istifadə olunur; müvafiq tərəflər tərəfindən tier_codec-a keçid cədvəli hazırlandıqdan sonra hamısı birlikdə istifadədən çıxarılacaq.

## İstifadə nümunəsi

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
