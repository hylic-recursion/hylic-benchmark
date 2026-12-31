//! Simulated module resolution benchmark.
//!
//! Two implementations of the same problem:
//! - "vanilla": written as a day-to-day Rust developer would, no hylic
//! - "hylic": using SeedGraph + Fold + dom:: executor

use hylic::domain::shared as dom;
use std::collections::HashMap;
use std::sync::Arc;

use super::work::{busy_work, spin_wait_us};

// -- Shared types --

#[derive(Clone)]
pub struct ModuleDef {
    pub name: String,
    pub deps: Vec<String>,
}

pub struct ModuleSimSpec {
    pub name: &'static str,
    pub module_count: usize,
    pub branch_factor: usize,
    pub parse_work: u64,
    pub parse_io_us: u64,
    pub accumulate_work: u64,
}

pub struct PreparedModuleSim {
    pub name: String,
    pub registry: Arc<HashMap<String, ModuleDef>>,
    pub root_name: String,
    pub spec: ModuleSimSpec,
}

/// Build a deterministic module registry as a balanced tree.
pub fn prepare(spec: &ModuleSimSpec) -> PreparedModuleSim {
    let mut registry = HashMap::new();
    let mut names: Vec<String> = Vec::new();

    for i in 0..spec.module_count {
        names.push(format!("mod_{}", i));
    }

    // Assign children breadth-first
    let mut next_child = 1usize;
    for i in 0..spec.module_count {
        let mut deps = Vec::new();
        for _ in 0..spec.branch_factor {
            if next_child >= spec.module_count {
                break;
            }
            deps.push(names[next_child].clone());
            next_child += 1;
        }
        registry.insert(
            names[i].clone(),
            ModuleDef {
                name: names[i].clone(),
                deps,
            },
        );
    }

    PreparedModuleSim {
        name: spec.name.to_string(),
        registry: Arc::new(registry),
        root_name: names[0].clone(),
        spec: ModuleSimSpec {
            name: spec.name,
            module_count: spec.module_count,
            branch_factor: spec.branch_factor,
            parse_work: spec.parse_work,
            parse_io_us: spec.parse_io_us,
            accumulate_work: spec.accumulate_work,
        },
    }
}

fn simulate_parse(parse_work: u64, parse_io_us: u64) -> u64 {
    spin_wait_us(parse_io_us);
    if parse_work > 0 { busy_work(parse_work) } else { 0 }
}

// -- Handrolled --

pub fn vanilla_rayon(sim: &PreparedModuleSim) -> u64 {
    use rayon::prelude::*;

    fn resolve(reg: &HashMap<String, ModuleDef>, name: &str, spec: &ModuleSimSpec) -> u64 {
        let deps = &reg[name].deps;
        let mut total = simulate_parse(spec.parse_work, spec.parse_io_us);
        let children: Vec<u64> = if deps.len() <= 1 {
            deps.iter().map(|dep| resolve(reg, dep, spec)).collect()
        } else {
            deps.par_iter().map(|dep| resolve(reg, dep, spec)).collect()
        };
        for child in children {
            if spec.accumulate_work > 0 {
                total = total.wrapping_add(busy_work(spec.accumulate_work));
            }
            total = total.wrapping_add(child);
        }
        total
    }
    resolve(&sim.registry, &sim.root_name, &sim.spec)
}

// -- Hylic implementation (uses shared mode dispatch) --

pub fn hylic_fold(sim: &PreparedModuleSim) -> dom::Fold<String, u64, u64> {
    let pw = sim.spec.parse_work;
    let pio = sim.spec.parse_io_us;
    let aw = sim.spec.accumulate_work;
    let init = move |_name: &String| -> u64 { simulate_parse(pw, pio) };
    let acc = move |heap: &mut u64, child: &u64| {
        if aw > 0 {
            *heap = heap.wrapping_add(busy_work(aw));
        }
        *heap = heap.wrapping_add(*child);
    };
    let fin = |heap: &u64| -> u64 { *heap };
    dom::fold(init, acc, fin)
}

pub fn hylic_treeish(reg: &Arc<HashMap<String, ModuleDef>>) -> hylic::graph::Treeish<String> {
    let reg = reg.clone();
    hylic::graph::treeish_visit(move |name: &String, cb: &mut dyn FnMut(&String)| {
        for dep in &reg[name].deps {
            cb(dep);
        }
    })
}

// -- Scenario definitions --

pub fn all_module_scenarios(large: bool) -> Vec<ModuleSimSpec> {
    let (sm, lg) = if large { (200, 1000) } else { (50, 200) };
    vec![
        ModuleSimSpec {
            name: "small-sparse/fast",
            module_count: sm,
            branch_factor: 3,
            parse_work: 10_000,
            parse_io_us: 0,
            accumulate_work: 1_000,
        },
        ModuleSimSpec {
            name: "small-dense/fast",
            module_count: sm,
            branch_factor: 8,
            parse_work: 10_000,
            parse_io_us: 0,
            accumulate_work: 1_000,
        },
        ModuleSimSpec {
            name: "small-sparse/slow",
            module_count: sm,
            branch_factor: 3,
            parse_work: 200_000,
            parse_io_us: 100,
            accumulate_work: 5_000,
        },
        ModuleSimSpec {
            name: "small-dense/slow",
            module_count: sm,
            branch_factor: 8,
            parse_work: 200_000,
            parse_io_us: 100,
            accumulate_work: 5_000,
        },
        ModuleSimSpec {
            name: "large-sparse/fast",
            module_count: lg,
            branch_factor: 3,
            parse_work: 10_000,
            parse_io_us: 0,
            accumulate_work: 1_000,
        },
        ModuleSimSpec {
            name: "large-dense/fast",
            module_count: lg,
            branch_factor: 8,
            parse_work: 10_000,
            parse_io_us: 0,
            accumulate_work: 1_000,
        },
        ModuleSimSpec {
            name: "large-sparse/slow",
            module_count: lg,
            branch_factor: 3,
            parse_work: 200_000,
            parse_io_us: 100,
            accumulate_work: 5_000,
        },
        ModuleSimSpec {
            name: "large-dense/slow",
            module_count: lg,
            branch_factor: 8,
            parse_work: 200_000,
            parse_io_us: 100,
            accumulate_work: 5_000,
        },
    ]
}

/// Build a BenchProblem<String> from a prepared module sim.
pub fn as_problem(sim: &PreparedModuleSim) -> super::problem::BenchProblem<String> {
    let fold = hylic_fold(sim);
    let treeish = hylic_treeish(&sim.registry);
    let expected = dom::FUSED.run(&fold, &treeish, &sim.root_name);
    super::problem::BenchProblem {
        name: sim.name.clone(),
        fold,
        treeish,
        root: sim.root_name.clone(),
        expected,
    }
}

/// Vanilla baselines (domain-specific, no hylic).
pub fn vanilla_baselines<'a>(sim: &'a PreparedModuleSim) -> Vec<super::runners::Runner<'a>> {
    use super::runners::Runner;
    vec![Runner {
        name: "vanilla.rayon",
        run: Box::new(|| vanilla_rayon(sim)),
    }]
}
