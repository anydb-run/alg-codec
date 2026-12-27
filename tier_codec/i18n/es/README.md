# tier_codec

Biblioteca de codificación/decodificación con compresión multinivel para motores de almacenamiento sin bloqueo de un solo núcleo, con bypass integrado de magic numbers multimedia, detección rápida de entropía con FearlessSIMD, protección contra bombas de descompresión y cesión cooperativa de cuantas de tiempo.

## Características principales

- Reutilización de estado dentro del núcleo: LocalTierCodec se marca explícitamente como no enviable entre hilos y reutiliza de forma persistente la tabla de hash de compresión de lz4_flex y el codificador/decodificador mzstd en Rust puro.
- Magic numbers y detección rápida de alta entropía: identifica automáticamente los magic numbers de formatos ya comprimidos como JPEG, PNG, WebP, MP4, HEIC, GZIP y ZSTD y los omite directamente; para bloques grandes de entrada, muestrea la distribución estadística mediante FearlessSIMD y permite la transmisión transparente de inherited_high_entropy para evitar nuevas detecciones.
- Beneficios y salvaguardas: si la tasa de compresión es inferior a aproximadamente el 3,125 % o la entrada es demasiado pequeña, se vuelve automáticamente a Raw; se valida estrictamente el límite de descompresión y la ventana de decodificación para prevenir bombas de descompresión.
- Programación por lotes cooperativa: proporciona una interfaz asíncrona de procesamiento por lotes Sans-I/O que, según el presupuesto de tiempo, activa automáticamente la cesión de control de la corrutina.
- Lista de mecanismos obsoletos: el antiguo lz4_frame sigue siendo utilizado de forma independiente por worker/deploy, kv/format, sql/exec y sql/trigger; se retirará de forma unificada una vez que cada uno lo migre a tier_codec según su propio calendario.

## Ejemplo de uso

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
