# tier_codec

Komprimerings- og dekomprimeringsbibliotek med fleire lag for låsfri lagringsmotor med éin kjerne, med innebygd bypass for mediamagiske tal, rask entropifiltering med FearlessSIMD, vern mot dekomprimeringsbomber og samarbeidande avståing av tidsstykker.

## Hovudfunksjonar

- Gjenbruk av tilstand innanfor kjernen: LocalTierCodec er uttrykkeleg merkt som ikkje sendbar mellom trådar, og gjenbrukar permanent hashtabellen for lz4_flex-komprimering og den reine Rust-mzstd-kodaren.
- Magiske tal og rask høg-entropi-filtering: Identifiserer automatisk magiske tal for komprimerte format som JPEG, PNG, WebP, MP4, HEIC, GZIP og ZSTD og bypassar dei direkte. For store inndata samplar han statistisk fordeling med FearlessSIMD, og stuttar gjennomsending av inherited_high_entropy for å unngå gjentakande undersøking.
- Gevinst og tryggleiksgrenser: Dersom komprimeringsgraden er under om lag 3,125 %, eller inndataa er for små, går han automatisk tilbake til Raw. Dekodingsgrenser og dekodingsvindauge blir strengt kontrollerte for å hindre dekomprimeringsbomber.
- Samarbeidande batchplanlegging: Tilbyr eit asynkront Sans-I/O-batchgrensesnitt som automatisk utløser at korutinar avstår tidsstykker basert på tidsbudsjettet.
- Liste over utdaterte mekanismar: Den gamle lz4_frame blir framleis brukt separat av worker/deploy, kv/format, sql/exec og sql/trigger. Han blir fasa ut samla når dei ulike komponentane seinare har fått tid til å flytte over til tier_codec.

## Brukardemonstrasjon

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
