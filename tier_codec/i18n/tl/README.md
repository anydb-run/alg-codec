# tier_codec

Isang layered compression codec library para sa single-core, lock-free storage engine, na may built-in na media magic number bypass, FearlessSIMD entropy quick screening, proteksyon laban sa decompression bomb, at time-slice cooperative yielding.

## Mga pangunahing feature

- Reuse ng state sa loob ng core: Ang LocalTierCodec ay hayagang minarkahan bilang hindi maaaring ipadala sa ibang thread, at permanenteng muling ginagamit ang lz4_flex compression hash table at ang purong Rust na mzstd codec.
- Magic number at high-entropy quick screening: Awtomatikong kinikilala ang mga compressed magic number tulad ng JPEG, PNG, WebP, MP4, HEIC, GZIP, at ZSTD, at direktang binabypass; para sa malalaking input, kumukuha ng sample gamit ang FearlessSIMD statistical distribution, at sinusuportahan ang pagpapasa ng inherited_high_entropy upang maiwasan ang paulit-ulit na pagsusuri.
- Benepisyo at safety guard: Awtomatikong babalik sa Raw kung ang compression ratio ay wala pang humigit-kumulang 3.125% o kung masyadong maliit ang input; mahigpit na tinitiyak ang decompression limit at decoding window upang maiwasan ang decompression bomb.
- Cooperative batch scheduling: Nagbibigay ng Sans-I/O asynchronous batch interface na awtomatikong nagti-trigger ng coroutine yielding batay sa time budget.
- Listahan ng mga luma nang mekanismong ititigil: Ang orihinal na lz4_frame ay patuloy na gagamitin nang hiwalay ng worker/deploy, kv/format, sql/exec, at sql/trigger; ititigil ito nang buo kapag ang bawat isa ay nailipat na sa tier_codec ayon sa kaukulang iskedyul.

## Halimbawa ng paggamit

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
