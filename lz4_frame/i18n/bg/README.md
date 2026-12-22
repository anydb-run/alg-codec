# lz4_frame

Адаптивен кодер/декодер на LZ4 компресионни рамки с проверка за цялост по IEEE CRC-32.

Кратките товари и некомпресируемите данни се извеждат в първоначален байтов вид; заглавие и полезен товар на компресирана рамка се записват само когато общият размер след компресия с LZ4 е по-малък. За оригинален товар, започващ с магическия номер на рамката, кодекът автоматично добавя заглавие на некомпресирана рамка, за да премахне двусмислието. При разопаковане се проверяват магическият номер, версията, запазените битове, оригиналната дължина, коефициентът на разширение при компресия и контролната сума CRC-32; неопакованите данни се връщат директно чрез заемане без копиране.

## Пример за употреба

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // По-дългите компресируеми товари се опаковат в LZ4 рамки с CRC32.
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

  // Кратките товари се връщат директно като оригинални байтове, без допълнително опаковане на рамково заглавие.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Оригинален товар, започващ с FRAME_MAGIC, винаги се опакова в рамка, за да се предотврати двусмислие при разопаковане.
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

  // В горещите пътища се преизползват изходният буфер и временният буфер за компресия.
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

## Описание на интерфейса

- `Frame::pack_adaptive`: Адаптивно опаковане — кратките данни и некомпресируемите данни се връщат непроменени, а данните с префикс, равен на магическия номер на рамката, се опаковат принудително в рамка.
- `Frame::pack_adaptive_into`: Записва в изходния буфер, предоставен от извикващия, и преизползва временния буфер `scratch`, като избягва повторни алокации и зануляване на края.
- `Frame::unpack`: Проверява и разопакова компресирани рамки; неопакованите или некомпресираните рамки директно заемат входния срез, а LZ4 рамка след разкомпресиране връща байтов вектор със собственост.
- `Frame::unpack_with_max`: Извършва проверка при разопаковане с потребителски зададен горен лимит за разкомпресиране.
- `Frame::is_frame`: Проверява дали байтовият срез започва с `FRAME_MAGIC`.
- `FrameBody`: Изброяване на резултата от разопаковането, съдържащо заетия срез `Borrowed` и притежаваните данни `Owned`.
- `FrameCodec`: Изброяване на форматите за кодиране на рамковото заглавие (`None` и `Lz4`), предоставящо методите за преобразуване `tag` и `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Константи за магическия номер на рамковия формат, номера на версията, дължината на фиксираното заглавие, максималната дължина при разкомпресиране по подразбиране и прага за компресия.
- `Error` и `Result`: Обхващат грешки като отсечено рамково заглавие, неизвестно кодиране, несъответствие на версията, ненулеви запазени битове, превишаване на дължината и неуспешна проверка CRC-32.

## Зависимости

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
