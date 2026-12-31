#!/usr/bin/env python3
"""Render the results of one or more runs of a benchmark group.

  bench-report.py --group matrix --run <dir>... --output-dir <dir>

A run is a directory as bench-one.bash writes it: `criterion/` and
`machine.json`. Several runs are one result, each from a machine of its own.
"""

import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

from bench_report.analysis.axes import emit_analysis
from bench_report.collect import Table, read_run
from bench_report.duel import fragment, sentence, verdicts
from bench_report.render import HEATMAP_CSS, csv_output, heatmap_fragment, text_table

# Column order matches the runner definition in runners.rs / baselines.rs.
# This is the authoritative display order for each benchmark suite.

MATRIX_COLUMNS = [
    # Handrolled baselines
    "real.rayon",
    # Framework competitors
    "rayon",
    # Funnel: PerWorker + OnArrival
    "funnel.pw.arrv.push", "funnel.pw.arrv.batch", "funnel.pw.arrv.k4", "funnel.pw.arrv.k2",
    # Funnel: Shared + OnArrival
    "funnel.sh.arrv.push", "funnel.sh.arrv.batch", "funnel.sh.arrv.k4", "funnel.sh.arrv.k2",
    # Funnel: PerWorker + OnFinalize
    "funnel.pw.fin.push", "funnel.pw.fin.batch", "funnel.pw.fin.k4", "funnel.pw.fin.k2",
    # Funnel: Shared + OnFinalize
    "funnel.sh.fin.push", "funnel.sh.fin.batch", "funnel.sh.fin.k4", "funnel.sh.fin.k2",
]

MODSIM_COLUMNS = [
    # Handrolled baseline
    "vanilla.rayon",
    # Framework competitors
    "rayon",
    # Funnel: PerWorker + OnArrival
    "funnel.pw.arrv.push", "funnel.pw.arrv.batch", "funnel.pw.arrv.k4", "funnel.pw.arrv.k2",
    # Funnel: Shared + OnArrival
    "funnel.sh.arrv.push", "funnel.sh.arrv.batch", "funnel.sh.arrv.k4", "funnel.sh.arrv.k2",
    # Funnel: PerWorker + OnFinalize
    "funnel.pw.fin.push", "funnel.pw.fin.batch", "funnel.pw.fin.k4", "funnel.pw.fin.k2",
    # Funnel: Shared + OnFinalize
    "funnel.sh.fin.push", "funnel.sh.fin.batch", "funnel.sh.fin.k4", "funnel.sh.fin.k2",
]

OVERHEAD_COLUMNS = [
    "fused", "hand.seq", "real.seq",
]

QUICK_COLUMNS = [
    "real.rayon",
    "funnel.pw.arrv.k4", "funnel.sh.arrv.k4",
    "funnel.pw.fin.k4", "funnel.sh.fin.k4",
]

GROUPS = [
    ("quick", "Quick", QUICK_COLUMNS),
    ("overhead", "Overhead: the cost of the framework", OVERHEAD_COLUMNS),
    ("matrix", "Matrix: every preset", MATRIX_COLUMNS),
    ("modsim", "Module simulation", MODSIM_COLUMNS),
]

# The preset a user gets who chooses none, against rayon used directly.
DUELS = {
    "matrix": ("funnel.pw.fin.push", "real.rayon", "the default funnel", "handrolled rayon", "matrix"),
    "modsim": ("funnel.pw.fin.push", "vanilla.rayon", "the default funnel", "handrolled rayon", "module simulation"),
    "overhead": ("fused", "hand.seq", "fused", "a handrolled recursion", "matrix"),
}


def about(machines: list[dict]) -> str:
    def each(key):
        return ", ".join(sorted({str(m[key]) for m in machines}))
    runs = f"{len(machines)} machines" if len(machines) > 1 else "One machine"
    return (f"{runs}: {each('cpu')}, {each('threads')} threads. hylic {each('hylic')}, {each('rustc')}. "
            f"{each('date')}.")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--group", required=True, choices=[g[0] for g in GROUPS])
    parser.add_argument("--run", type=Path, required=True, nargs="+")
    parser.add_argument("--output-dir", type=Path, required=True)
    args = parser.parse_args()

    title, columns = next((t, c) for name, t, c in GROUPS if name == args.group)
    runs = [read_run(run / "criterion", args.group) for run in args.run]
    if not all(runs):
        sys.exit(f"no results of {args.group} in one of {[str(r) for r in args.run]}")
    table = Table(runs, columns)
    where = about([json.loads((run / "machine.json").read_text()) for run in args.run])

    out = args.output_dir
    out.mkdir(parents=True, exist_ok=True)
    (out / "bench-style.css").write_text(HEATMAP_CSS)
    (out / f"{args.group}.html").write_text(heatmap_fragment(table, title, where))
    (out / f"{args.group}.csv").write_text(csv_output(table))
    text = text_table(table, where)
    (out / f"{args.group}.txt").write_text(text)
    print(text)
    if args.group == "matrix":
        emit_analysis(table, out, where)
    if args.group in DUELS:
        mode, other, subject, other_name, suite = DUELS[args.group]
        found = verdicts(table, mode, other)
        (out / f"{args.group}-duel.html").write_text(fragment(found, subject, other_name, where))
        (out / f"{args.group}-duel.txt").write_text(sentence(found, subject, other_name, suite) + "\n")
        print(sentence(found, subject, other_name, suite))


if __name__ == "__main__":
    main()
