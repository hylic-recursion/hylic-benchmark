//! Overhead — framework cost.
//! Fused executor vs handrolled recursive baselines. No parallelism.
//! Reproduce: make -C hylic-benchmark _bench-overhead

#[path = "support/mod.rs"]
mod support;

use criterion::{Criterion, criterion_group, criterion_main};
use hylic::prelude::Fused;
use support::runners::runner;
use support::scenario::{self, Scale};
use support::{baselines, bench_cell};

fn bench_overhead(c: &mut Criterion) {
    let mut group = c.benchmark_group("overhead");

    for def in scenario::all_scenarios(Scale::from_env()) {
        let p = scenario::prepare(&def, "sm");
        let all = vec![
            runner("fused", &p, Fused),
            baselines::hand_seq(&p),
            baselines::real_seq(&p),
        ];
        for r in &all {
            bench_cell(&mut group, r, &p);
        }
    }

    group.finish();
}

criterion_group!(benches, bench_overhead);
criterion_main!(benches);
