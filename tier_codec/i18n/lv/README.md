# tier_codec

Viena kodola bezbloķu glabātuves dzinēja slāņota saspiešanas un dekompresijas bibliotēka ar iebūvētu multivides zīmogskaitļu apietu apstrādi, FearlessSIMD entropijas ātrās atlases mehānismu, dekompresijas bumbu aizsardzību un laika šķēļu kooperatīvu atkāpšanos.

## Galvenās funkcijas

- Stāvokļa atkārtota izmantošana kodolā: LocalTierCodec ir skaidri marķēts kā neizsūtāms starp pavedieniem un pastāvīgi atkārtoti izmanto lz4_flex saspiešanas hashtabuli un tīri Rust veidoto mzstd kodētāju un dekodētāju.
- Zīmogskaitļu un augstas entropijas ātrā atlase: automātiski identificē jau saspiestos zīmogskaitļus, piemēram, JPEG, PNG, WebP, MP4, HEIC, GZIP un ZSTD, un tos tieši apiet; lieliem ieejas blokiem ar FearlessSIMD veic izlases statistisko sadalījuma analīzi un atbalsto inherited_high_entropy caurlaidi, lai izvairītos no atkārtotas pārbaudes.
- Ieguvumi un drošības ierobežojumi: ja saspiešanas rādītājs ir mazāks par aptuveni 3,125 % vai ieeja ir pārāk maza, automātiski atgriežas pie Raw; stingri pārbauda dekompresijas robežas un dekodēšanas logu, lai novērstu dekompresijas bumbas.
- Kooperatīva partiju plānošana: nodrošina Sans-I/O asinhronu partiju saskarni, kas atbilstoši laika budžetam automātiski aktivizē koretīnu atkāpšanos.
- Veco mehānismu izņemšanas saraksts: iepriekšējais lz4_frame joprojām tiek neatkarīgi izmantots worker/deploy, kv/format, sql/exec un sql/trigger; tas tiks vienoti izņemts no lietošanas pēc tam, kad katrs no tiem atbilstošajā laikā būs migrējis uz tier_codec.

## Lietošanas piemērs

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
