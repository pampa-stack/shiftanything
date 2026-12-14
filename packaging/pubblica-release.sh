#!/usr/bin/env bash
# L'unico modo di mettere online una release o il catalogo firmato: prima il controllo dei percorsi personali (#507), poi `gh`.
# Il catalogo firmato e le note di release non passano da `package-tauri-updater.sh`: questo script li controlla insieme ai file che
# carica, e se il controllo non passa NON chiama `gh`. Nessun comando a mano da ricordare.
#
#   pubblica-release.sh release TAG CARTELLA_FILE NOTE.md COMMIT      bozza GitHub con tutti i file della cartella, le note e `--target COMMIT`
#   pubblica-release.sh catalogo FILE [FILE ...]                      carica nella release `catalogo` i `.signed`, i loro `.signed.gz` e gli `.indice.json` (la crea se manca)
#   pubblica-release.sh sito TAG --promptica DIR [--catture DIR] [--dry-run]
#       dopo la pubblicazione: apre su pampa-stack/promptica-it la PR `auto/shiftanything-TAG`
#       con la riserva della pagina aggiornata (e le schermate nuove se dai --catture)
#
# `SHIFT_NOMI_PERSONE` è obbligatoria (nomi di persona, virgola o a capo, da 1Password, mai nel repo): senza, il controllo non è valido
# e lo script si ferma. Per i test: SHIFT_GH è il comando al posto di `gh`, SHIFT_PYTHON quello al posto di `python3`.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
gh_bin="${SHIFT_GH:-gh}"
py="${SHIFT_PYTHON:-python3}"
fail() { printf 'error: %s\n' "$1" >&2; exit 1; }
usage() { printf 'uso: pubblica-release.sh release TAG CARTELLA NOTE.md COMMIT | catalogo FILE.signed... | sito TAG --promptica DIR [--catture DIR] [--dry-run]\n' >&2; exit 64; }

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
    "$gh_bin" release create "$tag" --draft --target "$commit" --title "Sh*ftAnything ${tag#v}" --notes-file "$note" "${files[@]}"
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
    "$gh_bin" release view catalogo >/dev/null 2>&1 \
      || "$gh_bin" release create catalogo --latest=false --title "Elenco delle app verificate" --notes "File firmati letti dall'app all'avvio. Non è una versione."
    # Gli indici per ultimi: un lettore che vede una sequenza nuova nell'indice deve trovare già online il file che essa indica.
    pesanti=(); indici=()
    for file in "$@"; do
      if [[ "$file" == *.indice.json ]]; then indici+=("$file"); else pesanti+=("$file"); fi
    done
    [[ ${#pesanti[@]} -eq 0 ]] || "$gh_bin" release upload catalogo "${pesanti[@]}" --clobber
    [[ ${#indici[@]} -eq 0 ]] || "$gh_bin" release upload catalogo "${indici[@]}" --clobber
    ;;
  sito)
    [[ $# -ge 1 ]] || usage
    tag="$1"; shift
    [[ "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+([-.][0-9A-Za-z.]+)?$ ]] || fail 'TAG deve essere come v0.27.2.'
    promptica=""; catture=""; prova=false
    while [[ $# -ge 1 ]]; do
      case "$1" in
        --promptica) [[ $# -ge 2 ]] || usage; promptica="$2"; shift 2 ;;
        --catture) [[ $# -ge 2 ]] || usage; catture="$2"; shift 2 ;;
        --dry-run) prova=true; shift ;;
        *) usage ;;
      esac
    done
    [[ -n "$promptica" ]] || usage
    pagina="$promptica/public/sito/shiftanything.html"
    pagina_next="$promptica/app/shiftanything/page.tsx"
    [[ -f "$pagina" && -f "$pagina_next" ]] || fail 'Nel checkout indicato manca la pagina (public/sito/shiftanything.html o app/shiftanything/page.tsx).'
    [[ -z "$catture" || -d "$catture" ]] || fail 'La cartella delle catture non esiste.'
    # La PR apre file pubblici già revisionati nella PR stessa, non carica artefatti:
    # niente controllo dei percorsi, niente nomi di persona richiesti qui.
    ramo="auto/shiftanything-$tag"
    titolo="Sh*ftAnything $tag: riserva e schermate aggiornate"
    lavoro="$(mktemp -d)"
    # shellcheck disable=SC2064
    trap "rm -rf '$lavoro'; git -C '$promptica' worktree remove --force '$lavoro/albero' 2>/dev/null || true" EXIT
    # La release deve essere pubblicata: releases/latest la vede solo dopo.
    "$gh_bin" release view "$tag" --json tagName,name,publishedAt,isDraft,assets > "$lavoro/release.json" \
      || fail "Release $tag non trovata: pubblicala prima di aggiornare il sito."
    "$gh_bin" release download "$tag" --pattern counts.json --dir "$lavoro" --clobber >/dev/null \
      || fail "counts.json non è nella release $tag."
    git -C "$promptica" fetch origin main --quiet \
      || fail 'Non riesco a leggere origin/main del checkout del sito.'
    git -C "$promptica" worktree add --detach "$lavoro/albero" origin/main --quiet \
      || fail 'Non riesco a preparare il checkout del sito.'
    parametri=(--html "$lavoro/albero/public/sito/shiftanything.html" --tsx "$lavoro/albero/app/shiftanything/page.tsx"
      --release-json "$lavoro/release.json" --counts "$lavoro/counts.json" --corpo "$lavoro/corpo.md")
    [[ -z "$catture" ]] || parametri+=(--catture "$catture")
    if [[ "$prova" == true ]]; then
      "$py" "$here/sito-aggiorna.py" "${parametri[@]}" --dry-run
      printf -- '--- la PR che aprirebbe ---\nbase: main\nhead: %s\ntitolo: %s\n' "$ramo" "$titolo"
      cat "$lavoro/corpo.md"
      exit 0
    fi
    "$py" "$here/sito-aggiorna.py" "${parametri[@]}"
    git -C "$lavoro/albero" checkout -b "$ramo" --quiet
    git -C "$lavoro/albero" add public/sito/shiftanything.html app/shiftanything/page.tsx public/sito/arte/shiftanything/catture
    git -C "$lavoro/albero" commit --quiet -m "$titolo"
    git -C "$lavoro/albero" push --quiet -u origin "$ramo"
    "$gh_bin" pr create --repo pampa-stack/promptica-it --base main --head "$ramo" --title "$titolo" --body-file "$lavoro/corpo.md"
    git -C "$promptica" worktree remove --force "$lavoro/albero"
    ;;
  *) usage ;;
esac
