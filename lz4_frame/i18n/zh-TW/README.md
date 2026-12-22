# lz4_frame

自適應 LZ4 壓縮框架編解碼器，附帶 IEEE CRC-32 完整性校驗。

短負載與不可壓縮資料會以原始位元組形式輸出；僅當 LZ4 壓縮後的整體體積較小時，才寫入壓縮框架標頭與有效負載。對於以框架魔數開頭的原始負載，編解碼器會自動加入未壓縮框架標頭以消除二義性。解包時會驗證魔數、版本、保留位、原始長度、壓縮膨脹比與 CRC-32 校驗和；未封裝的資料則直接透過零拷貝機制回傳。

## 使用範例

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // 較長的可壓縮負載會被封裝為帶有 CRC32 的 LZ4 框架。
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

  // 短負載會直接以原始位元組回傳，不會額外封裝框架標頭。
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // 以 FRAME_MAGIC 開頭的原始負載一律會封裝成框架，以防解包時產生歧義。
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

  // 在熱點路徑中複用輸出緩衝區與壓縮暫存緩衝區。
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

## 介面說明

- `Frame::pack_adaptive`：自適應封裝，短資料與不可壓縮資料原樣回傳，以框架魔數開頭的資料則強制加上框架。
- `Frame::pack_adaptive_into`：寫入呼叫方提供的輸出緩衝區並複用 `scratch` 暫存緩衝區，避免重複配置與結尾清零。
- `Frame::unpack`：驗證並解包壓縮框架，未加框架或未壓縮的框架直接借用輸入切片，LZ4 框架解壓後回傳擁有所有權的位元組向量。
- `Frame::unpack_with_max`：使用自訂解壓上限執行解包驗證。
- `Frame::is_frame`：判斷位元組切片是否以 `FRAME_MAGIC` 開頭。
- `FrameBody`：解包結果列舉型，包含借用切片 `Borrowed` 與擁有所有權的 `Owned`。
- `FrameCodec`：框架標頭編碼格式列舉型（`None` 與 `Lz4`），提供 `tag` 與 `from_tag` 轉換方法。
- `FRAME_MAGIC`、`FRAME_VERSION`、`FRAME_HEADER_LEN`、`FRAME_RAW_MAX`、`COMPRESS_MIN`：框架格式魔數、版本號、固定標頭長度、預設最大解壓長度與壓縮閾值常量。
- `Error` 與 `Result`：涵蓋截斷框架標頭、未知編碼、版本不符、保留位非零、長度超限以及 CRC-32 校驗失敗等錯誤。

## 依賴

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
