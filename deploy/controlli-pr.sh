#!/usr/bin/env bash
# Il giro dei controlli delle PR: porta la copia dedicata del repo al ramo principale e lancia tools/controlli_pr.py,
# che fa girare test, fmt, clippy, wasm e Windows in contenitori senza rete e scrive gli esiti come commit status.
# Usa il login di `gh` dell'utente che lo lancia: nessun token nuovo. Specifica: specs/controlli-pr-su-vps/spec.md.
# Uscite: 0 giro finito (anche con PR rosse); 2 copia dedicata mancante; 3 un altro giro è in corso; 4 nel ramo
# mancano i file dei controlli (il timer si abilita solo dopo l'unione della PR); 5 copia modificata a mano;
# 6 poco spazio su disco; 7 gh, git o docker non utilizzabili; 8 immagine Docker non costruita.
# Argomenti extra vanno a controlli_pr.py: --solo <numero PR>, --forza, --dry-run (prova senza scrivere su GitHub).
# Variabili d'ambiente, tutte facoltative:
#   GITHUB_REPOSITORY  proprietario/nome (predefinita: pampa-stack/shiftanything)
#   CONTROLLI_COPIA    copia dedicata (predefinita: /mnt/dati/lavori/shiftanything-controlli)
#   CONTROLLI_RAMO     ramo da seguire (predefinito: f/pro-371-next-verification)
#   CONTROLLI_STATO    target, cache, log e blocco (predefinita: /mnt/dati/lavori/controlli-pr-stato)
#   CONTROLLI_AUTORI   autori ammessi, separati da spazi (predefinito: pampa-stack dependabot[bot])
#   CONTROLLI_MAX_PR, CONTROLLI_TEMPO_PASSO, CONTROLLI_TEMPO_PR, CONTROLLI_TEMPO_GIRO, CONTROLLI_LIBERO_DATI_GB,
#   CONTROLLI_LIBERO_RADICE_GB, CONTROLLI_TETTO_TARGET_GB, CONTROLLI_TETTO_CARGO_GB, CONTROLLI_MEMORIA, CONTROLLI_CPU
set -euo pipefail

main() {
  local repo="${GITHUB_REPOSITORY:-pampa-stack/shiftanything}"
  local copy="${CONTROLLI_COPIA:-/mnt/dati/lavori/shiftanything-controlli}"
  local branch="${CONTROLLI_RAMO:-f/pro-371-next-verification}"
  local state="${CONTROLLI_STATO:-/mnt/dati/lavori/controlli-pr-stato}"
  export PYTHONDONTWRITEBYTECODE=1

  if [ ! -e "$copy/.git" ]; then
    echo "Copia dedicata mancante: $copy. Si crea con: gh repo clone $repo $copy" >&2
    exit 2
  fi
  mkdir -p "$state"
  # Un solo giro alla volta: il timer e una prova a mano non si pestano. Il blocco (descrittore 9) non passa ai
  # programmi lanciati, così un contenitore rimasto vivo non lo tiene.
  exec 9> "$state/giro.lock"
  if ! flock -n 9; then
    echo "Un altro giro è già in corso ($state/giro.lock)" >&2
    exit 3
  fi
  if [ -n "$(git -C "$copy" status --porcelain --untracked-files=no)" ]; then
    echo "La copia dedicata $copy ha modifiche a mano: ripulirla prima del giro" >&2
    exit 5
  fi
  # Lo script, i comandi dei passi e l'immagine sono quelli del ramo principale, mai quelli di una PR.
  git -C "$copy" fetch --quiet origin "+refs/heads/$branch:refs/remotes/origin/$branch" 9>&-
  git -C "$copy" checkout --quiet --detach "origin/$branch" 9>&-
  for file in tools/controlli_pr.py deploy/controlli-pr/Dockerfile; do
    if [ ! -f "$copy/$file" ]; then
      echo "Nel ramo $branch manca $file: il timer si abilita solo dopo l'unione della PR dei controlli" >&2
      exit 4
    fi
  done
  python3 "$copy/tools/controlli_pr.py" --repo "$repo" --copia "$copy" --stato "$state" --ramo "$branch" "$@" 9>&-
}

main "$@"
exit $?
