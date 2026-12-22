# lz4_frame

自适应 LZ4 压缩帧编解码器，附带 IEEE CRC-32 完整性校验。

短负载与不可压缩数据保持原始字节形式输出；仅当 LZ4 压缩后整体体积更小时才写入压缩帧头与载荷。对于以帧魔数开头的原始负载，编解码器会自动添加未压缩帧头以消除二义性。解包时验证魔数、版本、保留位、原始长度、压缩膨胀比与 CRC-32 校验和，未封装的数据则直接借用零拷贝返回。

## 使用示例

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // 较长的可压缩负载会被封装为带 CRC32 的 LZ4 帧。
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

  // 短负载直接按原始字节返回，不额外封装帧头。
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // 以 FRAME_MAGIC 开头的原始负载始终封装成帧，防止解包歧义。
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

  // 在热点路径中复用输出缓冲区与压缩暂存缓冲区。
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

## 接口说明

- `Frame::pack_adaptive`：自适应封装，短数据与不可压缩数据原样返回，帧魔数前缀数据强制加帧。
- `Frame::pack_adaptive_into`：写入调用方提供的输出缓冲区并复用 `scratch` 暂存缓冲区，避免重复分配与尾部清零。
- `Frame::unpack`：验证并解包压缩帧，未加帧或未压缩帧直接借用输入切片，LZ4 帧解压后返回拥有所有权的字节向量。
- `Frame::unpack_with_max`：按解包后的字节数限制长度，未封帧原文同样受限。帧头不计入上限。原文没有校验和，要求完整性的调用方须另行校验。
- `Frame::is_frame`：判断字节切片是否以 `FRAME_MAGIC` 开头。
- `FrameBody`：解包结果枚举，包含借用切片 `Borrowed` 与拥有所有权 `Owned`。
- `FrameCodec`：帧头编码格式枚举（`None` 与 `Lz4`），提供 `tag` 与 `from_tag` 转换方法。
- `FRAME_MAGIC`、`FRAME_VERSION`、`FRAME_HEADER_LEN`、`FRAME_RAW_MAX`、`COMPRESS_MIN`：帧格式魔数、版本号、固定头长度、默认最大解压长度与压缩阈值常量。
- `Error` 与 `Result`：覆盖截断帧头、未知编码、版本不匹配、保留位非零、长度超限及 CRC-32 校验失败等错误。

## 依赖

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
