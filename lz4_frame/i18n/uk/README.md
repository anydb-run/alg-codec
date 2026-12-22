# lz4_frame

Адаптивний кодер/декодер кадрів стиснення LZ4 із перевіркою цілісності IEEE CRC-32.

Короткі навантаження та нестиснені дані виводяться у вигляді вихідних байтів; заголовок і корисне навантаження стисненого кадру записуються лише тоді, коли загальний розмір після стиснення LZ4 є меншим. Якщо вихідне навантаження починається з магічного числа кадру, кодер/декодер автоматично додає заголовок нестисненого кадру, щоб усунути неоднозначність. Під час розпакування перевіряються магічне число, версія, зарезервовані біти, початкова довжина, коефіцієнт стиснення/розширення та контрольна сума CRC-32; неінкапсульовані дані просто повертаються за допомогою нульового копіювання.

## Приклад використання

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Довге стиснене навантаження інкапсулюється в кадр LZ4 із CRC32.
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

  // Коротке навантаження повертається безпосередньо у вигляді вихідних байтів, без додаткового інкапсулювання в кадр.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Вихідне навантаження, що починається з FRAME_MAGIC, завжди інкапсулюється в кадр, щоб запобігти неоднозначності під час розпакування.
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

  // У критичних шляхах повторно використовуються буфер виводу та тимчасовий буфер стиснення.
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

## Опис інтерфейсу

- `Frame::pack_adaptive`: адаптивне інкапсулювання; короткі дані та нестиснені дані повертаються без змін, а дані з префіксом магічного числа кадру обов'язково інкапсулюються в кадр.
- `Frame::pack_adaptive_into`: запис у наданий викликачем буфер виводу з повторним використанням тимчасового буфера `scratch`, що унеможливлює додаткове виділення пам'яті та нульове заповнення хвоста.
- `Frame::unpack`: перевірка та розпакування стисненого кадру; для кадрів без заголовка або нестиснених кадрів просто повертається посилання на вхідний зріз, а після розпакування кадру LZ4 повертається вектор байтів із правом власності.
- `Frame::unpack_with_max`: виконує розпакування та перевірку з використанням заданого користувачем обмеження на розпакування.
- `Frame::is_frame`: визначає, чи починається зріз байтів із `FRAME_MAGIC`.
- `FrameBody`: перелік результатів розпакування, що містить посилання `Borrowed` та дані з правом власності `Owned`.
- `FrameCodec`: перелік форматів кодування заголовків кадрів (`None` та `Lz4`), що надає методи `tag` і `from_tag` для перетворення.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: константи для магічного числа формату кадру, номера версії, фіксованої довжини заголовка, довжини максимального розпакування за замовчуванням і порогу стиснення.
- `Error` і `Result`: охоплюють такі помилки, як обрізання заголовка кадру, невідоме кодування, невідповідність версій, ненульові зарезервовані біти, перевищення довжини та невдала перевірка CRC-32.

## Залежності

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
