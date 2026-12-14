#!/usr/bin/env bash
# L'unico modo di mettere online una release o il catalogo firmato: prima il controllo dei percorsi personali (#507), poi `gh`.
# Il catalogo firmato e le note di release non passano da `package-tauri-updater.sh`: questo script li controlla insieme ai file che
# carica, e se il controllo non passa NON chiama `gh`. Nessun comando a mano da ricordare.
#
#   pubblica-release.sh release TAG CARTELLA_FILE NOTE.md COMMIT      bozza GitHub con tutti i file della cartella, le note e `--target COMMIT`
#   pubblica-release.sh catalogo FILE [FILE ...]                      carica nella release `catalogo` i `.signed`, i loro `.signed.gz` e gli `.indice.json` (la crea se manca)
#
# `SHIFT_NOMI_PERSONE` è obbligatoria (nomi di persona, virgola o a capo, da 1Password, mai nel repo): senza, il controllo non è valido
# e lo script si ferma. Per i test: SHIFT_GH è il comando al posto di `gh`, SHIFT_PYTHON quello al posto di `python3`.
# SHIFT_REPO (predefinito pampa-stack/shiftanything) è passato come `--repo` a ogni chiamata `gh`.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
gh_bin="${SHIFT_GH:-gh}"
# Il repository su cui si pubblica: sempre esplicito, perché in un clone con altri remote (es. `upstream`) `gh` sceglierebbe da solo (#636).
repo="${SHIFT_REPO:-pampa-stack/shiftanything}"
py="${SHIFT_PYTHON:-python3}"
fail() { printf 'error: %s\n' "$1" >&2; exit 1; }
usage() { printf 'uso: pubblica-release.sh release TAG CARTELLA NOTE.md COMMIT | catalogo FILE.signed...\n' >&2; exit 64; }

# Lo stesso controllo, con gli stessi argomenti, per tutto ciò che sta per uscire. Qualunque esito diverso da 0 ferma lo script prima di `gh`.
controlla() {
  "$py" "$here/../tools/controllo_percorsi_personali.py" "$@" >&2 \
    || fail 'Un percorso locale o un nome di persona sta in ciò che stai per pubblicare (o manca SHIFT_NOMI_PERSONE): non si pubblica niente.'
}

comando="${1:-}"
[[ $# -ge 1 ]] || usage
shift
case "$comando" in
  release)
    [[ $# = 4 ]] || usage
    tag="$1"; cartella="$2"; note="$3"; commit="$4"
    [[ "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+([-.][0-9A-Za-z.]+)?$ ]] || fail 'TAG deve essere come v0.27.2.'
    [[ "$commit" =~ ^[0-9a-f]{40}$ ]] || fail 'COMMIT deve essere il commit completo (40 caratteri).'
    [[ -d "$cartella" && -f "$note" ]] || fail 'La cartella dei file e le note devono esistere.'
    controlla --assets "$cartella" --file "$note"
    files=()
    while IFS= read -r -d '' file; do files+=("$file"); done < <(find "$cartella" -maxdepth 1 -type f -print0 | sort -z)
    [[ ${#files[@]} -ge 1 ]] || fail 'La cartella dei file è vuota.'
    "$gh_bin" release create "$tag" --draft --target "$commit" --title "Sh*ftAnything ${tag#v}" --notes-file "$note" --repo "$repo" "${files[@]}"
    ;;
  catalogo)
    [[ $# -ge 1 ]] || usage
    for file in "$@"; do
      [[ -f "$file" && ( "$file" == *.signed || "$file" == *.signed.gz || "$file" == *.indice.json ) ]] \
        || fail 'Si caricano solo file .signed, .signed.gz e .indice.json che esistono.'
    done
    args=(--solo-assets)
    for file in "$@"; do args+=(--file "$file"); done
    controlla "${args[@]}"
    "$gh_bin" release view catalogo --repo "$repo" >/dev/null 2>&1 \
      || "$gh_bin" release create catalogo --repo "$repo" --latest=false --title "Elenco delle app verificate" --notes "File firmati letti dall'app all'avvio. Non è una versione."
    # Gli indici per ultimi: un lettore che vede una sequenza nuova nell'indice deve trovare già online il file che essa indica.
    pesanti=(); indici=()
    for file in "$@"; do
      if [[ "$file" == *.indice.json ]]; then indici+=("$file"); else pesanti+=("$file"); fi
    done
    [[ ${#pesanti[@]} -eq 0 ]] || "$gh_bin" release upload catalogo --repo "$repo" "${pesanti[@]}" --clobber
    [[ ${#indici[@]} -eq 0 ]] || "$gh_bin" release upload catalogo --repo "$repo" "${indici[@]}" --clobber
    ;;
  *) usage ;;
esac
