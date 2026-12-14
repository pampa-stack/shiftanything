#!/usr/bin/env bash
# Il giro automatico che finisce in una PR: `app-nuove` (ogni giorno) o `controllo-mensile` (1 e 15).
# Lo lancia un timer (deploy/shiftanything-app-nuove.timer, deploy/shiftanything-controllo-mensile.timer) su una macchina con `gh`
# loggato dove `gh pr create` è permesso; sulle altre (VPS1) si lancia con --senza-pr (il testo resta in CACHE/NOME/pr/pr.md, fuori dalla copia).
# Un solo giro alla volta (lucchetto con mkdir, funziona anche su macOS). Usa una copia dedicata del repo (mai un worktree di lavoro) e il login di `gh` già presente: nessun token nuovo.
#
#   giro-con-pr.sh app-nuove|controllo-notturno|controllo-mensile [--senza-pr]
#
# Variabili d'ambiente, tutte facoltative:
#   SHIFT_COPIA_AUTOMATICA  copia dedicata (predefinita: $HOME/shiftanything-automatico; si crea con `gh repo clone pampa-stack/shiftanything`)
#   SHIFT_PATH_EXTRA        cartelle da aggiungere al PATH (predefinite: cargo, Homebrew, /usr/local; i test la svuotano)
#   SHIFT_CACHE_AUTOMATICA  cartella che ricorda i giri (predefinita: $HOME/.cache/shiftanything-automatico)
# Il PATH di launchd e systemd è quasi vuoto: lo script aggiunge i posti di Homebrew e di cargo e, prima di cominciare, dice quali strumenti mancano (exit 7).
# Esce con 7 se manca uno strumento, 2 se la copia manca, 3 se un altro giro è in corso, 5 se la copia ha modifiche a mano, 6 se lo lanci da root, 1 se lo script Python
# si ferma o `gh pr create` fallisce. Si installa solo come servizio dell'utente (`systemctl --user`, docs/giri-automatici.md): da root non parte.
set -euo pipefail

# Ora di partenza di un processo, uguale ad ogni lettura (stesso formato su Linux e macOS); vuota se il processo non esiste.
identita() {
  LC_ALL=C ps -o lstart= -p "$1" 2>/dev/null | sed 's/^ *//; s/ *$//' || true
}

main() {
  local nome="${1:-}"
  shift || true
  if [ "$(id -u)" = 0 ]; then
    echo "Il giro automatico non parte da root: installa le unità con systemctl --user (docs/giri-automatici.md)" >&2
    exit 6
  fi
  # launchd parte con /usr/bin:/bin:/usr/sbin:/sbin: né brew né cargo si troverebbero (il giro fallirebbe a metà).
  export PATH="${SHIFT_PATH_EXTRA-$HOME/.cargo/bin:/opt/homebrew/bin:/opt/homebrew/sbin:/usr/local/bin:/usr/local/sbin}:$PATH"
  local servono=(git gh python3 ps)
  if [ "$nome" = "controllo-mensile" ] || [ "$nome" = "controllo-notturno" ]; then servono+=(cargo); fi
  if [ "$nome" = "controllo-notturno" ]; then servono+=(ssh); fi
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
    controllo-notturno) script=tools/controllo_notturno.py ;;
    *) echo "uso: giro-con-pr.sh app-nuove|controllo-notturno|controllo-mensile [--senza-pr]" >&2; exit 64 ;;
  esac
  local apri=(--apri-pr)
  if [ "${1:-}" = "--senza-pr" ]; then apri=(); fi
  if [ ! -e "$copia/.git" ]; then
    echo "Copia dedicata mancante: $copia. Si crea con: gh repo clone pampa-stack/shiftanything $copia" >&2
    exit 2
  fi
  # Lucchetto con un link simbolico: `ln -s` è atomico e il testo del link (pid|ora di partenza di quel processo) nasce insieme al lucchetto, quindi
  # nessun altro giro lo vede mai senza pid (con mkdir + file dentro, sì). L'ora di partenza distingue il vero proprietario da un altro processo che,
  # dopo un riavvio, ha preso lo stesso pid. Niente flock: su macOS non c'è.
  local lucchetto mio tenuto pid quando attuale
  lucchetto="$(git -C "$copia" rev-parse --absolute-git-dir)/giro-automatico.lock"
  mio="$$|$(identita "$$")"
  if [ "${mio#*|}" = "" ]; then
    echo "Impossibile leggere l’identità del giro" >&2
    exit 3
  fi
  if ! ln -s "$mio" "$lucchetto" 2>/dev/null; then
    tenuto="$(readlink "$lucchetto" 2>/dev/null || true)"
    pid="${tenuto%%|*}"
    quando="${tenuto#*|}"
    attuale="$(identita "$pid")"
    if [ -n "$tenuto" ] && [ -n "$pid" ] && [ -n "$quando" ] && { [ "$attuale" = "$quando" ] || { [ -z "$attuale" ] && kill -0 "$pid" 2>/dev/null; }; }; then
      echo "Un altro giro è già in corso su $copia (pid $pid)" >&2
      exit 3
    fi
    # Il proprietario non c'è più (giro morto male, o riavvio): si toglie solo se è ancora lo stesso lucchetto che abbiamo letto.
    if [ "$(readlink "$lucchetto" 2>/dev/null || true)" = "$tenuto" ]; then rm -f "$lucchetto"; fi
    ln -s "$mio" "$lucchetto" 2>/dev/null || { echo "Un altro giro è già in corso su $copia" >&2; exit 3; }
  fi
  if [ "$(readlink "$lucchetto" 2>/dev/null || true)" != "$mio" ]; then
    echo "Un altro giro è già in corso su $copia" >&2
    exit 3
  fi
  lock_exit_path=$lucchetto lock_exit_owner=$mio
  trap 'if [ "$(readlink "$lock_exit_path" 2>/dev/null || true)" = "$lock_exit_owner" ]; then rm -f "$lock_exit_path"; fi' EXIT
  trap 'exit 143' TERM INT HUP
  if [ -n "$(git -C "$copia" status --porcelain --untracked-files=no)" ]; then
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
