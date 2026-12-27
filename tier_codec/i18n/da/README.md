# tier_codec

Lagdelt codec-bibliotek til låsefri single-core lagermotorer, med indbygget media-magic-number-bypass, hurtig entropiscreening med FearlessSIMD, beskyttelse mod decompression-bombs og tidsskivebaseret samarbejdende yield.

## Hovedfunktioner

- Tilstandsgenbrug inden for kernen: LocalTierCodec markeres eksplicit som ikke-sendbar mellem tråde og holder permanent genbrugt lz4_flex komprimeringshashtabel samt ren Rust mzstd codec.
- Magic-numre og hurtig screening af høj entropi: Identificerer automatisk komprimerede magic-numre som JPEG, PNG, WebP, MP4, HEIC, GZIP og ZSTD og bypasser dem direkte. For store inputs bruges FearlessSIMD til statistisk prøvetagning af fordeling, med understøttelse af videreformidling af inherited_high_entropy for at undgå gentagen detektion.
- Gevinster og sikkerhedsrelæer: Hvis komprimeringsraten er under ca. 3,125 % eller inputtet er for lille, falder den automatisk tilbage til Raw. Dekompressionsgrænser og afkodningsvinduer valideres strengt for at forhindre decompression-bombs.
- Samarbejdende batchplanlægning: Tilbyder asynkront batch-grænseflade uden I/O, som automatisk udløser coroutine-yield baseret på tidsbudgettet.
- Liste over udfasede gamle mekanismer: Den oprindelige lz4_frame bruges fortsat separat af worker/deploy, kv/format, sql/exec og sql/trigger. Den udfases samlet, når de efterfølgende hver især har planlagt overførslen til tier_codec.

## Brugsdemonstration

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
