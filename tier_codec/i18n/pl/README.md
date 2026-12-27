# tier_codec

Warstwowa biblioteka kodeka kompresyjnego dla bezzamkowego silnika magazynowego jednego rdzenia; w standardzie: omijanie znaków magicznych mediów, szybki przesiew entropii FearlessSIMD, ochrona przed bombą dekompresji i współdzielone oddawanie czału czasowego.

## Główne cechy

- Stan reużytkowany w ramach rdzenia: LocalTierCodec jest wyraźnie oznaczony jako nieprzenoszalny między wątkami; trwale reużyta tablica hasz kompresji lz4_flex oraz kodek mzstd w czystym Rucie.
- Znaki magiczne i szybki przesiew wysokiej entropii: automatyczne rozpoznawanie znaków magicznych skompresowanych formatów (JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD) z bezpośrednim omijaniem; próbkowanie dużych wejść z użyciem rozkładu statystycznego FearlessSIMD; wsparcie dla przekazywania inherited_high_entropy w celu uniknięcia ponownego wykrywania.
- Korzyści i zabezpieczenia: automatyczne cofnięcie do Raw, gdy stopień kompresji jest niższy niż ok. 3,125% lub wejście jest zbyt małe; ścisła walidacja limitu dekompresji i okna dekodowania w celu zapobiegania bombom dekompresji.
- Współdzielone harmonizowanie wskaźników: asynchroniczny interfejs wskaźników Sans-I/O, automatycznie wywołujący użycie współbieżne (yield) we współdzielonym (coroutine) w oparciu o budżet czasowy.
- Lista mechanizmów wycofanych: dotychczasowy lz4_frame jest nadal używany niezależnie przez moduły worker/deploy, kv/format, sql/exec, sql/trigger; wycofanie nastąpi zbiorczo po kolejnych planowanych migracjach do tier_codec.

## Przykład użycia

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
