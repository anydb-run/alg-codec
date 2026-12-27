# tier_codec

Višeslojna kodno-dekoderska knjižnica za kompresiju za pohrani bez zaključavanja s jednom jezgrom, s ugrađenim zaobilaznim putem za medijske potpisne oznake, brzim odabirom entropije pomoću FearlessSIMD-a, zaštitom od bombaških napada dekompresije i kooperativnim ustupanjem vremenskih dijelova.

## Ključne značajke

- Ponovna uporaba stanja unutar jezgre: LocalTierCodec izričito je označen kao nedostupan za prijenos između niti te trajno ponovno koristi lz4_flex tablicu hashiranja za kompresiju i mzstd kodek za kodiranje i dekodiranje u čistom Rustu.
- Potpisne oznake i brzi odabir visoke entropije: automatski prepoznaje već komprimirane potpisne oznake poput JPEG-a, PNG-a, WebP-a, MP4-a, HEIC-a, GZIP-a i ZSTD-a te ih izravno zaobilazi; za velike ulazne blokove uzorkuje statističku raspodjelu pomoću FearlessSIMD-a te podržava proziran prijenos inherited_high_entropy kako bi se izbjeglo ponovno ispitivanje.
- Korist i sigurnosne ograde: ako stopa kompresije nije barem približno 3,125 % ili je ulaz premalen, automatski se vraća na Raw; strogo se provjeravaju gornje granice dekompresije i prozor dekodiranja kako bi se spriječili napadi bombaške dekompresije.
- Kooperativno grupno raspoređivanje: pruža asinkroni grupni interfejs Sans-I/O koji prema vremenskom budžetu automatski pokreće ustupanje korutina.
- Popis povlačenja starih mehanizama: postojeći lz4_frame i dalje ga zasebno koriste worker/deploy, kv/format, sql/exec i sql/trigger; nakon što ga svaki od njih naknadno premjesti u tier_codec prema vlastitom rasporedu, bit će ujednačeno povučen.

## Primjer uporabe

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
