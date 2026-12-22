# lz4_frame

অনুকূলীয় LZ4 কম্প্ৰেছন ফ্ৰেম এনক’ডাৰ-ডিক’ডাৰ, IEEE CRC-32 অখণ্ডতা যাচাইৰ সৈতে।

ছোট ল’ড আৰু কম্প্ৰেছ কৰিব নোৱাৰা ডেটা মূল বাইটৰ ৰূপতেই আউটপুট হয়; LZ4-ত কম্প্ৰেছ কৰাৰ পিছত মুঠ আকাৰ কম হ’লেহে কম্প্ৰেছড ফ্ৰেমৰ হেডাৰ আৰু ল’ড লিখা হয়। ফ্ৰেম মেজিকৰে আৰম্ভ হোৱা মূল ল’ডৰ ক্ষেত্ৰত এনক’ডাৰ-ডিক’ডাৰে স্বয়ংক্ৰিয়ভাৱে অনকম্প্ৰেছড ফ্ৰেম হেডাৰ যোগ কৰি দ্ব্যৰ্থতা দূৰ কৰে। ডিপেক কৰাৰ সময়ত মেজিক, সংস্কৰণ, সংৰক্ষিত বিট, মূল দৈৰ্ঘ্য, কম্প্ৰেছন-ডিকম্প্ৰেছন অনুপাত আৰু CRC-32 চেকছাম যাচাই কৰা হয়; পেক কৰা নোহোৱা ডেটা পোনপটীয়াকৈ জিৰো-কপিৰে ঘূৰাই দিয়া হয়।

## ব্যৱহাৰৰ উদাহৰণ

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // দীঘলীয়া কম্প্ৰেছযোগ্য ল’ডক CRC32-সহ LZ4 ফ্ৰেম হিচাপে পেক কৰা হয়।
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

  // ছোট ল’ড মূল বাইট হিচাপে পোনপটীয়াকৈ ঘূৰাই দিয়া হয়, অতিৰিক্ত ফ্ৰেম হেডাৰ পেক নকৰা হয়।
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC-ৰে আৰম্ভ হোৱা মূল ল’ডক ডিপেকৰ সময়ত দ্ব্যৰ্থতা প্ৰতিৰোধৰ বাবে সদায় ফ্ৰেম হিচাপে পেক কৰা হয়।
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

  // হট পাথত আউটপুট বাফাৰ আৰু কম্প্ৰেছনৰ অস্থায়ী বাফাৰ পুনৰ ব্যৱহাৰ কৰা হয়।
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

## ইণ্টাৰফেইচৰ ব্যাখ্যা

- `Frame::pack_adaptive`: অনুকূলীয় পেকিং; ছোট ডেটা আৰু কম্প্ৰেছ কৰিব নোৱাৰা ডেটা মূল ৰূপতেই ঘূৰাই দিয়ে, আৰু ফ্ৰেম মেজিকৰ প্ৰিফিক্স থকা ডেটাত বাধ্যতামূলকভাৱে ফ্ৰেম যোগ কৰে।
- `Frame::pack_adaptive_into`: কলাৰে প্ৰদান কৰা আউটপুট বাফাৰত লিখে আৰু `scratch` অস্থায়ী বাফাৰ পুনৰ ব্যৱহাৰ কৰে, যাৰ ফলত পুনৰ বণ্টন আৰু শেষৰ শূন্যীকৰণ প্ৰতিৰোধ হয়।
- `Frame::unpack`: কম্প্ৰেছড ফ্ৰেম যাচাই কৰি ডিপেক কৰে; ফ্ৰেমবিহীন বা অনকম্প্ৰেছড ফ্ৰেমৰ ক্ষেত্ৰত ইনপুট স্লাইচ পোনপটীয়াকৈ ব’ৰ’ কৰে, আৰু LZ4 ফ্ৰেম ডিকম্প্ৰেছ কৰাৰ পিছত মালিকানাধীন বাইট ভেক্টৰ ঘূৰাই দিয়ে।
- `Frame::unpack_with_max`: ব্যৱহাৰকাৰী-নিৰ্ধাৰিত ডিকম্প্ৰেছন সীমা ব্যৱহাৰ কৰি ডিপেক আৰু যাচাই সম্পন্ন কৰে।
- `Frame::is_frame`: বাইট স্লাইচটো `FRAME_MAGIC`-ৰে আৰম্ভ হয় নে নহয় সেয়া নিৰ্ণয় কৰে।
- `FrameBody`: ডিপেকৰ ফলাফলৰ এনাম; ইয়াত ব’ৰ’ কৰা স্লাইচ `Borrowed` আৰু মালিকানাধীন ডেটা `Owned` অন্তৰ্ভুক্ত।
- `FrameCodec`: ফ্ৰেম হেডাৰ এনক’ডিং ফৰ্মেটৰ এনাম (`None` আৰু `Lz4`); ইয়াত `tag` আৰু `from_tag` ৰূপান্তৰ পদ্ধতি আছে।
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: ফ্ৰেম ফৰ্মেটৰ মেজিক, সংস্কৰণ নম্বৰ, স্থায়ী হেডাৰ দৈৰ্ঘ্য, ডিফল্ট সৰ্বাধিক ডিকম্প্ৰেছন দৈৰ্ঘ্য আৰু কম্প্ৰেছন থ্ৰেছহোল্ডৰ ধ্ৰুৱক।
- `Error` আৰু `Result`: কাট-অফ হোৱ

## নিৰ্ভৰশীলতা

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
