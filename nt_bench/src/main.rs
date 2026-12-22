//! nt_syntax / serde_nt performance benchmark (baseline: nested-text + its serde implementation).
//!
//! Run: cargo run --profile bench -p nt_bench

use std::{
  alloc::{GlobalAlloc, Layout, System},
  borrow::Cow,
  collections::BTreeMap,
  hint::black_box,
  sync::atomic::{AtomicUsize, Ordering},
  time::Instant,
};

use nested_text::Top;
use serde::{Deserialize, Serialize};

// ---- Allocation counting ----
struct Count;
static ALLOC: AtomicUsize = AtomicUsize::new(0);

// SAFETY: all three methods forward counting and memory operations verbatim to `System`; the allocator contract is guaranteed by `System`;
// counting only uses Relaxed atomic increments and does not affect memory semantics.
unsafe impl GlobalAlloc for Count {
  unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
    ALLOC.fetch_add(1, Ordering::Relaxed);
    // SAFETY: forward directly to the global system allocator `System`
    unsafe { System.alloc(layout) }
  }
  unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
    // SAFETY: `ptr` and `layout` are passed in pair by the caller per the `GlobalAlloc` contract and forwarded to `System`
    unsafe { System.dealloc(ptr, layout) }
  }
  unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
    ALLOC.fetch_add(1, Ordering::Relaxed);
    // SAFETY: `ptr`, `layout` and `size` are passed by the caller per the `GlobalAlloc` contract and forwarded to `System`
    unsafe { System.realloc(ptr, layout, size) }
  }
}

#[global_allocator]
static GLOBAL: Count = Count;

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
struct Section {
  name: String,
  desc: String,
  tag_li: Vec<String>,
  nest: BTreeMap<String, String>,
}

type Doc = BTreeMap<String, Section>;

#[derive(Deserialize, Debug)]
struct BorrowedSection<'a> {
  name: &'a str,
  #[serde(borrow)]
  desc: Cow<'a, str>,
  tag_li: Vec<&'a str>,
  nest: BTreeMap<&'a str, &'a str>,
}

type BorrowedDoc<'a> = BTreeMap<&'a str, BorrowedSection<'a>>;

fn sample(n: usize) -> Doc {
  (0..n)
    .map(|i| {
      (
        format!("sec{i}"),
        Section {
          name: format!("名称 {i}"),
          desc: format!("第一行 {i}\n第二行\n第三行"),
          tag_li: vec!["甲".into(), "乙".into(), "丙".into()],
          nest: BTreeMap::from([("a".into(), "1".into()), ("b".into(), "2".into())]),
        },
      )
    })
    .collect()
}

fn bench<F: FnMut()>(name: &str, round_n: u32, mut f: F) {
  for _ in 0..10 {
    f();
  }
  let alloc = ALLOC.load(Ordering::Relaxed);
  let start = Instant::now();
  for _ in 0..round_n {
    f();
  }
  let elapsed = start.elapsed();
  let alloc = (ALLOC.load(Ordering::Relaxed) - alloc) as f64 / f64::from(round_n);
  println!(
    "{name:<28} {:>9.2?}/次  分配 {:>8.0} 次/次",
    elapsed / round_n,
    alloc
  );
}

fn main() {
  let doc = sample(200);
  let text = serde_nt::to_string(&doc).unwrap();
  println!("基准：nt_syntax / serde_nt vs nested-text\n");

  // Parsing layer
  bench("nt_syntax::validate", 200, || {
    nt_syntax::validate(&text).unwrap();
    black_box(());
  });
  bench("nt_syntax::parse", 200, || {
    black_box(nt_syntax::parse(&text).unwrap());
  });
  bench("nested_text::loads", 200, || {
    black_box(nested_text::loads(&text, Top::Any).unwrap());
  });

  // serde deserialization (owned vs zero-copy borrowed)
  bench("serde_nt::from_str (owned)", 200, || {
    black_box(serde_nt::from_str::<Doc>(&text).unwrap());
  });
  bench("serde_nt::from_str (borrow)", 200, || {
    black_box(serde_nt::from_str::<BorrowedDoc>(&text).unwrap());
  });
  bench("nested_text::from_str", 200, || {
    black_box(nested_text::from_str::<Doc>(&text).unwrap());
  });

  // Serialization
  bench("serde_nt::to_string", 200, || {
    black_box(serde_nt::to_string(&doc).unwrap());
  });
  bench("nested_text::to_string", 200, || {
    black_box(nested_text::to_string(&doc).unwrap());
  });

  // Cross-check: both implementations deserialize to the same result, the zero-copy and owned versions match field by field, and serialization round-trips
  let a: Doc = serde_nt::from_str(&text).unwrap();
  let b: Doc = nested_text::from_str(&text).unwrap();
  let borrowed: BorrowedDoc = serde_nt::from_str(&text).unwrap();
  assert_eq!(a, b);
  assert_eq!(borrowed.len(), a.len());
  for (key, v) in &borrowed {
    let owned = &a[*key];
    assert_eq!(v.name, owned.name);
    assert_eq!(v.desc, owned.desc);
    assert_eq!(v.tag_li, owned.tag_li);
    assert_eq!(v.nest.len(), owned.nest.len());
    for (k, val) in &v.nest {
      assert_eq!(owned.nest.get(*k).map(String::as_str), Some(*val));
    }
  }
  {
    let value = &a;
    let t = serde_nt::to_string(value).unwrap();
    assert_eq!(serde_nt::from_str::<Doc>(&t).unwrap(), *value);
  }
  println!("\n语义一致性校验通过");
}
