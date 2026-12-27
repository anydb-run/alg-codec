# tier_codec

Libreria di codifica/decodifica con compressione a livelli per un motore di storage single-core e lock-free, con bypass integrato per i magic number multimediali, screening rapido dell'entropia con FearlessSIMD, protezione contro le bomb di decompressione e cessione collaborativa di slice temporali.

## Caratteristiche principali

- Riutilizzo dello stato all'interno del nucleo: LocalTierCodec è esplicitamente contrassegnato come non trasmissibile tra thread e mantiene in modo persistente la tabella di hash per la compressione di lz4_flex e il codificatore/decodificatore mzstd in puro Rust.
- Magic number e screening rapido dell'alta entropia: identifica automaticamente i magic number di formati già compressi come JPEG, PNG, WebP, MP4, HEIC, GZIP e ZSTD, bypassandoli direttamente; per i blocchi di input di grandi dimensioni, utilizza FearlessSIMD per campionare la distribuzione statistica e supporta la propagazione di inherited_high_entropy per evitare ricognizioni duplicate.
- Benefici e protezioni: se il tasso di compressione è inferiore a circa il 3,125% o l'input è troppo piccolo, si ritorna automaticamente a Raw; vengono rigorosamente verificati i limiti di decompressione e la finestra di decodifica per prevenire le bomb di decompressione.
- Orchestrazione collaborativa in batch: fornisce un'interfaccia asincrona batch Sans-I/O che, in base al budget temporale, attiva automaticamente la cessione di controllo da parte delle coroutine.
- Elenco dei meccanismi obsoleti: il vecchio lz4_frame continua a essere utilizzato separatamente da worker/deploy, kv/format, sql/exec e sql/trigger; una volta che ciascuno di essi sarà migrato a tier_codec secondo il rispettivo piano, verrà definitivamente dismesso.

## Esempio d'uso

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
