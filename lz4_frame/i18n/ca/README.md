# lz4_frame

Codificador/descodificador adaptatiu de trames de compressió LZ4, amb verificació d'integritat IEEE CRC-32.

Les càrregues curtes i les dades incompressibles es mostren en format de bytes originals; només quan la mida total després de la compressió LZ4 sigui menor s'escriuen l'encapçalament de la trama comprimida i la càrrega útil. Per a les càrregues originals que comencin pel màgic de trama, el codificador/descodificador hi afegeix automàticament un encapçalament no comprimit per eliminar l'ambigüitat. Durant el desempaquetatge es verifiquen el màgic, la versió, els bits reservats, la longitud original, la relació d'expansió de compressió i la suma de verificació CRC-32; les dades no empaquetades es retornen directament mitjançant zero-copy.

## Exemple d'ús

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Les càrregues llargues i compressibles s'empaqueten com a trames LZ4 amb CRC32.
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

  // Les càrregues curtes es retornen directament com a bytes originals, sense afegir un encapçalament de trama addicional.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Les càrregues originals que comencin per FRAME_MAGIC sempre s'empaqueten en una trama per evitar ambigüitats en el desempaquetatge.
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

  // En els camins crítics, es reutilitzen el búfer de sortida i el búfer provisional de compressió.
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

## Descripció de la interfície

- `Frame::pack_adaptive`: empaquetatge adaptatiu; les dades curtes i les incompressibles es retornen tal qual, mentre que les dades amb el prefix del màgic de trama s'empaqueten obligatòriament en una trama.
- `Frame::pack_adaptive_into`: escriu en el búfer de sortida proporcionat pel cridant i reutilitza el búfer provisional `scratch` per evitar assignacions repetides i esborraments de cua.
- `Frame::unpack`: valida i desempaqueta trames comprimides; les trames sense encapçalament o no comprimides retornen directament una referència al fragment d'entrada, mentre que les trames LZ4 descomprimides retornen un vector de bytes amb propietat.
- `Frame::unpack_with_max`: executa la validació del desempaquetatge utilitzant un límit màxim de descompressió personalitzat.
- `Frame::is_frame`: determina si un fragment de bytes comença per `FRAME_MAGIC`.
- `FrameBody`: enumeració dels resultats del desempaquetatge, que inclou el fragment prestat `Borrowed` i el propi `Owned`.
- `FrameCodec`: enumeració dels formats d'encodificació de l'encapçalament de trama (`None` i `Lz4`), amb mètodes de conversió `tag` i `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: constants del màgic del format de trama, el número de versió, la longitud fixa de l'encapçalament, la longitud màxima predeterminada de descompressió i el llindar de compressió.
- `Error` i `Result`: cobreixen errors com ara encapçalament de trama truncat, codificació desconeguda, versió no compatible, bits reservats no nuls, longitud excés i fallada de la verificació CRC-32.

## Dependències

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
