# Lotto B della PR #517

Il controllo automatico del lotto ha ammesso LosslessCut v3.70.2 su Windows x64. La lettura ha verificato 151.717.535 byte e lo SHA-256 pubblicato. Il lettore Rust ha decodificato 158 voci, ha verificato i flussi e ha trovato `LosslessCut.exe` nella radice. ComfyUI v0.47.0 Intel supera i limiti comuni degli archivi portatili con 73.494 voci e 5.523.195.433 byte espansi. Il suo avvio passa da `run_intel_gpu.bat`. L'esito automatico registra il rifiuto e la scheda resta senza «Installa».

Su macOS il launcher usa `pkgutil --expand-full` in sandbox e copia l'unica app firmata e notarizzata destinata direttamente a `/Applications`. Riconosce sia una destinazione `/Applications` sia una destinazione `/` con `Applications/Foo.app` nel payload. I file di supporto destinati alla cartella applicazioni seguono il comportamento già revisionato della #517. Una cartella `Scripts` non vuota interrompe la lettura e l'installazione. Il controllo automatico richiede anche la notarizzazione dell'installer. Il launcher mostra il motivo nella scheda quando il pacchetto richiede una regola di installazione non disponibile. Il percorso di estrazione non esegue script di installazione e non registra una ricevuta di sistema.

## Pezzo → dove sta già

| Pezzo | Dove sta già |
| --- | --- |
| Lettura e decompressione 7z | [sevenz-rust2 0.28.0](https://github.com/hasenbanck/sevenz-rust2/tree/abe37f4da8f0c7c66a49074c1f0b7dc84466cd13), Apache-2.0, 134 stelle e ultimo commit l'11 dicembre 2026 al controllo. Il decoder LZMA/LZMA2 transitivo è [lzma-rust2 0.26.1](https://github.com/hasenbanck/lzma-rust2/tree/f43c6864f8909ced7ef5dcb6cf0d9609384339cd), Apache-2.0. |
| Installazione portatile, aggiornamento e ripristino, rimozione dei file registrati | `crates/native/src/portable.rs`, transazione esistente del percorso ZIP. |
| Origine, identità, hash e disponibilità dei pacchetti | `tools/standard_installabile.py`, `tools/controllo_automatico.py`, `crates/core/src/auto_check.rs`. |
| Espansione, firma e copia della app macOS | `pkgutil`, Gatekeeper e il percorso MacPkg esistente della #517 in `crates/native/src/install.rs`. |

## Conteggio del lotto

| Sistema | Prima del lotto | Con i dati candidati | Delta del lotto |
| --- | ---: | ---: | ---: |
| Windows x64 | 249 | 250 | +1 |
| macOS arm64 | 233 | 233 | 0 |
| Linux x64 | 365 | 365 | 0 |

Il conteggio candidato usa come data d'edizione il giorno delle nuove letture. Nell'edizione incorporata del 9 dicembre i totali restano 249, 232 e 365. Il ramo conteneva già l'esito favorevole di Everywhere, datato 10 dicembre. Il ramo censisce cinque pkg, mentre `origin/main` ne censisce sei perché comprende già ownCloud Client. I due censimenti identificano in totale sei dei sette pkg menzionati nel mandato.

## Rilettura e collaudo sull'Air per il MAIN

1. Aprire un worktree locale della punta della PR e usare un account macOS standard di collaudo. Eseguire `cargo clippy -p artcraft-launcher-native --all-targets -- -D warnings` e `cargo test -p artcraft-launcher-native --no-fail-fast`. Usare `CARGO_TARGET_DIR` dentro il worktree.
2. Preparare l'elenco dai risultati esistenti con i comandi sotto. Il confronto include anche i candidati di `origin/main`. Per gli asset cambiati, la precedenza spetta alla rilevazione di main. Il lettore scarica e controlla l'hash, espande il pkg e legge i bundle senza avviarli.

   ```sh
   export LOTTO_B_WORK="$(mktemp -d)"
   git show origin/main:docs/verification/standard-installabile/esiti.json > "$LOTTO_B_WORK/esiti-main.json"
   python3 - <<'PY'
   import json
   import os
   from pathlib import Path
   from tools.controllo_automatico import CARDS, REPORT, read_json, repository

   work = Path(os.environ["LOTTO_B_WORK"])
   data = read_json(REPORT / "esiti.json")["systems"]["macos/arm64"]
   main = read_json(work / "esiti-main.json")["systems"]["macos/arm64"]
   repos = {card["id"]: repository(card) for card in read_json(CARDS)}
   rows = {**data, **main}
   items = []
   for app_id, row in sorted(rows.items()):
       if not row.get("passes") or not row.get("asset", "").lower().endswith(".pkg"):
           continue
       url = row.get("url") or f"https://github.com/{repos[app_id]}/releases/download/{row['tag']}/{row['asset']}"
       items.append({"id": app_id, "url": url, **{k: row[k] for k in ("asset", "sha256", "bytes")}})
   (work / "elenco.json").write_text(json.dumps(items, indent=2))
   PY
   python3 tools/lettura_statica_mac.py "$LOTTO_B_WORK/elenco.json" "$LOTTO_B_WORK/letture.json" --work "$LOTTO_B_WORK/packages"
   ```

3. Consegnare `letture.json` alla Regia, in particolare l'esito di OpenToonz con il nuovo lettore e di ownCloud Client. Per aggiornare il dato candidato, passare le letture all'opzione `build --mac` di `tools/controllo_automatico.py` con la cache in uso e confrontare gli esiti per asset e hash.
4. In un worktree di prova, alzare **solo localmente** la data `v2.date` dell'edizione incorporata al giorno della lettura da provare. Eseguire `CARGO_TARGET_DIR="$PWD/target" cargo run -p shiftanything-tauri-proof`. Verificare il tasto di Everywhere e l'assenza del tasto con un motivo nei casi rifiutati. Provare Installa, Apri e Rimuovi su Everywhere, controllare che la copia abbia il Team ID `83M3UPNLH6` con `codesign -dv --verbose=4 <percorso-della-app>` e verificare che la rimozione porti la copia al Cestino. Fermarsi davanti a richieste di permessi di macOS. Scartare il worktree di prova con la modifica locale dell'edizione dopo il collaudo.
5. Per il collaudo Windows, usare la stessa procedura con l'edizione candidata in un account standard della VM. Provare Installa, Apri e Rimuovi su LosslessCut, verificare il percorso dell'eseguibile nella cartella app del launcher e la conservazione di un file di prova aggiunto a quella cartella. ComfyUI deve restare senza tasto. Fermarsi davanti a richieste UAC o SmartScreen.
