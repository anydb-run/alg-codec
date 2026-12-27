# tier_codec

Et hierarkisk komprimerings- og dekomprimeringsbibliotek tilpasset en enkeltkjernet, låsfri lagringsmotor, med innebygd bypass for mediefiltypemerkinger, FearlessSIMD-basert hurtigentropiscreening, beskyttelse mot dekompresjonsbomber og samarbeidende avståelse av tidsskiver.

## Hovedfunksjoner

- Gjenbruk av tilstand innenfor kjernen: LocalTierCodec er uttrykkelig merket som ikke sendbar mellom tråder, og gjenbruker permanent lz4_flex-komprimeringshashtabellen samt den rene Rust-implementasjonen mzstd for koding og dekoding.
- Filtypemerkinger og hurtigscreening for høy entropi: Gjenkjenner automatisk komprimerte filtyper som JPEG, PNG, WebP, MP4, HEIC, GZIP og ZSTD og bypasser dem direkte. For store inndata prøveveies fordelingen med FearlessSIMD, og inherited_high_entropy kan sendes videre for å unngå gjentatt screening.
- Gevinst og sikkerhetsbegrensninger: Ved en komprimeringsgevinst på under omtrent 3,125 % eller ved for små inndata tilbakestilles det automatisk til Raw. Dekompresjonsgrenser og dekodingsvinduer valideres strengt for å forhindre dekompresjonsbomber.
- Samarbeidende batchplanlegging: Tilbyr et asynkront batchgrensesnitt uten I/O som automatisk utløser avståelse mellom korutiner basert på tidsbudsjettet.
- Liste over utdaterte mekanismer: Den opprinnelige lz4_frame brukes fortsatt uavhengig av worker/deploy, kv/format, sql/exec og sql/trigger, og tas samlet ut av bruk når hver komponent etter hvert er ferdig med å migrere til tier_codec.

## Brukereksempel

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
