"""Ricontrolla le schede Repo con le regole di oggi e corregge categoria e descrizione che non corrispondono al progetto."""

import argparse
import json
from datetime import date
from pathlib import Path

import schede_importate
import schede_repo
from agente_schema import write_atomic

FREE = ("Il codice è disponibile gratis.", "The code is available free of charge.")


def corrected(row, node, today, taxonomy, review):
    """Return (new_row, reason) when today's rules put the card in another category, else None.

    The category comes from `schede_repo.classify`, which weighs description and topics together, so the card changes
    whenever that choice differs from the stored one; a card the rules no longer select is left alone."""
    chosen = schede_repo.selected(node, today, set(), taxonomy, review)
    if chosen is None:
        return None
    _, _, category, what, who = chosen
    if category == row["category"]:
        return None
    description = {}
    for lang, sentence, text in zip(("it", "en"), FREE, what, strict=True):
        tail = row["description"][lang]
        tail = tail[tail.find(sentence):] if sentence in tail else sentence
        description[lang] = f"{text} {tail}"
    audience = dict(zip(("it", "en"), who, strict=True))
    return {**row, "category": category, "description": description, "audience": audience}, f"{row['category']} → {category}"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cards", type=Path, help="JSONL delle schede")
    parser.add_argument("--nodes", nargs="+", type=Path, required=True, help="pagine GraphQL con i metadati")
    parser.add_argument("--date", required=True, type=date.fromisoformat)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--report", type=Path)
    parser.add_argument("--keep", type=Path, help="elenco di URL GitHub, uno per riga: schede riviste a mano che restano come sono")
    args = parser.parse_args()
    nodes = {}
    for path in args.nodes:
        for node in json.loads(path.read_text(encoding="utf-8"))["nodes"]:
            if node:
                nodes["https://github.com/" + node["nameWithOwner"].lower()] = node
    taxonomy, review = list(schede_repo.taxa()), schede_repo.reviewed_copy()
    keep = {line.strip().lower() for line in args.keep.read_text(encoding="utf-8").splitlines() if line.strip()} if args.keep else set()
    rows = [json.loads(line) for line in args.cards.read_text(encoding="utf-8").splitlines() if line.strip()]
    out, report = [], []
    for row in rows:
        node = nodes.get(row["repo"].lower())
        result = corrected(row, node, args.date, taxonomy, review) if node and row["repo"].lower() not in keep else None
        if result:
            new, reason = result
            try:
                schede_importate.prevent_copy((*new["description"].values(), *new["audience"].values()), [node.get("description")])
            except ValueError:
                # Il testo della nuova categoria ripete la descrizione di GitHub: la scheda resta com'è e il rapporto lo dice.
                report.append({"repo": row["repo"], "da": row["category"], "a": new["category"], "motivo": "non cambiata: testo coincidente"})
                out.append(row)
                continue
            report.append({"repo": row["repo"], "da": row["category"], "a": new["category"], "motivo": reason})
            row = new
        out.append(row)
    write_atomic(args.out, schede_importate.jsonl(out))
    if args.report:
        write_atomic(args.report, schede_importate.jsonl(report))
    changed = sum(1 for item in report if not item["motivo"].startswith("non cambiata"))
    print(f"{len(rows)} schede, {changed} corrette, {len(report) - changed} lasciate com'erano")


if __name__ == "__main__":
    main()
