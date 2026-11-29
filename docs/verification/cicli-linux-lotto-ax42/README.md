# Lotto Linux x64 del 29 novembre (AX42): 7 app verificate, 4 no

Il 29 novembre 2026 `NativeBackend` di questo ramo ha installato, aperto, aggiornato, riaperto e rimosso otto app su Ubuntu 24.04 x64; sette entrano tra le verificate (Input Remapper no, vedi sotto),
in un guest usa e getta (QEMU/KVM, 2 vCPU). Due sono AppImage, sei sono DEB di terzi (cinque verificati): per i DEB è la prima volta che il launcher li
installa con una ricevuta per versione, come le MSI su Windows (`docs/install-sources.md`). Quattro app provate o valutate non entrano.

## Esito

- **DeepChat** (AppImage): [Prima](deepchat/previous.png) · [Dopo](deepchat/current.png) · [Log](deepchat/lifecycle.log) · [Hash](deepchat/hashes.tsv)
- **CodeNomad** (AppImage): [Prima](codenomad/previous.png) · [Dopo](codenomad/current.png) · [Log](codenomad/lifecycle.log) · [Hash](codenomad/hashes.tsv)
- **Clash Verge Rev** (DEB `clash-verge`): [Prima](clash-verge-rev/previous.png) · [Dopo](clash-verge-rev/current.png) · [Log](clash-verge-rev/lifecycle.log) · [Hash](clash-verge-rev/hashes.tsv)
- **Vibe** (DEB `vibe`): [Prima](vibe-transcribe/previous.png) · [Dopo](vibe-transcribe/current.png) · [Log](vibe-transcribe/lifecycle.log) · [Hash](vibe-transcribe/hashes.tsv)
- **PDFsam Basic** (DEB `pdfsam-basic`): [Prima](pdfsam-basic/previous.png) · [Dopo](pdfsam-basic/current.png) · [Log](pdfsam-basic/lifecycle.log) · [Hash](pdfsam-basic/hashes.tsv)
- **chaiNNer** (DEB `chainner`): [Prima](chainner/previous.png) · [Dopo](chainner/current.png) · [Log](chainner/lifecycle.log) · [Hash](chainner/hashes.tsv)
- **Input Remapper** (ciclo passato, NON verificata, vedi sotto; DEB `input-remapper`): [Prima](input-remapper/previous.png) · [Dopo](input-remapper/current.png) · [Log](input-remapper/lifecycle.log) · [Hash](input-remapper/hashes.tsv)
- **Rescuezilla** (DEB `rescuezilla`): [Prima](rescuezilla/previous.png) · [Dopo](rescuezilla/current.png) · [Log](rescuezilla/lifecycle.log) · [Hash](rescuezilla/hashes.tsv)

## File e hash

Hash calcolati con `sha256sum` sui file scaricati con `curl` fuori dal launcher (`strumento/prepara.sh`), uguali al digest che GitHub
pubblica per ogni file e a quello che il launcher scarica e controlla (la ricevuta in `crates/core/src/linux_lot.rs`). La sonda
(`strumento/linux-cycle.rs`) confronta le tre fonti prima di ogni passo e si ferma se differiscono.

| App | Release | File | Byte | SHA-256 |
|---|---|---|---|---|
| DeepChat | v1.1.3 | `DeepChat-1.1.3-linux-x86_64.AppImage` | 408.276.328 | `67b9065aecd8c9d4f88fc85dd2f78f47c8d67f1c86c52077cd0280b476ef9d86` |
| DeepChat | v1.1.4 | `DeepChat-1.1.4-linux-x86_64.AppImage` | 401.749.554 | `d09d9818d3f4bd4a7e347555a4223dc9b912e210b7fa27be1dfcb12e338e5721` |
| CodeNomad | v1.1.0 | `CodeNomad-Tauri-linux-x64-1.1.0.AppImage` | 186.120.696 | `cc5d82dbd45b4987857db043e276bd986ae040d78d85750f618f8b4b58943ca3` |
| CodeNomad | v1.2.0 | `CodeNomad-Tauri-linux-x64-1.2.0.AppImage` | 229.386.744 | `385a06be4035eceffc37a5584c3ec118a88702d11f63a8a27de9663f21572d08` |
| Clash Verge Rev | v2.5.9 | `Clash.Verge_2.5.9_amd64.deb` | 103.358.910 | `f1466d934ead64d46b64351e6789f1823b24a794f834965a2c3a97bfdc667261` |
| Clash Verge Rev | v2.5.10 | `Clash.Verge_2.5.10_amd64.deb` | 103.408.266 | `add8564811ba4d2305da443288d23a26c5ed19674b676a0bb58b99ec4f7d13cf` |
| Vibe | v3.3.5 | `vibe_3.3.5_amd64.deb` | 35.838.562 | `37a39256b0bb17b0dcbb13370e43f7f5f03242e32e4b7a2ab516535842c87c79` |
| Vibe | v3.3.8 | `vibe_3.3.8_amd64.deb` | 35.774.670 | `1c0b4042874241cf98de2918d3e131d4df7ea44e4619ef6a7945a2a7a9dea0be` |
| PDFsam Basic | v6.0.10 | `pdfsam-basic_6.0.10-1_amd64.deb` | 99.564.780 | `484106b1b87f7d0747c2f6486cdbb6776d9f99a186cf712aa98f0b48d5e2ba85` |
| PDFsam Basic | v6.0.11 | `pdfsam-basic_6.0.11-1_amd64.deb` | 99.754.854 | `31260d8bdf0812843386522d647e08e322cc59a5ff1ca0481e67f2c5ef0e1ce7` |
| chaiNNer | v0.26.0 | `chaiNNer_0.26.0-x64-linux-debian.deb` | 105.398.956 | `8815617cba23c7a89c34e2a9faa2d5906d12c6ceffb36afbe6f8aeeeb67b4d44` |
| chaiNNer | v0.26.1 | `chaiNNer_0.26.1-x64-linux-debian.deb` | 105.493.614 | `1acfa45ca27a38be85c1c3599a5e947693a190264e279c861f5eeeff0486a315` |
| Input Remapper | 2.2.0 | `input-remapper-2.2.0.deb` | 486.522 | `f880fe7d3593f53e6433fef39a5b36e9aca17d9efee1ba6f9ff28b27cba50df2` |
| Input Remapper | 2.2.1 | `input-remapper-2.2.1.deb` | 222.972 | `6ad397c517a05cc001d45f821122d18506fe3f4d7bf1cb966b012cac54a949d2` |
| Rescuezilla | 2.6.1 | `rescuezilla_2.6.1-1_all.deb` | 544.874 | `add3a4cd132581588a08aa189f2ad925231ad2ec051a829ea681971b55608664` |
| Rescuezilla | 2.6.2 | `rescuezilla_2.6.2-1_all.deb` | 571.846 | `5a97b79660f644662f6a16080743ec1f5e3ae80aa8a6a602377aa22982c1842b` |

## Cosa è stato provato, passo per passo

| Passo | Risultato |
|---|---|
| Rifiuto (solo DEB) | Con una regola polkit che dice no, `installa` e `aggiorna` finiscono in errore («the system installer stopped with error 127 …»), il launcher rileva ancora la stessa versione (nulla o la vecchia) e nessun lavoro finisce come riuscito. Il rifiuto «finestra chiusa» (pkexec 126) finisce in «cancelled» e «Install cancelled» (non un errore) ed è coperto dal test `two_debs_reach_root_as_one_apt_call`. Righe `REFUSED` nei log. |
| Installa la versione vecchia | La ricetta sceglie il file con la ricevuta; scaricato dal launcher; per i DEB `apt-get install` via `pkexec` (regola polkit solo nel guest). Il rilevamento legge la versione dal pacchetto (`dpkg-query`) o dal record dell'AppImage; per i DEB anche il programma in `/usr/bin` (`/usr/sbin/rescuezilla` per Rescuezilla). |
| Apri | `Command::Launch` con Xvfb e xfwm4 senza compositing; una cattura della **sola finestra** (`xwd -id`), tenuta solo se ha le dimensioni della finestra che il gestore riporta. Le catture sono state lette prima del commit. |
| Dati dell'utente | Un file e un'impostazione sintetici con hash prima e dopo ogni passo: uguali, anche dopo la rimozione. |
| Aggiorna | Alla versione nuova: stesso controllo di ricevuta, hash e versione. |
| Rimuovi | Il pacchetto non è più in `dpkg` e il programma è sparito (DEB); il record, il file e la voce di menu del launcher sono spariti (AppImage). `left-after-remove.txt` elenca cosa resta nella home. |

## Cose da sapere (per app)

- **DeepChat** si sostituisce da sé: con la rete aperta la 1.1.3 ha scaricato la 1.1.4 e ha rimpiazzato il proprio AppImage nella cartella del launcher prima
  dell'aggiornamento del launcher (visto nel primo giro, che per questo si è fermato: «stato rilevato 1.1.4 prima di aggiornare»). Per questo le aperture del ciclo hanno
  il solo loopback (`iptables` sull'utente di prova, tolto dopo ogni apertura). La voce di menu del launcher ha la classe finestra misurata (`deepchat`).
- **chaiNNer** al primo avvio scarica il proprio Python: senza rete non mostra nessuna finestra. Le sue aperture hanno la rete (`SHIFT_LOT_NET=1`). Le finestre mostrano `v0.26.0` con l'avviso di aggiornamento e `v0.26.1`.
- **Vibe**: la finestra chiede la rete per scaricare il modello («No Connection», le aperture hanno il solo loopback). Le due catture sono uguali e non si stabilizzano (`NOT_STABLE` nel log): la versione la dicono dpkg e il launcher.
- **CodeNomad** non trova OpenCode (finestra «OpenCode setup required»); il ciclo non lo installa. La 1.2.0 mostra «App 1.2.0 · UI 1.2.0».
- **Rescuezilla** mostra in basso `2.6.1` e `2.6.2`. **La finestra nera al centro è una finestra dell'app, non del launcher né di polkit.** Il launcher della prova è un programma senza finestre (`linux-cycle`, solo `Command::Launch`), e polkit non ha mostrato nulla (nel guest una regola dà il permesso, nessun agente grafico gira). È la finestra «attendere» che Rescuezilla apre da sé all'avvio mentre cerca i dischi: nel codice del pacchetto (`rescuezilla/utility.py`, `PleaseWaitModalPopup`) è un `Gtk.Dialog` modale, sempre in primo piano, e mentre è aperta la finestra principale è disabilitata (`set_sensitive(False)`), che è esattamente la schermata di benvenuto sbiadita che si vede sotto. L'area del dialogo (etichetta e barra di avanzamento) è nera: è l'app sotto Xvfb, senza GPU né compositore, che non la disegna nel momento della cattura; non ho potuto riaprire il guest (cancellato a fine lavoro) per leggere il titolo di quella finestra e confermare che sia proprio questa, quindi è l'identificazione più probabile ma non misurata. Non cambia l'esito: l'app si apre e mostra la versione nelle due catture.
- `apt remove` (non `purge`) lascia i file di configurazione del pacchetto: `package-files-left.txt` dove ce ne sono. I dati di ciascuna app nella home restano.

## Non verificate

| App | Motivo |
|---|---|
| Input Remapper | Il ciclo è passato (2.2.0 → 2.2.1, [log](input-remapper/lifecycle.log)), ma decisione di MAIN del 29 novembre: **il launcher non deve sostituire un pacchetto installato dalla distribuzione con uno di terzi**. Ubuntu 24.04 ha un pacchetto `input-remapper` 2.0.1: il launcher lo rileva come installato (stesso nome) e `apt-get install` del DEB di terzi lo sostituisce. Finché il launcher non distingue per origine (ticket aperto) l'app resta fuori: ricetta, ricevute e costante tolte, prove tenute qui. |
| EasyTier | AppImage: la **2.4.5**, ultima stabile prima della 2.6.4 (2.5.0–2.6.3 sono pre-release), si rilancia da sé con `pkexec` e la copia root non trova `WebKitNetworkProcess` (percorso relativo): nessuna finestra, il processo esce con 0. La 2.6.4 si apre. Senza una versione vecchia che si apre non c'è un ciclo. [Diagnosi](easytier-non-verificata/diagnosi.txt) · [log 2.4.5](easytier-non-verificata/lifecycle-2.4.5.log). Ricetta e ricevute tolte. |
| Meetily | Un solo pacchetto stabile per Linux (0.5.0: AppImage e DEB); le release prima non ne hanno. |
| GanttProject | Un solo AppImage stabile (3.3.3330, gennaio 2024); la 3.4.3398 è una pre-release e il launcher non la offre. |

## Fuori dal perimetro e perché

- **Lotto VPS1** (`f/cicli-linux-lotto-29nov`): le 13 app AppImage di `LINUX_LOT_APPIMAGES` e le tentate Doop, Sonic Visualiser, eSearch.
- **`.tar.gz` senza `bin/<id>`** (Filee, TaskExplorer, OpenRefine, Cardinal, textgen): il formato `TarGz` del launcher vuole `bin/<id>` nell'archivio; servirebbe un formato nuovo per app, come il `.tar.xz` di Umi-OCR.
- `.zip` Linux (Sioyek, Restic Browser, GUI.for.SingBox), `.run` (Amnezia VPN), `.tar.zst` (Everywhere, Ollama), binari nudi (koboldcpp, Magpie): il launcher non li installa.
- OpenSnitch: il DEB è solo il demone, l'interfaccia è un altro pacchetto. UTM: il DEB è per iOS. Subtitle Edit, Meshroom, Open Brush: solo release beta o nightly.
- Sunshine, Outline VPN: come nel lotto VPS1.

## Riproduzione

1. Guest Ubuntu 24.04 x64 (immagine cloud con firma Canonical) con `xvfb xauth xdotool x11-utils x11-apps xfwm4 python3-pil dbus-x11 polkitd pkexec iptables libfuse2t64`, utente `qa` senza privilegi e sudo, hostname `shift-launcher-qa`, `kernel.apparmor_restrict_unprivileged_userns=0`. Regola polkit solo nel guest: `polkit.addRule(function(a, s) { if (s.user == "qa") return polkit.Result.YES; });` in `/etc/polkit-1/rules.d/49-…rules`.
2. Sull'host: `strumento/prepara.sh <id> <owner/repo> <tag vecchio> <file> <tag nuovo> <file>` (release JSON, download e `sha256sum`); copiare i risultati in `~/proof` del guest con i nomi `<id>-old.json`, `<id>-new.json`, `<id>-old.sha256`, `<id>-new.sha256`.
3. Copiare `strumento/linux-cycle.rs` in `crates/native/src/bin/linux-cycle.rs`, `cargo build --locked -p artcraft-launcher-native --bin linux-cycle`, e portare nel guest l'eseguibile con `ciclo-guest.sh`, `mostra.sh`, `xwd2png.py`.
4. `bash ciclo-guest.sh <id> <pacchetto debian o -> <attesa> <regex del titolo della finestra>` (con `SHIFT_LOT_NET=1` se l'app vuole la rete aperta). `strumento/salva_prova.sh` copia i risultati qui; `strumento/provenienza.py` scrive `media-provenance.json`; `strumento/aggiungi_verificata.py <id>` mette l'app in `verified-platforms.json`.
