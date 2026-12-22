use std::{hint::black_box, time::Instant};

use blob_pack::{PackBuilder, PackView, crc32c_fast, crc32c_scalar};

fn main() {
  let mut builder = PackBuilder::new(1, 6).expect("builder");
  let payload = vec![0x5Au8; 1024];
  let count = 4_096u64;
  let mut id_li = Vec::with_capacity(count as usize);
  for i in 0..count {
    let id = i + 1;
    builder.push(id, &payload).expect("push");
    id_li.push(id);
  }
  let raw = builder.finish().expect("finish");
  let view = PackView::from_bytes(&raw).expect("view");
  let mut batch_out = vec![None; id_li.len()];

  let rounds = 25usize;
  let t0 = Instant::now();
  for _ in 0..rounds {
    for &id in &id_li {
      black_box(view.index().locate(black_box(id)));
    }
  }
  let locate_scalar = t0.elapsed();

  let t1 = Instant::now();
  for _ in 0..rounds {
    view
      .index()
      .locate_batch(black_box(&id_li), black_box(&mut batch_out));
  }
  let locate_batch = t1.elapsed();

  let crc_buf = vec![0xA5u8; 64 * 1024];
  let crc_rounds = 4_000usize;
  let t2 = Instant::now();
  for _ in 0..crc_rounds {
    black_box(crc32c_fast(black_box(&crc_buf)));
  }
  let crc_s8 = t2.elapsed();

  let t3 = Instant::now();
  for _ in 0..crc_rounds {
    black_box(crc32c_scalar(black_box(&crc_buf)));
  }
  let crc_s1 = t3.elapsed();

  println!("entries={count} bytes={}", raw.len());
  println!(
    "locate({} queries): single={locate_scalar:?} batch_simd={locate_batch:?}",
    rounds * id_li.len()
  );
  println!("crc32c(256 MiB): slicing8={crc_s8:?} scalar={crc_s1:?}");
}
