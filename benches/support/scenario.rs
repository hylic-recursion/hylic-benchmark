use hylic::prelude::*;
use std::sync::Arc;

use super::problem::BenchProblem;
use super::tree::{self, NodeId, TreeSpec};
use super::work::WorkSpec;

/// Complete benchmark scenario definition.
pub struct ScenarioDef {
    pub name: &'static str,
    pub moniker: &'static str,
    pub tree: TreeSpec,
    pub work: WorkSpec,
}

/// ψ
pub struct Adjacency {
    pub children: Arc<Vec<Vec<NodeId>>>,
    pub work: WorkSpec,
}

impl Coalgebra<NodeId> for Adjacency {
    fn visit(&self, node: &NodeId, f: &mut dyn FnMut(NodeId)) {
        self.work.do_graph();
        self.children[*node].iter().copied().for_each(f)
    }
}

/// φ
pub struct Working(pub WorkSpec);

impl Algebra<NodeId> for Working {
    type Heap = u64;
    type Out = u64;
    fn init(&self, _: &NodeId) -> u64 {
        self.0.do_init()
    }
    fn accumulate(&self, heap: &mut u64, result: u64) {
        self.0.do_accumulate(heap, &result)
    }
    fn finalize(&self, heap: u64) -> u64 {
        self.0.do_finalize(&heap)
    }
}

pub type Scenario = BenchProblem<NodeId, Adjacency, Working>;

pub fn prepare(def: &ScenarioDef, label: &str) -> Scenario {
    let (children, _) = tree::gen_tree(&def.tree);
    let work = def.work.clone();
    let graph = Adjacency {
        children,
        work: work.clone(),
    };
    BenchProblem::new(format!("{}/{}", def.moniker, label), hylo(graph, Working(work)), 0)
}

// ── Scenario catalog ───────────────────────────────────────

fn def(name: &'static str, moniker: &'static str, tree: TreeSpec, work: WorkSpec) -> ScenarioDef {
    ScenarioDef {
        name,
        moniker,
        tree,
        work,
    }
}

fn w(init: u64, acc: u64, fin: u64, graph: u64, io: u64) -> WorkSpec {
    WorkSpec {
        init_work: init,
        accumulate_work: acc,
        finalize_work: fin,
        graph_work: graph,
        graph_io_us: io,
    }
}

/// Subset for the quick benchmark: scenarios where funnel vs baseline
/// shows meaningful variation. Excludes near-parity workloads
/// (io, graph-io, deep, fin, lg-dense).
pub fn quick_scenarios(scale: Scale) -> Vec<ScenarioDef> {
    let (n, _n_large) = match scale {
        Scale::Small => (200, 500),
        Scale::Large => (2000, 5000),
    };
    vec![
        def(
            "noop",
            "noop",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(0, 0, 0, 0, 0),
        ),
        def(
            "hashtable",
            "hash",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(5_000, 1_000, 0, 5_000, 0),
        ),
        def(
            "parse-light",
            "parse-lt",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(50_000, 5_000, 5_000, 10_000, 0),
        ),
        def(
            "parse-heavy",
            "parse-hv",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(200_000, 10_000, 10_000, 50_000, 0),
        ),
        def(
            "aggregate",
            "aggr",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(5_000, 100_000, 5_000, 5_000, 0),
        ),
        def(
            "transform",
            "xform",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(5_000, 5_000, 100_000, 5_000, 0),
        ),
        def(
            "balanced",
            "bal",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(50_000, 50_000, 50_000, 50_000, 0),
        ),
        def(
            "wide-shallow",
            "wide",
            TreeSpec {
                node_count: n,
                branch_factor: 20,
            },
            w(50_000, 10_000, 10_000, 10_000, 0),
        ),
        def(
            "graph-heavy",
            "graph-hv",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(5_000, 10_000, 5_000, 200_000, 0),
        ),
    ]
}

// ANCHOR: scenario_catalog
pub fn all_scenarios(scale: Scale) -> Vec<ScenarioDef> {
    let (n, n_large) = match scale {
        Scale::Small => (200, 500),
        Scale::Large => (2000, 5000),
    };
    vec![
        def(
            "noop",
            "noop",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(0, 0, 0, 0, 0),
        ),
        def(
            "hashtable",
            "hash",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(5_000, 1_000, 0, 5_000, 0),
        ),
        def(
            "parse-light",
            "parse-lt",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(50_000, 5_000, 5_000, 10_000, 0),
        ),
        def(
            "parse-heavy",
            "parse-hv",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(200_000, 10_000, 10_000, 50_000, 0),
        ),
        def(
            "aggregate",
            "aggr",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(5_000, 100_000, 5_000, 5_000, 0),
        ),
        def(
            "transform",
            "xform",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(5_000, 5_000, 100_000, 5_000, 0),
        ),
        def(
            "finalize-only",
            "fin",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(0, 0, 100_000, 0, 0),
        ),
        def(
            "balanced",
            "bal",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(50_000, 50_000, 50_000, 50_000, 0),
        ),
        def(
            "io-bound",
            "io",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(5_000, 0, 0, 0, 200),
        ),
        def(
            "wide-shallow",
            "wide",
            TreeSpec {
                node_count: n,
                branch_factor: 20,
            },
            w(50_000, 10_000, 10_000, 10_000, 0),
        ),
        def(
            "deep-narrow",
            "deep",
            TreeSpec {
                node_count: n,
                branch_factor: 2,
            },
            w(50_000, 10_000, 10_000, 10_000, 0),
        ),
        def(
            "large-dense",
            "lg-dense",
            TreeSpec {
                node_count: n_large,
                branch_factor: 10,
            },
            w(50_000, 10_000, 10_000, 10_000, 0),
        ),
        // Graph-heavy: edge discovery is the dominant cost (like module resolution).
        // Light dict-merge accumulate. Models dependency graph traversal.
        def(
            "graph-heavy",
            "graph-hv",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(5_000, 10_000, 5_000, 200_000, 0),
        ),
        // Graph-heavy with I/O: each edge has latency (like filesystem lookup).
        def(
            "graph-io",
            "graph-io",
            TreeSpec {
                node_count: n,
                branch_factor: 8,
            },
            w(5_000, 10_000, 5_000, 50_000, 200),
        ),
    ]
}
// ANCHOR_END: scenario_catalog

#[derive(Clone, Copy)]
pub enum Scale {
    Small,
    Large,
}

impl Scale {
    pub fn from_env() -> Self {
        match std::env::var("HYLIC_BENCH_SCALE").as_deref() {
            Ok("large" | "Large" | "LARGE") => Scale::Large,
            _ => Scale::Small,
        }
    }
}
