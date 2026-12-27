# tier_codec

Thư viện mã hóa/giải mã nén phân tầng dành cho công cụ lưu trữ không khóa đơn nhân, tích hợp sẵn cơ chế bỏ qua magic number phương tiện, sàng lọc nhanh entropy FearlessSIMD, bảo vệ chống bom giải nén và cơ chế nhường thời gian hợp tác theo phiến.

## Tính năng cốt lõi

- Tái sử dụng trạng thái trong nhân: LocalTierCodec được đánh dấu rõ là không thể gửi chéo luồng, duy trì và tái sử dụng bảng băm nén lz4_flex cùng bộ mã hóa/giải mã mzstd thuần Rust.
- Magic number và sàng lọc nhanh entropy cao: Tự động nhận dạng các magic number đã nén như JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD và bỏ qua trực tiếp; với khối đầu vào lớn, lấy mẫu thống kê phân phối bằng FearlessSIMD, hỗ trợ truyền thẳng inherited_high_entropy để tránh dò lặp lại.
- Lợi ích và rào chắn an toàn: Khi tỷ lệ nén dưới khoảng 3,125% hoặc đầu vào quá nhỏ, tự động chuyển về Raw; kiểm tra nghiêm ngặt giới hạn giải nén và cửa sổ giải mã để ngăn bom giải nén.
- Lập lịch theo lô hợp tác: Cung cấp giao diện theo lô bất đồng bộ Sans-I/O, tự động kích hoạt nhường coroutine theo ngân sách thời gian.
- Danh sách cơ chế cũ ngừng sử dụng: lz4_frame cũ vẫn được worker/deploy, kv/format, sql/exec, sql/trigger sử dụng độc lập; sau khi các thành phần này lên lịch chuyển sang tier_codec sẽ được ngừng sử dụng thống nhất.

## Minh họa sử dụng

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
