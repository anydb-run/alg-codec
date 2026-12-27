# tier_codec

Een gelaagde compressie- en decoderingsbibliotheek voor single-core, lock-free storage engines, met ingebouwde bypass voor mediemagic numbers, snelle entropiescreening met FearlessSIMD, bescherming tegen decompressie-bommen en coöperatieve time-slice-yielding.

## Kernkenmerken

- Herbruikbare status binnen de kernel: LocalTierCodec is expliciet gemarkeerd als niet over threads heen verzendbaar en hergebruikt persistent de lz4_flex-compressiehashtabel en de puur-Rust mzstd-encoder/decoder.
- Magic numbers en snelle screening op hoge entropie: herkent automatisch reeds gecomprimeerde magic numbers zoals JPEG, PNG, WebP, MP4, HEIC, GZIP en ZSTD en bypass deze direct; voor grote invoerblokken wordt met FearlessSIMD een steekproef van de verdeling genomen, en inherited_high_entropy kan transparant worden doorgegeven om herhaalde detectie te voorkomen.
- Opbrengst en veiligheidsmarges: bij een compressiewinst van minder dan ongeveer 3,125% of bij te kleine invoer wordt automatisch teruggevallen op Raw; decompressielimieten en decoderingsvensters worden strikt gevalideerd om decompressie-bommen te voorkomen.
- Coöperatieve batchplanning: biedt een asynchrone batchinterface zonder I/O, die op basis van het beschikbare tijdskrediet automatisch coöperatieve yielding van coroutines triggert.
- Afgeschreven mechanismen: het oorspronkelijke lz4_frame wordt nog steeds afzonderlijk gebruikt door worker/deploy, kv/format, sql/exec en sql/trigger. Zodra deze componenten op een later moment zijn overgezet naar tier_codec, wordt het definitief afgeschreven.

## Gebruiksvoorbeeld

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
