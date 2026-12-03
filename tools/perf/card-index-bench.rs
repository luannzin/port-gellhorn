//! Run from the repository root, after applying the patch to base/:
//! rustc --edition 2024 -O tools/perf/card-index-bench.rs -o card-index-bench
//! Reports CPU lookup costs only, not game FPS or a Windows crossover point.
#[path = "../../base/crates/victory-gpu/src/card_index.rs"]
mod card_index;

use std::hint::black_box;
use std::time::{Duration, Instant};

fn measure(mut f: impl FnMut() -> usize) -> f64 {
    for _ in 0..100 {
        black_box(f());
    }
    let start = Instant::now();
    let mut iterations = 0u64;
    while start.elapsed() < Duration::from_millis(150) {
        for _ in 0..100 {
            black_box(f());
        }
        iterations += 100;
    }
    start.elapsed().as_nanos() as f64 / iterations as f64
}

fn main() {
    println!("declared,looked,pattern,linear_ns,index_ns,ratio,index_used");
    for (declared, looked) in [
        (0, 128),
        (8, 32),
        (32, 128),
        (64, 256),
        (256, 512),
        (1024, 2048),
    ] {
        // Aligned addresses resemble Arc identities, without retaining resources.
        let ids: Vec<_> = (0..declared).map(|i| 0x10000 + i * 256).collect();
        for pattern in ["hits", "misses", "mixed"] {
            let queries: Vec<_> = (0..looked)
                .map(|i| {
                    let id = if declared == 0 { i } else { i % declared };
                    let offset = match pattern {
                        "misses" => 128,
                        "mixed" if i % 2 == 0 => 128,
                        _ => 0,
                    };
                    0x10000 + id * 256 + offset
                })
                .collect();
            let run = |enabled| {
                card_index::with_index(
                    black_box(&ids).iter().copied(),
                    queries.len(),
                    enabled,
                    |index| {
                        queries
                            .iter()
                            .filter(|q| {
                                index.map_or_else(
                                    || ids.contains(black_box(q)),
                                    |s| s.contains(black_box(q)),
                                )
                            })
                            .count()
                    },
                )
            };
            assert_eq!(run(false), run(true));
            // Alternate measurement order across cases.
            let (linear, indexed) = if declared % 3 == 0 {
                let indexed = measure(|| run(true));
                (measure(|| run(false)), indexed)
            } else {
                (measure(|| run(false)), measure(|| run(true)))
            };
            println!(
                "{declared},{looked},{pattern},{linear:.2},{indexed:.2},{:.3},{}",
                indexed / linear,
                card_index::worth_indexing(declared, looked)
            );
        }
    }
}
