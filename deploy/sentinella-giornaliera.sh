#!/usr/bin/env bash
# Il giro giornaliero in un solo comando: porta la copia dedicata del repo al ramo principale, legge release
# e pagine di documentazione, poi apre o aggiorna l'unica issue `aggiornamenti-app`.
# Usa il login di `gh` già presente sulla macchina: nessun token nuovo.
# Esce con codice diverso da 0 solo per errori veri: copia dedicata mancante o non aggiornabile, `gh` senza
# login o GitHub irraggiungibile, nessuna release letta (rete giù), issue non scritta. Pagine o app saltate
# sono elencate nell'uscita (journal) e non sono errori.
# Argomenti extra vanno a aggiorna_release.py. Con --app (per esempio --app meetily) l'elenco è parziale:
# è una prova e la issue non viene toccata, si stampa solo il testo che avrebbe.
# Variabili d'ambiente, tutte facoltative:
#   GITHUB_REPOSITORY  proprietario/nome (predefinita: pampa-stack/shiftanything)
#   SENTINELLA_COPIA   copia dedicata (predefinita: /mnt/dati/lavori/shiftanything-sentinella)
#   SENTINELLA_RAMO    ramo da leggere (predefinito: main, scaricato da origin a ogni giro prima di leggere);
#                      ogni ramo diverso da main è rifiutato (uscita 6) se non c'è anche SENTINELLA_PROVA=1
set -euo pipefail

work=""
trap 'if [ -n "$work" ]; then rm -r "$work"; fi' EXIT

main() {
  local repo="${GITHUB_REPOSITORY:-pampa-stack/shiftanything}"
  local copy="${SENTINELLA_COPIA:-/mnt/dati/lavori/shiftanything-sentinella}"
  local branch="${SENTINELLA_RAMO:-main}"
  export PYTHONDONTWRITEBYTECODE=1

  # Il timer legge sempre main (#375): un ramo diverso, anche scritto per errore nell'ambiente dell'unità, è una prova e va dichiarata.
  if [ "$branch" != "main" ] && [ "${SENTINELLA_PROVA:-}" != "1" ]; then
    echo "SENTINELLA_RAMO=$branch non è main: la sentinella legge solo main. Per una prova imposta anche SENTINELLA_PROVA=1" >&2
    exit 6
  fi

  if [ ! -e "$copy/.git" ]; then
    echo "Copia dedicata mancante: $copy. Si crea con: gh repo clone $repo $copy" >&2
    exit 2
  fi
  # Un solo giro alla volta: il timer e una prova a mano non si pestano.
  exec 9> "$(git -C "$copy" rev-parse --absolute-git-dir)/sentinella.lock"
  local lock_code=0
  python3 -c 'import errno, fcntl, sys
try:
    fcntl.flock(9, fcntl.LOCK_EX | fcntl.LOCK_NB)
except OSError as error:
    if error.errno in (errno.EACCES, errno.EAGAIN):
        sys.exit(3)
    print("Impossibile acquisire il blocco: " + str(error), file=sys.stderr)
    sys.exit(1)' || lock_code=$?
  if [ "$lock_code" -eq 3 ]; then
    echo "Un altro giro è già in corso su $copy" >&2
    exit 3
  elif [ "$lock_code" -ne 0 ]; then
    echo "Impossibile acquisire il blocco per il giro (python3 o fcntl non disponibili)" >&2
    exit 1
  fi
  if [ -n "$(git -C "$copy" status --porcelain --untracked-files=no)" ]; then
    echo "La copia dedicata $copy ha modifiche a mano: ripulirla prima del giro" >&2
    exit 5
  fi
  # Catalogo e baseline sono quelli del ramo principale, mai di una copia a metà lavoro.
  # Il blocco (descrittore 9) non passa ai programmi lanciati: un git gc staccato non lo tiene aperto.
  git -C "$copy" fetch --quiet origin "+refs/heads/$branch:refs/remotes/origin/$branch" 9>&-
  git -C "$copy" checkout --quiet --detach "origin/$branch" 9>&-
  # Rifiuta collegamenti in ogni componente dei percorsi letti dalla copia.
  if [ -L "$copy/tools" ]; then
    echo "Directory tools collegata: copia non valida" >&2
    exit 4
  fi
  if [ -n "$(find "$copy/tools" -type l -print -quit)" ]; then
    echo "Collegamento in tools: copia non valida" >&2
    exit 4
  fi
  for file in tools/aggiorna_release.py tools/apri_issue_aggiornamenti.py tools/doc-hashes.json; do
    if [ -L "$copy/$file" ] || [ ! -f "$copy/$file" ]; then
      echo "Nel ramo $branch manca $file: il timer si abilita solo dopo l'unione della PR della sentinella" >&2
      exit 4
    fi
  done
  local issue_flags=()
  local argument
  for argument in "$@"; do
    if [ "$argument" = "--app" ] || [[ "$argument" == --app=* ]]; then
      issue_flags=(--dry-run)
    fi
  done

  local author
  author="$(gh api user --jq .login 9>&-)"
  work="$(mktemp -d)"

  # Le voci AI (#115) si guardano se la baseline c'è già nel ramo letto: prima dell'unione il timer gira come prima.
  local ai_flags=()  # vuoto è normale: con set -u bash 3.2 (Mac) vuole ${nome[@]+"${nome[@]}"}
  local ai_files=(tools/ai-baseline.json tools/ai_catalogo.py crates/core/ai.json crates/core/ai-testi.json crates/core/ai-programmi.json crates/core/ai-categorie.json crates/core/ai-vocabolario.txt)
  local ai_ready=1 ai_file
  for ai_file in "${ai_files[@]}"; do
    [ ! -L "$copy/$ai_file" ] && [ -f "$copy/$ai_file" ] || ai_ready=0
  done
  if [ -L "$copy/crates" ] || [ -L "$copy/crates/core" ]; then
    ai_ready=0
  fi
  if [ "$ai_ready" = 1 ]; then
    ai_flags=(--ai-baseline "$copy/tools/ai-baseline.json")
  fi
  python3 "$copy/tools/aggiorna_release.py" --docs-baseline "$copy/tools/doc-hashes.json" ${ai_flags[@]+"${ai_flags[@]}"} \
    --output "$work/snapshot" "$@" > "$work/release-watch.log" 9>&-
  python3 - "$work/snapshot/release-report.json" 9>&- <<'PY'
import json
import sys

report = json.load(open(sys.argv[1], encoding="utf-8"))
if not report["checked"]:
    sys.exit("Nessuna release letta: rete o GitHub non raggiungibili")
print(f"Release lette: {len(report['checked'])}, app saltate: {len(report['skipped'])}, "
      f"pagine cambiate: {len(report.get('doc_changes', []))}, pagine saltate: {len(report.get('doc_skipped', []))}, "
      f"voci AI cambiate: {len(report.get('ai_changes', []))}")
if report.get("ai_skipped"):
    print(f"  voci AI saltate: {report['ai_skipped']}")
reasons = {}
for item in report["skipped"] + report.get("doc_skipped", []):
    reasons.setdefault(item["reason"], []).append(item["id"])
for reason, ids in sorted(reasons.items()):
    print(f"  saltate per {reason}: {' '.join(sorted(ids))}")
for item in report.get("tag_inesistente", []):
    print(f"  TAG CHE NON ESISTE: {item['id']} indica {item['tag']} in {item['repo']}")
if report.get("tag_non_controllati"):
    print(f"  tag non controllati (GitHub non ha risposto): {' '.join(sorted(report['tag_non_controllati']))}")
PY
  python3 "$copy/tools/apri_issue_aggiornamenti.py" --report "$work/snapshot/release-report.json" \
    --repo "$repo" --author "$author" ${issue_flags[@]+"${issue_flags[@]}"} 9>&-
}

# Il checkout può riscrivere questo stesso file mentre gira: bash legge prima tutta la funzione,
# e `exit` sulla stessa riga evita che continui a leggere il file nuovo.
main "$@"; exit
