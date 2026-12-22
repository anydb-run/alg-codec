//! Systematic Cauchy Reed-Solomon encoder and in-place reconstructor over GF(2^8).

use std::iter::once;

use crate::{
  error::{Error, Result},
  gf::{inv, mul},
  simd::{dot, mul_add_slice, mul_slice},
};

const MAX_SHARD: usize = u8::MAX as usize;
const MAX_LOST_DATA: usize = MAX_SHARD / 2;

/// Systematic Cauchy Reed-Solomon codec supporting any `data_cnt + parity_cnt <= 255`.
#[derive(Debug, Clone)]
pub struct Codec {
  data_cnt: usize,
  parity_cnt: usize,
}

fn check_count(expected: usize, actual: usize) -> Result<()> {
  if actual != expected {
    return Err(Error::ShardCountMismatch { expected, actual });
  }
  Ok(())
}

fn check_len(expected: usize, mut len_li: impl Iterator<Item = usize>) -> Result<()> {
  if let Some(actual) = len_li.find(|&len| len != expected) {
    return Err(Error::ShardLenMismatch { expected, actual });
  }
  Ok(())
}

#[inline]
fn combine<'a, const XOR: bool>(dst: &mut [u8], mut term_li: impl Iterator<Item = (u8, &'a [u8])>) {
  // Amortize setup over several vectors and overwrite on the first group.
  let mut initialized = false;
  if dst.len() >= 256 {
    while term_li.size_hint().0 >= 4 {
      let Some(t0) = term_li.next() else { break };
      let Some(t1) = term_li.next() else {
        if initialized {
          mul_add_slice(t0.0, t0.1, dst);
        } else {
          mul_slice(t0.0, t0.1, dst);
        }
        return;
      };
      let Some(t2) = term_li.next() else {
        if initialized {
          mul_add_slice(t0.0, t0.1, dst);
        } else {
          mul_slice(t0.0, t0.1, dst);
        }
        mul_add_slice(t1.0, t1.1, dst);
        return;
      };
      let Some(t3) = term_li.next() else {
        if initialized {
          mul_add_slice(t0.0, t0.1, dst);
        } else {
          mul_slice(t0.0, t0.1, dst);
        }
        mul_add_slice(t1.0, t1.1, dst);
        mul_add_slice(t2.0, t2.1, dst);
        return;
      };
      if initialized {
        dot::<XOR, true>([t0, t1, t2, t3], dst);
      } else {
        dot::<XOR, false>([t0, t1, t2, t3], dst);
        initialized = true;
      }
    }
  }
  if !initialized && let Some((coeff, src)) = term_li.next() {
    mul_slice(coeff, src, dst);
  }
  for (coeff, src) in term_li {
    mul_add_slice(coeff, src, dst);
  }
}

// Evaluate a product of linear factors, omitting the vanishing factor at a root.
fn product(z: u8, root_li: &[u8]) -> u8 {
  root_li
    .iter()
    .filter(|&&r| r != z)
    .fold(1, |acc, &r| mul(acc, z ^ r))
}

impl Codec {
  /// Constructs a codec for `data_cnt` data shards and `parity_cnt` parity shards.
  pub fn new(data_cnt: usize, parity_cnt: usize) -> Result<Self> {
    if data_cnt == 0 || parity_cnt == 0 || data_cnt.saturating_add(parity_cnt) > MAX_SHARD {
      return Err(Error::InvalidProfile);
    }
    Ok(Self {
      data_cnt,
      parity_cnt,
    })
  }

  /// Number of data shards per stripe.
  #[inline]
  pub fn data_cnt(&self) -> usize {
    self.data_cnt
  }

  /// Number of parity shards per stripe.
  #[inline]
  pub fn parity_cnt(&self) -> usize {
    self.parity_cnt
  }

  /// Total shard count (`data_cnt + parity_cnt`).
  #[inline]
  pub fn total_cnt(&self) -> usize {
    self.data_cnt + self.parity_cnt
  }

  #[inline]
  fn parity_row(&self, row: usize, data_li: &[impl AsRef<[u8]>], dst: &mut [u8]) {
    if row == 0 {
      combine::<true>(dst, data_li.iter().map(|s| (1, s.as_ref())));
      return;
    }
    // Parity and data occupy disjoint coordinates 0..p and p..p+k.
    combine::<false>(
      dst,
      data_li.iter().enumerate().map(|(i, src)| {
        // Scale each Cauchy column by its data coordinate, making row zero all ones.
        let z = (self.parity_cnt + i) as u8;
        (mul(z, inv(row as u8 ^ z)), src.as_ref())
      }),
    );
  }

  /// Encodes `data_li` into `parity_li` in place without allocating.
  pub fn encode(&self, data_li: &[&[u8]], parity_li: &mut [&mut [u8]]) -> Result<()> {
    check_count(self.data_cnt, data_li.len())?;
    check_count(self.parity_cnt, parity_li.len())?;
    let len = data_li[0].len();
    check_len(
      len,
      data_li[1..]
        .iter()
        .map(|s| s.len())
        .chain(parity_li.iter().map(|s| s.len())),
    )?;
    if len != 0 {
      for (row, dst) in parity_li.iter_mut().enumerate() {
        self.parity_row(row, data_li, dst);
      }
    }
    Ok(())
  }

  /// Reconstructs all absent shards marked `false` in `present_li` in place.
  pub fn reconstruct(&self, shard_li: &mut [&mut [u8]], present_li: &[bool]) -> Result<()> {
    self.rebuild::<true>(shard_li, present_li)
  }

  /// Recovers requested data for a degraded read, leaving parity untouched.
  ///
  /// Use empty slices for absent data that the read does not need and for
  /// absent parity. All present shards and requested outputs must cover the
  /// same byte range. The caller must verify each source before marking it present.
  pub fn reconstruct_data(&self, shard_li: &mut [&mut [u8]], present_li: &[bool]) -> Result<()> {
    self.rebuild::<false>(shard_li, present_li)
  }

  fn rebuild<const FULL: bool>(
    &self,
    shard_li: &mut [&mut [u8]],
    present_li: &[bool],
  ) -> Result<()> {
    let total = self.total_cnt();
    check_count(total, shard_li.len())?;
    check_count(total, present_li.len())?;
    let len = if FULL {
      let len = shard_li[0].len();
      check_len(len, shard_li[1..].iter().map(|s| s.len()))?;
      len
    } else {
      let mut used = shard_li
        .iter()
        .zip(present_li)
        .enumerate()
        .filter_map(|(i, (s, &ok))| {
          (ok || (i < self.data_cnt && !s.is_empty())).then_some(s.len())
        });
      let len = used.next().unwrap_or(0);
      check_len(len, used)?;
      len
    };

    let (data_ok, parity_ok) = present_li.split_at(self.data_cnt);
    let lost = data_ok.iter().filter(|&&ok| !ok).count();
    let missing = lost + parity_ok.iter().filter(|&&ok| !ok).count();
    if missing > self.parity_cnt {
      return Err(Error::TooManyMissing {
        missing,
        max_parity: self.parity_cnt,
      });
    }
    if missing == 0 || len == 0 {
      return Ok(());
    }

    if !FULL
      && !data_ok
        .iter()
        .zip(&shard_li[..self.data_cnt])
        .any(|(&ok, s)| !ok && !s.is_empty())
    {
      return Ok(());
    }
    if lost == 1 && parity_ok[0] {
      let Some(idx) = data_ok.iter().position(|&ok| !ok) else {
        return Ok(());
      };
      let (data, parity) = shard_li.split_at_mut(self.data_cnt);
      let (before, rest) = data.split_at_mut(idx);
      let Some((dst, after)) = rest.split_first_mut() else {
        return Ok(());
      };
      combine::<true>(
        dst,
        once(&parity[0])
          .chain(before.iter())
          .chain(after.iter())
          .map(|s| (1, &s[..])),
      );
    } else if lost != 0 {
      self.recover_data(shard_li, data_ok, parity_ok, lost);
    }
    if !FULL || missing == lost {
      return Ok(());
    }
    let (data_li, parity_li) = shard_li.split_at_mut(self.data_cnt);
    for (row, (dst, &ok)) in parity_li.iter_mut().zip(parity_ok).enumerate() {
      if !ok {
        self.parity_row(row, data_li, dst);
      }
    }
    Ok(())
  }

  fn recover_data(
    &self,
    shard_li: &mut [&mut [u8]],
    data_ok: &[bool],
    parity_ok: &[bool],
    lost: usize,
  ) {
    // At most min(k, p) data shards can be recovered. Pick one parity per loss.
    let mut y = [0; MAX_LOST_DATA];
    let mut x = [0; MAX_LOST_DATA];
    let (y, x) = (&mut y[..lost], &mut x[..lost]);
    let p = self.parity_cnt;
    for (slot, i) in y
      .iter_mut()
      .zip((0..self.data_cnt).filter(|&i| !data_ok[i]))
    {
      *slot = (p + i) as u8;
    }
    for (slot, i) in x.iter_mut().zip((0..p).filter(|&i| parity_ok[i])) {
      *slot = i as u8;
    }

    // F(t) = sum z*d_j/(t XOR z), where z is data coordinate p+j. Multiply F by
    // A(t)/B(t), where A and B have roots y and x respectively. The new poles
    // are exactly the k available sources. Their residues give the weights
    // below, using B' at a parity pole. Evaluate at a lost y and undo A'/B.
    let mut source_li = [(0, 0, 0); MAX_SHARD];
    let source_li = &mut source_li[..self.data_cnt];
    let data = (0..self.data_cnt)
      .filter(|&i| data_ok[i])
      .map(|i| (i, (p + i) as u8));
    let parity = x.iter().map(|&z| (self.data_cnt + z as usize, z));
    for (slot, (idx, z)) in source_li.iter_mut().zip(data.chain(parity)) {
      let weight = mul(product(z, y), inv(product(z, x)));
      *slot = (
        idx as u8,
        z,
        if idx < self.data_cnt {
          mul(z, weight)
        } else {
          weight
        },
      );
    }

    for &t in y.iter() {
      let idx = t as usize - p;
      if shard_li[idx].is_empty() {
        continue;
      }
      let scale = mul(product(t, x), inv(mul(t, product(t, y))));
      let (before, rest) = shard_li.split_at_mut(idx);
      let Some((dst, after)) = rest.split_first_mut() else {
        continue;
      };
      combine::<false>(
        dst,
        source_li.iter().map(|&(i, z, weight)| {
          let i = i as usize;
          let src = if i < idx {
            &before[i]
          } else {
            &after[i - idx - 1]
          };
          (mul(scale, mul(weight, inv(t ^ z))), &src[..])
        }),
      );
    }
  }
}
