//! Matrix — full executor comparison.
//! 16 funnel policy variants × 14 workload scenarios + all baselines.
//! Reproduce: make bench-compare (or make -C hylic-benchmark _bench-matrix)

#[path = "support/mod.rs"]
mod support;

use criterion::{Criterion, criterion_group, criterion_main};
use hylic::exec::funnel;
use std::hint::black_box;
use support::executor_set::{ExecutorSet, FunnelSpecs};
use support::scenario::{self, PreparedScenario, Scale};
use support::{baselines, bench_cell, runners};

fn bench_matrix(c: &mut Criterion) {
    let nw = support::config::bench_workers();

    funnel::Pool::with(nw, |fpool| {
        let es = ExecutorSet {
            fpool,
            nw,
            funnel: FunnelSpecs::new(nw),
        };
        let mut group = c.benchmark_group("matrix");

        for def in scenario::all_scenarios(Scale::from_env()) {
            let s = PreparedScenario::from_def(&def, "sm");
            let p = s.as_problem();
            let mut all = runners::all_hylic_runners(&p, &es);
            all.extend(baselines::hand_baselines(&s));
            for r in &all {
                bench_cell(&mut group, r.name, &p.name, |b, _| {
                    b.iter(|| black_box((r.run)()))
                });
            }
        }

        group.finish();
    });
}

criterion_group!(benches, bench_matrix);
criterion_main!(benches);
