//! `par_iter` over the children of each node.

use hylic::exec::Each;
use hylic::prelude::*;
use rayon::prelude::*;

// ANCHOR: rayon
#[derive(Clone, Copy, Debug)]
pub struct Rayon;

impl<N, G, A> Executor<N, G, A> for Rayon
where
    N: Send,
    G: Coalgebra<N> + Sync,
    A: Algebra<N> + Sync,
    A::Out: Send,
{
    fn forest(&self, graph: &G, algebra: &A, mut heap: A::Heap, roots: &mut Each<N>) -> A::Out {
        let mut nodes = Vec::new();
        roots(&mut |n| nodes.push(n));
        if nodes.len() < 2 {
            for n in nodes {
                algebra.accumulate(&mut heap, self.run(graph, algebra, n));
            }
        } else {
            let results: Vec<_> = nodes.into_par_iter().map(|n| self.run(graph, algebra, n)).collect();
            for r in results {
                algebra.accumulate(&mut heap, r);
            }
        }
        algebra.finalize(heap)
    }
}
// ANCHOR_END: rayon

#[test]
fn runs_as_fused_does() {
    let show = fold(
        u32::to_string,
        |h: &mut String, r: String| *h += &format!("({r})"),
        |h| h,
    );
    let h = hylo(treeish(|n: &u32| 0..*n), show);
    assert_eq!(h.run(&Rayon, 5), h.run(&Fused, 5));
}
