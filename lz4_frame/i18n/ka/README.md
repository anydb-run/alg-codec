# lz4_frame

ადაპტური LZ4 კომპრესიის ჩარჩოების კოდირებისა და დეკოდირების ალგორითმი, IEEE CRC-32 მთლიანობის შემოწმებით.

მოკლე მუხტები და დაუკომპრესირებელი მონაცემები გამოსატანად თავდაპირველი ბაიტების ფორმით ინარჩუნებს; კომპრესიის ჩარჩოს თავსა და მუხტს წერს მხოლოდ მაშინ, როდესაც LZ4-ით კომპრესირების შემდეგ მთლიანი მოცულობა მცირდება. თუ თავდაპირველი მუხტი იწყება ჩარჩოს მაგიური ნომრით, კოდირებისა და დეკოდირების ალგორითმი ავტომატურად დაამატებს არაკომპრესირებული ჩარჩოს თავს, რათა ორმნიშვნელობა აღმოიფხვრას. დაშლისას შემოწმდება მაგიური ნომერი, ვერსია, რეზერვირებული ბიტები, თავდაპირველი სიგრძე, კომპრესიისა და გაფართოების თანაფარდობა და CRC-32 ჯამი; ჩარჩოს გარეშე მონაცემები კი უშუალოდ, ნულ-დაკოპირების გზით ბრუნდება.

## გამოყენების მაგალითი

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // გრძელი დასაკომპრესირებელი მუხტი დაფარული იქნება CRC32-იანი LZ4 ჩარჩოთი.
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

  // მოკლე მუხტი უშუალოდ თავდაპირველი ბაიტების სახით ბრუნდება, დამატებითი ჩარჩოს თავის გარეშე.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC-ით დაწყებული თავდაპირველი მუხტი ყოველთვის ჩარჩოში დაფარული იქნება, რათა დაშლისას ორმნიშვნელობა არ წარმოიშვას.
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

  // სითბოს მქონე გზებში გამოსატანი ბუფერი და კომპრესიის დროებითი ბუფერი ხელახლა გამოიყენება.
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

## ინტერფეისის აღწერა

- `Frame::pack_adaptive`: ადაპტური დაფარვა; მოკლე და დაუკომპრესირებელი მონაცემები თავდაპირველი სახით ბრუნდება, ხოლო ჩარჩოს მაგიური ნომრით დაწყებული მონაცემები აუცილებლად ჩარჩოში ემატება.
- `Frame::pack_adaptive_into`: წერს მომხმარებლის მიერ მოწოდებულ გამოსატან ბუფერში და ხელახლა იყენებს `scratch` დროებით ბუფერს, რათა თავიდან აიცილოს განმეორებითი ალოკაცია და ბოლოს ნულების დაწერა.
- `Frame::unpack`: ამოწმებს და აშლის კომპრესირებულ ჩარჩოს; ჩარჩოს გარეშე ან დაუკომპრესირებელ ჩარჩოების შემთხვევაში შემავალ სლაისს პირდაპირ იყენებს, ხოლო LZ4-ით დეკომპრესირების შემდეგ საკუთრებამიან ბაიტების ვექტორს ბრუნავს.
- `Frame::unpack_with_max`: დაშლის
- `Frame::is_frame`: განსაზღვრავს, იწყება თუ არა ბაიტების სლაიგი `FRAME_MAGIC`-ით.
- `FrameBody`: გაშლის შედეგის ენუმი, რომელიც მოიცავს გაწლიონებულ სლაიგს `Borrowed` და საკუთრებაში მყოფს `Owned`.
- `FrameCodec`: ჩარჩოს თავის კოდირების ფორმატის ენუმი (`None` და `Lz4`), რომელიც ავლენს `tag` და `from_tag` გარდაქმნის მეთოდებს.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: ჩარჩოს ფორმატის მაგიური რიცხვი, ვერსიის ნომერი, მუდმივი თავის სიგრძე, ნაგულისხმევი მაქსიმალური განუკუმპრესიის სიგრძე და კომპრესიის სავარძილო მუდმივები.
- `Error` და `Result`: მოიცავს ჩამოკვეთილ ჩარჩოს თავს, უცნობ კოდირებას, ვერსიების შეუსაბამობას, მონიშნული ბიტების ნულისგან განსხვავებულობას, სიგრძის ზღვრის გადაკეტვას და CRC-32 შემოწმების წარუმაფესობას მსგავს შეცდომებს.

## ಅವಲಂಬನೆಗಳು

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
