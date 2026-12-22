# lz4_frame

ਆਪਣੇ-ਆਪ ਅਨੁਕੂਲ LZ4 ਕੰਪ੍ਰੈਸ਼ਨ ਫਰੇਮ ਐਨਕੋਡਰ-ਡੀਕੋਡਰ, IEEE CRC-32 ਅਖੰਡਤਾ ਜਾਂਚ ਨਾਲ।

ਛੋਟੇ ਲੋਡ ਅਤੇ ਅਕੰਪ੍ਰੈਸ ਕਰਨਯੋਗ ਨਾ ਹੋਣ ਵਾਲਾ ਡਾਟਾ ਮੂਲ ਬਾਈਟ ਰੂਪ ਵਿੱਚ ਆਉਟਪੁੱਟ ਕੀਤਾ ਜਾਂਦਾ ਹੈ; ਸਿਰਫ਼ ਤਦ ਹੀ ਕੰਪ੍ਰੈਸ਼ਨ ਫਰੇਮ ਹੈਡਰ ਅਤੇ ਪੇਲੋਡ ਲਿਖੇ ਜਾਂਦੇ ਹਨ ਜਦੋਂ LZ4 ਕੰਪ੍ਰੈਸ਼ਨ ਤੋਂ ਬਾਅਦ ਕੁੱਲ ਆਕਾਰ ਘੱਟ ਹੋਵੇ। ਜੇ ਮੂਲ ਲੋਡ ਫਰੇਮ ਮੈਜਿਕ ਨਾਲ ਸ਼ੁਰੂ ਹੁੰਦਾ ਹੈ, ਤਾਂ ਐਨਕੋਡਰ-ਡੀਕੋਡਰ ਦੋਅਰਥਕਤਾ ਦੂਰ ਕਰਨ ਲਈ ਆਪਣੇ ਆਪ ਬਿਨਾਂ ਕੰਪ੍ਰੈਸ਼ਨ ਵਾਲਾ ਫਰੇਮ ਹੈਡਰ ਜੋੜ ਦਿੰਦਾ ਹੈ। ਅਨਪੈਕ ਕਰਦੇ ਸਮੇਂ ਮੈਜਿਕ, ਵਰਜ਼ਨ, ਰਿਜ਼ਰਵਡ ਬਿੱਟਾਂ, ਮੂਲ ਲੰਬਾਈ, ਕੰਪ੍ਰੈਸ਼ਨ-ਡੀਕੰਪ੍ਰੈਸ਼ਨ ਅਨੁਪਾਤ ਅਤੇ CRC-32 ਚੈਕਸਮ ਦੀ ਜਾਂਚ ਕੀਤੀ ਜਾਂਦੀ ਹੈ; ਬਿਨਾਂ ਪੈਕ ਕੀਤੇ ਡਾਟੇ ਨੂੰ ਸਿੱਧਾ ਜ਼ੀਰੋ-ਕਾਪੀ ਰਿਟਰਨ ਕੀਤਾ ਜਾਂਦਾ ਹੈ।

## ਵਰਤੋਂ ਦੀ ਉਦਾਹਰਨ

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // ਲੰਬੇ, ਕੰਪ੍ਰੈਸ ਕਰਨਯੋਗ ਲੋਡ ਨੂੰ CRC32 ਵਾਲੇ LZ4 ਫਰੇਮ ਵਿੱਚ ਪੈਕ ਕੀਤਾ ਜਾਂਦਾ ਹੈ।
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

  // ਛੋਟੇ ਲੋਡ ਨੂੰ ਬਿਨਾਂ ਵਾਧੂ ਫਰੇਮ ਹੈਡਰ ਦੇ ਸਿੱਧੇ ਮੂਲ ਬਾਈਟਾਂ ਵਜੋਂ ਵਾਪਸ ਕੀਤਾ ਜਾਂਦਾ ਹੈ।
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC ਨਾਲ ਸ਼ੁਰੂ ਹੋਣ ਵਾਲੇ ਮੂਲ ਲੋਡ ਨੂੰ ਅਨਪੈਕ ਦੌਰਾਨ ਦੋਅਰਥਕਤਾ ਤੋਂ ਬਚਾਉਣ ਲਈ ਹਮੇਸ਼ਾ ਫਰੇਮ ਵਿੱਚ ਪੈਕ ਕੀਤਾ ਜਾਂਦਾ ਹੈ।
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

  // ਹਾਟ-ਪਾਥ ਵਿੱਚ ਆਉਟਪੁੱਟ ਬਫਰ ਅਤੇ ਕੰਪ੍ਰੈਸ਼ਨ ਸਕ੍ਰੈਚ ਬਫਰ ਦੀ ਮੁੜ ਵਰਤੋਂ ਕੀਤੀ ਜਾਂਦੀ ਹੈ।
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

## ਇੰਟਰਫੇਸ ਵੇਰਵਾ

- `Frame::pack_adaptive`: ਆਪਣੇ-ਆਪ ਅਨੁਕੂਲ ਪੈਕਿੰਗ; ਛੋਟੇ ਡਾਟੇ ਅਤੇ ਅਕੰਪ੍ਰੈਸ ਕਰਨਯੋਗ ਨਾ ਹੋਣ ਵਾਲਾ ਡਾਟਾ ਮੂਲ ਰੂਪ ਵਿੱਚ ਵਾਪਸ ਕੀਤਾ ਜਾਂਦਾ ਹੈ, ਜਦਕਿ ਫਰੇਮ ਮੈਜਿਕ ਪ੍ਰੀਫਿਕਸ ਵਾਲੇ ਡਾਟੇ ਵਿੱਚ ਫਰੇਮ ਜ਼ਰੂਰ ਜੋੜਿਆ ਜਾਂਦਾ ਹੈ।
- `Frame::pack_adaptive_into`: ਕਾਲਰ ਦੁਆਰਾ ਦਿੱਤੇ ਆਉਟਪੁੱਟ ਬਫਰ ਵਿੱਚ ਲਿਖਦਾ ਹੈ ਅਤੇ `scratch` ਸਕ੍ਰੈਚ ਬਫਰ ਦੀ ਮੁੜ ਵਰਤੋਂ ਕਰਦਾ ਹੈ, ਜਿਸ ਨਾਲ ਦੁਹਰੀ ਐਲੋਕੇਸ਼ਨ ਅਤੇ ਅੰਤਲੇ ਹਿੱਸੇ ਨੂੰ ਜ਼ੀਰੋ ਕਰਨ ਦੀ ਲੋੜ ਖਤਮ ਹੁੰਦੀ ਹੈ।
- `Frame::unpack`: ਕੰਪ੍ਰੈਸਡ ਫਰੇਮ ਦੀ ਜਾਂਚ ਕਰਕੇ ਉਸਨੂੰ ਅਨਪੈਕ ਕਰਦਾ ਹੈ; ਬਿਨਾਂ ਫਰੇਮ ਜਾਂ ਬਿਨਾਂ ਕੰਪ੍ਰੈਸ਼ਨ ਵਾਲੇ ਫਰੇਮ ਲਈ ਇਨਪੁੱਟ ਸਲਾਈਸ ਨੂੰ ਸਿੱਧਾ ਬੋਰੋ ਕੀਤਾ ਜਾਂਦਾ ਹੈ, ਜਦਕਿ LZ4 ਫਰੇਮ ਨੂੰ ਡੀਕੰਪ੍ਰੈਸ ਕਰਨ ਤੋਂ ਬਾਅਦ ਮਾਲਕੀ ਵਾਲਾ ਬਾਈਟ ਵੈਕਟਰ ਵਾਪਸ ਕੀਤਾ ਜਾਂਦਾ ਹੈ।
- `Frame::unpack_with_max`: ਕਸਟਮ ਡੀਕੰਪ੍ਰੈਸ਼ਨ ਸੀਮਾ ਵਰਤ ਕੇ ਅਨਪੈਕਿੰਗ ਅਤੇ ਜਾਂਚ ਕਰਦਾ ਹੈ।
- `Frame::is_frame`: ਜਾਂਚ ਕਰਦਾ ਹੈ ਕਿ ਕੀ ਬਾਈਟ ਸਲਾਈਸ `FRAME_MAGIC` ਨਾਲ ਸ਼ੁਰੂ ਹੁੰਦੀ ਹੈ।
- `FrameBody`: ਅਨ-ਪੈਕ ਕੀਤੇ ਨਤੀਜੇ ਦਾ ਐਨਿਊਮ, ਜਿਸ ਵਿੱਚ ਉਧਾਰ ਸਲਾਈਸ `Borrowed` ਅਤੇ ਮਾਲਕੀ ਵਾਲਾ `Owned` ਸ਼ਾਮਲ ਹਨ।
- `FrameCodec`: ਫ੍ਰੇਮ ਹੈੱਡਰ ਕੋਡਿੰਗ ਫਾਰਮੈਟ ਦਾ ਐਨਿਊਮ (`None` ਅਤੇ `Lz4`), ਜੋ `tag` ਅਤੇ `from_tag` ਰੂਪਾਂਤਰਨ ਮੈਥਡ ਪ੍ਰਦਾਨ ਕਰਦਾ ਹੈ।
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: ਫ੍ਰੇਮ ਫਾਰਮੈਟ ਮੈਜਿਕ, ਵਰਜ਼ਨ ਨੰਬਰ, ਫਿਕਸਡ ਹੈੱਡਰ ਲੰਬਾਈ, ਡਿਫ਼ੌਲਟ ਅਧਿਕਤਮ ਡੀਕੰਪ੍ਰੈਸ਼ਨ ਲੰਬਾਈ ਅਤੇ ਕੰਪ੍ਰੈਸ਼ਨ ਥ੍ਰੈਸ਼ਹੋਲਡ ਕੰਸਟੈਂਟ।
- `Error` ਅਤੇ `Result`: ਕੱਟੇ ਹੋਏ ਫ੍ਰੇਮ ਹੈੱਡਰ, ਅਣਜਾਣ ਕੋਡਿੰਗ, ਵਰਜ਼ਨ ਮੇਲ ਨਾ ਖਾਣਾ, ਰਿਜ਼ਰਵ ਬਿੱਟ ਗੈਰ-ਸਿਫ਼ਰ, ਲੰਬਾਈ ਹੱਦ ਪਾਰ ਅਤੇ CRC-32 ਚੈਕਸਮ ਵਿਫਲਤਾ ਵਰਗੀਆਂ ਗਲਤੀਆਂ ਨੂੰ ਢਕਦੇ ਹਨ।

## ਨਿਰਭਰਤਾਵਾਂ

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
