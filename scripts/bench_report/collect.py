"""Read criterion's estimates of one or more runs of a group."""

import json
import math
import statistics
from pathlib import Path


def read_run(criterion_dir: Path, group: str) -> dict:
    """{(workload, mode): (mean in ms, relative standard error)}"""
    cells = {}
    for path in sorted((criterion_dir / group).glob("*/*/new/estimates.json")):
        mean = json.loads(path.read_text())["mean"]
        workload, mode = path.parent.parent.name, path.parent.parent.parent.name
        ns = mean["point_estimate"]
        cells[workload, mode] = (ns / 1e6, mean["standard_error"] / ns)
    return cells


class Table:
    """A group over its runs, each on a machine of its own."""

    def __init__(self, runs: list[dict], column_order: list[str]):
        keys = set(runs[0])
        for run in runs[1:]:
            if set(run) != keys:
                raise SystemExit(f"the runs hold different cells: {sorted(keys ^ set(run))[:5]}")
        self.runs = runs
        self.workloads = sorted({w for w, _ in keys})
        present = {m for _, m in keys}
        self.modes = [m for m in column_order if m in present] + sorted(present - set(column_order))
        self.keys = keys

    def has(self, workload, mode):
        return (workload, mode) in self.keys

    def ms(self, workload, mode) -> float:
        return statistics.median(run[workload, mode][0] for run in self.runs)

    def row(self, workload):
        return [m for m in self.modes if self.has(workload, m)]

    def fastest(self, workload):
        return min(self.row(workload),
                   key=lambda m: sum(math.log(run[workload, m][0]) for run in self.runs))

    def against(self, workload, mode, other) -> tuple[float, float]:
        """How much longer `mode` takes than `other`, and the margin of error,
        both as a log ratio. Taken within each run, so a machine's speed
        cancels out."""
        diffs = [math.log(r[workload, mode][0] / r[workload, other][0]) for r in self.runs]
        within = sum(r[workload, mode][1] ** 2 + r[workload, other][1] ** 2 for r in self.runs)
        n = len(diffs)
        error = math.sqrt(within) / n
        if n > 1:
            error = max(error, statistics.stdev(diffs) / math.sqrt(n))
        return statistics.fmean(diffs), T_95.get(n - 1, 1.96) * error

    def in_front(self, workload) -> set[str]:
        """The fastest, and all that it does not beat by more than the margin."""
        best = self.fastest(workload)
        front = {best}
        for m in self.row(workload):
            if m != best:
                diff, margin = self.against(workload, m, best)
                if diff <= margin:
                    front.add(m)
        return front


# Student's t, two-sided 95 %, by degrees of freedom; one run has criterion's error alone.
T_95 = {1: 12.71, 2: 4.30, 3: 3.18, 4: 2.78, 5: 2.57, 6: 2.45, 7: 2.36, 8: 2.31, 9: 2.26}


def percent(log_ratio: float) -> float:
    return (math.exp(log_ratio) - 1) * 100
