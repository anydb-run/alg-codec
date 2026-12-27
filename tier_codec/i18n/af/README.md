# tier_codec

'n Gelaagde kompresiekodek-biblioteek vir 'n enkelkern-sleutellose stoor-enjin, met ingeboude media-magic-number-omseiling, FearlessSIMD-entropie-snelkeuring, dekompressie-bom-beskerming en tydflik-samewerkende opskorting.

## Kernkenmerke

- In-kern-statushergebruik: LocalTierCodec word uitdruklik as nie-draadversendbaar gemerk en hergebruik permanent die lz4_flex-kompressiehashtabel en die suiwer Rust mzstd-kodek.
- Magic-nummers en hoë-entropie-snelkeuring: Herken outomaties reeds gekompresseerde magic-nummers soos JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD ens. en omseil hulle direk; steekproef groot invoervolumes met FearlessSIMD-standaardverdeling en ondersteun die deurgawe van inherited_high_entropy om herhaalde ondersoeke te vermy.
- Voordeel- en veiligheidsbeperkings: Val outomaties terug op Raw wanneer die kompresieverhouding minder as ongeveer 3.125% is of die invoer te klein is; valideer streng die maksimum dekompressiegrootte en dekodeervenster om dekompressiebomme te voorkom.
- Samewerkende batchbeplanning: Verskaf 'n Sans-I/O-asynchrone batchkoppelvlak wat op grond van die tydbudget outomaties korutines laat opskort.
- Uitgefaseerde meganismelys: Die oorspronklike lz4_frame word steeds onafhanklik deur worker/deploy, kv/format, sql/exec en sql/trigger gebruik; dit sal later volgens hul eie skedules na tier_codec oorgeplaas en in 'n slag uitgefaseer word.

## Gebruiksdemonstrasie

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
