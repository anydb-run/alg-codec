# lz4_frame

ଅନୁକୂଳନଶୀଳ LZ4 କମ୍ପ୍ରେସନ୍ ଫ୍ରେମ୍ ଏନ୍‌କୋଡର୍-ଡିକୋଡର୍, IEEE CRC-32 ଅଖଣ୍ଡତା ଯାଞ୍ଚ ସହିତ।

ଛୋଟ ଲୋଡ୍ ଓ ଅକମ୍ପ୍ରେସ୍‌ଯୋଗ୍ୟ ଡାଟାକୁ ମୂଳ ବାଇଟ୍ ରୂପରେ ଆଉଟ୍‌ପୁଟ୍ କରାଯାଏ; କେବଳ LZ4 କମ୍ପ୍ରେସନ୍ ପରେ ମୋଟ ଆକାର କମିଲେ ହିଁ କମ୍ପ୍ରେସ୍‌ଡ ଫ୍ରେମ୍ ହେଡର୍ ଓ ପେଲୋଡ୍ ଲେଖାଯାଏ। ଫ୍ରେମ୍ ମ୍ୟାଜିକ୍‌ରେ ଆରମ୍ଭ ହେଉଥିବା ମୂଳ ଲୋଡ୍ ପାଇଁ ଏନ୍‌କୋଡର୍-ଡିକୋଡର୍ ସ୍ୱୟଂଚାଳିତ ଭାବେ ଅକମ୍ପ୍ରେସ୍‌ଡ ଫ୍ରେମ୍ ହେଡର୍ ଯୋଡ଼ି ଦ୍ୱୟର୍ଥକତା ଦୂର କରେ। ଅନ୍‌ପ୍ୟାକ୍ କରିବାବେଳେ ମ୍ୟାଜିକ୍, ସଂସ୍କରଣ, ସଂରକ୍ଷିତ ବିଟ୍, ମୂଳ ଲମ୍ବ, କମ୍ପ୍ରେସନ୍-ଡିକମ୍ପ୍ରେସନ୍ ଅନୁପାତ ଓ CRC-32 ଚେକସମ୍ ଯାଞ୍ଚ କରାଯାଏ; ପ୍ୟାକ୍ ନ ହୋଇଥିବା ଡାଟାକୁ ସିଧାସଳଖ ଜିରୋ-କପି ଭାବେ ଫେରାଇ ଦିଆଯାଏ।

## ବ୍ୟବହାର ଉଦାହରଣ

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // ଦୀର୍ଘ କମ୍ପ୍ରେସ୍‌ଯୋଗ୍ୟ ଲୋଡ୍‌କୁ CRC32 ସହିତ LZ4 ଫ୍ରେମ୍‌ରେ ପ୍ୟାକ୍ କରାଯାଏ।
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

  // ଛୋଟ ଲୋଡ୍‌କୁ ଅତିରିକ୍ତ ଫ୍ରେମ୍ ହେଡର୍ ବିନା ମୂଳ ବାଇଟ୍ ଭାବେ ଫେରାଇ ଦିଆଯାଏ।
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGICରେ ଆରମ୍ଭ ହେଉଥିବା ମୂଳ ଲୋଡ୍‌କୁ ଅନ୍‌ପ୍ୟାକ୍ ସମୟର ଦ୍ୱୟର୍ଥକତା ରୋକିବା ପାଇଁ ସବୁବେଳେ ଫ୍ରେମ୍‌ରେ ପ୍ୟାକ୍ କରାଯାଏ।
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

  // ହଟ୍ ପାଥ୍‌ରେ ଆଉଟ୍‌ପୁଟ୍ ବଫର୍ ଓ କମ୍ପ୍ରେସନ୍ ସ୍କ୍ରାଚ୍ ବଫର୍ ପୁନଃବ୍ୟବହାର କରାଯାଏ।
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

## ଇଣ୍ଟରଫେସ୍ ବିବରଣୀ

- `Frame::pack_adaptive`: ଅନୁକୂଳନଶୀଳ ପ୍ୟାକିଂ; ଛୋଟ ଡାଟା ଓ ଅକମ୍ପ୍ରେସ୍‌ଯୋଗ୍ୟ ଡାଟାକୁ ମୂଳ ରୂପରେ ଫେରାଇ ଦିଆଯାଏ, ଆଉ ଫ୍ରେମ୍ ମ୍ୟାଜିକ୍ ପ୍ରିଫିକ୍ସ ଥିବା ଡାଟାକୁ ବାଧ୍ୟତାମୂଳକ ଭାବେ ଫ୍ରେମ୍‌ରେ ଯୋଡ଼ାଯାଏ।
- `Frame::pack_adaptive_into`: କଲର୍ ପ୍ରଦାନ କରିଥିବା ଆଉଟ୍‌ପୁଟ୍ ବଫର୍‌ରେ ଲେଖାଯାଏ ଏବଂ `scratch` ସ୍କ୍ରାଚ୍ ବଫର୍ ପୁନଃବ୍ୟବହାର କରାଯାଏ, ଯାହା ଦ୍ୱାରା ପୁନରାବୃତ୍ତ ଆଲୋକେସନ୍ ଓ ଶେଷ ଅଂଶକୁ ଶୂନ୍ୟରେ ସେ
- `Frame::unpack`: କମ୍ପ୍ରେସ୍ ଫ୍ରେମ୍ କୁ ଯାଞ୍ଚ ଓ ଅନପ୍ୟାକ୍ କରେ; ଫ୍ରେମ୍ ନଥିବା କିମ୍ବା ଅକମ୍ପ୍ରେସ୍ ଫ୍ରେମ୍ ପାଇଁ ଇନପୁଟ୍ ସ୍ଲାଇସ୍ ସିଧା ଧାର କରେ, ଏବଂ LZ4 ଫ୍ରେମ୍ ଅନପ୍ୟାକ୍ ହେବା ପରେ ମାଲିକାନା ଥିବା ବାଇଟ୍ ଭେକ୍ଟର ଫେରାଏ।
- `Frame::unpack_with_max`: ନିଜସ୍ୱ ଅନପ୍ୟାକ୍ ସୀମା ବ୍ୟବହାର କରି ଅନପ୍ୟାକ୍ ଯାଞ୍ଚ କରେ।
- `Frame::is_frame`: ବାଇଟ୍ ସ୍ଲାଇସ୍ `FRAME_MAGIC` ରୁ ଆରମ୍ଭ ହେଉଛି କି ନାହିଁ ନିର୍ଣ୍ଣୟ କରେ।
- `FrameBody`: ଅନପ୍ୟାକ୍ ଫଳାଫଳ ଏନମ୍, ଯେଉଁଥିରେ ଧାର କରାଯାଇଥିବା ସ୍ଲାଇସ୍ `Borrowed` ଏବଂ ମାଲିକାନା ଥିବା `Owned` ଅନ୍ତର୍ଭୁକ୍ତ।
- `FrameCodec`: ଫ୍ରେମ୍ ହେଡର୍ ଏନକୋଡିଂ ଫର୍ମାଟ୍ ଏନମ୍ (`None` ଓ `Lz4`), ଏବଂ `tag` ଓ `from_tag` ରୂପାନ୍ତର ପଦ୍ଧତି ପ୍ରଦାନ କରେ।
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: ଫ୍ରେମ୍ ଫର୍ମାଟ୍ ମ୍ୟାଜିକ୍ ନମ୍ବର, ସଂସ୍କରଣ ନମ୍ବର, ସ୍ଥିର ହେଡର୍ ଲମ୍ବ, ଡିଫଲ୍ଟ ସର୍ବାଧିକ ଅନପ୍ୟାକ୍ ଲମ୍ବ ଓ କମ୍ପ୍ରେସନ୍ ଥ୍ରେସହୋଲ୍ଡ ସ୍ଥିରାଙ୍କ।
- `Error` ଓ `Result`: କଟିଯାଇଥିବା ଫ୍ରେମ୍ ହେଡର୍, ଅଜ୍ଞାତ ଏନକୋଡିଂ, ସଂସ୍କରଣ ଅସମଞ୍ଜସ, ରିଜର୍ଭଡ୍ ବିଟ୍ ଅଣ-ଶୂନ୍ୟ, ଲମ୍ବ ସୀମା ଅତିକ୍ରମ ଏବଂ CRC-32 ଯାଞ୍ଚ ବିଫଳତା ଆଦି ତ୍ରୁଟିକୁ ଅନ୍ତର୍ଭୁକ୍ତ କରେ।

## ନିର୍ଭରତା

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
