#!/bin/bash
# Spiegazioni EE (#120): i controlli prima di segnare una PR di lotto «pronta», uno dopo l'altro.
#
#   bash tools/ee_finale.sh [CARTELLA_USCITA]
#
# Scrive in CARTELLA_USCITA (predefinita: una cartella temporanea nuova) un file per controllo e `fine.txt`:
#   build.txt     ee_spiegazioni.py build --ricontrolla (rifà il controllo delle citazioni su tutte le voci)
#   catalogo.txt  catalogo_remoto.py check
#   funzioni.txt  funzioni_catalogo.py verifica
#   test.txt      python3 -m unittest discover -s tools/tests   (circa 100 s con 2 CPU)
# Alla fine `ee/edizione.json` torna com'era: la firma la fa solo la regia. Esce 0 se tutti i controlli sono passati.
# Per le librerie che mancano al sistema (es. cryptography) imposta EE_PYLIB=cartella: va in PYTHONPATH.
# Serve la rete (il ricontrollo riscarica il codice di ogni voce: minuti, crescono col numero di voci).
# Rifiuta di partire se `ee/edizione.json` ha modifiche non committate: alla fine viene riportato com'è nel commit.
# Prima di lanciarlo: ramo con la base unita, `ee/lavoro/*` svuotato.
if [ "$1" = "--help" ] || [ "$1" = "-h" ]; then
  sed -n '2,15p' "$0" | sed 's/^# \{0,1\}//'
  exit 0
fi
case "$1" in -*) echo "opzione sconosciuta: $1 (usa --help)" >&2; exit 2 ;; esac
U="${1:-$(mktemp -d)}"
case "$U" in /*) ;; *) U="$PWD/$U" ;; esac
cd "$(dirname "$0")/.." || exit 2
if ! git diff --quiet -- ee/edizione.json; then
  echo "ee/edizione.json ha modifiche non committate: salvale o annullale a mano e rilancia" >&2
  exit 2
fi
mkdir -p "$U"
export PYTHONPATH="${EE_PYLIB:+$EE_PYLIB:}$PWD/tools"
rm -f "$U/fine.txt"
B=$(mktemp -d)
FALLITI=0
passo() { # nome, file, comando...
  local f="$U/$2"; shift 2
  "$@" > "$f" 2>&1; local e=$?
  echo "exit=$e" >> "$f"
  [ $e -eq 0 ] || FALLITI=$((FALLITI + 1))
}
passo build build.txt python3 tools/ee_spiegazioni.py build --out "$B" --ricontrolla
git checkout -- ee/edizione.json
rm -rf "$B"
passo catalogo catalogo.txt python3 tools/catalogo_remoto.py check
passo funzioni funzioni.txt python3 tools/funzioni_catalogo.py verifica
passo test test.txt python3 -m unittest discover -s tools/tests
echo "controlli falliti: $FALLITI" > "$U/fine.txt"
echo "$U"
exit $((FALLITI > 0))
