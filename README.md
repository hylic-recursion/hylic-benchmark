# hylic-benchmark

Criterion harness for [`hylic`](https://github.com/hylic-recursion/hylic). Not published to crates.io; lives next to the core crate so the benchmark workloads can call into internal APIs (`Funnel::Pool::with`, `StealQueue`, the per-policy `Spec` constructors) directly.

Four benches:

- **Overhead**: `fused` against handwritten sequential recursions.
- **Matrix**: the sixteen `Funnel` presets, rayon through hylic and rayon by hand, over fourteen workloads.
- **Module-sim**: a synthetic module resolver, sparse or dense, with cheap or expensive nodes.
- **Quick**: five runners over nine workloads, for development. `make bench-quick-light-ab` compares revisions of `hylic`.

All parallel runners get the same number of threads. The fastest of a row has the star, and whatever is within the margin of error of it is marked `≈`.

Rendered output, including the interactive Matrix viewer and the rendered tables, is published with the docs site:
**[Benchmark results](https://hylic-recursion.github.io/hylic-docs/cookbook/benchmarks.html)**.

## Running locally

```bash
make bench-overhead          # ~1 minute
make bench-quick-light       # ~3 minutes — subset for dev iteration
make bench-matrix            # ~20 minutes — full 16-funnel × 14-scenario matrix
make bench-modsim            # ~10 minutes — module-resolution simulator
```

The make targets dispatch through scripts at the workspace root: criterion JSON is post-processed into HTML, CSV, and txt tables, written to `target/bench-latest/`, and copied into the hylic-docs source tree for the next book build.

Workload definitions are in `benches/support/`: scenarios in `scenario.rs`, work shapes in `work.rs`, the runner matrix in `runners.rs`, and the policy presets used in the Matrix bench in `executor_set.rs`. Every bench harness asserts that the computed `R` matches a reference Fused run before timing begins; a runner producing a faster-but-incorrect answer cannot reach the tables.

## Related crates

[`hylic`](https://github.com/hylic-recursion/hylic) is what's being benchmarked. [`hylic-docs`](https://github.com/hylic-recursion/hylic-docs) is where the rendered results are published.

## License

Licensed under the [MIT License](./LICENSE).
