# tier_codec

Nukleo bakarreko blokeorik gabeko biltegiratze-motorrentzako geruzakako konpresio-deskonpresio liburutegia; media-magikoen saihespena, FearlessSIMD entropia-azkar-sailkapena, deskonpresio-bonben aurkako babesa eta denbora-tarteetan elkarrekin baliabideak uztea barne.

## Ezaugarri nagusiak

- Nukleo-barruko egoera-berrerabilerak: LocalTierCodec argi markatzen da harian zehar ezin dela bidali, eta iraunkorrean berrerabiltzen ditu lz4_flex konpresio-hashtaula eta Rust hutsezko mzstd konpresio-deskonpresio-eragilea.
- Magikoak eta entropia-handiko datuen azkar-sailkapena: automatikoki identifikatzen ditu JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD eta bestelako fitxategi konprimatuen magikoak, eta zuzenean saihesten ditu; sarrera handietan laginketa-bidez FearlessSIMD erabiltzen du banaketa estatistikoa neurtzeko, eta inherited_high_entropy transmititzeko aukera ematen du, bilaketa berririk egin ez dadin.
- Eraginkortasuna eta segurtasun-babesneurriz: konpresio-errendimendua 3.125% ingurukoa baino txikiagoa bada edo sarrera txikiegia bada, automatikoki itzultzen da Rawi; gainera, zorrotz egiaztatzen ditu deskonpresio-muga eta dekodifikazio-leihotia, deskonpresio-bonben aurka babesteko.
- Elkarlanketa-eranskidatzea saskiratu: Sans-I/O interfaze asinkrono eta saskiratuko bat eskaintzen du, eta denbora-aurrekontuaren arabera automatikoki pizten du korutinaren baliabide-uztea.
- Mekanismo zaharren erretiratze-zerrenda: jatorrizko lz4_frame oraindik ere worker/deploy, kv/format, sql/exec eta sql/trigger moduluek bereizita erabiltzen dute; gerora, moduluek beren egutegien arabera tier_codec-era migratu ondoren, batera erretiratuko da.

## Erabilera-adibidea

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
