//! A module resolver, simulated: with hylic and by hand.

use hylic::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

use super::problem::BenchProblem;
use super::runners::Runner;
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

// -- With hylic --

/// ψ
pub struct Requires(Arc<HashMap<String, ModuleDef>>);

impl Coalgebra<String> for Requires {
    fn visit(&self, name: &String, f: &mut dyn FnMut(String)) {
        self.0[name].deps.iter().cloned().for_each(f)
    }
}

/// φ
pub struct Resolving {
    parse_work: u64,
    parse_io_us: u64,
    accumulate_work: u64,
}

impl Algebra<String> for Resolving {
    type Heap = u64;
    type Out = u64;
    fn init(&self, _: &String) -> u64 {
        simulate_parse(self.parse_work, self.parse_io_us)
    }
    fn accumulate(&self, heap: &mut u64, result: u64) {
        if self.accumulate_work > 0 {
            *heap = heap.wrapping_add(busy_work(self.accumulate_work));
        }
        *heap = heap.wrapping_add(result);
    }
    fn finalize(&self, heap: u64) -> u64 {
        heap
    }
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

pub fn as_problem(sim: &PreparedModuleSim) -> BenchProblem<String, Requires, Resolving> {
    let resolving = Resolving {
        parse_work: sim.spec.parse_work,
        parse_io_us: sim.spec.parse_io_us,
        accumulate_work: sim.spec.accumulate_work,
    };
    let pair = hylo(Requires(sim.registry.clone()), resolving);
    BenchProblem::new(sim.name.clone(), pair, sim.root_name.clone())
}

pub fn by_hand(sim: &PreparedModuleSim) -> Runner<'_> {
    Runner {
        name: "vanilla.rayon",
        run: Box::new(|| vanilla_rayon(sim)),
    }
}
