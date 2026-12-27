# tier_codec

Biblioteca de codificação/decodificação com compressão em camadas para motores de armazenamento sem bloqueio e de núcleo único, com bypass de magic numbers de mídia, triagem rápida de entropia com FearlessSIMD, proteção contra bombas de descompressão e cooperação por cedência de fatias de tempo.

## Recursos principais

- Reutilização de estado no núcleo: o LocalTierCodec é explicitamente marcado como não compartilhável entre threads, mantendo em uso persistente as tabelas de hash de compressão do lz4_flex e os codificadores/decodificadores mzstd em Rust puro.
- Magic numbers e triagem rápida de alta entropia: identifica automaticamente magic numbers de dados já comprimidos, como JPEG, PNG, WebP, MP4, HEIC, GZIP e ZSTD, e os contorna diretamente; para grandes blocos de entrada, realiza amostragem com estatísticas do FearlessSIMD e suporta a propagação de inherited_high_entropy para evitar detecções redundantes.
- Benefícios e salvaguardas: se a taxa de compressão for inferior a cerca de 3,125% ou a entrada for muito pequena, reverte automaticamente para Raw; valida rigorosamente os limites de descompressão e a janela de decodificação para prevenir bombas de descompressão.
- Agendamento em lote cooperativo: oferece uma interface assíncrona de lote Sans-I/O que aciona automaticamente a cedência de corrotinas com base no orçamento de tempo.
- Lista de depreciação de mecanismos antigos: o lz4_frame original continua em uso independente por worker/deploy, kv/format, sql/exec e sql/trigger; será descontinuado de forma unificada após a migração gradual para o tier_codec, conforme o cronograma de cada componente.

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
