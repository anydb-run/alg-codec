# tier_codec

Ett lagerbaserat komprimerings- och avkodningsbibliotek för enkelkärniga, låsfria lagringsmotorer, med inbyggd bypass för mediamagiska nummer, snabb entropiscreening med FearlessSIMD, skydd mot dekompressionsbomber samt tidsskivebaserad samarbetsmässig avgivning.

## Huvudfunktioner

- Återanvändning av tillstånd inom kärnan: LocalTierCodec är explicit markerad som icke-sändbar mellan trådar och återanvänder permanent lz4_flex-komprimeringshashtabellen samt den rena Rust-implementeringen mzstd för kodning och avkodning.
- Magiska nummer och snabb screening av hög entropi: Identifierar automatiskt redan komprimerade magiska nummer som JPEG, PNG, WebP, MP4, HEIC, GZIP och ZSTD och kör en bypass direkt. För stora inmatningsblock tas stickprov med FearlessSIMD för att analysera statistisk fördelning, och inherited_high_entropy kan vidarebefordras för att undvika upprepad detektering.
- Avkastning och säkerhetsskydd: Om komprimeringsvinsten understiger cirka 3,125 % eller om inmatningen är för liten, faller systemet automatiskt tillbaka till Raw. Dekompressionsgränser och avkodningsfönster valideras strikt för att förhindra dekompressionsbomber.
- Samarbetsmässig batchplanering: Tillhandahåller ett asynkront batchgränssnitt utan I/O (Sans-I/O) som automatiskt utlöser avgivning av korutiner baserat på tidsbudget.
- Lista över utdaterade gamla mekanismer: Den ursprungliga lz4_frame används fortfarande separat av worker/deploy, kv/format, sql/exec och sql/trigger. Den fasas ut enhetligt efter att respektive komponenter senare har flyttat över till tier_codec enligt sin egen tidsplan.

## Användningsexempel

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
