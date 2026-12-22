use core::{error::Error as StdError, hint::black_box};
use std::time::{Duration, Instant};

use lz4_frame::{FRAME_MAGIC, Frame};

const SIZE_LI: [usize; 3] = [256, 4096, 65536];
const SAMPLE_COUNT: usize = 15;
const WARMUP_DUR: Duration = Duration::from_millis(20);
const SAMPLE_TARGET_DUR: Duration = Duration::from_millis(15);

#[derive(Clone, Copy)]
enum Kind {
  Compressible,
  Incompressible,
  MagicPrefix,
}

impl Kind {
  const ALL: [Self; 3] = [Self::Compressible, Self::Incompressible, Self::MagicPrefix];

  const fn label(self) -> &'static str {
    match self {
      Self::Compressible => "compressible",
      Self::Incompressible => "incompressible",
      Self::MagicPrefix => "magic_prefix",
    }
  }
}

fn make_payload(size: usize, kind: Kind) -> Vec<u8> {
  match kind {
    Kind::Compressible => {
      let pattern = b"tenant=42,table=orders,region=us-east-1,status=committed,amount=123456;";
      let mut out = Vec::with_capacity(size);
      while out.len() < size {
        let take = (size - out.len()).min(pattern.len());
        out.extend_from_slice(&pattern[..take]);
      }
      out
    }
    Kind::Incompressible => {
      let mut state = 0x1234_5678_9abc_def0u64 ^ (size as u64);
      (0..size)
        .map(|_| {
          state ^= state << 13;
          state ^= state >> 7;
          state ^= state << 17;
          state as u8
        })
        .collect()
    }
    Kind::MagicPrefix => {
      let mut out = make_payload(size, Kind::Incompressible);
      let copy_len = out.len().min(FRAME_MAGIC.len());
      out[..copy_len].copy_from_slice(&FRAME_MAGIC[..copy_len]);
      out
    }
  }
}

fn measure_ns_per_op<F>(mut op: F) -> (f64, f64)
where
  F: FnMut(),
{
  let mut batch = 256usize;
  let warm_start = Instant::now();
  while warm_start.elapsed() < WARMUP_DUR {
    let t0 = Instant::now();
    for _ in 0..batch {
      op();
    }
    let dt = t0.elapsed();
    if dt < Duration::from_millis(2) && batch < (1 << 20) {
      batch *= 2;
    }
  }

  let probe_t0 = Instant::now();
  for _ in 0..batch {
    op();
  }
  let probe_ns = probe_t0.elapsed().as_nanos() as f64;
  if probe_ns > 0.0 {
    let target_ns = SAMPLE_TARGET_DUR.as_nanos() as f64;
    let scaled = ((batch as f64) * (target_ns / probe_ns)) as usize;
    batch = scaled.clamp(64, 1 << 20);
  }

  let mut sample_li = Vec::with_capacity(SAMPLE_COUNT);
  for _ in 0..SAMPLE_COUNT {
    let t0 = Instant::now();
    for _ in 0..batch {
      op();
    }
    let elapsed_ns = t0.elapsed().as_nanos() as f64;
    sample_li.push(elapsed_ns / (batch as f64));
  }
  sample_li.sort_by(f64::total_cmp);
  let median = sample_li[sample_li.len() / 2];
  let p99_idx = ((sample_li.len() * 99) / 100).min(sample_li.len() - 1);
  let p99 = sample_li[p99_idx];
  (median, p99)
}

fn mib_per_sec(bytes: usize, ns: f64) -> f64 {
  if ns <= 0.0 {
    return 0.0;
  }
  (bytes as f64) * 1e9 / (ns * 1024.0 * 1024.0)
}

fn main() -> Result<(), Box<dyn StdError>> {
  println!("lz4_frame benchmark (median ns/op | p99 ns/op | MiB/s)");

  let mut out = Vec::new();
  let mut scratch = Vec::new();

  for &size in &SIZE_LI {
    for &kind in &Kind::ALL {
      let raw = make_payload(size, kind);
      let label = kind.label();

      // Warm up out/scratch for steady-state reuse measurement.
      Frame::pack_adaptive_into(&raw, &mut out, &mut scratch)?;
      let packed = out.clone();

      let (med, p99) = measure_ns_per_op(|| {
        let res = Frame::pack_adaptive_into(black_box(&raw), &mut out, &mut scratch);
        let _ = black_box(res);
        black_box(out.as_slice());
      });
      let tp = mib_per_sec(size, med);
      println!(
        "pack_adaptive_into  size={size:5} {label:<14}: {med:9.2} ns | p99 {p99:9.2} ns | {tp:8.2} MiB/s (out={} B)",
        packed.len()
      );

      let (med, p99) = measure_ns_per_op(|| {
        let res = Frame::pack_adaptive(black_box(&raw));
        let _ = black_box(res);
      });
      let tp = mib_per_sec(size, med);
      println!(
        "pack_adaptive       size={size:5} {label:<14}: {med:9.2} ns | p99 {p99:9.2} ns | {tp:8.2} MiB/s"
      );

      let (med, p99) = measure_ns_per_op(|| {
        let res = Frame::unpack(black_box(&packed));
        let _ = black_box(res);
      });
      let tp = mib_per_sec(size, med);
      println!(
        "unpack              size={size:5} {label:<14}: {med:9.2} ns | p99 {p99:9.2} ns | {tp:8.2} MiB/s"
      );
    }
  }

  Ok(())
}
