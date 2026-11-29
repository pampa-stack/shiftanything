# Immagine in cui girano i controlli delle PR: Rust stabile con gli strumenti e i pacchetti che servono ai passi.
# Il codice della PR gira qui dentro, senza rete e senza segreti (vedi deploy/controlli-pr.sh).
# Si ricostruisce da sola (deploy/controlli-pr.sh) quando questo file cambia o ha più di 7 giorni: il Rust
# stabile e i pacchetti restano aggiornati.
FROM ubuntu:24.04

# Un server dei pacchetti che non risponde non deve fermare la ricostruzione per ore (29 nov 2026: apt-get update senza
# risposta per 32 minuti): tempo massimo di 30 secondi per richiesta e 3 tentativi.
# Specchio dei pacchetti alternativo, se archive.ubuntu.com non risponde (29 nov 2026: irraggiungibile da VPS2 per ore, mentre
# lo specchio del fornitore rispondeva). Si passa con CONTROLLI_APT_MIRROR=http://... nell'ambiente del comando.
ARG APT_MIRROR=""
RUN if [ -n "$APT_MIRROR" ]; then sed -i "s#http://archive.ubuntu.com/ubuntu/#${APT_MIRROR%/}/#g" /etc/apt/sources.list.d/ubuntu.sources; fi
RUN printf 'Acquire::http::Timeout "30";\nAcquire::https::Timeout "30";\nAcquire::Retries "3";\n' > /etc/apt/apt.conf.d/80-controlli

# Gli stessi pacchetti della CI (.github/workflows/ci.yml), quelli che Tauri 2 chiede su Ubuntu
# (https://v2.tauri.app/start/prerequisites/#linux) e il compilatore incrociato per Windows.
RUN apt-get update \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      build-essential pkg-config ca-certificates curl git python3 python3-pip python3-venv \
      libxkbcommon-dev libwayland-dev libx11-dev libxrandr-dev libxi-dev libgl1-mesa-dev \
      libwebkit2gtk-4.1-dev libgtk-3-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev \
      gcc-mingw-w64-x86-64 \
 && rm -rf /var/lib/apt/lists/*

# rustup (rust-lang/rustup) installa la toolchain stabile con i componenti e i bersagli dei passi.
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo PATH=/usr/local/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path --profile minimal \
      -c clippy -c rustfmt -t wasm32-unknown-unknown -t x86_64-pc-windows-gnu \
 && chmod -R a+rX /usr/local/rustup /usr/local/cargo

# Librerie Python che i test di tools/tests importano (jsonschema, pydantic) e programmi che i test Rust lanciano
# (gpg per le firme dei nightly, ps/pgrep per i test dei processi): sull'immagine minima di Ubuntu mancano.
# Dopo rustup: cambiarli non rifà il resto.
RUN apt-get update \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends python3-jsonschema python3-pydantic gnupg procps \
 && rm -rf /var/lib/apt/lists/*
