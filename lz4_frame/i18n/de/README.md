# lz4_frame

Adaptiver LZ4-Komprimierungs-Frame-Codec mit IEEE-CRC-32-Integritätsprüfung.

Kurze Nutzlasten und nicht komprimierbare Daten werden im Originalbyteformat ausgegeben; nur wenn das Gesamtvolumen nach der LZ4-Komprimierung kleiner ist, werden Komprimierungs-Frame-Header und Nutzlast geschrieben. Bei Originalnutzlasten, die mit der Frame-Magic beginnen, fügt der Codec automatisch einen unkomprimierten Frame-Header hinzu, um Mehrdeutigkeiten zu beseitigen. Beim Entpacken werden Magic, Version, reservierte Bits, Originallänge, Kompressions-Expansionsverhältnis und CRC-32-Prüfsumme validiert; nicht gekapselte Daten werden direkt per Zero-Copy zurückgegeben.

## Anwendungsbeispiel

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Längere komprimierbare Nutzlasten werden als LZ4-Frames mit CRC32 gekapselt.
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

  // Kurze Nutzlasten werden direkt als Originalbytes zurückgegeben, ohne zusätzlichen Frame-Header.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Originalnutzlasten, die mit FRAME_MAGIC beginnen, werden stets in einen Frame gekapselt, um Mehrdeutigkeiten beim Entpacken zu vermeiden.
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

  // In Hot-Paths werden Ausgabepuffer und Komprimierungs-Zwischenspeicher wiederverwendet.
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

## Schnittstellenbeschreibung

- `Frame::pack_adaptive`: Adaptive Kapselung; kurze Daten und nicht komprimierbare Daten werden unverändert zurückgegeben, Daten mit Frame-Magic-Präfix werden zwangsweise in einen Frame gekapselt.
- `Frame::pack_adaptive_into`: Schreibt in den vom Aufrufer bereitgestellten Ausgabepuffer und verwendet den `scratch`-Zwischenspeicher wieder, um wiederholte Allokationen und das Nullsetzen des Endes zu vermeiden.
- `Frame::unpack`: Validiert und entpackt komprimierte Frames; nicht gekapselte oder unkomprimierte Frames übernehmen den Eingabe-Slice direkt, LZ4-Frames geben nach der Dekomprimierung einen eigenen Byte-Vektor zurück.
- `Frame::unpack_with_max`: Führt die Entpackungsprüfung mit einem benutzerdefinierten Dekomprimierungslimit aus.
- `Frame::is_frame`: Prüft, ob ein Byte-Slice mit `FRAME_MAGIC` beginnt.
- `FrameBody`: Enum für Entpackungsergebnisse mit geliehenem Slice `Borrowed` und eigenem Wert `Owned`.
- `FrameCodec`: Enum der Frame-Header-Kodierungsformate (`None` und `Lz4`) mit den Konvertierungsmethoden `tag` und `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Konstanten für Frame-Magic, Versionsnummer, feste Header-Länge, standardmäßige maximale Dekomprimierungslänge und Komprimierungsschwellwert.
- `Error` und `Result`: Umfassen Fehler wie abgeschnittenen Frame-Header, unbekannte Kodierung, Versionskonflikt, von Null verschiedene reservierte Bits, überschrittene Längengrenze und fehlgeschlagene CRC-32-Prüfung.

## Abhängigkeiten

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
