# Cicli Linux — lotto G (8 dicembre 2026)

Ordine: sforzi sulle app mai verificate su Linux x64, con i formati che mancavano. **Verificate: 4** (Linux x64: da 345 a 349).

| App | Pacchetto | Versioni (ricevute) | Porta e percorso | Referto |
|---|---|---|---|---|
| SFTPGo Community | `.tar.xz` piatto | v2.7.5 → v2.7.6 | 8080 `/healthz` → 200 | [sftpgo](sftpgo/README.md) |
| Velociraptor | `.gz` di un programma | v0.77.3 → v0.77.4 | 8003 `/metrics` → 200 | [velociraptor](velociraptor/README.md) |
| WireGuard Portal | programma nudo | v2.3.0 → v2.3.1 | 8888 `/api/v0/config/settings` → 200 | [wg-portal](wg-portal/README.md) |
| SilverBullet Server | `.zip` con un programma | 3.0.0 → 3.0.1 | 3000 `/` → 307 / 401 | [silverbullet](silverbullet/README.md) |

Tutte senza finestra: «apri» = risponde su `127.0.0.1`, con la regola di [programmi-senza-finestra.md](../cicli-linux-linux-e/programmi-senza-finestra.md). Ogni ciclo gira nel guest QEMU/KVM Ubuntu 24.04.5 con la sonda costruita dallo strumento ([strumento](strumento/)) dal commit della riga `BUILT-FROM` di `lifecycle.log` (`49634b71`), con lo SHA-256 del binario. Per ognuna: `ss` vede solo `127.0.0.1` (anche per tutti i socket del processo), nessuna voce di menu, il servizio è fermo alla chiusura del launcher e prima della rimozione, `--listen 0.0.0.0:…` è rifiutato, i dati dell'utente hanno lo stesso SHA-256 dopo l'aggiornamento e dopo la rimozione. Le release e i digest si sono letti dalle pagine web (`releases/expanded_assets/<tag>`); l'API GitHub si è usata solo per il JSON di ogni release del ciclo (8 chiamate).

## Formati

Il censimento di E e F diceva che mancavano tre formati. In realtà:

| Formato | Come si legge | Stato |
|---|---|---|
| `.tar.gz`, `.zip` | `flate2` + `tar`, `zip` (già nel `Cargo.lock`) | già c'erano (#418) |
| `.tar.xz` | il programma `xz` di sistema, come già per Umi-OCR | già c'era; **non** si è aggiunta una libreria: `lzma-rs` (MIT, 151 stelle, nessuna release pubblicata, la sua pagina dice «un sottoinsieme del formato `.xz`») non basta per archivi di terzi, e una libreria che aggancia il C di `liblzma` aggiunge una dipendenza per un formato che già funziona. SFTPGo lo prova |
| programma nudo (ELF) e `.gz` di un programma | **nuovo**: `archive_tree::unpack_program` | WG Portal (nudo), Velociraptor (`.gz`) |

`unpack_program`: il formato si legge dai primi byte (`7f 45 4c 46`, o gzip con ELF dentro); la ricetta deve essere piatta (`flat`) e il nome dell'entry un solo nome semplice; il limite di byte è contato su ciò che si legge davvero (non da un'intestazione); il file è creato nuovo con 0o755 (setuid, setgid e sticky non esistono); un `.gz` troncato, corrotto, con byte dopo la fine o con un secondo membro è rifiutato; la copia installata resta intatta se il file è ostile. Test: `a_bare_program_and_a_gzip_of_one_install_update_and_stay_runnable_only_by_their_owner`, `a_hostile_program_file_is_refused_and_the_installed_copy_stays` (limiti, non piatto, troncato, corrotto, byte dopo la fine, due membri, nome dell'entry che sale), `a_gzip_of_a_tar_is_still_read_as_a_tar_and_never_as_a_program`. I tar e gli zip ostili hanno i loro test già esistenti (`hostile_archives_…`, `hostile_zips_…`).

Altro cambiamento del launcher: prima di avviare un servizio, le cartelle dell'utente della ricetta che non esistono si creano (`archivi_gz::make_user_folders`, con test): Velociraptor rifiuta una cartella dati assente. Un collegamento messo dall'utente al posto della cartella non si tocca.

## Non fatte, e perché

| App | Motivo |
|---|---|
| Pocket ID | non parte senza `ENCRYPTION_KEY` di almeno 16 byte (provato). Una chiave fissa nella ricetta sarebbe la stessa per ogni installazione: serve che il launcher ne generi una per installazione e la tenga in `data/`. Non esiste ancora |
| Vikunja | lo `.zip` contiene il programma con la versione nel nome (`vikunja-v2.8.0-linux-amd64`), e l'entry di una ricetta è un nome fisso: serve un meccanismo di nome per versione |
| Wekan | richiede MongoDB (documentazione); non provata |
| GUI.for.SingBox | `.zip` con finestra: richiede una prova con finestra e cattura da Linux; non fatta in questo lotto |
| Etherpad, Euro Office, Grafana, Calibre-Web | solo `.deb`/`.rpm`. Un `.deb` è un archivio `ar` con `data.tar.*` che si può estrarre senza root, ma i programmi cercano file di sistema (`/etc`, `/usr/share`, utenti e servizi creati dagli script del pacchetto): **non si è provato** se partono; Grafana, in più, si scarica dal sito del produttore e non da una release GitHub, fuori dalle fonti consentite. Non fatte |
| Syncthing | già esclusa (apre `*:22000`) |

`verified-versions.json` non esiste in `apps/shiftanything-tauri-proof/` su `main`: nessuna riga da aggiungere.

Nessuna immagine fatta sui Mac; nessuna immagine in assoluto (nessuna ha finestra). Nessun sorgente di app GPL/AGPL letto: SFTPGo e Velociraptor sono AGPL-3.0, e di loro si è visto solo l'aiuto a riga di comando e il comportamento.

## Sul commit dei cicli

`BUILT-FROM` dice `49634b71`, la punta con il codice finale dei crate; dopo c'è solo il commit dei referti e dei documenti.

## Parte 2 (8 dicembre 2026): nome fisso e chiave per installazione

**Verificate: 2** (Linux x64: da 349 a 351), con due meccanismi nuovi del launcher. Cicli sulla punta `03a12df3` (riga `BUILT-FROM` di ogni `lifecycle.log`).

| App | Pacchetto | Versioni | Porta e percorso | Referto |
|---|---|---|---|---|
| Pocket ID | programma nudo | v2.19.2 → v2.19.3 | 1411 `/healthz` → 204 | [pocket-id](pocket-id/README.md) |
| Vikunja | `.zip` con la versione nel nome del programma | v2.7.1 → v2.8.0 | 3456 `/health` → 200 | [vikunja](vikunja/README.md) |

- **Nome fisso** (`ArchiveRecipe::entry_from`): il file in cima all'archivio il cui nome comincia e finisce come dice la ricetta (`vikunja-v…-linux-amd64`) è installato come `layout.entry`. Deve esserci esattamente un file normale che corrisponde (non una cartella, non un collegamento); zero o più d'uno, un nome già occupato, o un archivio non piatto sono rifiutati e la copia installata resta com'è.
- **Chiave per installazione** (`ArchiveRecipe::secrets`): 16–64 byte casuali da `/dev/urandom`, in esadecimale, in un file nuovo con modo 0o600 direttamente dentro una cartella dell'utente della ricetta, fatto alla prima partenza e riletto alle successive; passato al programma solo come variabile d'ambiente; mai nei log, negli argomenti o nei referti (il ciclo lo controlla con `KEY ok`). Un file chiave che è un collegamento, una cartella o non ha la forma giusta è rifiutato e mai riscritto né seguito; un modo più largo è ristretto a 0o600. L'aggiornamento lo conserva (sta in `data/`) e anche la rimozione che lascia i dati: la chiave fa parte dei dati e si cancella solo insieme a loro. Una ricetta che dichiara una chiave fuori da una cartella dell'utente, troppo corta o con lo stesso nome di una variabile della ricetta è rifiutata da un test.
- Una prima versione cancellava la chiave alla rimozione: Pocket ID reinstallato sopra i dati rimasti non partiva (`failed to decrypt key`). Per decisione presa la chiave segue i dati; il ciclo rifatto lo conferma.

## Censimento finale del lotto G (8 dicembre 2026)

Linux x64 verificate: **345 → 351** (349 con la PR #422, 351 con questa). Candidate dell'ordine e loro stato:

| App | Stato |
|---|---|
| SFTPGo, Velociraptor, WireGuard Portal, SilverBullet | verificate (parte 1, #422) |
| Pocket ID, Vikunja | verificate (parte 2, questa PR) |
| Wekan | non fatta: richiede MongoDB (dalla documentazione; non provata) |
| GUI.for.SingBox | non fatta: `.zip` di un'app con finestra; serve una prova con finestra e cattura da Linux |
| Etherpad, Euro Office, Grafana, Calibre-Web | non fatte: solo `.deb`/`.rpm`; l'estrazione senza root non è stata provata e Grafana si scarica dal sito del produttore, fuori dalle fonti consentite |
| Syncthing | già esclusa (apre `*:22000`) |

Formati nuovi del launcher: programma nudo, `.gz` di un programma, nome fisso con la versione nel nome del file, chiave per installazione. Il `.tar.xz` si legge con il `xz` di sistema (nessuna libreria aggiunta).
