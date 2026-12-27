# tier_codec

Yksiydlinen lukolittomalle tallennusmoottorille tarkoitettu tasoitettu painannuskoodaus- ja -dekoodauskirjasto, jossa on sisäänrakennettu median magic-number-ohitus, FearlessSIMD-entropian pikasirklaus, purkubombin suojaus ja aikaleikkauksen yhteistyöperustainen luovutus.

## Ydinominaisuudet

- Ydinsisäinen tilan uudelleenkäyttö: LocalTierCodec on eksplisiittisesti merkitty ei lähetettäväksi ydinten välillä, ja se pysyvästi uudelleenkäyttää lz4_flex-painannushasutaulua sekä puhtaan Rustin mzstd-koodaus-/dekoodausmoduulin.
- Magic-numeroiden ja korkean entropian pikasirklaus: tunnistaa automaattisesti JPEG-, PNG-, WebP-, MP4-, HEIC-, GZIP- ja ZSTD-tyyppiset jo painatut magic-numerot ja ohittaa ne suoraan; näytteistää suuret syötteet FearlessSIMD:n tilastollisen jakauman avulla ja tukee inherited_high_entropy-liputteen läpäisyä toistuvien tarkistusten välttämiseksi.
- Hyödyt ja turvallisuusraide: jos painantatehokkuus on alle n. 3,125 % tai syöte on liian pieni, palautetaan automaattisesti Raw-muotoon; purkutukiraja ja dekoodausikkuna validoidaan tiukasti purkubombin ehkäisemiseksi.
- Yhteistyöperustainen eräsijoittelu: tarjoaa Sans-I/O -asynkronista eräliittymää, jossa aikabudjettiin perustuen laukaistaan automaattisesti koprogrammin luovutus.
- Vanhojen mekanismien poistolista: alkuperäinen lz4_frame on edelleen itsenäisessä käytössä osissa worker/deploy, kv/format, sql/exec ja sql/trigger, ja se poistetaan kokonaan vasta, kun osat on siirretty tier_codec:iin.

## Käyttöesimerkki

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
