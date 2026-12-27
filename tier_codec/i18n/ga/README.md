# tier_codec

Leabharlann leathchódaithe agus díchódaithe comhbhrúite shraitheach do innill stórála aonchroí gan ghlas, le uimhreacha mágacha meán á seachaint go díreach, le scagadh tapa eantropachta FearlessSIMD, le cosaint in aghaidh bomaí díchódaithe, agus le seachadta comhoibríoch de réir amhslic.

## Príomhghnéithe

- Stát athúsáide laistigh den chroí: sainníonn LocalTierCodec go soiléir nach féidir é a sheoladh thar snáithíní; úsáidtear an tábla hashtach comhbhrúite lz4_flex agus an leathchódaitheoir/díchódaitheoir glan Rust mzstd go buan in aice leis.
- Uimhreacha mágacha agus scagadh tapa ard-eantropachta: aithníonn sé go huathoibríoch uimhreacha mágacha comhad comhbhrúite mar JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD agus téann sé thar iad go díreach; déanann sé sampláil ar ionchuir mhóra ag baint úsáide as an dáileadh staitistiúil FearlessSIMD; tacaíonn sé le inherited_high_entropy a phasáil chuig chéile chun athdheiseacht a sheachaint.
- Sochair agus sábháilteacht: má tá an cóimheas comhbhrúite faoi bhun thart ar 3.125% nó má tá an t-ionchur ró-bheag, téann sé ar ais go Raw go huathoibríoch; deimhniú docht ar uasteorainn an díchódaithe agus ar an bhfuinneog dhíchódaithe chun bomaí díchódaithe a chosc.
- Socrú comhoibríoch ar bhonn baile: soláthraíonn sé comhéadan asiontrach baile Sans-I/O, agus spreagann sé seachadta córaíochtaí go huathoibríoch de réir buiséid ama.
- Liosta seanghnéithe atá á gcur as feidhm: úsáideann worker/deploy, kv/format, sql/exec agus sql/trigger fós an sean-lz4_frame go neamhspleách; cuirfear as feidhm go hiomlán nuair a bheidh gach ceann acu aistrithe chuig tier_codec de réir a chéile.

## Léirithe úsáide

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
