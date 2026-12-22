# lz4_frame

අනුවර්ති LZ4 සම්පීඩන ෆ්‍රේම් කේතක/විකේතකය, IEEE CRC-32 අඛණ්ඩතා පරීක්ෂාවක් සමඟ.

කෙටි ප්‍රවාහ සහ සම්පීඩනය කළ නොහැකි දත්ත මුල් බයිට් ආකාරයෙන්ම ප්‍රතිදානය කරයි; LZ4 සම්පීඩනයෙන් පසු සමස්ත ප්‍රමාණය අඩු වන විට පමණක් සම්පීඩිත ෆ්‍රේම් ශීර්ෂය සහ ප්‍රවාහය ලියයි. ෆ්‍රේම් මැජික් අගයකින් ආරම්භ වන මුල් ප්‍රවාහ සඳහා, කේතක/විකේතකය ද්විඅර්ථීයතාව ඉවත් කිරීමට ස්වයංක්‍රීයව අසම්පීඩිත ෆ්‍රේම් ශීර්ෂයක් එක් කරයි. විසුළු කිරීමේදී මැජික් අගය, සංස්කරණය, වෙන් කර තැබූ බිටු, මුල් දිග, සම්පීඩන-විස්තාරණ අනුපාතය සහ CRC-32 පරීක්ෂණ එකතුව පරීක්ෂා කරයි; වැස්ට නොකළ දත්ත ශුන්‍ය-පිටපත්කරණයෙන් කෙළින්ම ආපසු ලබා දේ.

## භාවිත උදාහරණය

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // දිගු සහ සම්පීඩනය කළ හැකි ප්‍රවාහ CRC32 සහිත LZ4 ෆ්‍රේම් ලෙස වැසේ.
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

  // කෙටි ප්‍රවාහ අමතර ෆ්‍රේම් ශීර්ෂයක් නොවැසී මුල් බයිට් ලෙසම ආපසු ලබා දේ.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC විසින් ආරම්භ වන මුල් ප්‍රවාහ විසුළු කිරීමේ ද්විඅර්ථීයතාව වැළැක්වීමට සැමවිටම ෆ්‍රේම් ලෙස වැසේ.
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

  // උණුසුම් මාර්ගවල ප්‍රතිදාන බෆර් සහ සම්පීඩන අතුරු බෆර් නැවත භාවිත කරයි.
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

## අතුරුමුහුණත් විස්තර

- `Frame::pack_adaptive`: අනුවර්ති වැසීම; කෙටි දත්ත සහ සම්පීඩනය කළ නොහැකි දත්ත මුල් ආකාරයෙන්ම ආපසු ලබා දේ, ෆ්‍රේම් මැජික් පෙරහුරුවක් සහිත දත්ත අනිවාර්යයෙන්ම ෆ්‍රේම් ලෙස වැසේ.
- `Frame::pack_adaptive_into`: කැඳවුම්කරු සපයන ප්‍රතිදාන බෆරයට ලියා `scratch` අතුරු බෆරය නැවත භාවිත කරයි; නැවත වෙන් කිරීම් සහ අග කොටස ශුන්‍ය කිරීම වැළැක්වේ.
- `Frame::unpack`: සම්පීඩිත රාමුව සත්යාපනය කර විසංකීර්ණ කරයි; රාමු නොකළ හෝ සම්පීඩනය නොකළ රාමු සඳහා ආදාන ස්ලයිසය සෘජුවම ණයට ගනී; LZ4 රාමුව විසංකීර්ණ කිරීමෙන් පසු හිමිකාරිත්වය ඇති බයිට් දෛශිකයක් ලබා දෙයි.
- `Frame::unpack_with_max`: අභිරුචි විසංකරණ ඉහළ සීමාවක් භාවිතා කර විසංකරණ සත්යාපනය සිදු කරයි.
- `Frame::is_frame`: බයිට් ස්ලයිසය `FRAME_MAGIC` වලින් ආරම්භ වේදැයි තීරණය කරයි.
- `FrameBody`: විසංකරණ ප්‍රතිඵල එනුම් වර්ගය වන අතර, එහි ණයට ගත් ස්ලයිසය `Borrowed` සහ හිමිකාරිත්වය ඇති `Owned` ඇතුළත් වේ.
- `FrameCodec`: රාමු ශීර්ෂ කේතන ආකෘති එනුම් වර්ගය (`None` සහ `Lz4`), `tag` සහ `from_tag` පරිවර්තන ක්‍රම සපයයි.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: රාමු ආකෘති මැජික් අංකය, අනුවාද අංකය, ස්ථිර ශීර්ෂ දිග, පෙරනිමි උපරිම විසංකරණ දිග සහ සම්පීඩන සීමාව සඳහා වන නියතයන්.
- `Error` සහ `Result`: කැපුණු රාමු ශීර්ෂ, නොදන්නා කේතනය, අනුවාද නොගැලපීම, රක්ෂිත බිටු ශුන්‍ය නොවීම, දිග සීමාව ඉක්මවීම සහ CRC-32 සත්යාපනය අසාර්ථක වීම වැනි දෝෂ ආවරණය කරයි.

## යැපීම්

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
