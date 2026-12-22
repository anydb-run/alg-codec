# lz4_frame

অ্যাডাপটিভ LZ4 কম্প্রেশন ফ্রেম এনকোডার-ডিকোডার, IEEE CRC-32 ইন্টিগ্রিটি চেকসহ।

ছোট লোড ও কম্প্রেস করা যায় না এমন ডেটা মূল বাইট আকারেই আউটপুট হিসেবে ফেরত দেওয়া হয়; LZ4-এ কম্প্রেস করার পর মোট আকার কম হলেই শুধু কম্প্রেসড ফ্রেম হেডার ও পেলোড লেখা হয়। ফ্রেম ম্যাজিক দিয়ে শুরু হওয়া মূল লোডের ক্ষেত্রে এনকোডার-ডিকোডার স্বয়ংক্রিয়ভাবে একটি অনকম্প্রেসড ফ্রেম হেডার যোগ করে দ্ব্যর্থতা দূর করে। আনপ্যাক করার সময় ম্যাজিক, ভার্সন, রিজার্ভড বিট, মূল দৈর্ঘ্য, কম্প্রেশন-এক্সপ্যানশন অনুপাত ও CRC-32 চেকসাম পরীক্ষা করা হয়; প্যাকেজ করা না হওয়া ডেটা সরাসরি জিরো-কপি পদ্ধতিতে ব্যবহার করে ফেরত দেওয়া হয়।

## ব্যবহারের উদাহরণ

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // দীর্ঘ ও কম্প্রেস করা যায় এমন লোড CRC32-সহ LZ4 ফ্রেম হিসেবে প্যাক করা হবে।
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

  // ছোট লোড অতিরিক্ত ফ্রেম হেডার ছাড়াই মূল বাইট হিসেবে ফেরত দেওয়া হবে।
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC দিয়ে শুরু হওয়া মূল লোড আনপ্যাকিংয়ের দ্ব্যর্থতা এড়াতে সর্বদা ফ্রেম হিসেবে প্যাক করা হবে।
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

  // হট পাথে আউটপুট বাফার ও কম্প্রেশনের অস্থায়ী বাফার পুনঃব্যবহার করা হয়।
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

## ইন্টারফেস বিবরণ

- `Frame::pack_adaptive`: অ্যাডাপটিভ প্যাকিং; ছোট ডেটা ও কম্প্রেস করা যায় না এমন ডেটা মূল আকারেই ফেরত দেওয়া হয়, আর ফ্রেম ম্যাজিক প্রিফিক্সযুক্ত ডেটায় বাধ্যতামূলকভাবে ফ্রেম যোগ করা হয়।
- `Frame::pack_adaptive_into`: কলারের প্রদত্ত আউটপুট বাফারে লেখে এবং `scratch` অস্থায়ী বাফার পুনঃব্যবহার করে, ফলে পুনরাবৃত্ত অ্যালোকেশন ও শেষ অংশ শূন্য করার প্রয়োজন হয় না।
- `Frame::unpack`: কম্প্রেসড ফ্রেম যাচাই ও আনপ্যাক করে; ফ্রেমবিহীন বা অনকম্প্রেসড ফ্রেমের ইনপুট স্লাইস সরাসরি ব্যবহার করে, আর LZ4 ফ্রেম ডিকম্প্রেস করার পর মালিকানাসম্পন্ন বাইট ভেক্টর ফেরত দেয়।
- `Frame::unpack_with_max`: কাস্টম ডিকম্প্রেশন সীমা ব্যবহার করে আনপ্যাকিং ও যাচাই সম্পন্ন করে।
- `Frame::is_frame`: বাইট স্লাইসটি `FRAME_MAGIC` দিয়ে শুরু হয় কি না তা নির্ধারণ করে।
- `FrameBody`: আনপ্যাকিং ফলাফলের এনাম; এর মধ্যে রয়েছে ব্যবহারভিত্তিক স্লাইস `Borrowed` এবং মালিকানাসম্পন্ন `Owned`।
- `FrameCodec`: ফ্রেম হেডার এনকোডিং ফরম্যাটের এনাম (`None` ও `Lz4`); `tag` ও `from_tag` রূপান্তর পদ্ধতি প্রদান করে।
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: ফ্রেম ফরম্যাটের ম্যাজিক, ভার্সন নম্বর, স্থির হেডার দৈর্ঘ্য, ডিফল্ট সর্বোচ্চ ডিকম্প্রেশন দৈর্ঘ্য ও কম্প্রেশন থ্রেশহোল্ডের ধ্রুবক।
- `Error` ও `Result`: কাটা পড়া ফ্রেম হেডার, অজানা এনকোডিং, ভার্সনের অমিল, শূন্য নয় এমন রিজার্ভড বিট, সীমা অতিক্রমকারী দৈর্ঘ্য এবং CRC-32 চেকসাম ব্যর্থতাসহ বিভিন্ন ত্রুটি কভার করে।

## নির্ভরতা

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
