# lz4_frame

Adaptīvs LZ4 kompresijas kadru kodētājs un dekodētājs ar IEEE CRC-32 integritātes pārbaudi.

Īsas slodzes un nesaspiestie dati tiek izvadīti oriģinālajā baitu formātā; kompresijas kadra galvene un slodze tiek ierakstītas tikai tad, ja LZ4 saspiestais kopējais apjoms ir mazāks. Ja oriģinālā slodze sākas ar kadra maģisko skaitli, kodētājs automātiski pievieno nesaspiesta kadra galveni, lai novērstu divdomību. Dekodēšanas laikā tiek pārbaudīti maģiskais skaitlis, versija, rezervētie biti, oriģinālais garums, kompresijas un dekompresijas attiecība un CRC-32 kontrolsumma; neiekapsulētie dati tiek tieši atgriezti, izmantojot null-copy.

## Lietošanas piemērs

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Garāka saspiestama slodze tiek iekapsulēta LZ4 kadra formātā ar CRC32.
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

  // Īsa slodze tiek atgriezta tieši kā oriģinālie baiti, bez papildu kadra galvenes.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Oriģinālā slodze, kas sākas ar FRAME_MAGIC, vienmēr tiek iekapsulēta kadra formātā, lai izvairītos no dekodēšanas divdomības.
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

  // Karstajā izpildes ceļā tiek atkārtoti izmantoti izvades buferis un kompresijas pagaidu buferis.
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

## Saskarnes apraksts

- `Frame::pack_adaptive`: adaptīva iekapsulēšana; īsi dati un nesaspiesti dati tiek atgriezti nemainīti, bet dati ar kadra maģiskā skaitļa prefiksu obligāti tiek pievienoti kadram.
- `Frame::pack_adaptive_into`: raksta izsaukēja nodrošinātajā izvades buferī un atkārtoti izmanto `scratch` pagaidu buferi, lai izvairītos no atkārtotas atvēlēšanas un pēdējo baitu nullēšanas.
- `Frame::unpack`: pārbauda un dekodē kompresijas kadru; bez kadra pievienotus vai nesaspiestus kadrus atgriež, izmantojot ieejas šķēli, savukārt LZ4 dekompresijas rezultātu atgriež ar pilnām tiesībām uz baitu vektoru.
- `Frame::unpack_with_max`: veic dekodēšanas pārbaudi, izmantojot lietotāja norādītu dekompresijas maksimālo robežu.
- `Frame::is_frame`: nosaka, vai baitu šķēle sākas ar `FRAME_MAGIC`.
- `FrameBody`: dekodēšanas rezultāta enumerācija, kas ietver šķēles aizguvumu `Borrowed` un pilnas tiesības `Owned`.
- `FrameCodec`: kadra galvenes kodēšanas formāta enumerācija (`None` un `Lz4`), kas nodrošina `tag` un `from_tag` pārveidošanas metodes.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: kadra formāta maģiskais skaitlis, versijas numurs, fiksētās galvenes garums, noklusējuma maksimālais dekompresijas garums un kompresijas sliekšņa konstantes.
- `Error` un `Result`: aptver tādus kļūdu gadījumus kā apgriezta kadra galvene, nezināms kodējums, versiju neatbilstība, rezervētie biti, kas nav nulle, garuma pārsniegums un CRC-32 pārbaudes neveiksme.

## Atkarības

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
