# shellcheck shell=bash
# Si carica con `. packaging/remap-paths.sh` PRIMA di `cargo build --release` (#507): toglie dal binario i percorsi della macchina di build.
# Senza, rustc scrive nel programma (nei messaggi dei panic e nei simboli) il percorso assoluto del sorgente, di CARGO_HOME e di rustup,
# e con quello il nome di chi ha compilato. Il controllo `tools/controllo_percorsi_personali.py` è la prova che sia stato fatto.
#
# rustc applica l'ULTIMA regola che corrisponde: prima la più generica (la home), poi le più precise.
shift_remap_flags() {
  local root cargo_home rustup_home sysroot
  root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
  cargo_home="${CARGO_HOME:-$HOME/.cargo}"
  rustup_home="${RUSTUP_HOME:-$HOME/.rustup}"
  printf '%s\n' "--remap-path-prefix=$HOME=/build-home" "--remap-path-prefix=$root=/shiftanything" \
    "--remap-path-prefix=$cargo_home=/cargo" "--remap-path-prefix=$rustup_home=/rustup"
  if command -v rustc >/dev/null 2>&1; then
    sysroot="$(rustc --print sysroot 2>/dev/null || true)"
    [[ -z "$sysroot" ]] || printf '%s\n' "--remap-path-prefix=$sysroot=/rustc-sysroot"
  fi
}

shift_remap_apply() {
  local flag
  case "${RUSTFLAGS:-}" in
    *remap-path-prefix*) return 0 ;;
  esac
  while IFS= read -r flag; do
    RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }$flag"
  done < <(shift_remap_flags)
  export RUSTFLAGS
  # I programmi in C compilati dalle dipendenze (crate `cc`) leggono CFLAGS: stessa cosa per i loro simboli di debug.
  local root
  root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
  export CFLAGS="${CFLAGS:+$CFLAGS }-ffile-prefix-map=$root=/shiftanything -ffile-prefix-map=$HOME=/build-home"
  export CXXFLAGS="${CXXFLAGS:+$CXXFLAGS }-ffile-prefix-map=$root=/shiftanything -ffile-prefix-map=$HOME=/build-home"
}

shift_remap_apply

# Un binario di release che ha ancora il percorso assoluto del sorgente non si impacchetta: `shift_check_no_source_path BINARIO`.
shift_check_no_source_path() {
  local binary=$1 root path
  root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
  for path in "$root" "${CARGO_HOME:-$HOME/.cargo}" "${RUSTUP_HOME:-$HOME/.rustup}"; do
    if [[ ${#path} -ge 6 ]] && grep -aqF -- "$path" "$binary"; then
      echo "error: $(basename "$binary") contiene il percorso assoluto del sorgente, di Cargo o di rustup: compila con \`. packaging/remap-paths.sh\` prima di \`cargo build --release\`." >&2
      return 1
    fi
  done
}
