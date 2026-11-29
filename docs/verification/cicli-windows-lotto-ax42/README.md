# Windows x64: lotto AX42, da 58 a 73 app verificate

Prove del 29 novembre 2026 nella VM Windows 11 x64 dell'AX42 (build 26300), la stessa dei [cicli verso 50](../shiftanything-windows-ax42/cicli-50/README.md) e del [lotto #103](../cicli-windows-103/README.md). Le catture vengono solo dalla VM (QMP `screendump`, ritagliate sulla finestra dell'app) e ognuna è stata aperta e letta prima del commit; nessuna immagine è fatta su un Mac. Lo strumento dei cicli è `verify_windows_msi` come corretto in #126 (`install <tag>` fissa la versione, la riga `VERIFIED` misura il file).

## 1. Cosa passa

15 app: 3 con la scheda già nel catalogo (Mumble, Headlamp, Logseq) e 12 con scheda nuova. Le schede nuove valgono **solo su Windows x64**: su Linux e Mac non hanno ancora una prova (test `apps_added_for_their_windows_msi_install_from_github_only_on_windows_x64`). Il catalogo passa da 591 a 603 schede; `verified-platforms.json` da 58 a 73 voci per `windows.x64`; edizione 4 (`tools/catalogo_remoto.py build`).

## 2. Come sono state scelte

**Quello che il motore sa installare.** Su Windows il launcher installa solo **MSI delle release GitHub della repo della scheda, con una ricevuta** (nome, byte, SHA-256): `PackageKind` ha per Windows `Msi` e `PortableZip`, e lo zip vale solo per i nomi `-portable.zip` delle app Craft. Gli `.exe` (NSIS, Inno) e gli zip di terzi non si installano, e questo lotto non cambia il motore: sono fuori, come da mandato.

**Scansione.** (1) Tutte le 372 schede desktop non ancora verificate del catalogo, con le ultime 30 release stabili della loro repo (`gh api`): con un MSI x64 in due release di fila e più di 1.000 stelle restano Logseq, Mumble, Headlamp, Nuclear e Voice Studio (due MSI per release, uno per tutto il computer e uno per l'utente, che il launcher non sa distinguere), più le già escluse in #126 (GitHub Desktop, MailCraft con meno di 1.000 stelle). (2) Fuori dal catalogo: ricerca di repo GitHub con più di 1.000 stelle, non archiviate, con un push dopo il 1° marzo 2026, per 69 argomenti ([search-repos.py](strumenti/search-repos.py)): 3.986 repo, 3.796 fuori dal catalogo; con GraphQL ([scan-msi-graphql.py](strumenti/scan-msi-graphql.py)) le ultime 6 release stabili di ognuna. **176 repo** hanno un MSI x64 in due release stabili di fila: l'elenco, con l'esito e il motivo per ognuna, è in [candidate-176.tsv](candidate-176.tsv).

**Criterio.** App desktop vera per il pubblico del catalogo (niente librerie, demo, strumenti da sviluppatore di nicchia, driver, servizi, righe di comando), più di 1.000 stelle, push negli ultimi 6 mesi, licenza letta nel file `LICENSE` della repo e scritta nella scheda; tag che il launcher legge senza cambiare `version::parse`; un solo MSI x64 per release; categoria che c'è già; testi della scheda nostri. Scartate senza guardare oltre le app dalla zona grigia dei termini di servizio (scaricatori da servizi di streaming, client non ufficiali): ytDownloader e limusic sono state solo sondate (si installano e si tolgono, [hashes](hashes-computed.tsv)) e tenute di riserva; non servite.

**Sonde.** Prima dei cicli, 18 MSI sono stati scaricati nella VM, misurati, installati e tolti con `msiexec` ([probe-ax42.ps1](strumenti/probe-ax42.ps1)) per leggere nome registrato, editore, cartella ed eseguibile: da lì le ricette.

**Nuclear** (`player@1.56.4`, 19.000 stelle, AGPL-3.0) è fuori: GitHub scrive l'indirizzo di download con `%40` e `reviewed_windows_msi_asset` confronta l'indirizzo con `<prefisso>/<tag>/<nome>` carattere per carattere. Leggerlo vuol dire toccare il controllo dell'indirizzo, non solo la regola del tag.

## 3. Il ciclo

Ogni passo usa il motore del launcher (`NativeBackend`) tramite l'esempio compilato nella VM in Release per `x86_64-pc-windows-msvc` ([build-ax42.cmd](strumenti/build-ax42.cmd)): installa la versione vecchia con `install <tag>`, scrive un file sintetico in `%APPDATA%\ShiftQaAx42\<app>.txt`, apre con `Launch` e dopo 25 secondi registra i processi e la finestra, aggiorna con `update`, riapre, rimuove con `uninstall`, poi controlla che l'eseguibile non ci sia più, che non resti la voce di disinstallazione e che il file sintetico sia intatto. I passi sono generati da [apps-ax42.json](strumenti/apps-ax42.json) con [make-jobs.py](strumenti/make-jobs.py) e girano con [cycle-ax42.sh](strumenti/cycle-ax42.sh) sull'AX42; passi comuni in [common-ax42.ps1](strumenti/common-ax42.ps1); la cattura è [qmpshot-ax42.py](strumenti/qmpshot-ax42.py). Ogni `cycle.log` riporta URL ufficiale, byte e SHA-256 dei due MSI, tempi e controlli.

**Hash.** I 34 MSI (15 app più le due di riserva) sono stati scaricati sull'AX42 con `curl` e misurati con `sha256sum` ([hashes-computed.tsv](hashes-computed.tsv)); coincidono con il digest che GitHub pubblica ([github-digests.tsv](github-digests.tsv)) per 32 file. Per i 2 senza digest (Mumble v1.5.634 e v1.5.735, release del 2024) il riferimento è la misura ripetuta: AX42 e VM (sonda e ciclo), sempre uguale. Le righe `VERIFIED` di ogni installazione e aggiornamento riportano byte e SHA-256 misurati sul file aperto dal motore, e sono uguali alla ricevuta in `crates/core/src/release.rs`.

## 4. Risultati

| App | Versioni | MSI installato per ultimo | Firma Authenticode | Cartella | Processo aperto (FileVersion) | Tempi (installa, aggiorna, rimuovi) | Prove |
|---|---|---|---|---|---|---|---|
| Mumble | v1.5.634 → v1.5.735 | `mumble_client-1.5.735.x64.msi` 24.244.224 byte | non firmato | `C:\Program Files\Mumble\client` | 1.5.634 / 1.5.735 | 9,2 s · 4,4 s · 2,0 s | [prima](mumble/open-old.png) · [dopo](mumble/open-new.png) · [log](mumble/cycle.log) |
| Headlamp | v0.45.0 → v0.46.0 | `Headlamp-0.46.0-win-x64.msi` 171.320.777 byte | non firmato | `C:\Program Files\Headlamp` | 0.45.0 / 0.46.0 | 16,8 s · 27,6 s · 16,8 s | [prima](headlamp/open-old.png) · [dopo](headlamp/open-new.png) · [log](headlamp/cycle.log) |
| Logseq | 0.10.14 → 0.10.15 | `Logseq-win-x64-0.10.15.msi` 237.090.540 byte | non firmato | `C:\Program Files (x86)\Logseq` | versione dal registro | 74,9 s · 158,0 s · 92,9 s | [prima](logseq/open-old.png) · [dopo](logseq/open-new.png) · [log](logseq/cycle.log) |
| Mattermost | v6.3.2 → v6.4.0 | `mattermost-desktop-6.4.0-win-x64.msi` 132.722.688 byte | Mattermost, Inc. | `C:\Program Files\Mattermost` | 6.3.2 / 6.4.0 | 45,1 s · 26,9 s · 13,3 s | [prima](mattermost/open-old.png) · [dopo](mattermost/open-new.png) · [log](mattermost/cycle.log) |
| Rocket.Chat | 4.19.3 → 4.19.4 | `rocketchat-4.19.4-win-x64.msi` 130.572.288 byte | Rocket.Chat Technologies Corp. | `C:\Program Files\Rocket.Chat` | 4.19.3 / 4.19.4 | 24,3 s · 17,1 s · 3,2 s | [prima](rocketchat/open-old.png) · [dopo](rocketchat/open-new.png) · [log](rocketchat/cycle.log) |
| Zeal | v0.9.1 → v0.9.2 | `zeal-0.9.2-windows-x64.msi` 110.084.096 byte | persona fisica (nome omesso) | `C:\Program Files\Zeal` | 0.9.1 / 0.9.2 | 8,4 s · 21,5 s · 3,0 s | [prima](zeal/open-old.png) · [dopo](zeal/open-new.png) · [log](zeal/cycle.log) |
| Yubico Authenticator | 7.5.0 → 7.5.1 | `yubico-authenticator-7.5.1-win-x64.msi` 21.909.504 byte | Yubico AB | `C:\Program Files\Yubico\Yubico Authenticator` | 7.5.0 / 7.5.1 | 13,3 s · 8,3 s · 3,5 s | [prima](yubico-authenticator/open-old.png) · [dopo](yubico-authenticator/open-new.png) · [log](yubico-authenticator/cycle.log) |
| Blinko | 1.8.8 → 1.8.9 | `Blinko_1.8.9_x64_en-US.msi` 13.418.496 byte | non firmato | `C:\Program Files\Blinko` | versione dal registro | 12,1 s · 3,3 s · 1,7 s | [prima](blinko/open-old.png) · [dopo](blinko/open-new.png) · [log](blinko/cycle.log) |
| Lap | v0.4.0 → v0.4.1 | `Lap_0.4.1_x64_en-US.msi` 238.100.480 byte | non firmato | `C:\Program Files\Lap` | 0.4.0 / 0.4.1 | 20,7 s · 11,6 s · 2,3 s | [prima](lap/open-old.png) · [dopo](lap/open-new.png) · [log](lap/cycle.log) |
| LRCGET | 2.2.1 → 2.2.2 | `LRCGET_2.2.2_x64_en-US.msi` 80.347.136 byte | non firmato | `C:\Program Files\LRCGET` | 2.2.1 / 2.2.2 | 18,6 s · 10,1 s · 1,9 s | [prima](lrcget/open-old.png) · [dopo](lrcget/open-new.png) · [log](lrcget/cycle.log) |
| SoloMD | v5.4.5 → v5.4.6 | `SoloMD_5.4.6_x64_en-US.msi` 15.261.696 byte | non firmato | `C:\Program Files\SoloMD` | 5.4.5 / 5.4.6 | 14,4 s · 3,5 s · 2,3 s | [prima](solomd/open-old.png) · [dopo](solomd/open-new.png) · [log](solomd/cycle.log) |
| OpenDeck | v2.14.2 → v2.14.3 | `OpenDeck_2.14.3_x64_en-US.msi` 34.390.016 byte | non firmato | `C:\Program Files\OpenDeck` | 2.14.2 / 2.14.3 | 17,0 s · 6,2 s · 1,7 s | [prima](opendeck/open-old.png) · [dopo](opendeck/open-new.png) · [log](opendeck/cycle.log) |
| Beekeeper Studio | v6.3.2 → v6.3.3 | `Beekeeper-Studio-6.3.3.msi` 294.379.520 byte | Beekeeper Studio, Inc | `C:\Program Files\Beekeeper Studio` | 6.3.2 / 6.3.3 | 52,3 s · 61,9 s · 22,6 s | [prima](beekeeper-studio/open-old.png) · [dopo](beekeeper-studio/open-new.png) · [log](beekeeper-studio/cycle.log) |
| Clypra | v1.7.3 → v1.7.4 | `Clypra_1.7.4_x64_en-US.msi` 95.567.872 byte | non firmato | `C:\Program Files\Clypra` | 1.7.3 / 1.7.4 | 16,8 s · 7,9 s · 2,5 s | [prima](clypra/open-old.png) · [dopo](clypra/open-new.png) · [log](clypra/cycle.log) |
| Wasabi Wallet | v2.8.4 → v2.8.5 | `Wasabi-2.8.5.msi` 98.742.272 byte | non firmato | `C:\Program Files\WasabiWallet` | 2.8.4.0 / 2.8.5.0 | 23,5 s · 21,6 s · 7,4 s | [prima](wasabi-wallet/open-old.png) · [dopo](wasabi-wallet/open-new.png) · [log](wasabi-wallet/cycle.log) |

## 5. Note sulle app

- **Mumble**: le release recenti (v1.5.857 in poi) pubblicano solo `.exe`: l'ultimo MSI è la v1.5.735 del dicembre 2024. Il ciclo va dalla v1.5.634 alla v1.5.735, e per la regola dell'#105 (nessun pacchetto nell'ultima release) il launcher offre la release più nuova che ha un pacchetto riconosciuto. Il pacchetto del server (`mumble_server-*.msi`) è nella stessa release e non ha ricevuta. La cattura mostra la procedura guidata audio del primo avvio davanti alla finestra principale.
- **Headlamp**: la 0.45.0 mostra «An update is available»; la 0.46.0 apre le note di versione (0.46.0). Il pacchetto registra due voci, una nascosta (`SystemComponent=1`) con il codice del pacchetto e una `.msq` senza `WindowsInstaller`: il launcher legge solo la prima. Un eseguibile `headlamp.exe` avvia quello vero in `app-<versione>`.
- **Logseq** (0.10.x, scheda `logseq`; la scheda `logseq-db` è un'altra app, 2.0.x, senza MSI): stessa struttura di Headlamp; si installa sotto `Program Files (x86)`. L'aggiornamento dura 158 s (237 MB). Il `FileVersion` del processo è quello di Electron, quindi la versione si legge dal registro. La prima cattura è presa mentre la pagina di benvenuto si sta ancora caricando.
- **Mattermost** e **Rocket.Chat** sono client di un server: aprono la schermata di benvenuto e quella dell'indirizzo del server. Le due catture di Mattermost sono uguali; la versione aperta si legge nel `FileVersion` del processo (6.3.2 / 6.4.0).
- **Zeal**: la 0.9.1 si apre con il suo avviso «Zeal 0.9.2 is available»; la 0.9.2 apre la pagina iniziale. Firmato da una persona fisica: nome e città sono omessi dal log.
- **Yubico Authenticator**: senza chiave collegata mostra «Insert your YubiKey» (le due catture sono uguali; la versione è nel registro e nel `FileVersion`).
- **Blinko** è il client di un server Blinko: apre la schermata di accesso a tutto schermo (la finestra copre l'intero schermo; nella cattura c'è il puntatore del mouse). Il `FileVersion` dell'eseguibile è 0.1.0 in entrambe le versioni: la versione si legge dal registro.
- **Lap**, **LRCGET** e **SoloMD** aprono la schermata iniziale. Le finestre di Lap e LRCGET sono più alte dell'area di lavoro: le prime catture includevano la barra delle applicazioni, ritagliata a 752 righe con [crop-png.py](strumenti/crop-png.py); `qmpshot-ax42.py` ora lascia fuori la barra da solo. SoloMD mostra l'avviso sulla raccolta anonima di dati d'uso che l'app ha al primo avvio (disattivabile).
- **OpenDeck**: la 2.14.2 mostra come finestra in primo piano il suo avviso «OpenDeck update available», con la finestra principale dietro; la 2.14.3 apre la finestra principale («No devices detected»).
- **Beekeeper Studio**: la 6.3.2 mostra «Beekeeper Studio 6.3.3 is available. Contact your system administrator to install it.» (l'app non si aggiorna da sola quando è installata per tutto il computer); la 6.3.3 apre la schermata di benvenuto. Versione gratuita (Community Edition).
- **Clypra**: Windows Firewall mostra «Do you want to allow public and private networks to access this app?» sopra la finestra, in entrambe le catture; la finestra dell'app è dietro: nella prima cattura è oscurata dalla richiesta, nella seconda si legge «v1.7.4». Il passo di chiusura ora chiude anche questa richiesta, che altrimenti resta sullo schermo e copre l'app dopo (la prima cattura di Wasabi Wallet era coperta, rifatta da capo).
- **Wasabi Wallet** si è aperto sulla schermata di benvenuto, senza creare né aprire portafogli.

## 6. Cosa si è corretto durante il lotto

- Rocket.Chat e Beekeeper Studio: la ricetta non nominava l'eseguibile (`Rocket.Chat.exe`, `Beekeeper Studio.exe`, che non sono `<id>.exe`) e `Launch` rispondeva «registered with Windows, but the launcher can't find where it put the…». Corretto nella ricetta; le app erano state installate dal giro fallito e sono state tolte prima di rifare il ciclo da capo.
- Le prime catture di Wasabi Wallet erano coperte dalla richiesta del firewall lasciata da Clypra: giro rifatto con la richiesta chiusa.
- Le alternative di una scheda che coincidono con un profilo di SH*FTER (Notion, Obsidian, Adobe Lightroom, DataGrip, Adobe Premiere Pro) mettono l'app in quel profilo senza prove (il test `every_app_is_in_every_shifter_profile_its_rule_puts_it_in` lo fa vedere): nelle schede nuove si sono scelte altre alternative.
- L'orologio della VM è in un fuso diverso dalle date dei file estratti dal tar e cargo non ricompilava: il lavoro di compilazione ora porta i file all'ora della VM ([build-job-ax42.ps1](strumenti/build-job-ax42.ps1)).

## 7. Limiti dichiarati

- Il runner gira come Administrator con privilegi elevati: Windows Installer non mostra l'UAC (come nei [cicli verso 50](../shiftanything-windows-ax42/cicli-50/README.md#utente-standard)).
- La risposta JSON di ogni tag viene presa con `gh api repos/<repo>/releases/tags/<tag>` e passata al runner (`SHIFT_WINDOWS_MSI_RELEASES`); l'MSI viene comunque scaricato dal suo URL ufficiale e misurato.
- Funzioni delle app oltre l'apertura non provate; le app che chiedono un account o un server mostrano la schermata di accesso. La VM non ha scheda video: Clypra (accelerato dalla GPU) si apre, ma il rendering vero non è provato.
- Licenze: Zeal, Blinko, Lap, OpenDeck (GPL-3.0), Beekeeper Studio (GPL-3.0 con una cartella commerciale a parte nella repo) sono copyleft. Il launcher scarica e installa i loro MSI ufficiali; il loro codice sorgente non è stato letto, solo il file di licenza.
- La scheda di Beekeeper Studio dice GPL-3.0: è la licenza che la repo scrive per la Community Edition; il pacchetto installato è la versione gratuita («Free Version»).
- Un primo commit del ramo aveva il nome della persona che firma Zeal nel log; ora è omesso, ma resta nella cronologia del ramo.
- Il giro dei test del lavoro è nella PR.
