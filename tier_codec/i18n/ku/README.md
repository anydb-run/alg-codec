# tier_codec

Pirtûkxaneya şîfrekirin û şîfrevekirina kompresyona qatî ya ji bo motora depokirina yek-hêvokî ya bê qefl; bi navxweyî rêya derbasbûna nîşanên medyayê, hilbijartina bilez a entropiyê bi FearlessSIMD, parastina li dijî bombeyên vekirinê û devderandina hevkariyê ya perçeyên demê heye.

## Taybetmendiyên bingehîn

- Rewşa ji nû ve bikaranînê di nav hêvokê de: LocalTierCodec bi awayekî eşkere wekî neşandbar di navbera têlan de tê nîşankirin; tabloya heşkirina kompresyonê ya lz4_flex û şîfreker û şîfrevekerê mzstd yê tenê-Rust her dem têne ji nû ve bikaranîn.
- Nîşan û hilbijartina bilez a entropiya bilind: nîşanên pêşkomkirî yên wekî JPEG, PNG, WebP, MP4, HEIC, GZIP û ZSTD bi awayekî xweber têne naskirin û rasterast têne derbaskirin; ji bo parçeyên mezin ên têketinê belavbûna statîstîkî ya FearlessSIMD tê bikaranîn, û piştgirî dide derbaskirina inherited_high_entropy da ku lêkolîna dubare neyê kirin.
- Fejde û parastinên ewlehiyê: heke rêjeya kompresyonê ji nêzîkî 3.125% kêmtir be an têketin pir biçûk be, xweber vedigere Raw; sînorên herî bilind ên vekirinê û pencereya şîfrevekirinê bi tundî tên kontrolkirin da ku bombeyên vekirinê bên pêşîlêgirtin.
- Xebitandina komî ya hevkariyê: navrûyek hevdem a Sans-I/O ji bo xebitandinên komî pêşkêş dike û li gorî budceya demê xweber devderandina koroûtînan dest pê dike.
- Lîsteya mekanîzmayên kevn ên ji kar derxistinê: lz4_frame ya berê hîn jî ji aliyê worker/deploy, kv/format, sql/exec û sql/trigger ve bi serbixwe tê bikaranîn; piştî ku her yek bi rêza xwe veguhastina xwe ya ber bi tier_codec ve plansaz bike, dê bi hev re ji kar bê derxistin.

## Nîşandana bikaranînê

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
