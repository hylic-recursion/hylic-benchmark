//! Module simulation — realistic workload.
//! Dependency graph resolution with simulated file parsing and I/O.
//! Reproduce: make -C hylic-benchmark _bench-modsim

#[path = "support/mod.rs"]
mod support;

use criterion::{Criterion, criterion_group, criterion_main};
use hylic::exec::funnel;
use std::hint::black_box;
use support::executor_set::{ExecutorSet, FunnelSpecs};
use support::{bench_cell, module_sim, runners};

fn bench_modsim(c: &mut Criterion) {
    let nw = support::config::bench_workers();

    funnel::Pool::with(nw, |fpool| {
        let es = ExecutorSet {
            fpool,
            nw,
            funnel: FunnelSpecs::new(nw),
        };
        let mut group = c.benchmark_group("modsim");

        for spec in module_sim::all_module_scenarios(false) {
            let sim = module_sim::prepare(&spec);
            let p = module_sim::as_problem(&sim);

            let mut all = runners::all_hylic_runners(&p, &es);
            all.extend(module_sim::vanilla_baselines(&sim));

            for r in &all {
                bench_cell(&mut group, r.name, &p.name, |b, _| {
                    b.iter(|| black_box((r.run)()))
                });
            }
        }

        group.finish();
    });
}

criterion_group!(benches, bench_modsim);
criterion_main!(benches);
