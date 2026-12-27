# tier_codec

Bibliotecă de codare/decodare cu compresie pe niveluri, concepută pentru un motor de stocare fără blocaje, pe un singur nucleu, cu bypass integrat pentru magic numbers media, filtrare rapidă a entropiei cu FearlessSIMD, protecție împotriva bombelor de decompresie și cedare cooperantă a intervalului de timp.

## Caracteristici principale

- Reutilizarea stării în nucleu: LocalTierCodec este marcat explicit ca nefiind trimițabil între fire, reutilizând permanent tabelul de hash pentru compresia lz4_flex și codec-ul mzstd pur Rust.
- Magic numbers și filtrare rapidă a entropiei ridicate: identifică automat magic numbers ale datelor deja comprimate (JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD etc.) și le ocolește direct; pentru blocuri mari de intrare, eșantionează distribuția statistică folosind FearlessSIMD; suportă transmiterea transparentă a inherited_high_entropy pentru a evita redetectarea.
- Randament și mecanisme de siguranță: dacă rata de compresie este sub aproximativ 3,125% sau intrarea este prea mică, revine automat la Raw; validează strict limitele de decompresie și fereastra de decodare pentru a preveni bombele de decompresie.
- Planificare cooperantă pe loturi: oferă o interfață asincronă pentru procesarea pe loturi Sans-I/O, care declanșează automat cedarea controlului către corutine, în funcție de bugetul de timp.
- Listă de mecanisme vechi scoase din uz: vechiul lz4_frame continuă să fie utilizat independent de worker/deploy, kv/format, sql/exec, sql/trigger; va fi retras în mod unitar după ce fiecare componentă va fi migrată, conform unui calendar ulterior, către tier_codec.

## Exemplu de utilizare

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
