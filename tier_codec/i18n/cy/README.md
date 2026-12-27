# tier_codec

Llyfrgell codiad a dadgodiad cywasgedig haenedig ar gyfer innedd stori un-gronyn heb glo, gyda pasio o gwmpas rhifau hud cyfryngau, sgrinio cyflym entropi FearlessSIMD, amddiffyniad bomiau dadgywasgu a throedi cydweithredol lluosymau amser.

## Nodweddion craidd

- Ail-ddefnyddio cyflwr o fewn y craidd: nodir LocalTierCodec yn benodol fel na ellir ei anfon rhwng hwlithiau, gan aros yn barhaus i ail-ddefnyddio tabl hash cywasgu lz4_flex a chyfeiriwr a dadgyfeirydd mzstd Rust pur.
- Rhifau hud a sgrinio cyflym entropi uchel: adnabod yn awtomatig rhifau hud wedi'u cywasgu fel JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD a phasio o gwmpas yn uniongyrchol; defnyddio samplu dosbarthiad FearlessSIMD ar gyfer mewnbwn blociau mawr, a chefnogi trosglwyddo inherited_high_entropy i osgoi archwilio gwrthrychol.
- Elw a rhwystrau diogelwch: os yw'r gyfradd cywasgu yn llai na thua 3.125% neu os yw'r mewnbwn yn rhy bach, dychwelyd yn awtomatig i Raw; gwirio'n ddofn y terfyn uchaf dadgywasgu a'r ffenestr dadgodi i atal bomiau dadgywasgu.
- Trefnu swmpol cydweithredol: darparu rhyngwyneb swmpol asyncron Sans-I/O, gan sbarduno gwanio corutin yn awtomatig yn ôl y gyllideb amser.
- Rhestr gollyngu mecanyddiau hynafol: mae'r lz4_frame gwreiddiol yn dal i gael ei ddefnyddio'n annibynnol gan worker/deploy, kv/format, sql/exec a sql/trigger; ar ôl i'w symud i tier_codec yn ôl eu hamserlen eu hunain, caiff ei gollangu yn unedig.

## Dangosiad defnydd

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
