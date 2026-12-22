# lz4_frame

አዳፍጥ የLZ4 የኮምፕሬሽን ፍሬም ኢንኮደር/ዲኮደር፣ ከIEEE CRC-32 የሙሉነት ምርመራ ጋር።

አጭር ጭነቶችና ሊጫኑ የማይችሉ መረጃዎች በመጀመሪያው ባይቶች ቅርጽ ይወጣሉ፤ የLZ4 ኮምፕሬሽን ከተደረገ በኋላ አጠቃላይ መጠኑ ከቀነሰ ብቻ የተጫነው የፍሬም ራስና ጭነት ይጻፋል። በፍሬም ማጂክ ቁጥር የሚጀምር የመጀመሪያ ጭነት ሲኖር፣ ኢንኮደር/ዲኮደሩ በራሱ የማይጫን የፍሬም ራስ ይጨምራል። በመልቀቂያ ጊዜ ማጂክ ቁጥሩን፣ ስሪቱን፣ የተጠበቁ ቢቶችን፣ የመጀመሪያውን ርዝመት፣ የኮምፕሬሽንና የመስፋፋት መጠንን እንዲሁም የCRC-32 ማጠቃለያ ይፈትሻል፤ ያልተጠቕለለ መረጃ ግን በዜሮ ኮፒ አሰራር በቀጥታ ይመለሳል።

## የአጠቃቀም ምሳሌ

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // ረዘም ያለና ሊጫን የሚችል ጭነት ከCRC32 ጋር የተደረገ የLZ4 ፍሬም ሆኖ ይጠቕለላል።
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

  // አጭር ጭነቶች ተጨማሪ የፍሬም ራስ ሳይጠቀለሉ በመጀመሪያው ባይቶች ቅርጽ ይመለሳሉ።
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // በFRAME_MAGIC የሚጀምር የመጀመሪያ ጭነት ሁልጊዜ ፍሬም ሆኖ ይጠቕለላል፤ ይህም የመልቀቂያ ግራ መጋባትን ይከላከላል።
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

  // በቀጥታ የሚሠሩ መንገዶ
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

## የኢንተርፌስ መግለጫ

- `Frame::pack_adaptive`፦ ተስማሚ ማሸግ፤ አጭር ውሂብና ሊጫን የማይችል ውሂብ እንደራሱ ይመለሳል፣ ከፍሬም ማጂክ ቅድመ መለያ ጋር የሚመጣ ውሂብ ግን በግድ ፍሬም ይጨመርበታል።
- `Frame::pack_adaptive_into`፦ ጠራሚው የሚያቀርበውን የውጤት ቡፈር ይጽፋል እና `scratch` ጊዜያዊ ቡፈርን እንደገና ይጠቀማል፤ ይህም ደጋግም ማስገደድንና በመጨረሻውን ማጥራትን ይከላከላል።
- `Frame::unpack`፦ የተጫነውን ፍሬም ያረጋግጣል እና ይፈታል፤ ፍሬም ሳይጨመር ወይም ሳይጫን የቀረ ውሂብ የግብዓትን ስሌት በቀጥታ ይጠቀማል፤ የLZ4 ፍሬም ከተፈታ በኋላ ሙሉ ባለቤትነት ያለውን የባይቶ ቬክተር ይመልሳል።
- `Frame::unpack_with_max`፦ በተስተካከለ የማፍቅያ ዝምድና ወሰን የማፍቅያ ማረጋገጫን ያከናውናል።
- `Frame::is_frame`፦ የባይቶ ስሌት በ`FRAME_MAGIC` እንደሚጀምር ይገልጻል።
- `FrameBody`፦ የማፍቅያ ውጤት ኢንሁመሬሽን፤ የሚያልቅ ስሌት `Borrowed` እና ባለቤትነት ያለው `Owned`ን ያካትታል።
- `FrameCodec`፦ የፍሬም ራስ ማስተካከያ ቅርጸት ኢንሁመሬሽን (`None` እና `Lz4`)፤ `tag` እና `from_tag` የመለወጫ ዘዴዎችን ይሰጣል።
- `FRAME_MAGIC`፣ `FRAME_VERSION`፣ `FRAME_HEADER_LEN`፣ `FRAME_RAW_MAX`፣ `COMPRESS_MIN`፦ የፍሬም ቅርጸት ማጂክ፣ የቅጥያ ቁጥር፣ የቋሚ ራስ ርዝመት፣ የነባሪ ከፍተኛ የማፍቅያ ርዝመት እና የማጫን ደረት ቋሚዎች።
- `Error` እና `Result`፦ የተቆረጠ የፍሬም ራስ፣ የማይታወቅ ማስተካከያ፣ የማይስማማ ቅጥያ፣ ዜሮ ያልሆነ የተጠበቀ ቢት፣ ከወሰን የሚበልጥ ርዝመት እና የCRC-32 ማረጋገጫ ስህተትን ጨምሮ ስህተቶችን ይሸፍናሉ።

## ጥገኝነቶች

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
