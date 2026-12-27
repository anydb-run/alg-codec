# tier_codec

Üksikärnelise lukketa salvestusmootori jaoks mõeldud kihtitud kokkupressimise kodeerimise/dekodeerimise raamatukogu, milles on sisse ehitatud meedia maagiaarvude möödujuhtimine, FearlessSIMD entroopia kiirekuju, dekompressiooniplahvuste kaitse ja ajalõiku põhine koostööline luhtumine.

## Põhiomadused

- Kärne sees taaskasutatav olek: LocalTierCodec on selgelt tähistatud kui lõpetele saatamatu; püsivat taaskasutamist rakendatakse lz4_flex kokkupressimise ritsutabelil ja puhtalt Rusti põhineval mzstd kodeerijal/dekodeerijal.
- Maagiaarvud ja kõrgentroopia kiirekuju: tuvastab automaatselt JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD jt juba kokkupressitud maagiaarvud ja suunab need otse mööda; suurte sisendite puhul proovide põhjal rakendatakse FearlessSIMD statistilist jaotust; toetab inherited_high_entropy läbisaatmist korduvate uuringute vältimiseks.
- Tulu ja ohutuskaitse: kui kokkupressimissuhtarv on alla ligikaudu 3,125% või sisend on liiga väike, lülitatakse automaatselt üle Raw-formaatile; dekompressiooni ülempiiri ja dekodeerimise akna ranget kontrolli viiakse läbi dekompressiooniplahvuste vältimiseks.
- Koostööline partiide ajastus: pakub Sans-I/O asünkroonset partiiliidest, mis ajapüstituse põhjal automaatselt käivitab korrute luhtumist.
- Vanade mehhanismide väljavalimise loetelu: algne lz4_frame on endiselt sõltumatult kasutusel komponentides worker/deploy, kv/format, sql/exec, sql/trigger; pärast igaühe kohese ajakava järgi tier_codeci üleminekut viiakse need kõik ühtlaselt välja.

## Kasutuse näide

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
