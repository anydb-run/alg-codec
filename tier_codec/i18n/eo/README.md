# tier_codec

Etaga kompres-kodekodila biblioteko por unukerna senŝlosa magaziga motoro, kun enkonstruita preterpaso de mediaj maginombroj, rapida entropia preselekto per FearlessSIMD, protekto kontraŭ dekompres-bomboj kaj kunlabora rezigno laŭ tempofragmentoj.

## Ĉefaj trajtoj

- Stato-reuzado ene de la kerno: LocalTierCodec estas eksplicite markita kiel ne sendebla inter fadenaroj, kaj permanente reuzas la kompres-haŝtabelon de lz4_flex kaj la puran Rust-lingvan mzstd-kodekodilon.
- Maginombroj kaj rapide preselekto de alta entropio: aŭtomate rekonas la jam komprimajn maginombrojn de JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD kaj aliaj formatoj kaj rekte ilin preterpasas; por grandaj enigaĵoj prelevas specimenojn per FearlessSIMD por statistika distribuo; subtenas la transdonon de inherited_high_entropy por eviti ripetajn esplorojn.
- Profito kaj sekurecaj gardrajloj: kiam la kompresproporcio estas malpli ol proksimume 3.125% aŭ la enigaĵo estas tro malgranda, aŭtomate revenas al Raw; strikte kontrolas la supran limon de dekompresado kaj la dekodan fenestron por preventi dekompres-bombojn.
- Kunlabora amasa planado: provizas Sans-I/O asinkan amasan interfacon, kiu aŭtomate ekigas la rezignon de korojinoj laŭ la tempbudĝeto.
- Listo de retirataj malnovaj mekanismoj: la originala lz4_frame ankoraŭ estas sendepende uzata de worker/deploy, kv/format, sql/exec, sql/trigger; ĝi estos unue retirita post kiam ĉiu el ili laŭ sia propra horaro transiros al tier_codec.

## Ekzemplo de uzo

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
