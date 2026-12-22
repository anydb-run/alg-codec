# lz4_frame

Adaptacyjny kodek ramek kompresji LZ4 z kontrolą integralności IEEE CRC-32.

Krótkie ładunki i dane niekompresowalne są wyprowadzane w postaci surowych bajtów; nagłówek i ładunek skompresowanej ramki są zapisywane tylko wtedy, gdy całkowity rozmiar po kompresji LZ4 jest mniejszy. W przypadku surowego ładunku rozpoczynającego się od magicznej liczby ramki kodek automatycznie dodaje nagłówek ramki nieskompresowanej, aby wyeliminować niejednoznaczność. Podczas rozpakowywania weryfikowane są magiczna liczba, wersja, bity zarezerwowane, długość oryginalna, współczynnik rozwinięcia kompresji oraz suma kontrolna CRC-32; dane nieopakowane są zwracane bezpośrednio przez współdzielenie pamięci (zero-copy).

## Przykład użycia

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Dłuższe ładunki podlegające kompresji zostaną opakowane w ramkę LZ4 z CRC32.
  let raw = vec![7u8; 64 * 1024];
  let packed = Frame::pack_adaptive(&raw)?;
  println!(
    "compressible: raw={} B, packed={} B, framed={}",
    raw.len(),
    packed.len(),
    Frame::is_frame(&packed)
  );

  match Frame::unpack(&packed)? {
    FrameBody::Owned(decoded) => println!("unpacked owned len={}", decoded.len()),
    FrameBody::Borrowed(slice) => println!("unpacked borrowed len={}", slice.len()),
  }

  // Krótkie ładunki są zwracane bezpośrednio jako surowe bajty, bez dodatkowego opakowania w nagłówek ramki.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Surowy ładunek rozpoczynający się od FRAME_MAGIC jest zawsze opakowywany w ramkę, aby zapobiec niejednoznaczności rozpakowywania.
  let mut prefixed = FRAME_MAGIC.to_vec();
  prefixed.extend_from_slice(b"-raw-body");
  let prefixed_packed = Frame::pack_adaptive(&prefixed)?;
  let body = Frame::unpack(&prefixed_packed)?;
  println!(
    "magic-prefixed: raw={} B, packed={} B, match={}",
    prefixed.len(),
    prefixed_packed.len(),
    body.as_ref() == prefixed.as_slice()
  );

  // W ścieżkach krytycznych ponownie wykorzystywane są bufor wyjściowy i bufor tymczasowy kompresji.
  let mut out = Vec::new();
  let mut scratch = Vec::new();
  for byte in [1u8, 2, 3] {
    let batch = vec![byte; 4096];
    Frame::pack_adaptive_into(&batch, &mut out, &mut scratch)?;
    let unpacked = Frame::unpack(&out)?;
    println!(
      "reused batch={byte}: packed={} B, decoded={} B",
      out.len(),
      unpacked.as_ref().len()
    );
  }

  Ok(())
}
```

## Opis interfejsu

- `Frame::pack_adaptive`: adaptacyjne opakowywanie; krótkie dane i dane niekompresowalne są zwracane bez zmian, a dane z prefiksem magicznej liczby ramki są przymusowo opakowywane w ramkę.
- `Frame::pack_adaptive_into`: zapisuje do bufora wyjściowego dostarczonego przez wywołującego i ponownie wykorzystuje bufor tymczasowy `scratch`, unikając wielokrotnych alokacji i zerowania końcowej części.
- `Frame::unpack`: weryfikuje i rozpakowuje skompresowaną ramkę; ramki nieopakowane lub nieskompresowane zwracają bezpośrednio wycinek wejściowy, a po dekompresji ramki LZ4 zwracany jest wektor bajtów z prawem własności.
- `Frame::unpack_with_max`: wykonuje weryfikację rozpakowywania z niestandardowym limitem dekompresji.
- `Frame::is_frame`: sprawdza, czy wycinek bajtów rozpoczyna się od `FRAME_MAGIC`.
- `FrameBody`: wyliczenie wyników rozpakowywania, zawierające pożyczony wycinek `Borrowed` i dane z prawem własności `Owned`.
- `FrameCodec`: wyliczenie formatów kodowania nagłówka ramki (`None` i `Lz4`), udostępniające metody konwersji `tag` i `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: stałe magicznej liczby formatu ramki, numeru wersji, stałej długości nagłówka, domyślnej maksymalnej długości dekompresji i progu kompresji.
- `Error` i `Result`: obejmują błędy takie jak obcięty nagłówek ramki, nieznane kodowanie, niezgodność wersji, niezerowe bity zarezerwowane, przekroczenie limitu długości oraz niepowodzenie weryfikacji CRC-32.

## Zależności

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
