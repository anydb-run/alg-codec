# lz4_frame

အလိုအလျောက် ပြင်ဆင်သော LZ4 ကွပ်ပရက်ရှင်း ဖရိမ် ကုဒ်ခွဲ/ကုဒ်ဖွင့်စနစ်၊ IEEE CRC-32 အပြည့်အစုံစစ်ဆေးမှု ပါဝင်သည်။

လိုဒ်တိုများနှင့် ကွပ်ပရက်ရှင်းမရသော ဒေတာများကို မူလဘိုက်ပုံစံအတိုင်း ထုတ်ပေးသည်။ LZ4 ဖြင့် ကွပ်ပရက်ရှင်းပြီးနောက် စုစုပေါင်းအရွယ်အစား ပိုငယ်သွားသည့်အခါတွင်သာ ကွပ်ပရက်ရှင်းဖရိမ်ခေါင်းစဉ်နှင့် လိုဒ်ကို ရေးသွင်းသည်။ ဖရိမ်မေဂျစ်ဖြင့် စတင်သော မူလလိုဒ်များအတွက် ကုဒ်ခွဲ/ကုဒ်ဖွင့်စနစ်သည် ရှုပ်ထွေးမှုမရှိစေရန် မကွပ်ပရက်ရှင်းဖရိမ်ခေါင်းစဉ်ကို အလိုအလျောက် ထည့်သွင်းပေးသည်။ ဒေတာဖွင့်ရာတွင် မေဂျစ်၊ ဗားရှင်း၊ ထိန်းသိမ်းထားသော ဘစ်များ၊ မူလအလျား၊ ကွပ်ပရက်ရှင်း-ဖောင်းပွမှုအချိုးအစားနှင့် CRC-32 စစ်ဆေးချက်တို့ကို စစ်ဆေးပြီး၊ ဖရိမ်မထုပ်သော ဒေတာများကိုမူ zero-copy ဖြင့် တိုက်ရိုက် ပြန်ပေးသည်။

## အသုံးပြုနမူနာ

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // ကွပ်ပရက်ရှင်းလို့ရသော လိုဒ်ရှည်များကို CRC32 ပါသည့် LZ4 ဖရိမ်များအဖြစ် ထုပ်ပိုးမည်။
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

  // လိုဒ်တိုများကို ဖရိမ်ခေါင်းစဉ် ထပ်မံမထည့်ဘဲ မူလဘိုက်အတိုင်း တိုက်ရိုက်ပြန်ပေးမည်။
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC ဖြင့် စတင်သော မူလလိုဒ်များကို ဒေတာဖွင့်ရာ ရှုပ်ထွေးမှုမဖြစ်စေရန် ဖရိမ်အဖြစ် အမြဲထုပ်ပိုးမည်။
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

  // အမြင့်ဆုံးလုပ်ဆောင်ချက်လမ်းကြောင်းများတွင် ထုတ်လွှတ်ဘာဖာနှင့် ကွပ်ပရက်ရှင်းယာယီဘာဖာများကို ပြန်လည်အသုံးပြုမည်။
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

## အင်တာဖေ့စ်ရှင်းလင်းချက်

- `Frame::pack_adaptive`：အလိုအလျောက် ထုပ်ပိုးမှု—ဒေတာတိုများနှင့် ကွပ်ပရက်ရှင်းမရသော ဒေတာများကို မူလအတိုင်းပြန်ပေးပြီး၊ ဖရိမ်မေဂျစ်ဖြင့် စတင်သော ဒေတာများကိုမူ ဖရိမ်ခေါင်းစဉ် မဖြစ်မနေထည့်မည်။
- `Frame::pack_adaptive_into`：အသုံးပြုသူပေးထားသော ထုတ်လွှတ်ဘာဖာထဲသို့ ရေးသွင်းပြီး `scratch` ယာယီဘာဖာကို ပြန်လည်အသုံးပြုကာ ထပ်တလဲလဲ အလောလေးခွဲခြင်းနှင့် နောက်ဆုံးပိုင်း သုညဖြည့်
- `Frame::unpack`：ဖိသိပ်ထားသော ဖရိမ်ကို စစ်ဆေးပြီး ဖွင့်ထုတ်ပေးသည်။ ဖရိမ်မပါသော သို့မဟုတ် ဖိသိပ်မထားသော ဖရိမ်များတွင် အဝင် slice ကို တိုက်ရိုက်ငှားယူပြီး LZ4 ဖရိမ်ကို ဖိသိပ်ဖွင့်ပြီးနောက် ပိုင်ဆိုင်မှုရှိသော byte vector တစ်ခုကို ပြန်ပေးသည်။
- `Frame::unpack_with_max`：စိတ်ကြိုက်သတ်မှတ်ထားသော ဖိသိပ်ဖွင့်နိုင်မှု အမြင့်ဆုံးတန်ဖိုးဖြင့် ဖွင့်ထုတ်စစ်ဆေးမှုကို ဆောင်ရွက်သည်။
- `Frame::is_frame`：byte slice သည် `FRAME_MAGIC` ဖြင့် စတင်ခြင်း ရှိ/မရှိ ဆုံးဖြတ်သည်။
- ဖွင့်ထုတ်မှုရလဒ် enum ဖြစ်ပြီး ငှားယူထားသော slice `Borrowed` နှင့် ပိုင်ဆိုင်မှုရှိသော `Owned` တို့ ပါဝင်သည်။
- ဖရိမ်ခေါင်းစဉ် ကုဒ်ပြုလုပ်ပုံ format enum (`None` နှင့် `Lz4`) ဖြစ်ပြီး `tag` နှင့် `from_tag` ပြောင်းလဲပေးသော method များကို ပံ့ပိုးပေးသည်။
- `FRAME_MAGIC`、`FRAME_VERSION`、`FRAME_HEADER_LEN`、`FRAME_RAW_MAX`、`COMPRESS_MIN`：ဖရိမ်ပုံစံ၏ magic number၊ ဗားရှင်းနံပါတ်၊ ပုံသေခေါင်းစဉ်အလျား၊ မူလအမြင့်ဆုံးဖိသိပ်ဖွင့်နိုင်သည့်အလျားနှင့် ချုံ့မှုအဆင့်သတ်မှတ်ချက် constant များ။
- ဖရိမ်ခေါင်းစဉ် ဖြတ်တောက်ခံရခြင်း၊ မသိသော ကုဒ်ပြုလုပ်ပုံ၊ ဗားရှင်းမကိုက်ညီခြင်း၊ သီးသန့်ထားသော bit များ သုညမဟုတ်ခြင်း၊ အလျားကန့်သတ်ချက်ကျော်လွန်ခြင်းနှင့် CRC-32 စစ်ဆေးမှု မအောင်မြင်ခြင်း စသည့် အမှားများကို ဖုံးလွှမ်းသည်။

## မှီခိုမှုများ

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
