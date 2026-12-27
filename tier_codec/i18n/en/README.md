# tier_codec

A layered compression codec library for a single-core, lock-free storage engine, with built-in media magic-number bypass, FearlessSIMD entropy quick screening, decompression bomb protection, and time-slice cooperative yielding.

## Core Features

- In-core state reuse: LocalTierCodec is explicitly marked non-Send across threads and persistently reuses the lz4_flex compression hash table and the pure-Rust mzstd codec.
- Magic-number and high-entropy quick screening: Automatically detects already-compressed magic numbers such as JPEG, PNG, WebP, MP4, HEIC, GZIP, and ZSTD and bypasses them directly; for large inputs, samples and applies FearlessSIMD distribution statistics, and supports passing through inherited_high_entropy to avoid redundant probing.
- Gains and safety guards: Automatically falls back to Raw when the compression ratio is below ~3.125% or the input is too small; strictly validates decompression limits and decode windows to prevent decompression bombs.
- Cooperative batch scheduling: Provides a Sans-I/O asynchronous batch interface that automatically triggers coroutine yielding based on time budgets.
- Legacy mechanism retirement checklist: The original lz4_frame is still used independently by worker/deploy, kv/format, sql/exec, and sql/trigger; it will be uniformly retired after each is scheduled to migrate to tier_codec.

## Usage Demo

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
