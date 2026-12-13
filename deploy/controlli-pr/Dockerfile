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
 && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends python3-jsonschema python3-pydantic python3-yaml gnupg procps \
 && rm -rf /var/lib/apt/lists/*

# Programmi e pacchetti che i test di tools/tests chiedono all'ambiente (#144), a versione fissa: senza, quei test saltano e il passo
# `test-python` risulterebbe verde senza averli fatti girare (46 saltati il 30 nov 2026, 33 per cryptography). Ultimo strato; ma `ensure_image` costruisce con `--no-cache`: cambiare
# una versione rifà comunque tutto. Le versioni stanno in tools/tests/requirements.txt (cryptography, controllata da
# tools/tests/test_ambiente_prove.py); Node è la LTS 24 (https://nodejs.org/en/about/previous-releases), con l'SHA-256 di
# https://nodejs.org/dist/v<la versione dell'ARG>/SHASUMS256.txt scritto qui sotto: il file scaricato si controlla contro questa riga, non contro un'altra
# letta dalla rete. Per aggiornarli si cambiano le tre righe ARG insieme.
ARG NODE_VERSION=24.22.3
ARG NODE_SHA256=4f2b175a6d53a5c617a80dba2676238a0688cef28c6da4eba35c7d844e66fcfb
ARG CRYPTOGRAPHY_VERSION=50.0.2
RUN apt-get update \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends xz-utils \
 && rm -rf /var/lib/apt/lists/* \
 && curl --proto '=https' --tlsv1.2 -fsSL --retry 3 --retry-delay 5 --retry-connrefused --retry-all-errors --max-time 300 -o /tmp/node.tar.xz "https://nodejs.org/dist/v${NODE_VERSION}/node-v${NODE_VERSION}-linux-x64.tar.xz" \
 && echo "${NODE_SHA256}  /tmp/node.tar.xz" | sha256sum -c - \
 && tar -xJf /tmp/node.tar.xz -C /usr/local --strip-components=1 --no-same-owner \
 && rm /tmp/node.tar.xz \
 && node --version
# Un venv con i pacchetti di apt visibili (jsonschema, pydantic) e cryptography fissato (PEP 668: niente pip nel Python di sistema).
RUN python3 -m venv --system-site-packages /opt/test-venv \
 && /opt/test-venv/bin/python -m pip install --no-cache-dir --retries 5 --timeout 30 "cryptography==${CRYPTOGRAPHY_VERSION}" \
 && chmod -R a+rX /opt/test-venv
ENV PATH=/opt/test-venv/bin:$PATH
