# tier_codec

Lagskipt kóðunar- og afkóðunarbókasafn fyrir þjöppun í einkjarna, lisleysandi geymsluvéli, með innbyggðri miðlunarmarkauðaútsleið, FearlessSIMD-hraðsíun entropíu, vörn gegn afkóðunarbombum og samvinnubundinni tímaskiptagáfu.

## Aðaleiginleikar

- Endurnýting ástands innan kjarnans: LocalTierCodec er skýrt merkt sem ósendanlegt á milli þráða og endurnýtir stöðugt lz4_flex-þjöppunarhashtöflu ásamt hreinum Rust mzstd-afkóðara og kóðara.
- Markauð- og háentropíuhraðsíun: Greinir sjálfkrafa þjöppuð markauð (JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD o.s.frv.) og leiðir beint um þau; tekur úrtak með FearlessSIMD-tölfræðidreifingum fyrir stórar inntakur og styður miðlun inherited_high_entropy til að forðast endurteknar athuganir.
- Ávinningur og öryggisviðmið: Ef þjöppunarbótin er undir u.þ. 3,125% eða inntakan of lítil, er sjálfkrafa farið aftur í Raw; strangur skrefgátur á afkóðunarmörkum og afkóðunarglugga koma í veg fyrir afkóðunarbombur.
- Samvinnubundin hópviðvísun: Veitir Sans-I/O ósamhliða hópviðmót sem, samkvæmt tímaviðmiði, virkjar sjálfkrafa gáfu samvinnuaðgerða.
- Listi yfir úrelta kerfi: Upprunalega lz4_frame er enn notað sjálfstætt af worker/deploy, kv/format, sql/exec og sql/trigger; eftir að hvert þeirra er flutt yfir í tier_codec samkvæmt eigin tímasetningu verður það tekið úr notkun í sameiningu.

## Notkunardæmi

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
