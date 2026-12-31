//! The workloads written by hand, without hylic.

use super::runners::Runner;
use super::scenario::Scenario;
use super::tree::NodeId;
use super::work::WorkSpec;

pub fn hand_seq(s: &Scenario) -> Runner<'_> {
    Runner {
        name: "hand.seq",
        run: Box::new(|| handrolled_seq(s)),
    }
}

pub fn real_seq(s: &Scenario) -> Runner<'_> {
    Runner {
        name: "real.seq",
        run: Box::new(|| realworld_seq(s)),
    }
}

pub fn real_rayon(s: &Scenario) -> Runner<'_> {
    Runner {
        name: "real.rayon",
        run: Box::new(|| realworld_rayon(s)),
    }
}

// ── Implementations ─────────────────────────────────

fn handrolled_seq(s: &Scenario) -> u64 {
    fn recurse(children: &[Vec<NodeId>], work: &WorkSpec, node: NodeId) -> u64 {
        work.do_graph();
        let mut heap = work.do_init();
        for &child in &children[node] {
            work.do_accumulate(&mut heap, &recurse(children, work, child));
        }
        work.do_finalize(&heap)
    }
    recurse(&s.pair.graph.children, &s.pair.graph.work, s.root)
}

fn realworld_seq(s: &Scenario) -> u64 {
    use std::collections::HashMap;
    fn resolve(children: &[Vec<NodeId>], work: &WorkSpec, node: NodeId, cache: &mut HashMap<NodeId, u64>) -> u64 {
        if let Some(&v) = cache.get(&node) {
            return v;
        }
        work.do_graph();
        let mut heap = work.do_init();
        for &child in &children[node] {
            work.do_accumulate(&mut heap, &resolve(children, work, child, cache));
        }
        let result = work.do_finalize(&heap);
        cache.insert(node, result);
        result
    }
    let mut cache = HashMap::new();
    resolve(&s.pair.graph.children, &s.pair.graph.work, s.root, &mut cache)
}

fn realworld_rayon(s: &Scenario) -> u64 {
    use rayon::prelude::*;
    fn resolve(children: &[Vec<NodeId>], work: &WorkSpec, node: NodeId) -> u64 {
        work.do_graph();
        let mut heap = work.do_init();
        let ch = &children[node];
        if ch.len() <= 1 {
            for &child in ch {
                work.do_accumulate(&mut heap, &resolve(children, work, child));
            }
        } else {
            let results: Vec<u64> = ch.par_iter().map(|&c| resolve(children, work, c)).collect();
            for r in &results {
                work.do_accumulate(&mut heap, r);
            }
        }
        work.do_finalize(&heap)
    }
    resolve(&s.pair.graph.children, &s.pair.graph.work, s.root)
}
