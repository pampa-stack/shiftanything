#!/usr/bin/env python3
"""Checks what the guest said in a Windows cycle, on the whole of it (#443).

    controlla-ciclo.py step <output of one step>
        refuses the step when ANY line of its output is an error (`ERROR:` at the start of a line, `STEP_FAILED` or `BUILT_FROM_` anywhere),
        not just the first lines: a step can fail after printing a lot.
    controlla-ciclo.py log <cycle.log> --expect <built-from-N.txt>
        refuses a cycle log unless each of the steps a, b and c (the sections that start with `##### step <x>`) holds exactly one
        `BUILT-FROM commit=<40 hex> launcher-binary-sha256=<64 hex>` line, the three lines are identical, they are the line the host
        recorded for this build, and no section holds an error (as above).

The relay brings lines that end with CR LF; carriage returns are taken away before anything is matched. Exit 0 accepted, 1 refused (the reason on stderr).
Standard library only."""
import re
import sys
from pathlib import Path

BUILT = re.compile(r"^BUILT-FROM (commit=[0-9a-f]{40} launcher-binary-sha256=[0-9a-f]{64})$")
STEP = re.compile(r"^##### step (\w+) ")


def lines(text):
    return text.replace("\r", "").split("\n")


def errors(section):
    """The lines of a step's output that say it failed."""
    return [line for line in section if line.startswith("ERROR:") or "STEP_FAILED" in line or "BUILT_FROM_" in line or line.startswith("CYCLE_STOPPED")]


def check_step(text):
    found = errors(lines(text))
    return [f"the step failed: {found[0][:160]}"] if found else []


def sections(text):
    out, name = {}, None
    for line in lines(text):
        match = STEP.match(line)
        if match:
            name = match.group(1)
            out.setdefault(name, [])
        elif name is not None:
            out[name].append(line)
    return out


def check_log(text, expected):
    problems = []
    parts = sections(text)
    seen = []
    for step in ("a", "b", "c"):
        body = parts.get(step)
        if body is None:
            problems.append(f"step {step} is not in the log")
            continue
        found = [BUILT.match(line).group(1) for line in body if BUILT.match(line)]
        stray = [line for line in body if line.startswith("BUILT-FROM") and not BUILT.match(line)]
        if len(found) != 1 or stray:
            problems.append(f"step {step} has {len(found)} BUILT-FROM line(s) and {len(stray)} malformed, not exactly one")
        seen.extend(found)
        failed = errors(body)
        if failed:
            problems.append(f"step {step} failed: {failed[0][:160]}")
    if len(set(seen)) > 1:
        problems.append("the BUILT-FROM lines of the steps are not identical")
    if seen and expected is not None and any(line != expected for line in seen):
        problems.append(f"the BUILT-FROM line is not the one recorded for this build ({expected})")
    return problems


def main(argv):
    if len(argv) >= 3 and argv[1] == "step":
        problems = check_step(Path(argv[2]).read_text(errors="replace"))
    elif len(argv) == 5 and argv[1] == "log" and argv[3] == "--expect":
        record = Path(argv[4]).read_text().replace("\r", "").strip()
        if not re.fullmatch(r"commit=[0-9a-f]{40} launcher-binary-sha256=[0-9a-f]{64}", record):
            print(f"{argv[4]} is not a BUILT-FROM record: {record!r}", file=sys.stderr)
            return 1
        problems = check_log(Path(argv[2]).read_text(errors="replace"), record)
    else:
        print(__doc__, file=sys.stderr)
        return 2
    for problem in problems:
        print(problem, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
