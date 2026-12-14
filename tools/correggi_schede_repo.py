"""Ricontrolla le schede Repo con le regole di oggi e corregge categoria e descrizione che non corrispondono al progetto."""

import argparse
import json
from datetime import date
from pathlib import Path

import schede_importate
import schede_repo
from agente_schema import write_atomic

FREE = ("Il codice è disponibile gratis.", "The code is available free of charge.")
# A new category replaces the stored one when the stored one has no support in the description or topics,
# or when the new one is named this many characters earlier in the metadata.
MARGIN = 100


def first_match(node, category, taxonomy):
    description = node.get("description") or ""
    topics = [row["topic"]["name"] for row in node["repositoryTopics"]["nodes"]]
    text = " ".join([description, *topics])
    found = [m.start() for pattern, name, _, _, *tier in taxonomy
             if name == category and (m := pattern.search(description if tier and tier[0] else text))]
    return min(found) if found else None


def corrected(row, node, today, taxonomy, review):
    """Return (new_row, reason) when the card disagrees with the project, else None."""
    chosen = schede_repo.selected(node, today, set(), taxonomy, review)
    if chosen is None:
        return None
    _, _, category, what, who = chosen
    if category == row["category"]:
        return None
    old, new = first_match(node, row["category"], taxonomy), first_match(node, category, taxonomy)
    if old is not None and not (new is not None and old - new > MARGIN):
        return None
    description = {}
    for lang, sentence, text in zip(("it", "en"), FREE, what, strict=True):
        tail = row["description"][lang]
        tail = tail[tail.find(sentence):] if sentence in tail else sentence
        description[lang] = f"{text} {tail}"
    audience = dict(zip(("it", "en"), who, strict=True))
    return {**row, "category": category, "description": description, "audience": audience}, (
        "nessun sostegno per la categoria" if old is None else f"nuova categoria citata {old - new} caratteri prima")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cards", type=Path, help="JSONL delle schede")
    parser.add_argument("--nodes", nargs="+", type=Path, required=True, help="pagine GraphQL con i metadati")
    parser.add_argument("--date", required=True, type=date.fromisoformat)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--report", type=Path)
    args = parser.parse_args()
    nodes = {}
    for path in args.nodes:
        for node in json.loads(path.read_text(encoding="utf-8"))["nodes"]:
            if node:
                nodes["https://github.com/" + node["nameWithOwner"].lower()] = node
    taxonomy, review = list(schede_repo.taxa()), schede_repo.reviewed_copy()
    rows = [json.loads(line) for line in args.cards.read_text(encoding="utf-8").splitlines() if line.strip()]
    out, report = [], []
    for row in rows:
        node = nodes.get(row["repo"].lower())
        result = corrected(row, node, args.date, taxonomy, review) if node else None
        if result:
            new, reason = result
            schede_importate.prevent_copy((*new["description"].values(), *new["audience"].values()), [node.get("description")])
            report.append({"repo": row["repo"], "da": row["category"], "a": new["category"], "motivo": reason})
            row = new
        out.append(row)
    write_atomic(args.out, schede_importate.jsonl(out))
    if args.report:
        write_atomic(args.report, schede_importate.jsonl(report))
    print(f"{len(rows)} schede, {len(report)} corrette")


if __name__ == "__main__":
    main()
