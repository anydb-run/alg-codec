# lz4_frame

Codificatore/decodificatore di frame di compressione LZ4 adattivo, con verifica di integrità IEEE CRC-32.

I carichi utili brevi e i dati non comprimibili vengono restituiti in forma di byte grezzi; l'intestazione e il payload del frame compresso vengono scritti solo se la dimensione complessiva dopo la compressione LZ4 risulta inferiore. Per i carichi utili grezzi che iniziano con il magic number di un frame, il codificatore/decodificatore aggiunge automaticamente un'intestazione di frame non compresso per eliminare ogni ambiguità. Durante lo smistamento vengono verificati il magic number, la versione, i bit riservati, la lunghezza originale, il rapporto di espansione della compressione e la somma di controllo CRC-32; i dati non incapsulati vengono invece restituiti direttamente tramite zero-copy.

## Esempio di utilizzo

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // I carichi utili lunghi e comprimibili vengono incapsulati in frame LZ4 con CRC32.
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

  // I carichi utili brevi vengono restituiti direttamente come byte grezzi, senza alcuna intestazione di frame aggiuntiva.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // I carichi utili grezzi che iniziano con FRAME_MAGIC vengono sempre incapsulati in un frame, per evitare ambiguità durante lo smistamento.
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

  // Nei percorsi ad alta frequenza, vengono riutilizzati il buffer di output e il buffer temporaneo di compressione.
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

## Descrizione delle interfacce

- `Frame::pack_adaptive`: incapsulamento adattivo; i dati brevi e non comprimibili vengono restituiti così come sono, mentre i dati preceduti dal magic number del frame vengono obbligatoriamente aggiunti a un frame.
- `Frame::pack_adaptive_into`: scrive nel buffer di output fornito dal chiamante e riutilizza il buffer temporaneo `scratch`, evitando allocazioni ripetute e la pulizia finale.
- `Frame::unpack`: verifica e smista i frame compressi; per i frame non aggiunti o non compressi restituisce direttamente uno slice in prestito, mentre per i frame LZ4 restituisce un vettore di byte proprietario dopo la decompressione.
- `Frame::unpack_with_max`: esegue la verifica dello smistamento utilizzando un limite di decompressione personalizzato.
- `Frame::is_frame`: determina se uno slice di byte inizia con `FRAME_MAGIC`.
- `FrameBody`: enum dei risultati dello smistamento, che include `Borrowed` (slice in prestito) e `Owned` (proprietà esclusiva).
- `FrameCodec`: enum del formato di codifica dell'intestazione del frame (`None` e `Lz4`), con metodi di conversione `tag` e `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: costanti per il magic number del formato del frame, la versione, la lunghezza fissa dell'intestazione, la lunghezza massima di decompressione predefinita e la soglia di compressione.
- `Error` e `Result`: gestiscono errori quali troncamento dell'intestazione del frame, codifica sconosciuta, versione non corrispondente, bit riservati non nulli, superamento del limite di lunghezza e fallimento della verifica CRC-32.

## Dipendenze

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
