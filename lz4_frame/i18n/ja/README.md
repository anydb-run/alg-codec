# lz4_frame

適応型 LZ4 圧縮フレームのエンコーダ/デコーダ、IEEE CRC-32 完全性チェック付き。

短いペイロードと非圧縮データは、生のバイト形式のまま出力される。LZ4 圧縮後の全体サイズが小さくなった場合にのみ、圧縮フレームのヘッダーとペイロードが書き込まれる。フレームマジックで始まる生ペイロードに対しては、エンコーダ/デコーダが自動的に非圧縮フレームヘッダーを追加し、曖昧さを解消する。アンパック時にマジック、バージョン、予約ビット、生データ長、圧縮・膨張比、CRC-32 チェックサムを検証し、カプセル化されていないデータはゼロコピーで直接借用して返す。

## 使用例

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // 圧縮可能な長いペイロードは、CRC32 を付随する LZ4 フレームとしてカプセル化される。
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

  // 短いペイロードは、追加のフレームヘッダーなしで生のバイトとしてそのまま返される。
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC で始まる生ペイロードは常にフレームとしてカプセル化され、アンパック時の曖昧さを防ぐ。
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

  // ホットパスでは、出力バッファと圧縮用一時バッファを再利用する。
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

## インターフェース説明

- `Frame::pack_adaptive`：適応型カプセル化。短いデータと非圧縮データはそのまま返し、フレームマジックプレフィックス付きのデータには強制的にフレームを追加する。
- `Frame::pack_adaptive_into`：呼び出し元が提供する出力バッファに書き込み、`scratch` 一時バッファを再利用することで、重複したメモリ割り当てと末尾のゼロクリアを回避する。
- `Frame::unpack`：圧縮フレームを検証してアンパックする。フレームが付与されていない場合や非圧縮フレームの場合は入力スライスを直接借用し、LZ4 フレームは解凍後に所有権を持つバイトベクトルを返す。
- `Frame::unpack_with_max`：カスタムの解凍上限を指定してアンパック検証を実行する。
- `Frame::is_frame`：バイトスライスが `FRAME_MAGIC` で始まるかどうかを判定する。
- `FrameBody`：アンパック結果の列挙型。借用スライス `Borrowed` と所有権を持つ `Owned` を含む。
- `FrameCodec`：フレームヘッダーのエンコード形式の列挙型（`None` と `Lz4`）。`tag` と `from_tag` の変換メソッドを提供する。
- `FRAME_MAGIC`、`FRAME_VERSION`、`FRAME_HEADER_LEN`、`FRAME_RAW_MAX`、`COMPRESS_MIN`：フレーム形式のマジック、バージョン番号、固定ヘッダー長、デフォルト最大解凍長、圧縮閾値の定数。
- `Error` と `Result`：フレームヘッダーの切り詰め、未知のエンコード、バージョンの不一致、予約ビットが非ゼロ、長さ超過、CRC-32 チェックサム失敗などのエラーをカバーする。

## 依存関係

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
