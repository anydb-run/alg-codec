# lz4_frame

Trình mã hóa/giải mã khung nén LZ4 thích ứng, kèm kiểm tra toàn vẹn IEEE CRC-32.

Dữ liệu tải ngắn và dữ liệu không nén được giữ nguyên dạng byte gốc khi xuất ra; chỉ khi kích thước tổng thể sau nén LZ4 nhỏ hơn thì mới ghi đầu khung nén và phần tải. Với dữ liệu tải gốc bắt đầu bằng magic số khung, trình mã hóa/giải mã sẽ tự động thêm đầu khung không nén để loại bỏ sự mơ hồ. Khi giải gói, hệ thống xác minh magic số, phiên bản, các bit dự phòng, độ dài gốc, tỷ lệ giãn nở sau nén và tổng kiểm tra CRC-32; dữ liệu chưa được đóng gói sẽ được trả về trực tiếp bằng cơ chế zero-copy.

## Ví dụ sử dụng

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Dữ liệu tải dài có thể nén được sẽ được đóng gói thành khung LZ4 kèm CRC32.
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

  // Dữ liệu tải ngắn được trả về trực tiếp dưới dạng byte gốc, không đóng gói thêm đầu khung.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Dữ liệu tải gốc bắt đầu bằng FRAME_MAGIC luôn được đóng gói thành khung để tránh mơ hồ khi giải gói.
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

  // Tái sử dụng bộ đệm đầu ra và bộ đệm tạm thời nén trong các đường dẫn nóng.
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

## Mô tả giao diện

- `Frame::pack_adaptive`: Đóng gói thích ứng, dữ liệu ngắn và dữ liệu không nén được trả về nguyên trạng; dữ liệu có tiền tố magic số khung bắt buộc thêm đầu khung.
- `Frame::pack_adaptive_into`: Ghi vào bộ đệm đầu ra do bên gọi cung cấp và tái sử dụng bộ đệm tạm thời `scratch`, tránh cấp phát lặp lại và xóa trống phần đuôi.
- `Frame::unpack`: Xác minh và giải gói khung đã nén; khung không có đầu hoặc khung không nén được mượn trực tiếp lát cắt đầu vào, khung LZ4 sau khi giải nén trả về vector byte sở hữu toàn bộ dữ liệu.
- `Frame::unpack_with_max`: Thực hiện giải gói và xác minh bằng giới hạn giải nén tùy chỉnh.
- `Frame::is_frame`: Kiểm tra xem lát cắt byte có bắt đầu bằng `FRAME_MAGIC` hay không.
- `FrameBody`: Kiểu liệt kê kết quả giải gói, bao gồm `Borrowed` (mượn lát cắt) và `Owned` (sở hữu dữ liệu).
- `FrameCodec`: Kiểu liệt kê định dạng mã hóa đầu khung (`None` và `Lz4`), cung cấp phương thức chuyển đổi `tag` và `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Các hằng số gồm magic số định dạng khung, số phiên bản, độ dài đầu cố định, độ dài giải nén tối đa mặc định và ngưỡng nén.
- `Error` và `Result`: Bao gồm các lỗi như đầu khung bị cắt cụt, mã hóa không xác định, phiên bản không khớp, bit dự phòng khác không, độ dài vượt giới hạn và xác minh CRC-32 thất bại.

## Phụ thuộc

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
