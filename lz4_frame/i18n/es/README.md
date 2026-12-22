# lz4_frame

Codificador y decodificador de tramas de compresión LZ4 adaptativo, con verificación de integridad CRC-32 de IEEE.

Las cargas útiles cortas y los datos no comprimibles se devuelven en forma de bytes originales; solo cuando el tamaño total tras la compresión LZ4 es menor se escriben el encabezado y la carga útil de la trama comprimida. Para las cargas útiles originales que comienzan con el número mágico de trama, el codificador y decodificador añaden automáticamente un encabezado de trama sin comprimir para eliminar la ambigüedad. Al desempaquetar se verifican el número mágico, la versión, los bits reservados, la longitud original, la relación de expansión de la compresión y la suma de verificación CRC-32; los datos no encapsulados se devuelven directamente mediante préstamo zero-copy.

## Ejemplos de uso

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Las cargas útiles largas y compresibles se encapsulan como tramas LZ4 con CRC32.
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

  // Las cargas útiles cortas se devuelven directamente como bytes originales, sin encapsular un encabezado adicional.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Las cargas útiles originales que comienzan con FRAME_MAGIC siempre se encapsulan en una trama para evitar ambigüedades al desempaquetar.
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

  // En las rutas críticas se reutilizan el búfer de salida y el búfer temporal de compresión.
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

## Descripción de la interfaz

- `Frame::pack_adaptive`: encapsulado adaptativo; los datos cortos y no comprimibles se devuelven tal cual, y los datos con prefijo de número mágico de trama se fuerzan a añadir trama.
- `Frame::pack_adaptive_into`: escribe en el búfer de salida proporcionado por el llamador y reutiliza el búfer temporal `scratch`, evitando asignaciones repetidas y el llenado de ceros al final.
- `Frame::unpack`: valida y desempaqueta tramas comprimidas; las tramas sin añadir o sin comprimir devuelven directamente una referencia al segmento de entrada, y las tramas LZ4 devuelven, tras la descompresión, un vector de bytes con propiedad propia.
- `Frame::unpack_with_max`: realiza la validación del desempaquetado con un límite de descompresión personalizado.
- `Frame::is_frame`: determina si el segmento de bytes comienza con `FRAME_MAGIC`.
- `FrameBody`: enumeración del resultado del desempaquetado, que incluye el segmento prestado `Borrowed` y la variante con propiedad `Owned`.
- `FrameCodec`: enumeración del formato de codificación del encabezado de trama (`None` y `Lz4`), que proporciona los métodos de conversión `tag` y `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: constantes del número mágico del formato de trama, la versión, la longitud fija del encabezado, la longitud máxima predeterminada de descompresión y el umbral de compresión.
- `Error` y `Result`: abarcan errores como encabezado de trama truncado, codificación desconocida, versión incompatible, bits reservados distintos de cero, longitud excedida y fallo de verificación CRC-32.

## Dependencias

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
