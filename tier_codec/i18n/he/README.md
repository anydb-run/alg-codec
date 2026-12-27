# tier_codec

ספריית קידוד/פירוק דחיסה היררכית למנוע אחסון חד־ליבה ללא נעילה, הכוללת מעקף סימני זיהוי מדיה, זיהוי מהיר של אנטרופיה באמצעות FearlessSIMD, הגנה מפני פצצות פירוק, וסירוב תור בשיתוף פעולה מבוסס נתחי זמן.

## תכונות מרכזיות

- שימוש חוזר במצב בתוך הליבה: LocalTierCodec מסומן במפורש כבלתי־ניתן לשליחה בין־שריגים, ומחזיק באופן קבוע טבלת האש של דחיסת lz4_flex ואת מקודד/פותר mzstd הטהור של Rust לשימוש חוזר.
- זיהוי סימנים וזיהוי מהיר של אנטרופיה גבוהה: מזהה אוטומטית סימני זיהוי של נתונים דחוסים כגון JPEG, PNG, WebP, MP4, HEIC, GZIP ו־ZSTD ומעקף אותם ישירות; מדגים קלט גדול באמצעות FearlessSIMD לספירת התפלגויות, ותומך בהעברה שקופה של inherited_high_entropy כדי למנוע בדיקות חוזרות.
- תועלת ומנגנוני בטיחות: כאשר שיעור הדחיסה נמוך מ־3.125% לערך או שהקלט קטן מדי, חוזר אוטומטית ל־Raw; מבצע אימות מחמיר של גבולות הפירוק וחלון הפענוח כדי למנוע פצצות פירוק.
- תזמון גושני בשיתוף פעולה: מספק ממשק גושני אסינכרוני מבוסס Sans-I/O, המפעיל אוטומטית סירוב קורטינה בהתאם לתקציב הזמן.
- רשימת פרישה של מנגנונים ישנים: lz4_frame הקיים עדיין משמש באופן נפרד ב־worker/deploy, kv/format, sql/exec ו־sql/trigger; ייפרש באופן מאוחד לאחר שכל אחד מהם יזמין את המעבר ל־tier_codec.

## הדגמת שימוש

```rust
use tier_codec::{LocalTierCodec, TierProfile};

fn main() {
  let mut codec = LocalTierCodec::new().unwrap();
  let input = b"example-structured-object-payload-for-tier-codec-".repeat(16);
  let enc = codec.encode(&input, TierProfile::Hot, false).unwrap();
  let dec = codec.decode(enc.codec, &enc.payload, enc.raw_len).unwrap();
  assert_eq!(dec, input);
}
```
