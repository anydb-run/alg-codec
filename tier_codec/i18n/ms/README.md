# tier_codec

Pustaka pengekodan-penyahkodan pemampatan berlapis untuk enjin storan tanpa kunci berasaskan satu teras, dengan pintasan nombor ajaib media terbina dalam, tapisan pantas entropi FearlessSIMD, perlindungan bom nyahmampat dan pelepasan kerjasama berasaskan kepingan masa.

## Ciri Teras

- Keadaan guna semula dalam teras: LocalTierCodec ditanda secara eksplisit sebagai tidak boleh dihantar merentas bebenang, dan kekal menggunakan semula jadual cincangan pemampatan lz4_flex serta pengekod-penyahkod mzstd Rust tulen.
- Nombor ajaib dan tapisan pantas entropi tinggi: Mengenal pasti secara automatik nombor ajaib yang telah dimampatkan seperti JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD dan sebagainya lalu dipintas terus; bagi input bersaiz besar, pensampelan menggunakan FearlessSIMD untuk mengira taburan, dan menyokong penghantaran terus inherited_high_entropy bagi mengelakkan pengesanan berulang.
- Faedah dan penghad keselamatan: Jika kadar pemampatan kurang daripada kira-kira 3.125% atau input terlalu kecil, ia akan jatuh balik kepada Raw secara automatik; had nyahmampat dan tetingkap penyahkodan disemak dengan ketat untuk mencegah bom nyahmampat.
- Penjadualan berkelompok secara kerjasama: Menyediakan antara muka berkelompok tak segerak Sans-I/O yang mencetuskan pelepasan korutin secara automatik mengikut belanjawan masa.
- Senarai penamatan mekanisme lama: lz4_frame yang sedia ada masih digunakan secara berasingan oleh worker/deploy, kv/format, sql/exec dan sql/trigger, dan akan ditamatkan secara seragam selepas masing-masing dijadualkan berpindah ke tier_codec pada masa akan datang.

## Demonstrasi Penggunaan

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
