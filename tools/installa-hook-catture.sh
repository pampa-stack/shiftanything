#!/usr/bin/env bash
# Installa l'hook pre-push che ferma le catture dei Mac e a schermo intero (#108). Si lancia una volta per clone: l'hook sta
# nella cartella degli hook condivisa da tutti i worktree. Non sovrascrive un `pre-push` d'altri: lo dice ed esce con 1.
#   tools/installa-hook-catture.sh            installa (o aggiorna il nostro)
#   tools/installa-hook-catture.sh --forza    sostituisce un altro pre-push, tenendo una copia `pre-push.prima`
#   tools/installa-hook-catture.sh --togli    toglie il nostro
set -euo pipefail

MARCA="controllo-catture-108"

main() {
  local forza=0 togli=0 top dir sorgente destinazione
  for argomento in "$@"; do
    case "$argomento" in
      --forza) forza=1 ;;
      --togli) togli=1 ;;
      *) echo "Uso: $0 [--forza|--togli]" >&2; exit 2 ;;
    esac
  done
  top=$(git rev-parse --show-toplevel 2>/dev/null) || { echo "Non sono in un repo git" >&2; exit 2; }
  dir=$(git -C "$top" config --type=path --get core.hooksPath || true)
  if [ -n "$dir" ]; then echo "Nota: core.hooksPath punta a $dir: l'hook va lì, e vale per ogni repo che lo usa." >&2; fi
  if [ -z "$dir" ]; then dir=$(git -C "$top" rev-parse --git-path hooks); fi
  case "$dir" in /*) ;; *) dir="$top/$dir" ;; esac
  sorgente="$top/tools/hooks/pre-push"
  destinazione="$dir/pre-push"
  if [ "$togli" = 1 ]; then
    if [ -f "$destinazione" ] && grep -q "$MARCA" "$destinazione"; then rm -- "$destinazione"; echo "Tolto $destinazione"; else echo "Nessun nostro pre-push in $dir"; fi
    exit 0
  fi
  [ -f "$sorgente" ] || { echo "Manca $sorgente: l'hook è in un ramo che ha il controllo delle catture" >&2; exit 2; }
  mkdir -p "$dir"
  if [ -e "$destinazione" ] && ! grep -q "$MARCA" "$destinazione"; then
    if [ "$forza" != 1 ]; then
      echo "C'è già un pre-push che non è il nostro: $destinazione" >&2
      echo "Per tenere anche il tuo, nel tuo pre-push salva lo stdin e passalo a tutti e due (il primo che lo legge lo consuma):" >&2
      echo "    in=\$(cat); printf '%s\\n' \"\$in\" | <il tuo comando> \"\$@\" || exit 1; printf '%s\\n' \"\$in\" | \"$sorgente\" \"\$@\" || exit 1" >&2
      echo "oppure rilancia con --forza (lo sostituisce e tiene $destinazione.prima)." >&2
      exit 1
    fi
    cp -- "$destinazione" "$destinazione.prima"
  fi
  cp -- "$sorgente" "$destinazione"
  chmod +x "$destinazione"
  echo "Installato $destinazione"
}

main "$@"
