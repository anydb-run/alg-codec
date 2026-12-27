# tier_codec

針對單核無鎖儲存引擎的分層壓縮編解碼庫，內建媒體魔數旁路、FearlessSIMD 熵快篩、解壓炸彈防護與時間片協同式讓出。

## 核心特性

- 核內狀態複用：LocalTierCodec 明確標記為不可跨執行緒傳送，持續複用 lz4_flex 壓縮雜湊表與純 Rust mzstd 編解碼器。
- 魔數與高熵快篩：自動識別 JPEG、PNG、WebP、MP4、HEIC、GZIP、ZSTD 等已壓縮魔數並直接旁路；對大型輸入抽樣使用 FearlessSIMD 統計分佈，支援透傳 inherited_high_entropy 以避免重複偵測。
- 效益與安全護欄：壓縮率不足約 3.125% 或輸入過小時自動回退 Raw；嚴格校驗解壓上限與解碼視窗以防止解壓炸彈。
- 協同式批次調度：提供 Sans-I/O 非同步批次介面，依時間預算自動觸發協程讓出。
- 舊機制退役清單：原有 lz4_frame 仍由 worker/deploy、kv/format、sql/exec、sql/trigger 獨立使用，待後續各自排程遷入 tier_codec 後統一退役。

## 使用示範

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
