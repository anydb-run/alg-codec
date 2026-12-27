# tier_codec

シングルコア・ロックフリーなストレージエンジンを対象とした階層型圧縮・デコードライブラリ。メディアマジックナンバーのバイパス、FearlessSIMDによるエントロピー高速スクリーニング、デコンプレッション・ボム対策、タイムスライスに基づく協調的スレッド譲渡を内蔵。

## 主な特徴

- コア内での状態再利用：LocalTierCodec は明示的にスレッド間での送信不可としてマークされ、lz4_flex の圧縮ハッシュテーブルと純粋な Rust 実装の mzstd デコード/エンコード器を常駐させて再利用する。
- マジックナンバーと高エントロピー高速スクリーニング：JPEG、PNG、WebP、MP4、HEIC、GZIP、ZSTD などの既に圧縮されたマジックナンバーを自動識別して直接バイパス。大容量入力には FearlessSIMD を用いて分布をサンプリングし、inherited_high_entropy を透過伝送することで再探索を回避する。
- 効果と安全策：圧縮率が約 3.125% に満たない場合や入力が小さい場合は自動的に Raw にフォールバック。デコンプレッションの上限とデコードウィンドウを厳格に検証し、デコンプレッション・ボムを防ぐ。
- 協調的バッチスケジューリング：Sans-I/O 非同期バッチインターフェースを提供し、時間予算に基づいてコルーチンの譲渡を自動でトリガーする。
- 旧メカニズムの廃止リスト：既存の lz4_frame は引き続き worker/deploy、kv/format、sql/exec、sql/trigger で独立して使用される。今後、各モジュールのスケジュールに合わせて tier_codec に移行された後、一括で廃止される。

## 使用例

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
