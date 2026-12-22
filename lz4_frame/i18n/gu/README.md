# lz4_frame

અનુકૂલી LZ4 કમ્પ્રેશન ફ્રેમ એન્કોડર-ડિકોડર, IEEE CRC-32 અખંડતા ચકાસણી સાથે.

ટૂંકા લોડ અને અકમ્પ્રેસ કરી શકાય તેવા ડેટા મૂળ બાઇટ સ્વરૂપમાં આઉટપુટ થાય છે; LZ4 કમ્પ્રેશન પછી કુલ કદ ઘટે ત્યારે જ કમ્પ્રેસ્ડ ફ્રેમ હેડર અને પેલોડ લખાય છે. ફ્રેમ મેજિકથી શરૂ થતા મૂળ લોડ માટે, ડિકોડર સ્વચાલિત રીતે અનકમ્પ્રેસ્ડ ફ્રેમ હેડર ઉમેરે છે જેથી અસ્પષ્ટતા દૂર થાય. અનપૅકિંગ દરમિયાન મેજિક, વર્ઝન, રિઝર્વ્ડ બિટ્સ, મૂળ લંબાઈ, કમ્પ્રેશન-ઇન્ફલેશન રેશિયો અને CRC-32 ચેકસમની ચકાસણી કરાય છે; અનપૅક કરાયેલા ડેટાને ઝીરો-કોપી દ્વારા સીધા પાછા આપવામાં આવે છે.

## ઉપયોગનું ઉદાહરણ

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // લાંબા કમ્પ્રેસ કરી શકાય તેવા લોડને CRC32 સાથે LZ4 ફ્રેમમાં પેક કરવામાં આવે છે.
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

  // ટૂંકા લોડને વધારાના ફ્રેમ હેડર વિના મૂળ બાઇટ્સ તરીકે પાછા આપવામાં આવે છે.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGICથી શરૂ થતા મૂળ લોડને હંમેશાં ફ્રેમમાં પેક કરવામાં આવે છે, જેથી અનપૅકિંગ દરમિયાન અસ્પષ્ટતા ન થાય.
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

  // હોટ પાથમાં આઉટપુટ બફર અને કમ્પ્રેશન સ્ટ્રેચ બફરનું પુનઃઉપયોગ કરવામાં આવે છે.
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

## ઇન્ટરફેસ વિવરણ

- `Frame::pack_adaptive`: અનુકૂલી પેકિંગ; ટૂંકા ડેટા અને અકમ્પ્રેસ કરી શકાય તેવા ડેટા મૂળ સ્વરૂપમાં પાછા આપવામાં આવે છે, જ્યારે ફ્રેમ મેજિકથી શરૂ થતા ડેટામાં ફ્રેમ હેડર ફરજિયાત ઉમેરવામાં આવે છે.
- `Frame::pack_adaptive_into`: કોલર દ્વારા પૂરા પાડેલા આઉટપુટ બફરમાં લખે છે અને `scratch` સ્ટ્રેચ બફરનું પુનઃઉપયોગ કરે છે, જેથી વારંવાર એલોકેશન અને અંતિમ ભાગને શૂન્ય કરવાની જરૂરિયાત ટાળાય છે.
- `Frame::unpack`: કમ્પ્રેસ્ડ ફ્રેમની ચકાસણી કરીને અનપૅક કરે છે; ફ્રેમ વિનાના અથવા અનકમ્પ્રેસ્ડ ફ્રેમને ઇનપુટ સ્લાઇસ તરીકે સીધા પાછા આપે છે, જ્યારે LZ4 ફ્રેમને ડીકમ્પ્રેસ કર્યા પછી માલિકી ધરાવતો બાઇટ વેક્ટર પાછો આપે છે.
- `Frame::unpack_with_max`: કસ્ટમ ડીકમ્પ્રેશન મહત્તમ મર્યાદાનો ઉપયોગ કરીને અનપૅકિંગ અને ચકાસણી કરે છે.
- `Frame::is_frame`: બાઇટ સ્લાઇસ `FRAME_MAGIC`થી શરૂ થાય છે કે નહીં તે નક્કી કરે છે.
- `FrameBody`: અનપૅકિંગ પરિણામનું એન્યુમ, જેમાં બોરો કરેલો સ્લાઇસ `Borrowed` અને માલિકી ધરાવતો `Owned` સામેલ છે.
- `FrameCodec`: ફ્રેમ હેડર એન્કોડિંગ ફોર્મેટનું એન્યુમ (`None` અને `Lz4`), જે `tag` અને `from_tag` રૂપાંતરણ પદ્ધતિઓ પૂરી પાડે છે.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: ફ્રેમ ફોર્મેટ મેજિક નંબર, વર્ઝન નંબર, નિશ્ચિત હેડર લંબાઈ, ડિફૉલ્ટ મહત્તમ ડીકમ્પ્રેસ લંબાઈ અને કમ્પ્રેશન થ્રેશોલ્ડ સ્થિરાંકો.
- `Error` અને `Result`: કપાયેલા ફ્રેમ હેડર, અજ્ઞાત એન્કોડિંગ, અસંગત વર્ઝન, શૂન્યેતર રિઝર્વ્ડ બિટ્સ, લંબાઈ મર્યાદા ઓળંગવી અને CRC-32 ચેકસમ નિષ્ફળતા જેવી ભૂલોને આવરી લે છે.

## આધારિતતાઓ

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
