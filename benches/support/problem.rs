//! What every runner of a workload is given.

use hylic::prelude::*;

pub struct BenchProblem<N, G, A: Algebra<N>> {
    pub name: String,
    pub pair: Hylo<N, G, A>,
    pub root: N,
    pub expected: A::Out,
}

impl<N: Clone, G: Coalgebra<N>, A: Algebra<N>> BenchProblem<N, G, A> {
    pub fn new(name: String, pair: Hylo<N, G, A>, root: N) -> Self {
        let expected = pair.run(&Fused, root.clone());
        BenchProblem {
            name,
            pair,
            root,
            expected,
        }
    }
}
