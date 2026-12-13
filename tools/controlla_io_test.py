#!/usr/bin/env python3
"""Esegue la suite unittest e controlla il volume di scritture su Linux."""

import os
from pathlib import Path
import subprocess
import sys

IO = Path("/proc/self/io")
BUDGETS = {"write_bytes": 176 * 2**20, "wchar": 192 * 2**20}


def counters() -> dict[str, int]:
    values = dict(line.split(":", 1) for line in IO.read_text(encoding="ascii").splitlines())
    return {name: int(values[name]) for name in BUDGETS}


def run_suite(start_dir: Path, budgets: dict[str, int] = BUDGETS) -> int:
    try:
        before = counters()
        result = subprocess.run(
            [sys.executable, "-m", "unittest", "discover", "-s", str(start_dir), "-p", "test_*.py"],
            env={**os.environ, "PYTHONDONTWRITEBYTECODE": "1"},
            check=False,
        )
        # Dopo wait() /proc/self/io comprende anche i figli attesi, inclusi git e gli script.
        after = counters()
    except (OSError, ValueError, KeyError) as error:
        print(f"SENZA-CONFRONTO: impossibile misurare le scritture dei test Python ({error})", file=sys.stderr)
        return 1

    used = {name: after[name] - before[name] for name in budgets}
    counts = ", ".join(f"{name}={value}/{budgets[name]}" for name, value in used.items())
    print(f"Scritture test Python (byte usati/limite): {counts}", file=sys.stderr)
    # wchar conta le scritture via syscall anche nella /tmp su tmpfs del contenitore.
    if any(value > budgets[name] for name, value in used.items()):
        print("SENZA-CONFRONTO: limite di scritture dei test Python superato", file=sys.stderr)
        return 1
    return result.returncode if result.returncode >= 0 else 128 - result.returncode


if __name__ == "__main__":
    sys.exit(run_suite(Path(__file__).resolve().parent / "tests"))
