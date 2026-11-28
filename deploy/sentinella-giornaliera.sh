#!/usr/bin/env bash
# Il giro giornaliero in un solo comando: legge release e pagine di documentazione, poi apre o aggiorna
# l'unica issue `aggiornamenti-app`. Usa il login di `gh` già presente sulla macchina: nessun token nuovo.
# Esce con codice diverso da 0 solo per errori veri: `gh` senza login o GitHub irraggiungibile, nessuna
# release letta (rete giù), issue non scritta. Pagine o app saltate stanno nel report e non sono errori.
# Argomenti extra vanno a aggiorna_release.py (per esempio --app meetily per una prova).
# GITHUB_REPOSITORY (proprietario/nome) è facoltativa; predefinita: pampa-stack/shiftanything.
set -euo pipefail

repo="${GITHUB_REPOSITORY:-pampa-stack/shiftanything}"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
author="$(gh api user --jq .login)"
work="$(mktemp -d)"
trap 'rm -r "$work"' EXIT

python3 "$root/tools/aggiorna_release.py" --docs-baseline "$root/tools/doc-hashes.json" \
  --output "$work/snapshot" "$@" > "$work/release-watch.log"
python3 - "$work/snapshot/release-report.json" <<'PY'
import json
import sys

report = json.load(open(sys.argv[1], encoding="utf-8"))
if not report["checked"]:
    sys.exit("Nessuna release letta: rete o GitHub non raggiungibili")
print(f"Release lette: {len(report['checked'])}, app saltate: {len(report['skipped'])}, "
      f"pagine cambiate: {len(report.get('doc_changes', []))}, pagine saltate: {len(report.get('doc_skipped', []))}")
PY
python3 "$root/tools/apri_issue_aggiornamenti.py" --report "$work/snapshot/release-report.json" \
  --repo "$repo" --author "$author"
