//! A runner is an executor on a problem.

use hylic::prelude::*;
use hylic_benchmark::executor::rayon::Rayon;

use super::executor_set::ExecutorSet;
use super::problem::BenchProblem;

pub struct Runner<'a> {
    pub name: &'static str,
    pub run: Box<dyn Fn() -> u64 + 'a>,
}

pub fn runner<'a, N, G, A>(
    name: &'static str,
    p: &'a BenchProblem<N, G, A>,
    exec: impl Executor<N, G, A> + 'a,
) -> Runner<'a>
where
    N: Clone,
    G: Coalgebra<N>,
    A: Algebra<N, Out = u64>,
{
    Runner {
        name,
        run: Box::new(move || p.pair.run(&exec, p.root.clone())),
    }
}

/// All 16 funnel policy variants: 4 queue×accumulate × 4 wake.
pub fn funnel_runners<'a, N, G, A>(p: &'a BenchProblem<N, G, A>, es: &'a ExecutorSet) -> Vec<Runner<'a>>
where
    N: Clone + Send,
    G: Coalgebra<N> + Sync,
    A: Algebra<N, Heap = u64, Out = u64> + Sync,
{
    let s = &es.funnel;
    vec![
        // PerWorker + OnArrival × wake
        runner("funnel.pw.arrv.push", p, s.pw_arrv.attach(es.fpool)),
        runner("funnel.pw.arrv.batch", p, s.pw_arrv_batch.attach(es.fpool)),
        runner("funnel.pw.arrv.k4", p, s.pw_arrv_k4.attach(es.fpool)),
        runner("funnel.pw.arrv.k2", p, s.pw_arrv_k2.attach(es.fpool)),
        // Shared + OnArrival × wake
        runner("funnel.sh.arrv.push", p, s.sh_arrv.attach(es.fpool)),
        runner("funnel.sh.arrv.batch", p, s.sh_arrv_batch.attach(es.fpool)),
        runner("funnel.sh.arrv.k4", p, s.sh_arrv_k4.attach(es.fpool)),
        runner("funnel.sh.arrv.k2", p, s.sh_arrv_k2.attach(es.fpool)),
        // PerWorker + OnFinalize × wake
        runner("funnel.pw.fin.push", p, s.pw_fin.attach(es.fpool)),
        runner("funnel.pw.fin.batch", p, s.pw_fin_batch.attach(es.fpool)),
        runner("funnel.pw.fin.k4", p, s.pw_fin_k4.attach(es.fpool)),
        runner("funnel.pw.fin.k2", p, s.pw_fin_k2.attach(es.fpool)),
        // Shared + OnFinalize × wake
        runner("funnel.sh.fin.push", p, s.sh_fin.attach(es.fpool)),
        runner("funnel.sh.fin.batch", p, s.sh_fin_batch.attach(es.fpool)),
        runner("funnel.sh.fin.k4", p, s.sh_fin_k4.attach(es.fpool)),
        runner("funnel.sh.fin.k2", p, s.sh_fin_k2.attach(es.fpool)),
    ]
}

/// Rayon and every funnel.
pub fn all_hylic_runners<'a, N, G, A>(p: &'a BenchProblem<N, G, A>, es: &'a ExecutorSet) -> Vec<Runner<'a>>
where
    N: Clone + Send,
    G: Coalgebra<N> + Sync,
    A: Algebra<N, Heap = u64, Out = u64> + Sync,
{
    let mut all = vec![runner("rayon", p, Rayon)];
    all.extend(funnel_runners(p, es));
    all
}
