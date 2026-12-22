# lz4_frame

தன்னிசை LZ4 அழுத்தத் திரள் குறியீட்டு/விசெயலி, IEEE CRC-32 முழுமை சரிபார்ப்புடன்.

குறுகிய சுமைகளும் அழுத்த முடியாதத் தரவுகளும் அசல் பைட் வடிவிலேயே வெளியிடப்படும்; LZ4 அழுத்தத்திற்குப் பின் மொத்த அளவு குறைந்தால் மட்டுமே அழுத்திய திரள் தலைப்பையும் சுமையையும் எழுதப்படும். மந்திர எண்ணால் தொடங்கும் அசல் சுமைகளுக்கு, குறியீட்டு/விசெயலி தானாகவே அழுத்தப்படாத திரள் தலைப்பைச் சேர்த்து இருரூபீயத்தை நீக்கும். திறக்கும்போது மந்திர எண், பதிப்பு, ஒதுக்கப்பட்ட பிட்கள், அசல் நீளம், அழுத்த விரிவாக்க விகிதம் மற்றும் CRC-32 சரிபார்ப்புத்தொகை ஆகியவை சரிபார்க்கப்படும்; சுழுவடங்கிக்கோடாத தரவு நேரடியாகப் பூஜ்ஜிய நகர்வால் கொடுப்பனவாகத் திருப்பி வழங்கப்படும்.

## பயன்பாட்டு எடுத்துக்காட்டு

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // நீளமான, அழுத்தக்கூடிய சுமைகள் CRC32 உடன் கூடிய LZ4 திரள்களாகச் சுழுவடங்கிக்கோடுவதப்படும்.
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

  // குறுகிய சுமைகள் கூடுதல் திரள் தலைப்பின்றி அசல் பைட்களாகவே நேரடியாகத் திருப்பி வழங்கப்படும்.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC-ஆல் தொடங்கும் அசல் சுமைகள், திறக்கும்போது ஏற்படக்கூடிய குழப்பத்தைத் தவிர்க்க எப்போதும் திரள்களாகச் சுழுவடங்கிக்கோடுவதப்படும்.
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

  // அதிகப் பயன்பாட்டுப் பாதைகளில் வெளியீட்டு வ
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

## இடைமுக விளக்கம்

- `Frame::pack_adaptive`: தகவமைப்பு பேக்கிங்; குறுகிய தரவும் சுருக்க முடியாத தரவும் அப்படியே திருப்பப்படும், ஃப்ரேம் மேஜிக் முன்னொட்டுள்ள தரவு கட்டாயமாக ஃப்ரேம் செய்யப்படும்.
- `Frame::pack_adaptive_into`: அழைப்பாளர் வழங்கிய வெளியீட்டு இடையகத்தில் எழுதி, `scratch` தற்காலிக இடையகத்தை மீண்டும் பயன்படுத்தி, மீண்டும் மீண்டும் ஒதுக்கீடு செய்வதையும் இறுதிப் பகுதியைப் பூஜ்ஜியமாக்குவதையும் தவிர்க்கும்.
- `Frame::unpack`: சுருக்கப்பட்ட ஃப்ரேம்களைச் சரிபார்த்து விரிக்கும்; ஃப்ரேம் செய்யப்படாத அல்லது சுருக்கப்படாத ஃப்ரேம்கள் உள்ளீட்டு ஸ்லைஸை நேரடியாகக் கடன் வாங்கும், LZ4 ஃப்ரேம் விரிக்கப்பட்ட பிறகு உரிமையுள்ள பைட் வெக்டரைத் திருப்பித் தரும்.
- `Frame::unpack_with_max`: தனிப்பயன் அழுத்தம் நீக்கும் வரம்பைப் பயன்படுத்தி அன்பேக் சரிபார்ப்பைச் செய்யும்.
- `Frame::is_frame`: பைட் ஸ்லைஸ் `FRAME_MAGIC` உடன் தொடங்குகிறதா எனத் தீர்மானிக்கும்.
- `FrameBody`: அன்பேக் முடிவு எனம், கடன் வாங்கிய ஸ்லைஸ் `Borrowed` மற்றும் உரிமையுள்ள `Owned` ஆகியவற்றை உள்ளடக்கும்.
- `FrameCodec`: ஃப்ரேம் தலைப்பு குறியாக்க வடிவ எனம் (`None` மற்றும் `Lz4`), `tag` மற்றும் `from_tag` மாற்று முறைகளை வழங்கும்.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: ஃப்ரேம் வடிவ மேஜிக் எண், பதிப்பு எண், நிலையான தலைப்பு நீளம், இயல்புநிலை அதிகபட்ச அழுத்தம் நீக்கும் நீளம் மற்றும் சுருக்க வரம்பு மாறிலிகள்.
- `Error` மற்றும் `Result`: துண்டிக்கப்பட்ட ஃப்ரேம் தலைப்பு, அறியப்படாத குறியாக்கம், பதிப்பு பொருந்தாமை, ஒதுக்கப்பட்ட பிட்கள் பூஜ்ஜியமற்றிருப்பது, நீள வரம்பு மீறல் மற்றும் CRC-32 சரிபார்ப்புத் தோல்வி ஆகிய பிழைகளை உள்ளடக்கும்.

## சார்புகள்

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
