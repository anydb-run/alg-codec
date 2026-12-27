# tier_codec

Bibliotekë shtresore kompresim/dekomprim për motorin e ruajtjes pa kyçje me një bërthamë, me anashkalim të numrave magjikë të mediave, filtrim të shpejtë entropik me FearlessSIMD, mbrojtje kundër bombave të dekomprimimit dhe lëshim bashkëpunues sipas copëve kohor.

## Karakteristikat kryesore

- Ripërdorim i gjendjes brenda bërthamës: LocalTierCodec shënohet qartësisht si i papërshtatshëm për dërgim ndërmjet thread-eve, ripërdor vazhdimisht tabelën e hekurit të kompresimit të lz4_flex si dhe koduesit/dekoduesit e pastër Rust mzstd.
- Filtrim i shpejtë i numrave magjikë dhe i entropisë së lartë: njeh automatikisht numrat magjikë të formateve të kompresuara si JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD dhe i anashkalon drejtpërdrejt; për blloqet e mëdha të hyrjeve përdor FearlessSIMD për analizë statistikore të shpërndarjes, mbështet përcjelljen transparente të inherited_high_entropy për të shmangur zbulim të përsëritur.
- Përfitime dhe masa sigurie: kur norma e kompresimit është më e ulët se rreth 3.125% ose kur hyrja është shumë e vogël, kthehet automatikisht te Raw; kontrollon rreptësisht kufirin e dekomprimimit dhe dritaren e dekodimit për të parandaluar bombat e dekomprimimit.
- Orkestrim bashkëpunues në grupe: ofron ndërfaqe asinkrone grupe Sans-I/O, nxit automatikisht lëshimin e korutinave sipas buxhetit kohor.
- Lista e terheqjes së mekanizmave të vjetër: lz4_frame i mëparshëm vazhdon të përdoret veçmas nga worker/deploy, kv/format, sql/exec dhe sql/trigger; pasi secili prej tyre të planifikojë kalimin te tier_codec, tërheqja do të bëhet në mënyrë të bashkuar.

## Demonstrim i përdorimit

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
