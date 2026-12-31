#![allow(dead_code)]

pub mod baselines;
pub mod config;
pub mod executor_set;
pub mod module_sim;
pub mod problem;
pub mod runners;
pub mod scenario;
pub mod tree;
pub mod work;

use criterion::{BenchmarkGroup, BenchmarkId, measurement::WallTime};
use std::hint::black_box;

pub fn bench_cell<N, G, A>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    runner: &runners::Runner,
    problem: &problem::BenchProblem<N, G, A>,
) where
    A: hylic::Algebra<N, Out = u64>,
{
    let (mode, scenario) = (runner.name, &problem.name);
    eprintln!("[bench] {mode}/{scenario}");
    assert_eq!((runner.run)(), problem.expected, "{mode}/{scenario}");
    group.bench_function(BenchmarkId::new(mode, scenario), |b| {
        b.iter(|| black_box((runner.run)()))
    });
}
