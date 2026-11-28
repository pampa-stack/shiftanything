#!/usr/bin/env bash
# Il giro giornaliero in un solo comando: porta la copia dedicata del repo al ramo principale, legge release
# e pagine di documentazione, poi apre o aggiorna l'unica issue `aggiornamenti-app`.
# Usa il login di `gh` già presente sulla macchina: nessun token nuovo.
# Esce con codice diverso da 0 solo per errori veri: copia dedicata mancante o non aggiornabile, `gh` senza
# login o GitHub irraggiungibile, nessuna release letta (rete giù), issue non scritta. Pagine o app saltate
# stanno nel report e non sono errori.
# Argomenti extra vanno a aggiorna_release.py (per esempio --app meetily per una prova).
# Variabili d'ambiente, tutte facoltative:
#   GITHUB_REPOSITORY  proprietario/nome (predefinita: pampa-stack/shiftanything)
#   SENTINELLA_COPIA   copia dedicata (predefinita: /mnt/dati/lavori/shiftanything-sentinella)
#   SENTINELLA_RAMO    ramo da leggere (predefinito: f/pro-371-next-verification)
set -euo pipefail

work=""
trap 'if [ -n "$work" ]; then rm -r "$work"; fi' EXIT

main() {
  local repo="${GITHUB_REPOSITORY:-pampa-stack/shiftanything}"
  local copy="${SENTINELLA_COPIA:-/mnt/dati/lavori/shiftanything-sentinella}"
  local branch="${SENTINELLA_RAMO:-f/pro-371-next-verification}"
  export PYTHONDONTWRITEBYTECODE=1

  if [ ! -e "$copy/.git" ]; then
    echo "Copia dedicata mancante: $copy. Si crea con: gh repo clone $repo $copy" >&2
    exit 2
  fi
  # Catalogo e baseline sono quelli del ramo principale, mai di una copia a metà lavoro.
  git -C "$copy" fetch --quiet origin "+refs/heads/$branch:refs/remotes/origin/$branch"
  git -C "$copy" checkout --quiet --detach "origin/$branch"

  local author
  author="$(gh api user --jq .login)"
  work="$(mktemp -d)"

  python3 "$copy/tools/aggiorna_release.py" --docs-baseline "$copy/tools/doc-hashes.json" \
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
  python3 "$copy/tools/apri_issue_aggiornamenti.py" --report "$work/snapshot/release-report.json" \
    --repo "$repo" --author "$author"
}

# Il checkout può riscrivere questo stesso file mentre gira: bash legge prima tutta la funzione,
# e `exit` sulla stessa riga evita che continui a leggere il file nuovo.
main "$@"; exit
