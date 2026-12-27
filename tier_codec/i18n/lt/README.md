# tier_codec

Sluoksniuota suspaudimo ir dekodavimo biblioteka, skirta vieno branduolio, be užraktų saugyklos varikliui, su integruota multimedijos skaitmeninių požymių apėjimo sistema, „FearlessSIMD" entropijos spartintąja atranka, apsauga nuo dekompresijos bombų ir laikotarpiais grindžiamu savanorišku procesoriaus laiko atidavimu.

## Pagrindinės savybės

- Branduolio vidinės būsenos pernaudojimas: LocalTierCodec aiškiai žymima kaip negalima perduoti tarp gijų, nuolat pernaudoja lz4_flex suspaudimo maišos lentelę ir gryno Rust mzstd kodavimo/dekodavimo įrankį.
- Skaitmeniniai požymiai ir didelio entropijos spartintasis atranka: automatiškai atpažįsta jau suspaustų failų skaitmeninius požymius – JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD ir kt. – bei juos tiesiogiai apeina; didelių įvesties blokų atveju imtinai renka statistinį pasiskirstymą naudodama FearlessSIMD, palaiko paveldėto didelio entropijos žymos inherited_high_entropy perdavimą, kad būtų išvengta pakartotinių bandymų.
- Nauda ir saugumo apsaugos: kai suspaudimo rodiklis nesiekia maždaug 3,125 % arba įvestis per maža, automatiškai grįžtama prie Raw; griežtai tikrinami dekompresijos apribojimai ir dekodavimo langas, kad būtų užkirstas kelias dekompresijos bomboms.
- Kooperatyvusis partinis tvarkymas: teikia Sans-I/O asinchroninę partinių operacijų sąsają ir pagal numatytą laiko limitą automatiškai sukelia korutinų funkcijų savanorišką atidavimą.
- Panaikinamų senųjų mechanizmų sąrašas: ankstesnis lz4_frame vis dar atskirai naudojamas moduliuose worker/deploy, kv/format, sql/exec, sql/trigger; po to, kai kiekvienas iš jų savo grafiku perkels jį į tier_codec, jis bus visiškai panaikintas.

## Naudojimo demonstracija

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
