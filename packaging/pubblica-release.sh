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
# SHIFT_REPO (predefinito pampa-stack/shiftanything) è passato come `--repo` a ogni chiamata `gh`.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
gh_bin="${SHIFT_GH:-gh}"
# Il repository su cui si pubblica: sempre esplicito, perché in un clone con altri remote (es. `upstream`) `gh` sceglierebbe da solo (#636).
repo="${SHIFT_REPO:-pampa-stack/shiftanything}"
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
    if [[ -n "$catture" ]]; then
      titolo="Sh*ftAnything $tag: riserva e schermate aggiornate"
    else
      titolo="Sh*ftAnything $tag: riserva aggiornata"
    fi
    # Le catture finiscono sul sito pubblico: passano dal controllo delle
    # immagini e da quello dei percorsi (serve SHIFT_NOMI_PERSONE) prima
    # della PR.
    if [[ -n "$catture" ]]; then
      "$py" "$here/../tools/controllo_catture.py" file "$catture"/* >/dev/null \
        || fail 'Le catture non passano tools/controllo_catture.py: sistemale prima di aggiornare il sito.'
      controlla --solo-assets --assets "$catture"
    fi
    ramo="auto/shiftanything-$tag"
    lavoro="$(mktemp -d)"
    # shellcheck disable=SC2064
    trap "rm -rf '$lavoro'; git -C '$promptica' worktree remove --force '$lavoro/albero' 2>/dev/null || true" EXIT
    # La release deve essere pubblicata: releases/latest la vede solo dopo.
    # Ogni chiamata `gh` ha il suo --repo: senza, `gh` prende il repo della
    # cartella da cui gira e risponde per il repo sbagliato.
    "$gh_bin" release view --repo pampa-stack/shiftanything "$tag" --json tagName,name,publishedAt,isDraft,assets > "$lavoro/release.json" \
      || fail "Release $tag non trovata: pubblicala prima di aggiornare il sito."
    "$gh_bin" release download --repo pampa-stack/shiftanything "$tag" --pattern counts.json --dir "$lavoro" --clobber >/dev/null \
      || fail "counts.json non è nella release $tag."
    git -C "$promptica" fetch origin main --quiet \
      || fail 'Non riesco a leggere origin/main del checkout del sito.'
    # Rilancio per lo stesso tag: se il ramo è già online si riparte da lì
    # (ramo locale rimasto, push riuscito ma PR mancante, PR già aperta).
    base="origin/main"
    ramo_online="$(git -C "$promptica" ls-remote --heads origin "$ramo" || true)"
    if [[ -n "$ramo_online" ]]; then
      git -C "$promptica" fetch origin "$ramo" --quiet \
        || fail "Non riesco a leggere il ramo online $ramo."
      base="origin/$ramo"
    fi
    git -C "$promptica" worktree add --detach "$lavoro/albero" "$base" --quiet \
      || fail 'Non riesco a preparare il checkout del sito.'
    if [[ "$base" != "origin/main" ]]; then
      # Rigenera sopra la pagina pubblicata, non sopra il giro precedente.
      git -C "$lavoro/albero" checkout "origin/main" -- public/sito/shiftanything.html app/shiftanything/page.tsx
    fi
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
    # -B: un ramo locale rimasto dal giro precedente si riparte da qui.
    git -C "$lavoro/albero" checkout -B "$ramo" --quiet
    aggiunte=(public/sito/shiftanything.html app/shiftanything/page.tsx)
    [[ -e "$lavoro/albero/public/sito/arte/shiftanything/catture" ]] \
      && aggiunte+=(public/sito/arte/shiftanything/catture)
    git -C "$lavoro/albero" add "${aggiunte[@]}"
    if git -C "$lavoro/albero" diff --cached --quiet; then
      nota_commit=' (niente di nuovo da registrare)'
    else
      git -C "$lavoro/albero" commit --quiet -m "$titolo"
      nota_commit=''
    fi
    git -C "$lavoro/albero" push --quiet -u origin "$ramo" \
      || fail "Il push di $ramo non riesce (ramo online con altra storia?): sistemalo a mano e rilancia."
    # La PR la apre `riprendi`: se c'è già (aperta o unita) la riusa,
    # se no apre solo quella che manca (tools/pr_automatica.py).
    mkdir -p "$lavoro/pr-testo"
    cp "$lavoro/corpo.md" "$lavoro/pr-testo/pr-corpo.md"
    printf '%s\n' "$ramo" > "$lavoro/pr-testo/ramo.txt"
    esito_pr="$("$py" - "$here/../tools" "$ramo" "$titolo" "$lavoro/pr-testo" "$lavoro/albero" <<'PYEOF'
import sys
sys.path.insert(0, sys.argv[1])
import pr_automatica
esito = pr_automatica.riprendi(sys.argv[2], sys.argv[3], sys.argv[4], radice=sys.argv[5],
                               repo="pampa-stack/promptica-it")
print((esito["pr"] or "") + "\n" + esito["nota"])
PYEOF
)" || fail "La PR non si apre (login di gh scaduto?): il ramo $ramo è online, al prossimo giro si apre solo la PR."
    printf '%s%s\n' "$esito_pr" "$nota_commit"
    git -C "$promptica" worktree remove --force "$lavoro/albero"
    ;;
  *) usage ;;
esac
