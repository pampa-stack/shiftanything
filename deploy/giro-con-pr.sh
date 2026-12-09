#!/usr/bin/env bash
# Il giro automatico che finisce in una PR: `app-nuove` (ogni giorno) o `controllo-mensile` (1 e 15).
# Lo lancia un timer (deploy/shiftanything-app-nuove.timer, deploy/shiftanything-controllo-mensile.timer) su una macchina con `gh`
# loggato dove `gh pr create` è permesso; sulle altre (VPS1) si lancia con --senza-pr (il testo resta in CACHE/NOME/pr/pr.md, fuori dalla copia).
# Un solo giro alla volta (lucchetto con mkdir, funziona anche su macOS). Usa una copia dedicata del repo (mai un worktree di lavoro) e il login di `gh` già presente: nessun token nuovo.
#
#   giro-con-pr.sh app-nuove|controllo-mensile [--senza-pr]
#
# Variabili d'ambiente, tutte facoltative:
#   SHIFT_COPIA_AUTOMATICA  copia dedicata (predefinita: $HOME/shiftanything-automatico; si crea con `gh repo clone pampa-stack/shiftanything`)
#   SHIFT_PATH_EXTRA        cartelle da aggiungere al PATH (predefinite: cargo, Homebrew, /usr/local; i test la svuotano)
#   SHIFT_CACHE_AUTOMATICA  cartella che ricorda i giri (predefinita: $HOME/.cache/shiftanything-automatico)
# Il PATH di launchd e systemd è quasi vuoto: lo script aggiunge i posti di Homebrew e di cargo e, prima di cominciare, dice quali strumenti mancano (exit 7).
# Esce con 7 se manca uno strumento, 2 se la copia manca, 3 se un altro giro è in corso, 5 se la copia ha modifiche a mano, 6 se lo lanci da root, 1 se lo script Python
# si ferma o `gh pr create` fallisce. Si installa solo come servizio dell'utente (`systemctl --user`, docs/giri-automatici.md): da root non parte.
set -euo pipefail

main() {
  local nome="${1:-}"
  shift || true
  if [ "$(id -u)" = 0 ]; then
    echo "Il giro automatico non parte da root: installa le unità con systemctl --user (docs/giri-automatici.md)" >&2
    exit 6
  fi
  # launchd parte con /usr/bin:/bin:/usr/sbin:/sbin: né brew né cargo si troverebbero (il giro fallirebbe a metà).
  export PATH="${SHIFT_PATH_EXTRA-$HOME/.cargo/bin:/opt/homebrew/bin:/opt/homebrew/sbin:/usr/local/bin:/usr/local/sbin}:$PATH"
  local servono=(git gh python3)
  if [ "$nome" = "controllo-mensile" ]; then servono+=(cargo); fi
  local mancano=() cmd
  for cmd in "${servono[@]}"; do
    command -v "$cmd" >/dev/null 2>&1 || mancano+=("$cmd")
  done
  if [ "${#mancano[@]}" -gt 0 ]; then
    echo "Mancano questi strumenti nel PATH ($PATH): ${mancano[*]}. Su Mac: brew install gh python; cargo con rustup." >&2
    exit 7
  fi
  local copia="${SHIFT_COPIA_AUTOMATICA:-$HOME/shiftanything-automatico}"
  local cache="${SHIFT_CACHE_AUTOMATICA:-$HOME/.cache/shiftanything-automatico}"
  local script
  case "$nome" in
    app-nuove) script=tools/app_nuove_trending.py ;;
    controllo-mensile) script=tools/controllo_automatico_mensile.py ;;
    *) echo "uso: giro-con-pr.sh app-nuove|controllo-mensile [--senza-pr]" >&2; exit 64 ;;
  esac
  local apri=(--apri-pr)
  if [ "${1:-}" = "--senza-pr" ]; then apri=(); fi
  if [ ! -e "$copia/.git" ]; then
    echo "Copia dedicata mancante: $copia. Si crea con: gh repo clone pampa-stack/shiftanything $copia" >&2
    exit 2
  fi
  # Lucchetto con mkdir (atomico, senza flock che su macOS non c'è): dentro c'è il pid di chi lo tiene; se quel processo non esiste più, il lucchetto è
  # rimasto da un giro morto male e si riprende.
  local lucchetto
  lucchetto="$(git -C "$copia" rev-parse --absolute-git-dir)/giro-automatico.lock.d"
  if ! mkdir "$lucchetto" 2>/dev/null; then
    local pid
    pid="$(cat "$lucchetto/pid" 2>/dev/null || true)"
    if [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null; then
      echo "Un altro giro è già in corso su $copia (pid $pid)" >&2
      exit 3
    fi
    rm -rf "$lucchetto"
    if ! mkdir "$lucchetto" 2>/dev/null; then
      echo "Un altro giro è già in corso su $copia" >&2
      exit 3
    fi
  fi
  echo "$$" > "$lucchetto/pid"
  # shellcheck disable=SC2064  # il percorso va fissato ora: alla chiusura la variabile locale non esiste più
  trap "rm -rf '$lucchetto'" EXIT
  trap 'exit 143' TERM INT HUP
  if [ -n "$(git -C "$copia" status --porcelain)" ]; then
    echo "La copia dedicata $copia ha modifiche: ripulirla prima del giro" >&2
    exit 5
  fi
  # Si parte sempre da main com'è online, senza ramo: lo script crea il suo.
  git -C "$copia" fetch --quiet origin main
  git -C "$copia" checkout --quiet --detach origin/main
  mkdir -p "$cache/$nome"
  export PYTHONDONTWRITEBYTECODE=1
  cd "$copia"
  python3 "$script" --cache "$cache/$nome" ${apri[@]+"${apri[@]}"}
}

# Il checkout può riscrivere questo stesso file mentre gira: bash legge prima tutta la funzione.
main "$@"; exit
