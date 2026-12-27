# tier_codec

එක-කර්ණ lock-free storage engine සඳහා ස්තරානුක්‍රම compression codec library; මාධ්‍ය magic-number bypass, FearlessSIMD entropy quick screening, decompression bomb protection සහ time-slice cooperative yielding ඇතුළත්.

## මූලික ලක්ෂණ

- කර්ණ-ඇතුළත state reuse: LocalTierCodec thread අතර send කළ නොහැකි බව (non-Send) පැහැදිලිව සලකුණු කර ඇත; lz4_flex compression hash table සහ pure Rust mzstd codec resident reuse කරනු ලැබේ.
- Magic number සහ high-entropy quick screening: JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD යනාදි compression magic numbers automatic ලෙස හඳුනාගෙන direct bypass කරයි; භරික input සඳහා FearlessSIMD statistical distribution sampling භාවිතා කරයි; inherited_high_entropy pass-through සහාය කර duplicate probing වළක්වයි.
- Benefits සහ security guardrails: compression ratio ~3.125% ට අඩු නම් හෝ input ප්‍රමාණය ඉතා කුඩා නම් automatic ලෙස Raw වෙත fallback; decompression ceiling සහ decode window strict validate කර decompression bomb වළක්වයි.
- Cooperative batch scheduling: Sans-I/O asynchronous batch API ලබා දී, time budget අනුව automatic ලෙස coroutine yield උරා ගනී.
- පැරණි mechanism retirement list: මුල් lz4_frame worker/deploy, kv/format, sql/exec, sql/trigger විසින් තවමත් independently භාවිතා වෙමින් පවතී; අනාගතයේදී එකින් එක tier_codec වෙත migration වී පසුව unified retirement සිදු වේ.

## භාවිතා ප්‍රදර්ශනය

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
