# tier_codec

Vrstvená knižnica kompresie a dekompresie pre jednojadrový bezzámkový ukladací engine s integrovaným obídaním mediálnych magických čísel, rýchlym detekovaním vysokej entropie FearlessSIMD, ochranou proti bombám pri dekompresii a kooperatívnym prepúšťaním časových kvant.

## Hlavné vlastnosti

- Stav opätovne využívaný v jadre: LocalTierCodec je explicitne označený ako nezodosielateľný medzi vláknami a permanentne opätovne využíva kompresnú hasheujúcu tabuľku lz4_flex a čistý rustový kódek mzstd.
- Magické čísla a rýchle detekovanie vysokej entropie: automaticky rozpozná už komprimované magické čísla JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD atď. a priamo ich obchádza; pre veľké vstupy vykonáva odber vzoriek pomocou štatistického rozloženia FearlessSIMD, podporuje priamy prenos inherited_high_entropy, aby sa vyhol opakovanému skenovaniu.
- Úžitok a bezpečnostné zábrany: ak úspora po kompresii dosiahne menej ako približne 3,125 % alebo je vstup príliš malý, automaticky sa prechádza na Raw; prísne overuje hornú hranicu dekompresie a dekódovacie okno s cieľom zabrániť bombám pri dekompresii.
- Kooperatívne dávkové plánovanie: poskytuje asynchrónne dávkové rozhranie Sans-I/O, ktoré podľa časového rozpočtu automaticky spúšťa kooperatívne prepustenie.
- Zoznam vyradenia starších mechanizmov: pôvodný lz4_frame je naďalej samostatne používaný modulmi worker/deploy, kv/format, sql/exec, sql/trigger; po ich postupnom presune do tier_codec podľa vlastných harmonogramov bude jednotne vyradený.

## Ukážka použitia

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
