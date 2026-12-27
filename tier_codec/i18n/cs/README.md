# tier_codec

Vrstvená kompresní a dekompresní knihovna pro jednosouřadnicový bezúzemkový úložný stroj, integrující obcházení mediálních magic number, rychlý odhad entropie pomocí FearlessSIMD, ochranu před dekompresečními bombami a kooperativní uvolňování časových plátků.

## Klíčové vlastnosti

- Opakované využití stavu uvnitř jádra: LocalTierCodec je explicitně označen jako nepřenositelný mezi vlákny a trvale znovu využívá kompresní hashovací tabulku lz4_flex i čistě rustový kodek mzstd.
- Magic number a rychlý odhad vysoké entropie: automaticky rozpoznává již komprimované magic number (JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD apod.) a přímo je obchází; u velkých vstupů provádí vzorkování statistického rozdělení pomocí FearlessSIMD a podporuje přímé přenesení inherited_high_entropy, aby se předešlo opakovanému průzkumu.
- Úspory a bezpečnostní zábrany: při kompresním poměru nižším než přibližně 3,125 % nebo příliš malém vstupu se automaticky přechází na Raw; přísně ověřuje horní mez dekomprese a dekódovací okno, aby zabránilo dekompresečním bombám.
- Kooperativní dávkové plánování: poskytuje asynchronní dávkové rozhraní Sans-I/O a podle časového rozpočtu automaticky spouští yield spoluprocí.
- Seznam vyřazovaných starších mechanismů: původní lz4_frame nadále samostatně využívají worker/deploy, kv/format, sql/exec a sql/trigger; po jejich následném přesunu do tier_codec podle vlastního harmonogramu bude jednotně vyřazen.

## Ukázka použití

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
