# lz4_frame

अनुकूली LZ4 कम्प्रेसन फ्रेम एन्कोडर/डिकोडर, IEEE CRC-32 अखण्डता जाँचसहित।

छोटो पेयलोड र कम्प्रेस गर्न नसकिने डेटालाई मूल बाइटस्वरूपमै आउटपुट गरिन्छ; LZ4 कम्प्रेसनपछि समग्र आकार सानो भएमा मात्र कम्प्रेस्ड फ्रेम हेडर र पेयलोड लेखिन्छ। फ्रेम म्याजिकसँग सुरु हुने मूल पेयलोडका लागि एन्कोडर/डिकोडरले द्व्यर्थता हटाउन स्वतः अनकम्प्रेस्ड फ्रेम हेडर थप्छ। अनप्याकिङका क्रममा म्याजिक, संस्करण, आरक्षित बिटहरू, मूल लम्बाइ, कम्प्रेसन–डिकम्प्रेसन अनुपात र CRC-32 चेकसम जाँचिन्छ; फ्रेम नभएको डेटा भने सिधै जीरो-कपी बोरोजिङ गरी फिर्ता गरिन्छ।

## प्रयोग उदाहरण

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // लामो कम्प्रेस गर्न सकिने पेयलोडलाई CRC32 सहितको LZ4 फ्रेममा प्याक गरिन्छ।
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

  // छोटो पेयलोडलाई थप फ्रेम हेडर नथपी मूल बाइटस्वरूपमै फिर्ता गरिन्छ।
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC सँग सुरु हुने मूल पेयलोडलाई अनप्याकिङको द्व्यर्थता रोक्न सधैं फ्रेममा प्याक गरिन्छ।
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

  // हट पाथमा आउटपुट बफर र कम्प्रेसन अस्थायी बफर पुनःप्रयोग गरिन्छ।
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

## इन्टरफेस विवरण

- `Frame::pack_adaptive`: अनुकूली प्याकिङ; छोटो डेटा र कम्प्रेस गर्न नसकिने डेटालाई मूलस्वरूपमै फिर्ता गरिन्छ, फ्रेम म्याजिक प्रिफिक्स भएका डेटालाई अनिवार्य रूपमा फ्रेम थपिन्छ।
- `Frame::pack_adaptive_into`: कलरले उपलब्ध गराएको आउटपुट बफरमा लेख्दै `scratch` अस्थायी बफर पुनःप्रयोग गरिन्छ, जसले दोहोरो एलोकेसन र अन्त्यमा जीरो-क्लियर गर्ने आवश्यकता हटाउँछ।
- `Frame::unpack`: कम्प्रेस्ड फ्रेमको जाँच गरी अनप्याक गरिन्छ; फ्रेम नभएका वा अनकम्प्रेस्ड फ्रेमका लागि इनपुट स्लाइस सिधै बोरो गरिन्छ, जबकि LZ4 फ्रेम डिकम्प्रेसपछि स्वामित्वसहितको बाइट भेक्टर फिर्ता गरिन्छ।
- `Frame::unpack_with_max`: प्रयोगकर्ताद्वारा तोकिएको डिकम्प्रेसन सीमा प्रयोग गरी अनप्याकिङ जाँच गरिन्छ।
- `Frame::is_frame`: बाइट स्लाइस `FRAME_MAGIC` सँग सुरु हुन्छ कि हुँदैन भन्ने जाँच गरिन्छ।
- `FrameBody`: अनप्याकिङ परिणामको एनम, जसमा बोरो गरिएको स्लाइस `Borrowed` र स्वामित्वसहितको `Owned` समावेश छन्।
- `FrameCodec`: फ्रेम हेडर एन्कोडिङ प्रारूपको एनम (`None` र `Lz4`), जसले `tag` र `from_tag` रूपान्तरण विधिहरू उपलब्ध गराउँछ।
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: फ्रेम प्रारूपका म्याजिक, संस्करण नम्बर, स्थिर हेडर लम्बाइ, डिफल्ट अधिकतम डिकम्प्रेसन लम्बाइ र कम्प्रेसन थ्रेसहोल्डका स्थिरांकहरू।
- `Error` र `Result`: काटिएको फ्रेम हेडर, अज्ञात एन्कोडिङ, संस्करण मेल नखाने, आरक्षित बिटहरू शून्य नहुने, लम्बाइ सीमा उल्लंघन हुने र CRC-3

## निर्भरता

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
