# lz4_frame

קודק מסגרות דחיסת LZ4 אדפטיבי, עם בדיקת שלמות IEEE CRC-32。

מטענים קצרים ונתונים בלתי ניתנים לדחיסה מוחזרים כבתים מקוריים； כותרת מסגרת דחוסה ומטען נכתבים רק כאשר הנפח הכולל לאחר דחיסת LZ4 קטן יותר。 עבור מטען מקורי המתחיל בקסם המסגרת, הקודק מוסיף אוטומטית כותרת מסגרת לא דחוסה כדי למנוע דו-משמעות。 בעת פריקה מבדקים קסם, גרסה, ביטים שמורים, אורך מקורי, יחס התפשטות הדחיסה וסכום ביקורת CRC-32, ונתונים לא עטופים מוחזרים ישירות ללא העתקה。

## דוגמת שימוש

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // מטענים ארוכים הניתנים לדחיסה יועטפו כמסגרת LZ4 עם CRC32。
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

  // מטענים קצרים מוחזרים ישירות כבתים מקוריים, ללא עטיפת כותרת מסגרת נוספת。
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // מטען מקורי המתחיל ב-FRAME_MAGIC תמיד נעטף במסגרת, כדי למנוע דו-משמעות בעת פריקה。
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

  // בנתיבים חמים יש לעשות שימוש חוזר במאגר הפלט ובמאגר הזמני לדחיסה。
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

## תיאור הממשק

- `Frame::pack_adaptive`: עטיפה אדפטיבית, נתונים קצרים ונתונים בלתי ניתנים לדחיסה מוחזרים כמות שהם, ונתונים עם קידומת קסם המסגרת נאלצים להיעטף במסגרת。
- `Frame::pack_adaptive_into`: כותב אל מאגר פלט שסופק על ידי הקורא ומשתמש מחדש במאגר הזמני `scratch`, כדי להימנע מהקצאות חוזרות ומאיפוס הזנב.
- `Frame::unpack`: מאמת ופורק מסגרת דחוסה; מסגרות ללא מסגור או לא דחוסות שואלות ישירות את פרוסת הקלט; מסגרת LZ4 לאחר פריקה מחזירה וקטור בתים בבעלות.
- `Frame::unpack_with_max`: מבצע אימות פריקה עם מגבלת פריקה מותאמת אישית.
- `Frame::is_frame`: בודק אם פרוסת הבתים מתחילה ב-`FRAME_MAGIC`.
- `FrameBody`: מונה תוצאת פריקה, כולל פרוסה שאולה `Borrowed` ובעלות `Owned`.
- `FrameCodec`: מונה פורמט קידוד כותרת מסגרת (`None` ו-`Lz4`), מספק שיטות המרה `tag` ו-`from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: קבועי מספר קסם של פורמט המסגרת, מספר גרסה, אורך כותרת קבוע, אורך פריקה מרבי ברירת מחדל וסף דחיסה.
- `Error` ו-`Result`: מכסים שגיאות כגון כותרת מסגרת קטועה, קידוד לא ידוע, אי-התאמת גרסה, ביטים שמורים שאינם אפס, חריגה ממגבלת אורך וכשל בבדיקת CRC-32.

## תלויות

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
