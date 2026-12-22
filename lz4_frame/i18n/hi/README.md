# lz4_frame

अनुकूली LZ4 कंप्रेशन फ़्रेम एन्कोडर-डिकोडर, IEEE CRC-32 अखंडता जाँच के साथ।

छोटे लोड और अकंप्रेसेबल डेटा मूल बाइट्स के रूप में आउटपुट किए जाते हैं; कंप्रेस्ड फ़्रेम हेडर और पेलोड केवल तभी लिखे जाते हैं जब LZ4 कंप्रेशन के बाद कुल आकार कम हो। जिन्हें फ़्रेम मैजिक से शुरू होता मूल लोड, उसके लिए एन्कोडर-डिकोडर स्वतः एक अनकंप्रेस्ड फ़्रेम हेडर जोड़ता है ताकि द्व्यर्थता दूर हो जाए। अनपैकिंग के दौरान मैजिक, संस्करण, आरक्षित बिट्स, मूल लंबाई, कंप्रेशन-एक्सपैंशन अनुपात और CRC-32 चेकसम को सत्यापित किया जाता है; बिना फ़्रेम वाले डेटा को सीधे ज़ीरो-कॉपी के माध्यम से उधार लेकर वापस किया जाता है।

## उपयोग का उदाहरण

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // लंबे कंप्रेसेबल लोड्स को CRC32 के साथ LZ4 फ़्रेम में पैक किया जाता है।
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

  // छोटे लोड्स को बिना अतिरिक्त फ़्रेम हेडर के सीधे मूल बाइट्स के रूप में वापस किया जाता है।
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC से शुरू होने वाले मूल लोड्स को हमेशा फ़्रेम में पैक किया जाता है ताकि अनपैकिंग में द्व्यर्थता से बचा जा सके।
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

  // हॉट पाथ में आउटपुट बफ़र और कंप्रेशन स्क्रैच बफ़र का पुन: उपयोग किया जाता है।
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

## इंटरफ़ेस विवरण

- `Frame::pack_adaptive`: अनुकूली पैकिंग; छोटे डेटा और अकंप्रेसेबल डेटा को मूल रूप में वापस किया जाता है, फ़्रेम मैजिक उपसर्ग वाले डेटा में अनिवार्य रूप से फ़्रेम जोड़ा जाता है।
- `Frame::pack_adaptive_into`: कॉलर द्वारा प्रदान किए गए आउटपुट बफ़र में लिखता है और `scratch` स्क्रैच बफ़र का पुन: उपयोग करता है, जिससे बार-बार एलोकेशन और अंत में ज़ीरो-आउट करने से बचा जाता है।
- `Frame::unpack`: कंप्रेस्ड फ़्रेम को सत्यापित और अनपैक करता है; बिना फ़्रेम वाले या अनकंप्रेस्ड फ़्रेम के लिए इनपुट स्लाइस को सीधे उधार लिया जाता है, जबकि LZ4 फ़्रेम के डीकंप्रेशन के बाद स्वामित्व वाला बाइट वेक्टर वापस किया जाता है।
- `Frame::unpack_with_max`: अनुकूलित डीकंप्रेशन सीमा का उपयोग करके अनपैकिंग सत्यापन करता है।
- `Frame::is_frame`: यह निर्धारित करता है कि क्या बाइट स्लाइस `FRAME_MAGIC` से शुरू होता है।
- `FrameBody`: अनपैकिंग परिणाम का एनम, जिसमें उधार लिया गया स्लाइस `Borrowed` और स्वामित्व वाला `Owned` शामिल है।
- `FrameCodec`: फ़्रेम हेडर एन्कोडिंग फ़ॉर्मेट का एनम (`None` और `Lz4`), जो `tag` और `from_tag` रूपांतरण विधियाँ प्रदान करता है।
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: फ़्रेम फ़ॉर्मेट मैजिक, संस्करण संख्या, निश्चित हेडर लंबाई, डिफ़ॉल्ट अधिकतम डीकंप्रेशन लंबाई और कंप्रेशन थ्रेशोल्ड के लिए स्थिरांक।
- `Error` और `Result`: कटे हुए फ़्रेम हेडर, अज्ञात एन्कोडिंग, संस्करण मिसमैच, गैर-शून्य आरक्षित बिट्स, लंबाई सीमा से अधिक और CRC-32 जाँच विफलता जैसी त्रुटियों को कवर करते हैं।

## निर्भरताएँ

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
