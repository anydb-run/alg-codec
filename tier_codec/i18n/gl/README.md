# tier_codec

Biblioteca de codificación/decodificación con compresión por capas para motores de almacenamiento mononúcleo sen bloqueos, con paso directo de identificadores de formato multimedia, selección rápida de entropía con FearlessSIMD, protección contra bombas de descompresión e cesión cooperativa por cuña temporal.

## Características principais

- Reutilización do estado no núcleo: LocalTierCodec indícase explicitamente como non enviable entre fíos, e reutiliza de forma permanente a táboa de hash de compresión de lz4_flex e o codificador/decodificador mzstd en Rust puro.
- Identificadores de formato e selección rápida de alta entropía: identifica automaticamente e omite directamente os identificadores de formatos xa comprimidos como JPEG, PNG, WebP, MP4, HEIC, GZIP e ZSTD; para entradas grandes, realiza un muestreo mediante FearlessSIMD para analizar a distribución estatística, e permite transmitir inherited_high_entropy para evitar novas deteccións.
- Beneficios e salvagardas: se a mellora da compresión é inferior a arredor do 3,125 % ou a entrada é demasiado pequena, volve automaticamente a Raw; comproba rigorosamente os límites de descompresión e a xanela de decodificación para evitar bombas de descompresión.
- Programación cooperativa por lotes: ofrece unha interface asíncrona Sans-I/O para procesamento por lotes e activa automaticamente a cesión de control entre corutinas segundo o orzamento temporal.
- Lista de mecanismos obsoletos: o antigo lz4_frame segue a ser empregado de forma independente por worker/deploy, kv/format, sql/exec e sql/trigger; unha vez que cada compoñente o migre a tier_codec segundo o seu propio calendario, será retirado de maneira unificada.

## Exemplo de uso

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
