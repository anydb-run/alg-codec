# tier_codec

Többrétegű tömörítő- és dekódolókönyvtár egymagos, zárolásmentes tárolómotorokhoz, beépített médiamágikus szám bypass-szal, FearlessSIMD-alapú entrópia-gyors-szűréssel, dekódolási bomba elleni védelemmel és időszelet-alapú kooperatív átengedéssel.

## Főbb jellemzők

- Kernelbeli állapot-újrafelhasználás: A LocalTierCodec kifejezetten megjelöli, hogy nem küldhető át szálon, és folyamatosan újrahasználja az lz4_flex tömörítő hash-tábláját, valamint a tisztán Rust-ban írt mzstd tömörítő- és dekódolóját.
- Mágikus szám és nagy entrópiájú gyors szűrés: Automatikusan felismeri és közvetlenül bypass-olja az olyan már tömörített mágikus számokat, mint a JPEG, PNG, WebP, MP4, HEIC, GZIP és ZSTD; nagy bemeneteknél mintavételezéssel alkalmaz FearlessSIMD-alapú statisztikus eloszlást, és támogatja az inherited_high_entropy áttételt az ismételt vizsgálatok elkerülésére.
- Eredményesség és biztonsági korlátok: Amennyiben a tömörítési arány kevesebb, mint 3.125%, vagy a bemenet túl kicsi, automatikusan visszatér a Raw módra; szigorúan ellenőrzi a dekódolási felső határt és a dekódolási ablakot a dekódolási bombák megelőzésére.
- Kooperatív kötegelt ütemezés: Sans-I/O aszinkron kötegelt interfészt kínál, amely az időkeret alapján automatikusan kiváltja a korutinok átengedését.
- Régi mechanizmusok kivonási listája: A meglévő lz4_frame továbbra is önállóan használatos a worker/deploy, kv/format, sql/exec és sql/trigger modulokban; miután ezek a saját ütemezésük szerint átkerülnek a tier_codec modulba, egységesen kivonják őket.

## Használati példa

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
