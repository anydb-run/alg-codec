# lz4_frame

Codificador/descodificador adaptativo de fotogramas de compresión LZ4, con verificación de integridade mediante IEEE CRC-32.

As cargas curtas e os datos non comprimibles prodúcense en forma de bytes orixinais; só se escriben o cabezal e a carga útil do fotograma comprimido cando o tamaño total tras a compresión LZ4 é menor. Cando a carga útil orixinal comeza co marcador máxico de fotograma, o codificador/descodificador engade automaticamente un cabezal de fotograma non comprimido para eliminar a ambigüidade. Na desempaquetaxe compróbanse o marcador máxico, a versión, os bits reservados, a lonxitude orixinal, a relación de compresión/descompresión e a suma de verificación CRC-32; os datos non encapsulados devólvense directamente mediante zero-copy.

## Exemplos de uso

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // As cargas útiles longas e comprimibles encapsúlanse como fotogramas LZ4 con CRC32.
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

  // As cargas curtas devólvense directamente como bytes orixinais, sen engadir ningún cabezal de fotograma.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // As cargas útiles orixinais que comezan con FRAME_MAGIC encapsúlanse sempre nun fotograma para evitar ambigüidades na desempaquetaxe.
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

  // Reutilízanse o búfer de saída e o búfer temporal de compresión nas rutas críticas.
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

## Descrición da interface

- `Frame::pack_adaptive`: encapsulación adaptativa; os datos curtos e os datos non comprimibles devólvense tal cal, mentres que os datos precedidos polo marcador máxico de fotograma obrigan a engadir un fotograma.
- `Frame::pack_adaptive_into`: escribe no búfer de saída proporcionado polo chamador e reutiliza o búfer temporal `scratch`, evitando asignacións repetidas e a limpeza final.
- `Frame::unpack`: valida e desempaqueta fotogramas comprimidos; os datos sen fotograma ou non comprimidos devólvense mediante unha referencia ao fragmento de entrada, mentres que os fotogramas LZ4 descomprimidos devolven un vector de bytes con propiedade.
- `Frame::unpack_with_max`: realiza a validación da desempaquetaxe empregando un límite de descompresión personalizado.
- `Frame::is_frame`: determina se un fragmento de bytes comeza con `FRAME_MAGIC`.
- `FrameBody`: enumeración dos resultados da desempaquetaxe, que inclúe a referencia prestada `Borrowed` e a propiedade `Owned`.
- `FrameCodec`: enumeración dos formatos de codificación do cabezal de fotograma (`None` e `Lz4`), que ofrece os métodos de conversión `tag` e `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: constantes do marcador máxico do formato de fotograma, o número de versión, a lonxitude fixa do cabezal, a lonxitude máxima predeterminada de descompresión e o limiar de compresión.
- `Error` e `Result`: abranguen erros como o recorte do cabezal de fotograma, codificación descoñecida, versión incompatible, bits reservados distintos de cero, lonxitude excedida e fallo na verificación CRC-32.

## Dependencias

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
