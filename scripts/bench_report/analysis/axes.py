"""Funnel axes analysis: parse names, emit structured JSON for the interactive view."""

import json
from pathlib import Path

# The three funnel axes
QUEUE_AXIS = ("pw", "sh")
ACCUMULATE_AXIS = ("arrv", "fin")
WAKE_AXIS = ("push", "batch", "k4", "k2")

AXIS_NAMES = ["queue", "accumulate", "wake"]
AXIS_VALUES = [QUEUE_AXIS, ACCUMULATE_AXIS, WAKE_AXIS]

BASELINE = "real.rayon"


def parse_funnel_name(name: str) -> dict | None:
    """Parse 'funnel.pw.arrv.push' → {queue: 'pw', accumulate: 'arrv', wake: 'push'}.
    Returns None if not a funnel variant."""
    if not name.startswith("funnel."):
        return None
    parts = name.split(".")
    if len(parts) != 4:
        return None
    _, queue, acc, wake = parts
    if queue in QUEUE_AXIS and acc in ACCUMULATE_AXIS and wake in WAKE_AXIS:
        return {"queue": queue, "accumulate": acc, "wake": wake}
    return None


def emit_analysis(table, output_dir: Path, about: str):
    """matrix-analysis.json, and the viewer that reads it."""
    funnel, non_funnel = {}, {}
    for mode in table.modes:
        values = {wl: round(table.ms(wl, mode), 4) for wl in table.workloads if table.has(wl, mode)}
        if axes := parse_funnel_name(mode):
            funnel[mode.removeprefix("funnel.")] = {"axes": axes, "values": values}
        else:
            non_funnel[mode] = values
    (output_dir / "matrix-analysis.json").write_text(json.dumps({
        "baseline": BASELINE,
        "baseline_values": non_funnel[BASELINE],
        "workloads": table.workloads,
        "axis_names": AXIS_NAMES,
        "axis_values": dict(zip(AXIS_NAMES, map(list, AXIS_VALUES))),
        "non_funnel": non_funnel,
        "funnel": funnel,
        "about": about,
    }, indent=2))
    (output_dir / "matrix-analysis.html").write_text((Path(__file__).parent / "template.html").read_text())
