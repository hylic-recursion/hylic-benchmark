//! Quick — WIP benchmark for tracking improvements.
//!
//! Subset: real.rayon baseline + 4 funnel variants (pw/sh × arrv/fin, all k4)
//! across 9 workload scenarios. Two Makefile variants:
//!   bench-quick-light  — 20 samples, 5s measure (fast iteration)
//!   bench-quick-heavy  — 150 samples, 40s measure (overnight)
//!
//! Reproduce: make bench-quick-light  (or bench-quick-heavy)

#[path = "support/mod.rs"]
mod support;

use criterion::{Criterion, criterion_group, criterion_main};
use hylic::exec::funnel;
use support::runners::{Runner, runner};
use support::scenario::{self, Scale};
use support::{baselines, bench_cell};

fn bench_quick(c: &mut Criterion) {
    let nw = support::config::bench_workers();

    funnel::Pool::with(nw, |fpool| {
        // OnArrival × k4
        let pw_arrv_k4 = funnel::Spec::for_perworker_arrival(nw)
            .with_wake::<funnel::wake::EveryK<4>>(funnel::wake::every_k::EveryKSpec);
        let sh_arrv_k4 =
            funnel::Spec::for_wide_light(nw).with_wake::<funnel::wake::EveryK<4>>(funnel::wake::every_k::EveryKSpec);
        // OnFinalize × k4
        let pw_fin_k4 = funnel::Spec::for_high_throughput(nw);
        let sh_fin_k4 = funnel::Spec::for_shared_default(nw)
            .with_wake::<funnel::wake::EveryK<4>>(funnel::wake::every_k::EveryKSpec);

        let mut group = c.benchmark_group("quick");

        for def in scenario::quick_scenarios(Scale::from_env()) {
            let p = scenario::prepare(&def, "sm");

            let runners: Vec<Runner> = vec![
                baselines::real_rayon(&p),
                runner("funnel.pw.arrv.k4", &p, pw_arrv_k4.attach(fpool)),
                runner("funnel.sh.arrv.k4", &p, sh_arrv_k4.attach(fpool)),
                runner("funnel.pw.fin.k4", &p, pw_fin_k4.attach(fpool)),
                runner("funnel.sh.fin.k4", &p, sh_fin_k4.attach(fpool)),
            ];

            for r in &runners {
                bench_cell(&mut group, r, &p);
            }
        }

        group.finish();
    });
}

criterion_group!(benches, bench_quick);
criterion_main!(benches);
