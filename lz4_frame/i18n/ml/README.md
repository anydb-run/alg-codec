# lz4_frame

അഡാപ്റ്റീവ് LZ4 കമ്പ്രഷൻ ഫ്രെയിം എൻകോഡർ-ഡീകോഡർ, IEEE CRC-32 ഇന്റഗ്രിറ്റി ചെക്ക് ഉൾപ്പെടെ.

ചെറിയ ലോഡുകളും കമ്പ്രസ് ചെയ്യാനാവാത്ത ഡാറ്റയും ഒറിജിനൽ ബൈറ്റ് രൂപത്തിൽ തന്നെ ഔട്ട്പുട്ട് ചെയ്യും; LZ4 കമ്പ്രഷന് ശേഷം മൊത്തം വലുപ്പം കുറയുമെങ്കിൽ മാത്രമേ കമ്പ്രസ്ഡ് ഫ്രെയിം ഹെഡറും പേലോഡും എഴുതുകയുള്ളൂ. ഫ്രെയിം മാജിക് നമ്പർ ഉൾക്കൊള്ളുന്ന ഒറിജിനൽ ലോഡിന്, അർഥവ്യതിയാനം ഒഴിവാക്കാൻ ഡീകോഡർ ഓട്ടോമാറ്റിക്കായി അകമ്പ്രസ്ഡ് ഫ്രെയിം ഹെഡർ ചേർക്കും. അൺപാക്ക് ചെയ്യുമ്പോൾ മാജിക് നമ്പർ, വേർഷൻ, റിസർവ്ഡ് ബിറ്റുകൾ, ഒറിജിനൽ ദൈർഘ്യം, കമ്പ്രഷൻ-ഡീകമ്പ്രഷൻ അനുപാതം, CRC-32 ചെക്ക്സം എന്നിവ സ്ഥിരീകരിക്കും; പാക്ക് ചെയ്യാത്ത ഡാറ്റയാണെങ്കിൽ സീറോ-കോപ്പിയിലൂടെ നേരിട്ട് തിരികെ നൽകും.

## ഉപയോഗ ഉദാഹരണം

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // കമ്പ്രസ് ചെയ്യാവുന്ന ദീർഘമായ ലോഡുകൾ CRC32 ഉൾപ്പെടുന്ന LZ4 ഫ്രെയിമുകളായി പാക്ക് ചെയ്യപ്പെടും.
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

  // ചെറിയ ലോഡുകൾ അധിക ഫ്രെയിം ഹെഡർ പാക്ക് ചെയ്യാതെ ഒറിജിനൽ ബൈറ്റുകളായി തന്നെ തിരികെ നൽകും.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC ഉൾക്കൊള്ളുന്ന ഒറിജിനൽ ലോഡുകൾ അൺപാക്കിങ് അർഥവ്യതിയാനം ഒഴിവാക്കാൻ എല്ലായ്പ്പോഴും ഫ്രെയിമുകളായി പാക്ക് ചെയ്യപ്പെടും.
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

  // ഹോട്ട് പാതകളിൽ ഔട്ട്പുട്ട് ബഫറും കമ്പ്രഷൻ സ്ക്രാച്ച് ബഫറും പുനഃപ്രയോജനപ്പെടുത്തും.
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

## ഇന്റർഫേസ് വിശദീകരണം

- `Frame::pack_adaptive`: അഡാപ്റ്റീവ് പാക്കിങ്; ചെറിയ ഡാറ്റയും കമ്പ്രസ് ചെയ്യാനാവാത്ത ഡാറ്റയും ഒറിജിനൽ രൂപത്തിൽ തന്നെ തിരികെ നൽകും, ഫ്രെയിം മാജിക് നമ്പർ പ്രീഫിക്സ് ഉള്ള ഡാറ്റയ്ക്ക് നിർബന്ധമായും ഫ്രെയിം ചേർക്കും.
- `Frame::pack_adaptive_into`: കോൾ ചെയ്യുന്നവർ നൽകുന്ന ഔട്ട്പുട്ട് ബഫറിലേക്ക് എഴുതുകയും `scratch` സ്ക്രാച്ച് ബഫർ പുനഃപ്രയോജനപ്പെടുത്തുകയും ചെയ്യും; ഇതിലൂടെ ആവർത്തിത അലോകേഷനും അന്ത്യഭാഗം സീറോക്കളാക്കലും ഒഴിവാക്കാം.
- `Frame::unpack`: കമ്പ്രസ്ഡ് ഫ്രെയിം സ്ഥിരീകരിച്ച് അൺപാക്ക് ചെയ്യും; ഫ്രെയിം ചേർക്കാത്തതോ അകമ്പ്രസ്ഡ് ആയതോ ആയ ഫ്രെയിമുകൾക്ക് ഇൻപുട്ട് സ്ലൈസ് നേരിട്ട് ബോറോ ചെയ്യും, LZ4 ഫ്രെയിം ഡീകമ്പ്രസ് ചെയ്ത ശേഷം ഉടമസ്ഥതയുള്ള ബൈറ്റ് വെക്ടർ തിരികെ നൽകും.
- `Frame::unpack_with_max`: കസ്റ്റം ഡീകമ്പ്രഷൻ പരമാവധി ഉപയോഗിച്ച് അൺപാക്കിങ് സ്ഥിരീകരണം നടത്തും.
- `Frame::is_frame`: ബൈറ്റ് സ്ലൈസ് `FRAME_MAGIC` ഉപയോഗിച്ച് ആരംഭിക്കുന്നുണ്ടോ എന്ന് നിർണയിക്കും.
- `FrameBody`: അൺപാക്കിങ് ഫലങ്ങളുടെ എന്യൂമറ്റ്; ബോറോ ചെയ്ത സ്ലൈസായ `Borrowed`-ഉം ഉടമസ്ഥതയുള്ള ഡാറ്റയായ `Owned`-ഉം ഉൾപ്പെടും.
- `FrameCodec`: ഫ്രെയിം ഹെഡർ എൻകോഡിങ് ഫോർമാറ്റിന്റെ എന്യൂമറ്റ് (`None`-ഉം `Lz4`-ഉം); `tag`-ഉം `from_tag`-ഉം ഉൾപ്പെടുന്ന പരിവർത്തന മെത്തഡുകൾ നൽകും.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: ഫ്രെയിം ഫോർമാറ്റ് മാജിക് നമ്പർ, വേർഷൻ നമ്പർ, സ്ഥിര ഹെഡർ ദൈർഘ്യം, ഡീഫോൾട്ട് പരമാവധി ഡീകമ്പ്രഷൻ ദൈർഘ്യം, കമ്പ്രഷൻ ത്രെഷോൾഡ് എന്നിവയുടെ കോൺസ്റ്റന്റുകൾ.
- `Error`-ഉം `Result`-ഉം: ട്രങ്കേറ്റ് ചെയ്ത ഫ്രെയിം ഹെഡർ, അജ്ഞാത എൻകോഡിങ്, വേർഷൻ പൊരുത്തക്കേട്, റിസർവ്ഡ് ബിറ്റുകൾ സീറോയല്ലാത്തത്, ദൈർഘ്യ പരിധി ലംഘനം, CRC-32 ചെക്ക് പരാജയം തുടങ്ങിയ പിശകുകൾ കൈകാര്യം ചെയ്യും.

## ആശ്രിതത്വങ്ങൾ

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
