# tier_codec

Maktaba ya ukebuaji na ukodishaji-duburu wa piga-mbawa kwa injini ya hifadhi isiyo na kufuli ya kiini kimoja, yenye njia ya kupita namba za utambulisho za media, uchaguzi wa haraka wa entropi wa FearlessSIMD, ulinzi dhidi ya mabomu ya kufungua na kuachana kwa ushirikiano kwa vipindi vya muda.

## Sifa kuu

- Kutumia tena hali ndani ya kiini: LocalTierCodec huweka wazi kuwa haiwezi kutumwa kati ya nyuzi, na hudumisha kwa kudumu kutumia tena jedwali la hashi la ukodishaji la lz4_flex pamoja na kikodisha-duburu cha mzstd cha Rust pekee.
- Namba za utambulisho na uchaguzi wa haraka wa entropi ya juu: hutambua kiotomatiki namba za utambulisho za faili zilizokodishwa tayari kama JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD na kuzipita moja kwa moja, kwa ingizo kubwa hutumia sampuli za usambazaji wa takwimu wa FearlessSIMD, na huunga mkono kutuma inherited_high_entropy ili kuepuka utafutaji mara kwa mara.
- Manufaa na kinga za usalama: kiwango cha ukodishaji kikiwa chini ya takriban 3.125% au ingizo likiwa dogo mno, hudumuza kiotomatiki hadi Raw; hukagua kwa ukikuu kikomo cha juu cha kufungua na dirisha la ukodishaji-duburu ili kuzuia mabomu ya kufungua.
- Upangaji wa pamoja kwa ushirikiano: hutoa kiolesura cha kundi cha asinkroni cha Sans-I/O, na huanzisha kiotomatiki kuachana kwa korutini kulingana na bajeti ya muda.
- Orodha ya mifumo ya zamani ya kuondolewa: lz4_frame ya awali bado hutumiwa kando na worker/deploy, kv/format, sql/exec, sql/trigger; itaondolewa kikamilifu baada ya kila sehemu kuhamishwa kwenye tier_codec kwa mpangilio wa baadaye.

## Onyesho la matumizi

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
