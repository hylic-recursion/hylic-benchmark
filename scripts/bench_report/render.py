"""Tables as HTML fragments, text and CSV."""

from html import escape

from bench_report.collect import Table, percent

NOTE = "★ is the fastest. ≈ is within the margin of error (95 %) of it."


# How far behind the fastest a cell is fully red.
RED = 0.5


def ms(value: float) -> str:
    return f"{value * 1000:.0f}µs" if value < 1 else f"{value:.1f}ms"


def marked(table: Table, workload, mode, best, front) -> str:
    if mode == best:
        return "★"
    diff, _ = table.against(workload, mode, best)
    return ("≈ " if mode in front else "") + f"+{percent(diff):.0f}%"


def heatmap_fragment(table: Table, title: str, about: str) -> str:
    out = [f'<div class="bench-heatmap" data-title="{escape(title)}">', "<table>",
           '<tr><th class="wl-header">workload</th>' + "".join(f"<th>{m}</th>" for m in table.modes) + "</tr>"]
    for workload in table.workloads:
        best, front = table.fastest(workload), table.in_front(workload)
        row = table.row(workload)
        behind = {m: table.against(workload, m, best)[0] for m in row}
        out.append(f'<tr><td class="wl">{workload}</td>')
        for m in table.modes:
            if m not in row:
                out.append('<td class="na">—</td>')
                continue
            ratio = min(behind[m] / RED, 1)
            background = f"hsl({120 * (1 - ratio):.0f}, {55 + 15 * ratio:.0f}%, 38%)"
            cls = "cell best" if m == best else "cell front" if m in front else "cell"
            out.append(f'<td class="{cls}" style="background:{background}">{ms(table.ms(workload, m))} '
                       f'<span class="delta">{marked(table, workload, m, best, front)}</span></td>')
        out.append("</tr>")
    out += ["</table>", f'<p class="bench-timestamp">{NOTE} {escape(about)}</p>', "</div>"]
    return "\n".join(out)


def text_table(table: Table, about: str) -> str:
    width = max(18, *(len(m) + 2 for m in table.modes))
    lines = [f"{'workload':<16}" + "".join(f"{m:>{width}}" for m in table.modes)]
    lines.append("-" * len(lines[0]))
    for workload in table.workloads:
        best, front = table.fastest(workload), table.in_front(workload)
        cells = [f"{ms(table.ms(workload, m))} {marked(table, workload, m, best, front):>7}"
                 if table.has(workload, m) else "n/a" for m in table.modes]
        lines.append(f"{workload:<16}" + "".join(f"{c:>{width}}" for c in cells))
    return "\n".join(lines) + f"\n\n{NOTE}\n{about}\n"


def csv_output(table: Table) -> str:
    lines = ["workload,mode,run,mean_ms,relative_error"]
    for nth, run in enumerate(table.runs, 1):
        lines += [f"{w},{m},{nth},{mean:.4f},{error:.5f}" for (w, m), (mean, error) in sorted(run.items())]
    return "\n".join(lines) + "\n"


# CSS shared by all heatmap fragments — injected once by the loader
HEATMAP_CSS = """
.bench-heatmap { overflow-x: auto; }
.bench-heatmap table {
    width: max-content;
    border-collapse: collapse;
    font-family: 'SF Mono', 'Consolas', 'Monaco', monospace;
    font-size: 12px;
    margin: 8px 0 16px 0;
}
.bench-heatmap th {
    padding: 5px 10px;
    background: #2a2a2a;
    color: #aaa;
    border: 1px solid #444;
    font-weight: normal;
    white-space: nowrap;
}
.bench-heatmap th.wl-header {
    text-align: left;
}
.bench-heatmap td {
    padding: 4px 10px;
    border: 1px solid #444;
    text-align: right;
    background: #1e1e1e;
    color: #f0f0f0;
    white-space: nowrap;
}
.bench-heatmap td.wl {
    text-align: left;
    background: #1e1e1e;
    color: #999;
    font-weight: 600;
}
.bench-heatmap td.na {
    background: #1e1e1e;
    color: #555;
}
.bench-heatmap td.front {
    border: 2px solid #b8a04a;
}
.bench-heatmap td.best {
    border: 2px solid #ffd700;
    font-weight: 700;
    color: #fff;
}
.bench-heatmap td.faster { background: #1f6b3a; }
.bench-heatmap td.even { background: #4a4a4a; }
.bench-heatmap td.slower { background: #8a3a2a; }
.bench-heatmap .delta {
    color: #ccc;
    font-size: 10px;
}
.bench-timestamp {
    font-size: 11px;
    color: #777;
    margin: 4px 0 0 0;
}
"""
