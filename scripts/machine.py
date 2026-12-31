"""Where a run was measured, as JSON. Reads `cargo metadata` on stdin."""

import datetime
import json
import os
import re
import subprocess
import sys
from pathlib import Path


def output(*command) -> str:
    return subprocess.run(command, check=True, capture_output=True, text=True).stdout.strip()


hylic = next(p for p in json.load(sys.stdin)["packages"] if p["name"] == "hylic")
version = hylic["version"]
if hylic["source"] is None:
    version += "+" + output("git", "-C", str(Path(hylic["manifest_path"]).parent), "describe", "--always", "--dirty")

print(json.dumps({
    "cpu": re.search(r"model name\s*: (.*)", Path("/proc/cpuinfo").read_text())[1],
    "threads": int(os.environ.get("RAYON_NUM_THREADS") or os.cpu_count()),
    "hylic": version,
    "rustc": " ".join(output("rustc", "--version").split()[:2]),
    "date": datetime.date.today().isoformat(),
}, indent=2))
