# Issue #103: strumento dei cicli Windows corretto e nuovo lotto di app

Prove del 29 novembre 2026 nella VM Windows 11 x64 dell'AX42, la stessa dei [cicli verso 50](../shiftanything-windows-ax42/cicli-50/README.md). Le catture vengono solo dalla VM (QMP `screendump`, ritagliate sulla finestra dell'app); nessuna immagine è fatta su un Mac.

## 1. Lo strumento `verify_windows_msi`

[`crates/native/examples/verify_windows_msi.rs`](../../../crates/native/examples/verify_windows_msi.rs) ha due correzioni.

- **`install <tag>` installa davvero `tag`.** Prima metteva in cache la release e mandava il comando `Install`, che però segue la release più recente rivista: il 29 novembre `install v0.19.1` di GridCraft aveva installato la 0.20.0 (#103, log nella #102). Ora fissa la versione (`Configure` con `VersionTrack::Pinned`), aspetta che il motore la legga (evento `Latest` con quel tag) e la installa per nome con `InstallChosen`, come «Scegli versione». La release del tag entra anche nell'elenco delle versioni salvato, così il motore la trova senza chiedere all'API di GitHub: dall'indirizzo dell'AX42 la quota anonima finisce in fretta, e il primo giro di ksnip si era fermato proprio lì («pinned release v1.10.0 never arrived», [log](ksnip/primo-tentativo.log)). `update <tag>` resta il comando `Install`, come il pulsante Aggiorna.
- **La riga `VERIFIED` stampa l'hash misurato sul file.** Prima ripeteva il digest della release e saltava il confronto se il file scaricato non c'era più; e dopo un'installazione riuscita il motore cancella sempre il download, quindi il confronto non avveniva mai. Ora lo strumento apre il file scaricato quando il motore passa a «Installing» e, a installazione finita, ne misura byte e SHA-256 dal file aperto: se non corrispondono alla ricevuta, o il file non si è potuto aprire, il passo fallisce.

La parte che non dipende da Windows (quali comandi manda ogni passo, e la riga di prova) sta nel modulo `plan` e ha due test, che girano con `cargo test -p artcraft-launcher-native` su ogni sistema (`[[example]] test = true`). Con il comportamento di prima ([without-fix.patch](without-fix.patch)) falliscono entrambi: [test-without-fix.log](test-without-fix.log). La copia `shift89_windows_msi.rs` della #89 è tolta: la correzione ora è nell'esempio del repo.

## 2. Nuovo lotto: 11 app provate, 8 verificate

Windows x64 passa da 50 a 58 app verificate.

**Scelta.** Fra le app desktop del catalogo non ancora verificate su Windows, 17 hanno un MSI ufficiale nell'ultima release stabile su GitHub ([scan-msi.py](strumenti/scan-msi.py)). 12 avevano un MSI x64 in due release di fila e sono state sondate nella VM: scaricate, misurate, installate e tolte con `msiexec`, leggendo come si registrano ([probe103.ps1](strumenti/probe103.ps1), [sonda-msi.log](sonda-msi.log)). **Nuclear** è uscita: usa tag come `player@1.56.4`, e il launcher rifiuta per sicurezza i tag con `@`. Per **DB Browser for SQLite** la versione vecchia è la 3.12.2, come nella prova Mac, perché l'MSI della 3.13.0 si registra come 3.13.99, più nuova della 3.13.1. Le altre 11 hanno avuto il ciclo completo. Le 5 escluse in partenza: Calibre e GanttProject hanno un MSI in una sola release, GitHub Desktop pubblica solo un MSI di distribuzione aziendale che installa l'app al login successivo, Nextcloud Desktop pubblica gli MSI in un repository diverso da quello del catalogo, MailCraft è l'app che i test usano come esempio di app senza MSI rivisti.

**Ciclo.** Ogni passo usa il motore del launcher (`NativeBackend`) tramite lo strumento corretto, compilato nella VM in Release per `x86_64-pc-windows-msvc` ([build103.cmd](strumenti/build103.cmd)): installa la versione precedente, scrive un file sintetico in `%APPDATA%\ShiftQa103`, apre l'app con `Launch` e dopo 25 secondi registra il processo e la sua finestra, aggiorna con `Install`, riapre, rimuove con `Uninstall`, poi controlla che l'eseguibile non ci sia più, che non resti la voce di disinstallazione e che il file sintetico sia intatto. Passi: [common103.ps1](strumenti/common103.ps1), [jobs/](strumenti/jobs), [cycle103.sh](strumenti/cycle103.sh) sull'AX42; cattura con [qmpshot103.py](strumenti/qmpshot103.py), ritagliata sui bordi della finestra che Windows riporta (`DwmGetWindowAttribute`). Ogni cattura è stata aperta e letta.

**Hash.** Sull'AX42 ho scaricato i 22 MSI dalle release ufficiali e li ho misurati con `curl` e `sha256sum` ([hashes-computed.tsv](hashes-computed.tsv)): coincidono, byte e SHA-256, con il digest che GitHub pubblica ([github-digests.tsv](github-digests.tsv), `gh api`) per i 14 file che ne hanno uno. Gli altri 8 sono di release senza digest di GitHub: per DB Browser for SQLite i due MSI coincidono anche con il `SHA256SUMS.txt` dell'editore ([db-browser-sha256sums.txt](db-browser-sha256sums.txt)); per ksnip, Bespoke Synth e Sonic Visualiser il riferimento è la misura fatta qui, ripetuta nella VM due volte (sonda e ciclo), sempre uguale. Nella VM le 21 righe `VERIFIED` di installazioni e aggiornamenti riportano l'hash misurato sul file installato, e sono tutte uguali alla misura dell'AX42 e alla ricevuta in `crates/core/src/release.rs`.

| App | Versioni | MSI installato per ultimo | Firma Authenticode | Cartella | Processo aperto (FileVersion) | Tempi (installa, aggiorna, rimuovi) | Prove |
|---|---|---|---|---|---|---|---|
| ksnip | v1.10.0 → v1.10.1 | `ksnip-1.10.1.msi` 15.753.216 byte | non firmato | `C:\Program Files\ksnip` | versione dal registro | 12,9 s · 5,6 s · 2,5 s | [prima](ksnip/open-old.png) · [dopo](ksnip/open-new.png) · [log](ksnip/cycle.log) |
| Lapce | v0.4.5 → v0.4.6 | `Lapce-windows.msi` 20.393.984 byte | non firmato | `C:\Program Files\Lapce` | versione dal registro | 7,1 s · 4,4 s · 1,3 s | [prima](lapce/open-old.png) · [dopo](lapce/open-new.png) · [log](lapce/cycle.log) |
| Transmission | 4.1.3 → 4.1.4 | `transmission-4.1.4-x64.msi` 23.457.792 byte | SignPath Foundation | `C:\Program Files\Transmission` | 4.1.3 / 4.1.4 | 4,8 s · 6,9 s · 2,8 s | [prima](transmission/open-old.png) · [dopo](transmission/open-new.png) · [log](transmission/cycle.log) |
| Neovide | 0.17.4 → 0.17.5 | `neovide.msi` 13.066.240 byte | non firmato | `C:\Program Files\Neovide` | 0.17.4 / 0.17.5 | 11,1 s · 3,6 s · 1,5 s | [prima](neovide/open-old.png) · [dopo](neovide/open-new.png) · [log](neovide/cycle.log) |
| Sonic Visualiser | sv_v5.2 → sv_v5.2.1 | `sonic-visualiser-5.2.1-win64.msi` 22.614.016 byte | Particular Programs Ltd | `C:\Program Files\Sonic Visualiser` | versione dal registro | 4,3 s · 4,0 s · 1,6 s | [prima](sonic-visualiser/open-old.png) · [dopo](sonic-visualiser/open-new.png) · [log](sonic-visualiser/cycle.log) |
| DB Browser for SQLite | v3.12.2 → v3.13.1 | `DB.Browser.for.SQLite-v3.13.1-win64.msi` 19.857.408 byte | SignPath Foundation | `C:\Program Files\DB Browser for SQLite` | 3.12.2.20210502 / 3.13.1. | 8,5 s · 7,4 s · 2,3 s | [prima](db-browser-for-sqlite/open-old.png) · [dopo](db-browser-for-sqlite/open-new.png) · [log](db-browser-for-sqlite/cycle.log) |
| PDF4QT | v1.7.0.0 → v1.7.1.0 | `JakubMelka.PDF4QT_1.7.1.0.msi` 54.390.784 byte | non firmato | `C:\Program Files (x86)\PDF4QT` | versione dal registro | 8,4 s · 7,5 s · 2,9 s | [prima](pdf4qt/open-old.png) · [dopo](pdf4qt/open-new.png) · [log](pdf4qt/cycle.log) |
| Frescobaldi | v4.0.6 → v4.0.7 | `Frescobaldi-4.0.7.msi` 208.878.135 byte | non firmato | `C:\Program Files\Frescobaldi` | 4.0.6 / 4.0.7 | 50,2 s · 121,5 s · 56,7 s | [prima](frescobaldi/open-old.png) · [dopo](frescobaldi/open-new.png) · [log](frescobaldi/cycle.log) |

Note sulle app verificate:

- **Neovide** è un'interfaccia per Neovim e senza Neovim mostra solo «Failed to launch neovim runtime: program not found» ([primo giro](neovide/senza-neovim.log)). Come nella prova Linux, il ciclo valido è con Neovim 0.12.6 ufficiale (`nvim-win64.zip`, digest di GitHub controllato, [nvim-setup.ps1](strumenti/nvim-setup.ps1)) nel `PATH` del solo lavoro, tolto alla fine. La scheda dell'app dice già che serve Neovim.
- **Sonic Visualiser** si apre con la sua finestra di benvenuto, che chiede il permesso di usare la rete; non è stata toccata. L'oggetto del certificato contiene un indirizzo email personale: nel log è sostituito con `<email>`.
- **PDF4QT**: l'MSI x64 installa sotto `Program Files (x86)` e registra la versione con quattro numeri (`1.7.1.0`); il launcher apre l'editor (`Pdf4QtEditor.exe`).
- **DB Browser for SQLite** 3.12.2 si apre con il suo avviso «A new DB Browser for SQLite version is available (3.13.1)» davanti alla finestra principale: la cattura mostra l'avviso, che è la finestra in primo piano del processo. La 3.13.1 apre la finestra principale.
- **ksnip** apre la sua finestra compatta senza una cattura in corso; **Transmission** apre la richiesta «Change Session» del primo avvio sopra la finestra principale.
- Tag che il launcher prima non leggeva: `v1.7.1.0` di PDF4QT (quarto numero sempre 0) e `sv_v5.2.1` di Sonic Visualiser; le regole nuove sono in `release_tag_version`, e il test `windows_x64_selects_only_reviewed_msi_receipts` di `platform.rs` ora copre anche queste 8 app.

## App provate e non verificate

Ricetta e ricevute MSI di queste tre app sono state tolte; restano come prima sugli altri sistemi.

- **Sunshine** v2026.906.222525 → v2026.914.233613: installazione riuscita (25,4 s), ma l'MSI installa e avvia il servizio Windows «Sunshine Service», che tiene sempre in esecuzione `sunshine.exe` senza una finestra (interfaccia web su `https://localhost:47990`). Per questo il launcher rifiuta sia l'aggiornamento sia la rimozione con «Sunshine is running. Quit it, then try again.», e chiudere l'app non basta perché il servizio la riavvia. Tolta a mano fermando il servizio e poi con il comando `Uninstall` del launcher. [Log del ciclo](sunshine/cycle.log) · [diagnosi](sunshine/diagnosi.log)
- **Bespoke Synth** v1.2.1 → v1.3.0: installazione, aggiornamento e rimozione dal motore riuscite, ma l'app si chiude subito all'avvio con un errore di accesso alla memoria (0xC0000005, «Faulting module name: unknown»), in entrambe le versioni e anche lanciata a mano: nella VM non si apre. [Log](bespoke-synth/cycle.log) · [diagnosi](bespoke-synth/diagnosi.log)
- **UltiMaker Cura** 5.13.0 → 5.14.0: installazione, aggiornamento e rimozione riuscite, ma l'app si ferma sul suo avviso «Failed to probe OpenGL»: la VM non ha una scheda video. Un secondo giro con l'OpenGL software che Cura porta con sé (`opengl32sw.dll`, `QT_OPENGL=software`) dà lo stesso avviso. Su un PC vero potrebbe funzionare, ma qui non è provato. [Primo giro](ultimaker-cura/cycle.log) · [secondo giro](ultimaker-cura/opengl-software.log) · [avviso](ultimaker-cura/open-old.png)

## Limiti dichiarati

- Il runner gira come Administrator con privilegi elevati: Windows Installer non mostra l'UAC (come nei [cicli verso 50](../shiftanything-windows-ax42/cicli-50/README.md#utente-standard)).
- La risposta JSON di ogni tag viene presa con `gh api repos/<repo>/releases/tags/<tag>` e passata al runner (`SHIFT_WINDOWS_MSI_RELEASES`); l'MSI viene comunque scaricato dal suo URL ufficiale e misurato.
- Licenze: Transmission (GPL-2.0 o GPL-3.0), ksnip (GPL-3.0), Frescobaldi (GPL-2.0+), Sonic Visualiser (GPL-2.0) sono GPL. Il launcher scarica e installa i loro MSI ufficiali; il loro codice sorgente non è stato letto.
- Funzioni delle app oltre l'apertura non provate.
