# lz4_frame

ಅಡಾಪ್ಟಿವ್ LZ4 ಕಂಪ್ರೆಸ್ಡ್ ಫ್ರೇಮ್ ಎನ್‌ಕೋಡರ್/ಡಿಕೋಡರ್, IEEE CRC-32 ಅಖಂಡತಾ ಪರಿಶೀಲನೆಯೊಂದಿಗೆ.

ಸಣ್ಣ ಲೋಡ್ ಮತ್ತು ಕಂಪ್ರೆಸ್ ಮಾಡಲಾಗದ ಡೇಟಾವನ್ನು ಮೂಲ ಬೈಟ್ ರೂಪದಲ್ಲಿಯೇ ಔಟ್‌ಪುಟ್ ಮಾಡಲಾಗುತ್ತದೆ; LZ4 ಕಂಪ್ರೆಷನ್ ನಂತರ ಒಟ್ಟು ಗಾತ್ರವು ಮಾತ್ರ ಕಡಿಮೆಯಾದಾಗ ಕಂಪ್ರೆಸ್ಡ್ ಫ್ರೇಮ್ ಹೆಡರ್ ಮತ್ತು ಪೇಲೋಡ್ ಬರೆಯಲಾಗುತ್ತದೆ. ಫ್ರೇಮ್ ಮ್ಯಾಜಿಕ್‌ನಿಂದ ಆರಂಭವಾಗುವ ಮೂಲ ಲೋಡ್‌ಗಳಿಗೆ, ಅಸ್ಪಷ್ಟತೆಯನ್ನು ನಿವಾರಿಸಲು ಎನ್‌ಕೋಡರ್ ಸ್ವಯಂಚಾಲಿತವಾಗಿ ಅನ್‌ಕಂಪ್ರೆಸ್ಡ್ ಫ್ರೇಮ್ ಹೆಡರ್ ಸೇರಿಸುತ್ತದೆ. ಅನ್‌ಪ್ಯಾಕ್ ಮಾಡುವಾಗ ಮ್ಯಾಜಿಕ್, ಆವೃತ್ತಿ, ರಿಸರ್ವ್ಡ್ ಬಿಟ್‌ಗಳು, ಮೂಲ ಉದ್ದ, ಕಂಪ್ರೆಷನ್ ವಿಸ್ತರಣೆ ಅನುಪಾತ ಮತ್ತು CRC-32 ಚೆಕ್‌ಸಮ್ ಅನ್ನು ಪರಿಶೀಲಿಸಲಾಗುತ್ತದೆ; ಪ್ಯಾಕೇಜ್ ಮಾಡದ ಡೇಟಾವನ್ನು ನೇರವಾಗಿ ಝೀರೋ-ಕಾಪಿ ಮೂಲಕ ಹಿಂತಿರುಗಿಸಲಾಗುತ್ತದೆ.

## ಬಳಕೆಯ ಉದಾಹರಣೆ

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // ಉದ್ದವಾದ ಕಂಪ್ರೆಸ್ ಮಾಡಬಹುದಾದ ಲೋಡ್‌ಗಳನ್ನು CRC32 ಸಹಿತ LZ4 ಫ್ರೇಮ್ ಆಗಿ ಪ್ಯಾಕೇಜ್ ಮಾಡಲಾಗುತ್ತದೆ.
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

  // ಸಣ್ಣ ಲೋಡ್‌ಗಳನ್ನು ಹೆಚ್ಚುವರಿ ಫ್ರೇಮ್ ಹೆಡರ್ ಇಲ್ಲದೆ ಮೂಲ ಬೈಟ್‌ಗಳಾಗಿಯೇ ಹಿಂತಿರುಗಿಸಲಾಗುತ್ತದೆ.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC ನಿಂದ ಆರಂಭವಾಗುವ ಮೂಲ ಲೋಡ್‌ಗಳನ್ನು ಅನ್‌ಪ್ಯಾಕಿಂಗ್ ಅಸ್ಪಷ್ಟತೆಯನ್ನು ತಪ್ಪಿಸಲು ಯಾವಾಗಲೂ ಫ್ರೇಮ್ ಆಗಿ ಪ್ಯಾಕೇಜ್ ಮಾಡಲಾಗುತ್ತದೆ.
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

  // ಹಾಟ್ ಪಾತ್‌ಗಳಲ್ಲಿ ಔಟ್‌ಪುಟ್ ಬಫರ್ ಮತ್ತು ಕಂಪ್ರೆಷನ್ ತಾತ್ಕಾಲಿಕ ಬಫರ್ ಅನ್ನು ಮರುಬಳಕೆ ಮಾಡಲಾಗುತ್ತದೆ.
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

## ಇಂಟರ್‌ಫೇಸ್ ವಿವರಣೆ

- `Frame::pack_adaptive`: ಅಡಾಪ್ಟಿವ್ ಪ್ಯಾಕೇಜಿಂಗ್; ಸಣ್ಣ ಡೇಟಾ ಮತ್ತು ಕಂಪ್ರೆಸ್ ಮಾಡಲಾಗದ ಡೇಟಾವನ್ನು ಮೂಲ ರೂಪದಲ್ಲಿಯೇ ಹಿಂತಿರುಗಿಸುತ್ತದೆ, ಫ್ರೇಮ್ ಮ್ಯಾಜಿಕ್ ಪೂರ್ವಪ್ರತ್ಯಯ ಹೊಂದಿರುವ ಡೇಟಾವನ್ನು ಕಡ್ಡಾಯವಾಗಿ ಫ್ರೇಮ್ ಮಾಡುತ್ತದೆ.
- `Frame::pack_adaptive_into`: ಕರೆ ಮಾಡುವವರು ಒದಗಿಸಿದ ಔಟ್‌ಪುಟ್ ಬಫರ್‌ಗೆ ಬರೆಯುತ್ತದೆ ಮತ್ತು `scratch` ತಾತ್ಕಾಲಿಕ ಬಫರ್ ಅನ್ನು ಮರುಬಳಕೆ ಮಾಡುತ್ತದೆ, ಪುನರಾವರ್ತಿತ ಹಂಚಿಕೆ ಮತ್ತು ಅಂತ್ಯದ ಶೂನ್ಯೀಕರಣವನ್ನು ತಪ್ಪಿಸುತ್ತದೆ.
- `Frame::unpack`: ಕಂಪ್ರೆಸ್ಡ್ ಫ್ರೇಮ್ ಅನ್ನು ಪರಿಶೀಲಿಸಿ ಅನ್‌ಪ್ಯಾಕ್ ಮಾಡುತ್ತದೆ; ಫ್ರೇಮ್ ಮಾಡದ ಅಥವಾ ಅನ್‌ಕಂಪ್ರೆಸ್ಡ್ ಫ್ರೇಮ್‌ಗಳು ಇನ್‌ಪುಟ್ ಸ್ಲೈಸ್ ಅನ್ನು ನೇರವಾಗಿ ಎರವಲು ಪಡೆಯುತ್ತವೆ, LZ4 ಫ್ರೇಮ್ ಡಿಕಂಪ್ರೆಷನ್ ನಂತರ ಮಾಲೀಕತ್ವ ಹೊಂದಿರುವ ಬೈಟ್ ವೆಕ್ಟರ್ ಅನ್ನು ಹಿಂತಿರುಗಿಸುತ್ತದೆ.
- `Frame::unpack_with_max`: ಕಸ್ಟಮ್ ಡಿಕಂಪ್ರೆಷನ್ ಮಿತಿಯನ್ನು ಬಳಸಿ ಅನ್‌ಪ್ಯಾಕ್ ಪರಿಶೀಲನೆಯನ್ನು ನಿರ್ವಹಿಸುತ್ತದೆ.
- `Frame::is_frame`: ಬೈಟ್ ಸ್ಲೈಸ್ `FRAME_MAGIC` ನಿಂದ ಆರಂಭವಾಗುತ್ತದೆಯೇ ಎಂದು ಪರಿಶೀಲಿಸುತ್ತದೆ.
- `FrameBody`: ಅನ್‌ಪ್ಯಾಕ್ ಫಲಿತಾಂಶದ ಎನಮ್, ಎರವಲು ಪಡೆದ ಸ್ಲೈಸ್ `Borrowed` ಮತ್ತು ಮಾಲೀಕತ್ವ ಹೊಂದಿರುವ `Owned` ಅನ್ನು ಒಳಗೊಂಡಿದೆ.
- `FrameCodec`: ಫ್ರೇಮ್ ಹೆಡರ್ ಎನ್‌ಕೋಡಿಂಗ್ ಫಾರ್ಮ್ಯಾಟ್ ಎನಮ್ (`None` ಮತ್ತು `Lz4`), `tag` ಮತ್ತು `from_tag` ಪರಿವರ್ತನಾ ವಿಧಾನಗಳನ್ನು ಒದಗಿಸುತ್ತದೆ.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: ಫ್ರೇಮ್ ಫಾರ್ಮ್ಯಾಟ್ ಮ್ಯಾಜಿಕ್, ಆವೃತ್ತಿ ಸಂಖ್ಯೆ, ಸ್ಥಿರ ಹೆಡರ್ ಉದ್ದ, ಡೀಫಾಲ್ಟ್ ಗರಿಷ್ಠ ಡಿಕಂಪ್ರೆಷನ್ ಉದ್ದ ಮತ್ತು ಕಂಪ್ರೆಷನ್ ಥ್ರೆಶೋಲ್ಡ್ ಸ್ಥಿರಾಂಕಗಳು.
- `Error` ಮತ್ತು `Result`: ಕತ್ತರಿಸಿದ ಫ್ರೇಮ್ ಹೆಡರ್, ಅಜ್ಞಾತ ಎನ್‌ಕೋಡಿಂಗ್, ಆವೃತ್ತಿ ಹೊಂದಾಣಿಕೆಯಿಲ್ಲದಿರುವಿಕೆ, ರಿಸರ್ವ್ಡ್ ಬಿಟ್‌ಗಳು ಶೂನ್ಯವಲ್ಲದಿರುವಿಕೆ, ಉದ್ದ ಮಿತಿ ಮೀರಿಕೆ ಮತ್ತು CRC-32 ಪರಿಶೀಲನೆ ವಿಫಲತೆ ಮುಂತಾದ ದೋಷಗಳನ್ನು ಒಳಗೊಂಡಿದೆ.

## ಅವಲಂಬನೆಗಳು

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
