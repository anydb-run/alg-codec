use std::{hint::black_box, time::Instant};

use chunk_aead::{AeadAlg, AeadKey, ChunkCfg, ChunkCoalescer, DEFAULT_CHUNK_PLAIN_LEN, Error};

fn bench_alg(alg: AeadAlg, label: &str, payload: &[u8], iters: u32) -> Result<(), Error> {
  let key = [0x4bu8; 32];
  let aad = b"bench-aad-context";
  let expanded = AeadKey::new(alg, &key)?;
  let mut sealed = Vec::with_capacity(payload.len() + 64);
  let mut plain = Vec::with_capacity(payload.len());

  let mb = (payload.len() as f64 * f64::from(iters)) / (1024.0 * 1024.0);

  let t_seal = Instant::now();
  for i in 0..iters {
    sealed.clear();
    expanded.seal_chunk_into(aad, u64::from(i), black_box(payload), &mut sealed)?;
    black_box(&sealed);
  }
  let dt_seal = t_seal.elapsed();

  let t_open = Instant::now();
  for i in 0..iters {
    sealed.clear();
    expanded.seal_chunk_into(aad, u64::from(i), payload, &mut sealed)?;
    plain.clear();
    expanded.open_chunk_into(aad, u64::from(i), black_box(&sealed), &mut plain)?;
    black_box(&plain);
  }
  let dt_round = t_open.elapsed();

  println!(
    "[{label}] seal={:.1} MiB/s ({dt_seal:?}) seal+open={:.1} MiB/s ({dt_round:?})",
    mb / dt_seal.as_secs_f64(),
    mb / dt_round.as_secs_f64(),
  );
  Ok(())
}

fn bench_coalescer(payload: &[u8], iters: u32) -> Result<(), Error> {
  let key = [0x7eu8; 32];
  let aad = b"coalesce-bench";
  let cfg = ChunkCfg::default();
  let mb = (payload.len() as f64 * f64::from(iters)) / (1024.0 * 1024.0);

  let t0 = Instant::now();
  for _ in 0..iters {
    let mut co = ChunkCoalescer::new(cfg, Some((&key, aad)), payload.len() as u64)?;
    for chunk in payload.chunks(128 * 1024) {
      co.push_owned_chunk(chunk.to_vec())?;
      while co.pump_pending()? {
        while let Some(block) = co.pop_ready_chunk() {
          black_box(block);
        }
      }
    }
    co.finish()?;
    while let Some(block) = co.pop_ready_chunk() {
      black_box(block);
    }
    black_box(co.into_stats());
  }
  let dt = t0.elapsed();
  println!(
    "[coalescer-1MiB] {:.1} MiB/s ({dt:?})",
    mb / dt.as_secs_f64()
  );
  Ok(())
}

fn main() -> Result<(), Error> {
  let chunk_64k = vec![0x3du8; DEFAULT_CHUNK_PLAIN_LEN as usize];
  let stream_1m = vec![0x5au8; 1024 * 1024];

  bench_alg(AeadAlg::Aes256Gcm, "aes256gcm-64KiB", &chunk_64k, 2_000)?;
  bench_alg(
    AeadAlg::ChaCha20Poly1305,
    "chacha20poly1305-64KiB",
    &chunk_64k,
    2_000,
  )?;
  bench_coalescer(&stream_1m, 100)?;
  Ok(())
}
