# lz4_frame

مُشفِّر/مُفكِّك ترميز إطارات ضغط LZ4 التكيفي، مع تحقق من السلامة باستخدام IEEE CRC-32.

تُحتفظ الأحمال القصيرة والبيانات غير القابلة للضغط بصيغتها الأصلية من البايتات عند الإخراج؛ ولا يُكتب رأس الإطار المحمَّض والحمولة إلا إذا كان الحجم الإجمالي بعد ضغط LZ4 أصغر. أما بالنسبة للأحمال الأصلية التي تبدأ بالرقم السحري للإطار، فيضيف المُشفِّر/المُفكِّك تلقائيًا رأس إطار غير مضغوط لإزالة أي غموض. وأثناء فك التغليف، يتم التحقق من الرقم السحري ورقم الإصدار والبتات المحجوزة والطول الأصلي ونسبة التوسيع ومجموع CRC-32 التفتيشي، بينما تُعاد البيانات غير المُغلَّفة مباشرةً دون نسخ.

## أمثلة على الاستخدام

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // يتم تغليف الأحمال الطويلة القابلة للضغط في إطار LZ4 مع CRC32.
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

  // تُعاد الأحمال القصيرة مباشرةً كبايتات أصلية، من دون تغليفها برأس إطار إضافي.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // تُغلَّف دائمًا الأحمال الأصلية التي تبدأ بـ FRAME_MAGIC في إطار، لمنع الغموض أثناء فك التغليف.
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

  // تُعاد استخدام مخازن الإخراج المؤقتة ومخازن الضغط المؤقتة في المسارات شائعة الاستخدام.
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

## وصف الواجهة

- `Frame::pack_adaptive`: تغليف تكيفي؛ تُعاد البيانات القصيرة والبيانات غير القابلة للضغط كما هي، بينما تُجبر البيانات التي تسبقها أرقام سحرية للإطار على الإضافة إلى إطار.
- `Frame::pack_adaptive_into`: الكتابة في مخزن الإخراج المؤقت الذي يوفره المستدعي وإعادة استخدام مخزن `scratch` المؤقت، لتجنّب التخصيص المتكرر وتصفير الذيل.
- `Frame::unpack`: التحقق من الإطارات المضغوطة وفك تغليفها؛ أما الإطارات غير المُغلَّفة أو غير المضغوطة فتُعاد مباشرةً باستخدام شريحة الإدخال، بينما تُرجع الإطارات المضغوطة بصيغة LZ4 متجه بايتات يمتلك البيانات بالكامل بعد فك الضغط.
- `Frame::unpack_with_max`: تنفيذ التحقق من فك التغليف باستخدام حدّ أقصى مخصص لفك الضغط.
- `Frame::is_frame`: تحديد ما إذا كانت شريحة البايتات تبدأ بـ `FRAME_MAGIC`.
- `FrameBody`: تعداد لنتائج فك التغليف، يتضمن `Borrowed` الذي يستعير شريحة و`Owned` الذي يمتلك البيانات بالكامل.
- `FrameCodec`: تعداد لتنسيق ترميز رأس الإطار (`None` و`Lz4`)، ويوفّر طريقتي التحويل `tag` و`from_tag`.
- `FRAME_MAGIC`، `FRAME_VERSION`، `FRAME_HEADER_LEN`، `FRAME_RAW_MAX`، `COMPRESS_MIN`: ثوابت الرقم السحري لتنسيق الإطار، ورقم الإصدار، وطول الرأس الثابت، وأقصى طول افتراضي لفك الضغط، وعتبة الضغط.
- `Error` و`Result`: تغطي أخطاء مثل اقتطاع رأس الإطار، والترميز غير المعروف، وعدم تطابق الإصدار، ووجود بتات محجوزة غير صفرية، وتجاوز الحدّ الأقصى للطول، وفشل تحقق CRC-32 التفتيشي.

## التبعيات

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
