# lz4_frame

Адаптивный кодировщик/декодировщик кадров сжатия LZ4 с проверкой целостности по IEEE CRC-32.

Короткие данные и несжимаемые данные выводятся в виде исходных байтов; заголовок и полезная нагрузка сжатого кадра записываются только в том случае, если общий размер после сжатия LZ4 уменьшается. Для исходной полезной нагрузки, начинающейся с магического числа кадра, кодировщик/декодировщик автоматически добавляет заголовок несжатого кадра для устранения неоднозначности. При распаковке проверяются магическое число, версия, зарезервированные биты, исходная длина, коэффициент сжатия и контрольная сумма CRC-32; неинкапсулированные данные возвращаются напрямую через заимствование без копирования.

## Пример использования

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Длинная сжимаемая полезная нагрузка инкапсулируется в кадр LZ4 с CRC32.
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

  // Короткая полезная нагрузка возвращается в виде исходных байтов без дополнительного заголовка кадра.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Исходная полезная нагрузка, начинающаяся с FRAME_MAGIC, всегда инкапсулируется в кадр для предотвращения неоднозначности при распаковке.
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

  // В критическом по времени участке повторно используются буфер вывода и временный буфер сжатия.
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

## Описание интерфейса

- `Frame::pack_adaptive`: адаптивная инкапсуляция; короткие данные и несжимаемые данные возвращаются без изменений, а данные с префиксом магического числа кадра принудительно оборачиваются в кадр.
- `Frame::pack_adaptive_into`: запись в буфер вывода, предоставленный вызывающей стороной, с повторным использованием временного буфера `scratch`, что позволяет избежать повторного выделения памяти и обнуления хвостовой части.
- `Frame::unpack`: проверка и распаковка сжатого кадра; для данных без заголовка или несжатых кадров входной срез заимствуется напрямую, а после декомпрессии кадра LZ4 возвращается вектор байтов, владеющий данными.
- `Frame::unpack_with_max`: выполнение распаковки и проверки с использованием пользовательского ограничения на размер декомпрессии.
- `Frame::is_frame`: определение, начинается ли байтовый срез с `FRAME_MAGIC`.
- `FrameBody`: перечисление результатов распаковки, включающее заимствованный срез `Borrowed` и владеющий данными `Owned`.
- `FrameCodec`: перечисление форматов кодирования заголовка кадра (`None` и `Lz4`), предоставляющее методы преобразования `tag` и `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: константы магического числа формата кадра, номера версии, фиксированной длины заголовка, максимальной длины декомпрессии по умолчанию и порога сжатия.
- `Error` и `Result`: охватывают такие ошибки, как усечение заголовка кадра, неизвестное кодирование, несоответствие версий, ненулевые зарезервированные биты, превышение допустимой длины и сбой проверки CRC-32.

## Зависимости

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
