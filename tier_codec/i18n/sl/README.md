# tier_codec

Knjižnica za hierarhijsko stiskanje in dekodiranje za enojedreni shrambni mehanizem brez zaklepanja, z vgrajenim prehajanjem mimo medijskih identifikatorjev, hitrim pregledom entropije s FearlessSIMD, zaščito pred dekompresijsko bomo in sodelovalnim odstopanjem časovnih rezov.

## Glavne značilnosti

- Ponovna uporaba stanja znotraj jedra: LocalTierCodec je izrecno označen kot neprenosljiv med nitmi in trajno ponovno uporablja tabelo zgoševalnih hashev stiskalnika lz4_flex ter čistorustovske kodeke mzstd.
- Magic numbers in hitri pregled visoke entropije: samodejno prepozna že stisnjene identifikatorje JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD itd. in jih neposredno preskoči; za velike vhodne bloke uporablja FearlessSIMD za statistično analizo porazdelitve na podlagi vzorčenja ter omogoča prenos inherited_high_entropy za izogibanje ponovnemu pregledu.
- Učinki in varnostne omejitve: če je stopnja stiskanja manjša od približno 3,125 % ali je vhod premajhen, se samodejno povrne na surov način; strogo preverja zgornje meje razširjanja in dekodiralska okna, da prepreči dekompresijske bombe.
- Sodelovalno skupinsko razporejanje: zagotavlja asinhroni skupinski vmesnik Sans-I/O, ki glede na časovni proračun samodejno sproži odstopanje korutine.
- Seznam za umik starih mehanizmov: obstoječi lz4_frame še vedno samostojno uporabljajo worker/deploy, kv/format, sql/exec in sql/trigger; po nadaljnem planiranju migracije v tier_codec bo enotno umaknjen.

## Demo uporabe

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
