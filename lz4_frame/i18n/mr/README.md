# lz4_frame

अनुकूली LZ4 संपीडन फ्रेम एन्कोडर-डिकोडर, IEEE CRC-32 अखंडता तपासणीसह.

लघु लोड आणि असंपीड्य डेटा मूळ बाइट्सच्या स्वरूपात आउटपुट केले जातात; LZ4 संपीडनानंतर एकूण आकार कमी झाल्यासच संपीडित फ्रेम हेडर आणि पेलोड लिहिले जाते. फ्रेम मॅजिकने सुरू होणाऱ्या मूळ लोडसाठी, एन्कोडर-डिकोडर स्वयंचलितपणे अनसंपीडित फ्रेम हेडर जोडून द्व्यर्थता दूर करते. अनपॅकिंगदरम्यान मॅजिक, आवृत्ती, राखीव बिट्स, मूळ लांबी, संपीडन-विस्तार गुणोत्तर आणि CRC-32 चेकसम तपासले जातात; पॅकेजिंग न केलेला डेटा थेट झिरो-कॉपीने परत केला जातो.

## वापराचे उदाहरण

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // दीर्घ आणि संपीड्य लोड CRC32 सह LZ4 फ्रेममध्ये पॅक केले जातात.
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

  // लघु लोड अतिरिक्त फ्रेम हेडरशिवाय मूळ बाइट्समध्येच परत केले जातात.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC ने सुरू होणारा मूळ लोड अनपॅकिंगमधील द्व्यर्थता टाळण्यासाठी नेहमीच फ्रेममध्ये पॅक केला जातो.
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

  // हॉट पाथमध्ये आउटपुट बफर आणि संपीडनासाठीचे तात्पुरते बफर पुनर्वापरले जातात.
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

## इंटरफेसचे स्पष्टीकरण

- `Frame::pack_adaptive`: अनुकूली पॅकिंग; लघु आणि असंपीड्य डेटा मूळ स्वरूपात परत केला जातो, तर फ्रेम मॅजिकने सुरू होणारा डेटा सक्तीने फ्रेममध्ये जोडला जातो.
- `Frame::pack_adaptive_into`: कॉलरने दिलेल्या आउटपुट बफरमध्ये लिहिते आणि `scratch` तात्पुरते बफर पुनर्वापरते, ज्यामुळे वारंवार आवंटन आणि शेवटचे शून्यीकरण टाळता येते.
- `Frame::unpack`: संपीडित फ्रेमची तपासणी करून ते अनपॅक करते; फ्रेम नसलेले किंवा अनसंपीडित फ्रेम इनपुट स्लाइस म्हणून थेट परत केले जातात, तर LZ4 फ्रेम डीकंप्रेस केल्यानंतर मालकी हक्क असलेला बाइट व्हेक्टर परत केला जातो.
- `Frame::unpack_with_max`: सानुकूलित डीकंप्रेशन मर्यादा वापरून अनपॅकिंग आणि तपासणी करते.
- `Frame::is_frame`: बाइट स्लाइस `FRAME_MAGIC` ने सुरू होते की नाही ते निर्धारित करते.
- `FrameBody`: अनपॅकिंग परि
- `FrameCodec`: फ्रेम हेडर एन्कोडिंग फॉरमॅट एन्युमरेशन (`None` आणि `Lz4`), `tag` आणि `from_tag` रूपांतरण पद्धती प्रदान करते.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: फ्रेम फॉरमॅट मॅजिक नंबर, आवृत्ती क्रमांक, स्थिर हेडर लांबी, डीफॉल्ट कमाल डीकंप्रेशन लांबी आणि कॉम्प्रेशन थ्रेशोल्ड स्थिरांक.
- `Error` आणि `Result`: कापलेला फ्रेम हेडर, अज्ञात एन्कोडिंग, आवृत्ती जुळत नाही, राखीव बिट्स शून्य नाही, लांबी मर्यादा ओलांडली आणि CRC-32 तपासणी अयशस्वी यांसारख्या त्रुटी कव्हर करते.

## अवलंबित्वे

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
