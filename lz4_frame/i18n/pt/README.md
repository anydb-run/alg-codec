# lz4_frame

Codec adaptativo de quadros compactados LZ4, com verificação de integridade CRC-32 IEEE.

Cargas úteis curtas e dados incompressíveis são emitidos na forma de bytes originais; o cabeçalho e a carga do quadro compactado só são escritos quando o tamanho total após a compactação LZ4 for menor. Para cargas úteis originais iniciadas pelo número mágico do quadro, o codec adiciona automaticamente um cabeçalho de quadro não compactado para eliminar ambiguidades. Na descompactação, são verificados o número mágico, a versão, os bits reservados, o comprimento original, a taxa de expansão da compactação e a soma de verificação CRC-32; os dados não encapsulados são retornados diretamente por meio de zero-copy.

## Exemplo de uso

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Cargas úteis longas e compactáveis são encapsuladas como quadros LZ4 com CRC32.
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

  // Cargas úteis curtas são retornadas diretamente como bytes originais, sem encapsulamento adicional de cabeçalho de quadro.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Cargas úteis originais iniciadas por FRAME_MAGIC são sempre encapsuladas em quadro, para evitar ambiguidades na descompactação.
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

  // Reutilize o buffer de saída e o buffer temporário de compactação em caminhos críticos.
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

## Descrição da interface

- `Frame::pack_adaptive`: encapsulamento adaptativo; dados curtos e dados incompressíveis são retornados como estão, e dados com prefixo de número mágico de quadro são obrigatoriamente encapsulados em quadro.
- `Frame::pack_adaptive_into`: grava no buffer de saída fornecido pelo chamador e reutiliza o buffer temporário `scratch`, evitando realocações e limpeza do final do buffer.
- `Frame::unpack`: valida e descompacta quadros compactados; quadros não encapsulados ou não compactados emprestam diretamente a fatia de entrada, e quadros LZ4 descompactados retornam um vetor de bytes com propriedade.
- `Frame::unpack_with_max`: executa a validação da descompactação usando um limite máximo de descompressão personalizado.
- `Frame::is_frame`: verifica se a fatia de bytes começa com `FRAME_MAGIC`.
- `FrameBody`: enumeração do resultado da descompactação, contendo a fatia emprestada `Borrowed` e a variante com propriedade `Owned`.
- `FrameCodec`: enumeração do formato de codificação do cabeçalho do quadro (`None` e `Lz4`), que fornece os métodos de conversão `tag` e `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: constantes de número mágico do formato de quadro, número de versão, comprimento fixo do cabeçalho, comprimento máximo padrão de descompressão e limiar de compactação.
- `Error` e `Result`: cobrem erros como cabeçalho de quadro truncado, codificação desconhecida, incompatibilidade de versão, bits reservados não nulos, excesso de comprimento e falha na verificação CRC-32.

## Dependências

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
