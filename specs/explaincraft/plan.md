# Piano: il motore di EE come app di Prompticraft (#120)

Fase 3/9, 29 novembre 2026. Base `f/pro-371-next-verification` (ebacb4a). Spec: [spec.md](spec.md). Questo piano descrive il lavoro che **segue** la decisione di Pampa; in questo passo si scrivono solo documenti e script di prova.

## Pezzo → repo che lo fa già

La tabella completa è in [spec.md](spec.md#pezzo--repo-che-lo-fa-già). Per il piano contano questi riusi:

| Pezzo | Chi lo fa già | Dove |
|---|---|---|
| Motore di spiegazione | `AsyncFuncAI/deepwiki-open` (MIT, 18.520 stelle, commit `327da973`) | da pacchettizzare |
| Installare, verificare con `SHA256SUMS.txt`, aggiornare, togliere | motore di installazione del launcher | `crates/native/src/install.rs`, `crates/core/src/release.rs`, `crates/core/src/platform.rs` |
| Scaricare un archivio con tetto e senza reindirizzamenti liberi | `Http::get_bytes_with`, `github_release_cdn` | `crates/native/src/http.rs` |
| Estrarre un archivio senza uscire dalla cartella | `crates/native/src/install/archive_tree.rs` | già qui |
| Numeri casuali per la chiave dell'avvio | `getrandom` 0.3 | già dipendenza di `crates/native` |
| Portachiavi per la chiave di un provider cloud dell'utente | `keyring` (schema di `specs/chiave-api-14`) | previsto da #14 |
| Guardia del motore (Host, Origin, chiave, percorsi, rete) | nostra, in Python | `specs/explaincraft/prova/guardia_motore.py` (prototipo con 14 test) |
| Ambiente Python per sistema da un lock con hash | `uv pip install --require-hashes --python-platform …` (astral-sh/uv, Apache-2.0/MIT) | solo in costruzione |

Nostro codice nuovo = colla: guardia, avvio, ricetta, modulo di EE. Nessuna riscrittura del motore.

## Pezzi

**A. Repo del motore** (da creare solo dopo l'ok di Pampa e il controllo del marchio)
- Fork con attribuzione MIT di `AsyncFuncAI/deepwiki-open`. Si tiene la storia di upstream; le nostre modifiche stanno **in una cartella a parte** (`explaincraft/`) più al massimo 1–2 patch piccole in `patches/`, così un aggiornamento di upstream si fonde senza conflitti.
- `LICENSE` di upstream invariata; `NOTICE` con «Copyright (c) 2024 Sheing Ng» e la nostra riga; `UPSTREAM` con commit fissato.
- `explaincraft/guardia_motore.py` (dal prototipo), `explaincraft/avvio.py` (legge la chiave dall'ingresso, sceglie la porta, scrive una riga `{"ready":true,"port":N}` e parte), `explaincraft/config/` (`embedder.json` con `nomic-embed-text:latest`, `generator.json` con solo `ollama` e i provider cloud ammessi, `repo.json`).
- Lock: `requirements.txt` generato da `api/poetry.lock` con `lock_to_requirements.py` (già in `prova/`), tutti gli hash. Aggiornamento: uno script che confronta `main` di upstream con il commit fissato, rigenera il lock e apre una PR; **mai** un rilascio automatico.
- Costruzione per sistema, da un runner Linux con `uv pip install --only-binary :all: --python-platform {x86_64-unknown-linux-gnu, x86_64-pc-windows-msvc, aarch64-apple-darwin}` (le ruote ci sono per i 23 pacchetti nativi su tutti e tre, vedi `prova/ruote_per_piattaforma.py`). `langid` si compila una volta (Python puro).
- File di rilascio e checksum: `explain-engine-<versione>-linux-x86_64.tar.gz` (`bin/explain-engine` + `share/…`, il formato di `PackageKind::TarGz`), `explain-engine-<versione>-windows-x64-portable.zip` (`PortableZip`), `explain-engine-<versione>-macos-aarch64.zip` (`MacZip`, app firmata e notarizzata), più `SHA256SUMS.txt`. Il nome del file porta lo stesso `<stem>` dell'`id` del catalogo; l'`id` neutro `explain-engine` è scelto apposta per non cambiare quando cambia il nome.
- Le modifiche a `.github/workflows/` vanno in una PR a sé (regola 17 di `AGENTS.md`).

**B. Launcher: voce di catalogo e ricetta**
- `crates/core/curated.json`: voce `explain-engine` (licenza MIT, repo, descrizione it/en, `delivery`, piattaforme, pacchetti con `size_min`). Il catalogo ha 1,7 MB su 4 MiB: una voce non pesa.
- `crates/core/src/curated.rs`: costante dell'app; `platform.rs`: Linux e Windows passano da `parse_asset_name` con il formato generico `<stem>-<versione>-<os>-<arch>` senza codice nuovo; macOS richiede un riconoscitore in `reviewed_mac_archive` (come `keycastr_mac_asset`) e `mac_team` del team Promptica.
- `verified-platforms.json`: l'id entra per piattaforma **solo dopo** il ciclo completo (installa, apri, aggiorna, riapri, togli, dati tenuti), come le altre app (`docs/verification/…`). `home/` dell'app si conserva agli aggiornamenti (`linux::install_tree` cambia solo `bin/` e `share/`): il motore tiene lì i suoi dati.
- «Apri»: il motore non ha finestra. Cosa mostra la scheda al posto di «Apri» lo decide il design (#119). Proposta: «Usato da EE» e un pulsante «Prova» che avvia, controlla e ferma.
- Ollama: la voce `ollama` c'è ma è installabile solo su macOS arm64. Su Linux e Windows EE spiega come installarlo; estendere la ricetta di Ollama è un lavoro a parte, con il suo ciclo.

**C. EE: il modulo che chiama il motore** (Rust, in `crates/native`; la logica pura in `crates/core`)
1. Rileva: motore installato (cartella del launcher) e Ollama in ascolto (`GET http://127.0.0.1:11434/api/tags`, solo loopback) con i due modelli.
2. Scarica il sorgente: archivio del commit di un repo **pubblico** da GitHub (tetto di dimensione e di file, sola `https://github.com/` e il suo CDN come `github_release_cdn`), estratto con `archive_tree.rs` in una cartella di EE; ricorda il commit.
3. Avvia il motore: chiave casuale da 32 byte con `getrandom`, passata sull'ingresso standard; sceglie una porta libera; attende la riga `ready`; mai in riga di comando né in un file.
4. `POST /wiki/tasks` con `type=local`, poi `GET /wiki/tasks/{id}` ogni 2 s (e non `/health`: durante la generazione §SALUTE§), poi `GET /api/wiki_cache`.
5. Salva il risultato nella cache di EE con la provenienza: repo, **commit**, versione del motore, modello, modalità (locale o chiave dell'utente), data. Mostra il Markdown **senza HTML grezzo**.
6. Ferma il motore dopo 10 minuti senza lavoro e alla chiusura; se muore durante un compito, mostra la causa dalla sua uscita e dalla risposta di Ollama.
7. Testi della regola di Pampa: nella modalità locale e prima di ogni uso della chiave dell'utente (spec, «La regola di Pampa»), da `NAME` in un solo punto.

**D. Aggiornamento**
- Il motore si aggiorna come ogni app: il launcher vede la release nuova, scarica, verifica `SHA256SUMS.txt`, sostituisce `bin/` e `share/`; i dati in `home/` restano.
- «Release nuova, spiegazione rifatta» (#120): la provenienza di una spiegazione include la versione del motore e il modello; EE propone di rifarla quando il commit del repo o il motore cambiano.
- Il commit fissato di upstream si muove con una PR di rigenerazione del lock, letta da una persona, con la prova sul repo di riferimento (hexyl) e la guardia che passa.

## Prove per dire «fatto»

1. Guardia: i 14 test di `prova/test_guardia.py` (fanno parte del repo del motore), più la prova dal vivo: 401 senza chiave, 421 con `Host` estraneo, 403 con `Origin`, 404 per `/local_repo/structure`, 400 per un percorso fuori dalla cartella dei sorgenti.
2. Rete: con la guardia accesa una generazione completa (prova 3 della spec) registra solo connessioni loopback.
3. Ciclo di ogni piattaforma sul computer vero (Linux; Mac Air; Windows VM quando libera): installa, avvia, genera su hexyl con un modello locale, aggiorna, togli; `home/` resta.
4. Un test del contratto con un Ollama finto (risposte fisse per struttura e pagine): così la CI non scarica 1,7 GB di modelli e non dipende dalla velocità della CPU.
5. Licenze: ogni pacchetto del lock controllato con `licenze_pacchetti.py`; `ATTRIBUTION.md` e `NOTICE` con le righe di quelli che entrano; l'RFC delle licenze (rischio 8) deciso **prima** di spedire.

## Alternative

| | Cosa | Perché sì o no |
|---|---|---|
| **1** | Pacchetto con Python incluso (proposta) | Funziona su un computer senza Python, con checksum nostri. Blocco: licenze (spec, rischio 8) e peso (§ZIP§ compresso). |
| 2 | Chiedere Python e `uv` all'utente e installare le dipendenze al primo avvio | Niente Python da spedire, ma scarica pacchetti da PyPI al primo uso: salta il modello «release con SHA256SUMS» e richiede Python sul computer. Tenuto solo per lo sviluppo. |
| 3 | Docker | Non c'è sui computer degli utenti; scartato. |
| 4 | Riscrivere in Rust i 4 passaggi (clone → indice → struttura → pagine) dentro EE | Niente Python, niente blocco licenze, peso minimo. Costo: più righe nostre e perdita dei miglioramenti di upstream. È la via d'uscita se l'RFC delle licenze non passa; contraddice la decisione 1 del commento (usare deepwiki-open), quindi va deciso da Pampa. |
| 5 | Solo spiegazioni già pronte e chiave dell'utente, senza motore locale | Più leggero, ma tradisce «tutto in locale» per i repo non nel catalogo. |

## Rischi del piano

1. **Tempi.** Sulla CPU di questa macchina un repo da 22 file richiede §TEMPO§: la modalità locale è per i repo che il catalogo non ha, non per l'uso corrente. Il lavoro di notte con un modello con quota (decisione 2 del commento) è il percorso normale.
2. **Tre sistemi, tre firme.** Windows e macOS vanno fatti sui computer veri; macOS aggiunge la firma di ogni libreria. Da stimare per ultimi, dopo il ciclo Linux.
3. **Ollama non installabile ovunque.** EE funziona solo se l'utente ha già Ollama (Linux, Windows) o se lo installa dal catalogo (macOS).
4. **Upstream cambia rotta.** Mitigazione: commit fissato, modifiche nostre fuori dal codice, interfaccia di EE ridotta a 4 chiamate.
5. **La guardia di rete non è un sandbox.** Va scritto così nell'interfaccia e nei documenti: protegge dagli errori, non da codice ostile nel motore.

## Compiti

1. **Pampa decide** (dopo la spec): lo scopo dei sistemi della v1; RFC delle licenze o via d'uscita 4; creare il repo; controllo del marchio (#119).
2. Repo del motore: `explaincraft/` (guardia, avvio, configurazione), lock, script di costruzione per Linux x64; ciclo Linux.
3. Voce di catalogo e ricetta Linux; ciclo Linux dal launcher.
4. Modulo EE (rilevare, scaricare, avviare, chiamare, salvare con la provenienza), con il contratto provato su un Ollama finto.
5. macOS arm64 (firma e notarizzazione), poi Windows x64 (prova con Defender).
6. Collegare l'interfaccia quando #119 è approvato.
