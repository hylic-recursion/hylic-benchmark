"""One mode against another over every workload, and what that says in a sentence."""

from bench_report.collect import Table, percent


def verdicts(table: Table, mode: str, other: str) -> dict:
    """{workload: (difference in %, margin in %, faster | even | slower)}"""
    out = {}
    for workload in table.workloads:
        if table.has(workload, mode) and table.has(workload, other):
            diff, margin = table.against(workload, mode, other)
            word = "even" if abs(diff) <= margin else "faster" if diff < 0 else "slower"
            out[workload] = (percent(diff), percent(margin), word)
    return out


def sentence(found: dict, subject: str, other: str, suite: str) -> str:
    by_size = sorted((abs(v[0]), v[0], w) for w, v in found.items())
    (within, _, _), (_, most, where) = by_size[-2:]
    count = {w: sum(v[2] == w for v in found.values()) for w in ("faster", "even", "slower")}
    return (f"On the {len(found)} workloads of the {suite}, {subject} is faster than {other} on {count['faster']}, "
            f"even with it on {count['even']} and slower on {count['slower']}. "
            f"The difference is {most:+.1f}% on {where} and at most {within:.1f}% on the others.")


def fragment(found: dict, subject: str, other: str, about: str) -> str:
    rows = "".join(f'<tr><td class="wl">{w}</td><td class="{word}">{diff:+.1f}%</td><td>± {margin:.1f}%</td>'
                   f'<td>{word}</td></tr>' for w, (diff, margin, word) in sorted(found.items(), key=lambda x: x[1][0]))
    return (f'<div class="bench-heatmap"><table>'
            f'<tr><th class="wl-header">workload</th><th>time against {other}</th><th>margin</th><th></th></tr>'
            f'{rows}</table><p class="bench-timestamp">{about}</p></div>')
