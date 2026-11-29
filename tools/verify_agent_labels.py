"""Compare the labels Rust gives with the Python rule, for every app of the catalog.

    cargo run -p artcraft-launcher-core --example agent_label_contract --locked > /tmp/labels.tsv
    python3 tools/verify_agent_labels.py /tmp/labels.tsv
"""

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from etichette_agente import agent_label

root = Path(__file__).resolve().parents[1]
catalog = json.loads((root / "crates/core/curated.json").read_text(encoding="utf-8"))
rust = dict(line.split("\t") for line in Path(sys.argv[1]).read_text(encoding="utf-8").splitlines())


def python_label(entries):
    label = agent_label(entries)
    if not entries:
        return "unchecked"
    if label is None:
        return "-"
    if label["kind"] == "community_mcp":
        return f"community {label['stars']} {label['license'] or '-'}"
    return label["kind"]


wrong = [(app["id"], rust.get(app["id"]), python_label(app["agent"])) for app in catalog if rust.get(app["id"]) != python_label(app["agent"])]
assert len(rust) == len(catalog), (len(rust), len(catalog))
assert not wrong, wrong[:10]
print(f"PASS agent labels: {len(catalog)} apps, Rust and Python agree")
