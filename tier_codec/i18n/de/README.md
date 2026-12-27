# tier_codec

Eine schichtbasierte Kompressions- und Dekompressionsbibliothek für eine single-core, lock-free-Speicher-Engine, mit integrierter Umgehung von Medien-Magic-Numbers, schnellem Entropie-Filter mit FearlessSIMD, Schutz vor Decompression-Bombs sowie zeitgetakteter, kooperativer Kontextabgabe.

## Kerneigenschaften

- Wiederverwendung des Zustands im Kernel: LocalTierCodec ist explizit als nicht über Threads hinweg sendbar markiert und verwendet dauerhaft die LZ4-Flex-Kompressions-Hashtabelle sowie den reinen Rust-mzstd-Codec.
- Magic-Numbers und schneller Hochentropie-Filter: Erkennt automatisch bereits komprimierte Magic-Numbers wie JPEG, PNG, WebP, MP4, HEIC, GZIP und ZSTD und umgeht diese direkt. Bei großen Eingaben werden Stichproben mittels FearlessSIMD zur Verteilungsanalyse verwendet; inherited_high_entropy kann transparent weitergegeben werden, um wiederholte Erkennungen zu vermeiden.
- Nutzen und Sicherheitsvorkehrungen: Bei einer Kompressionsrate von unter etwa 3,125 % oder bei zu kleinen Eingaben wird automatisch auf Raw zurückgegriffen; Dekompressionsgrenzen und Dekodierungsfenster werden streng geprüft, um Decompression-Bombs zu verhindern.
- Kooperatives Batch-Scheduling: Stellt eine asynchrone Sans-I/O-Batch-Schnittstelle bereit, die gemäß dem Zeitbudget automatisch Kontextabgaben von Koroutinen auslöst.
- Liste der ausgemusterten alten Mechanismen: Das ursprüngliche lz4_frame wird weiterhin von worker/deploy, kv/format, sql/exec und sql/trigger separat genutzt. Sobald diese Komponenten nacheinander in tier_codec migriert wurden, wird es endgültig außer Betrieb genommen.

## Anwendungsbeispiel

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
