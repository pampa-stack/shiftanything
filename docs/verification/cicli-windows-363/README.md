# Cicli Windows con dati veri sul codice finale (#363)

Il ticket [#363](https://github.com/pampa-stack/shiftanything/issues/363) chiedeva due cose per i quattro cicli Windows A della PR #357 (Material Maker, Godot, Cutter, Kopia): provare che i dati dell'app restano, con un file scritto dall'app stessa e non con un marker nostro fuori dai suoi dati, e ripetere il ciclo sul codice finale. Qui i quattro cicli sono rifatti sulla VM Windows A di AX42 (Windows 11 x64, Administrator, relay locale), con il motore del launcher (`NativeBackend`) compilato nella VM dal codice di `origin/main` `c72b5832` più la sola modifica del verificatore descritta sotto. Il profilo è quello vero (`%APPDATA%`, `%LOCALAPPDATA%` non sono isolati) e le app stanno nel percorso normale `%LOCALAPPDATA%\ShiftAnything\apps\<id>`.

**Esito: 3 cicli completi, 1 scheda tolta.** Windows x64 passa da 108 a **107** app verificate.

| App | Versioni | Dati scritti dall'app | Esito |
|---|---|---|---|
| [Material Maker](material-maker/cycle.log) | 1.7 → 1.8 (ZIP) | `prova.ptex` salvato con Ctrl+S nella finestra | ciclo passato, resta verificata |
| [Godot Engine](godot-engine/cycle.log) | 4.7.1 → 4.7.2 (ZIP) | `main.tscn` salvato dall'editor 4.7.1 | ciclo passato, resta verificata |
| [Kopia](kopia/cycle.log) | 0.23.0 → 0.23.1 (ZIP KopiaUI) | archivio e istantanea creati dal `kopia.exe` dell'app | ciclo passato, resta verificata (nuova finestra non catturata, vedi sotto) |
| [Cutter](cutter/cycle.log) | 2.4.1 → 2.5.0 (ZIP) | progetto `prova.rzdb` salvato dal `rizin.exe` dell'app | ciclo passato tecnicamente, **scheda tolta per Windows**: la 2.4.1 non ha digest pubblicato |

## Cosa è cambiato nel codice

- `crates/native/examples/verify_windows_msi.rs`: il verificatore ora conosce Kopia, Cutter, Material Maker e Godot. Le loro regole ZIP sono funzioni per app, non righe della tabella `windows_zips`, e il verificatore di main rifiutava i quattro con «app has no reviewed Windows MSI or ZIP recipe». Prima i cicli giravano con una patch locale; ora è lo stesso codice di main.
- Cutter per Windows è tolto: via la regola ZIP e le due ricevute Windows in `crates/core/src/platform.rs` e `release.rs`, via il ramo ZIP e la regola «versione assente» in `crates/native/src/install.rs`, via la riga `windows.x64` di `apps/shiftanything-tauri-proof/verified-platforms.json` e la fixture in `session.rs`. Il test `cutter_has_no_windows_package_while_its_old_zip_has_no_upstream_digest` tiene fuori i due ZIP. Le ricevute macOS di Cutter non sono toccate.

## Come sono fatti i cicli

Per ogni app, nella VM e col verificatore compilato da main: `detect` (macchina vuota), `install` della versione precedente (scaricata da GitHub, controllata contro la ricevuta, riga `VERIFIED` con byte e SHA-256 misurati sul file scaricato), `launch`, finestra letta, **l'app scrive i suoi dati**, SHA-256 di quei file, `update` alla nuova, SHA-256 degli stessi file **prima di riaprire** (`PROOF_AFTER_UPDATE_SAME`), uso dei dati con la versione nuova, `launch`, finestra letta, SHA-256 di nuovo, `uninstall`, `detect`, SHA-256 ancora (`PROOF_AFTER_REMOVE_SAME`). Ogni passo fallisce se il motore rifiuta. Le catture sono della sola finestra, fatte dal guest (`CopyFromScreen`) e lette una a una prima del commit; sono elencate con SHA-256 in [media-provenance.json](media-provenance.json).

I file «di prova» (la copia del materiale, il progetto Godot, il programma analizzato da Cutter, la cartella da salvare con Kopia) sono nostri e stanno in `C:\sq\ct363\data-<app>`; ciò che conta come dato dell'app è quello che l'app ha scritto. Dopo ogni ciclo un passo `x` toglie dalla VM solo i file nuovi comparsi nelle cartelle di profilo dell'app (confronto con l'elenco fatto prima di installare) e la cartella `C:\sq\ct363\data-<app>`; il suo log è in `cleanup.log` di ogni app. Il digest di ogni pacchetto è confrontato qui sotto con la fonte pubblicata.

Regola di lettura: il confronto che conta è quello **dopo l'aggiornamento e prima della riapertura**, perché a riaprire l'app riscrive alcuni suoi file (impostazioni, cache). Dopo la riapertura sono cambiati solo quei file; i documenti dell'utente no.

## Digest dei pacchetti

| Pacchetto | Byte | SHA-256 misurato (VM) | Fonte pubblicata |
|---|---|---|---|
| `material_maker_1_7_windows.zip` | 109.821.136 | `deb4416bc939…0808` | digest sulla pagina della release 1.7: uguale |
| `material_maker_1_8_windows.zip` | 109.622.143 | `4dc604a09b8f…5ee9ff` | digest sulla pagina della release 1.8: uguale |
| `Godot_v4.7.1-stable_win64.exe.zip` | 84.198.557 | `c7a289051eaefb…cf3d90a1` | digest sulla pagina: uguale; `SHA512-SUMS.txt` della release confrontato con lo SHA-512 del file scaricato sull'host: uguale |
| `Godot_v4.7.2-stable_win64.exe.zip` | 86.013.866 | `731980f9608d61…aca1e953` | come sopra: uguale (digest e `SHA512-SUMS.txt`) |
| `KopiaUI-0.23.0-win.zip` | 154.549.140 | `748e9135e5ac…bf99a` | `checksums.txt` della release 0.23.0: uguale |
| `KopiaUI-0.23.1-win.zip` | 156.437.031 | `66e1075a036e…04602` | `checksums.txt` della release 0.23.1: uguale |
| `Cutter-v2.5.0-Windows-x86_64.zip` | 140.530.846 | `a04154a03a39…e69` | digest sulla pagina della release 2.5.0: uguale |
| `Cutter-v2.4.1-Windows-x86_64.zip` | 142.553.852 | `7156882b7987…39175` | **nessuna**: la pagina della release 2.4.1 non ha digest e non c'è un file di somme |

Gli SHA-256 completi sono nei log (`VERIFIED …`). Le pagine sono state lette dal web (`releases/expanded_assets/<tag>`), non dall'API.

## Material Maker 1.7 → 1.8: passato

Il motore ha installato lo ZIP [1.7](https://github.com/RodZill4/material-maker/releases/tag/1.7) in `…\ShiftAnything\apps\material-maker`, aperto l'app, aggiornato allo ZIP [1.8](https://github.com/RodZill4/material-maker/releases/tag/1.8), riaperto e rimosso. **Dati veri:** nel guest ho aperto una copia di uno degli esempi dell'app (`examples\lava.ptex`, nome `prova.ptex`) nella finestra vera e premuto Ctrl+S: l'app ha scritto il file (da 5.331 a 8.623 byte, la barra di stato dice «Project saved on …/prova.ptex») e ha scritto nel profilo `%APPDATA%\material_maker_2` le impostazioni `mm_config.ini` e l'elenco `recent_files.bin`. I tre file hanno lo stesso SHA-256 prima e dopo l'aggiornamento e dopo la rimozione (`PROOF_AFTER_UPDATE_SAME=True`, `PROOF_AFTER_REMOVE_SAME=True`). La 1.8 apre `prova.ptex` e mostra lo stesso materiale ([dopo](material-maker/data-new.png), da confrontare con [prima](material-maker/data-old.png)); `prova.ptex` e `recent_files.bin` restano uguali anche dopo la riapertura, `mm_config.ini` cambia perché l'app lo riscrive alla chiusura. All'uscita l'app chiede «Quit Material Maker?» e il passo preme OK, così l'app scrive il suo profilo (chiusa a forza, non lo scriveva: è il motivo per cui il ciclo della #357 non vedeva il profilo). Catture: [aperta 1.7](material-maker/open-old.png) · [1.7 col materiale](material-maker/data-old.png) · [aperta 1.8](material-maker/open-new.png) · [1.8 col materiale](material-maker/data-new.png). L'editor gira a 4–5 FPS nella VM. Dopo la rimozione resta una cartella con `doc\_sources` vuote: è la [#354](https://github.com/pampa-stack/shiftanything/issues/354), vedi sotto.

## Godot Engine 4.7.1 → 4.7.2: passato

Il motore ha installato lo ZIP standard x64 [4.7.1](https://github.com/godotengine/godot-builds/releases/tag/4.7.1-stable), aperto il gestore progetti, aggiornato allo ZIP [4.7.2](https://github.com/godotengine/godot-builds/releases/tag/4.7.2-stable), riaperto e rimosso. **Dati veri:** il progetto di prova (un `project.godot` minimo e due script) è nostro; l'editor 4.7.1, lanciato senza finestra con uno script, ha salvato la scena `main.tscn` (`SAVE_ERR=0`, 145 byte) e importato il progetto (cartella `.godot`); aprendo l'editor con la finestra ha scritto le impostazioni `editor_settings-4.7.tres` e `projects.cfg` nel profilo `%APPDATA%\Godot`. I cinque file proposti hanno lo stesso SHA-256 dopo l'aggiornamento, dopo la riapertura e dopo la rimozione. L'editor 4.7.2 carica la scena (`ROOT=Radice CHILD=Figlio`) e la finestra del progetto la mostra nel pannello dei file con `4.7.2.stable` nella barra in basso ([prima](godot-engine/data-old.png) · [dopo](godot-engine/data-new.png)). Le catture del gestore progetti ([1](godot-engine/open-old.png) · [2](godot-engine/open-new.png)) non mostrano la versione nella parte visibile e sono uguali: la versione si legge nel log. La cache delle ombre `.godot\shader_cache` si rifà con la nuova versione, come previsto, e non è nell'elenco.

## Kopia 0.23.0 → 0.23.1: passato, con un limite

Il motore ha installato lo ZIP KopiaUI [0.23.0](https://github.com/kopia/kopia/releases/tag/v0.23.0) **nel percorso normale `%LOCALAPPDATA%\ShiftAnything\apps\kopia`** (la #357 lo aveva provato in un percorso portatile), aperto, aggiornato a [0.23.1](https://github.com/kopia/kopia/releases/tag/v0.23.1), riaperto e rimosso. **Dati veri:** il `kopia.exe` dentro l'app (`resources\server\kopia.exe`) ha creato un archivio vero in una cartella nostra e una istantanea di una cartella con un file; ha scritto la configurazione `%APPDATA%\kopia\repository.config`. I 12 file (configurazione e file dell'archivio) hanno lo stesso SHA-256 dopo l'aggiornamento, dopo la riapertura e dopo la rimozione. Con il `kopia.exe` della 0.23.1: `repository status` legge l'archivio, `snapshot list` mostra l'istantanea e `restore` la ripristina uguale all'originale (`RESTORED_SAME_AS_SOURCE=True`). La password dell'archivio è un valore casuale generato nel guest, non compare nei log. Il log mostra anche il server `kopia.exe`, figlio dell'app, attivo con la 0.23.1 (`KOPIA_SERVER_PROCESSES=1`). **Limite:** con un archivio collegato KopiaUI resta nel vassoio e non apre nessuna finestra, nemmeno rilanciandola o avviandola con un profilo vuoto (il log lo mostra: `NO_WINDOW`); quindi manca la cattura della finestra della 0.23.1. La riapertura è provata dai processi `KopiaUI` 0.23.1 (FileVersion `0.23.1`, ProductVersion `0.23.1.0`) e dal server attivo; la finestra della 0.23.0 è letta ([prima](kopia/open-old.png)), prima di creare l'archivio. Nella #357 la finestra nuova si vedeva perché non c'era nessun archivio.

## Cutter 2.4.1 → 2.5.0: ciclo passato, scheda tolta per Windows

Il motore ha installato lo ZIP [2.4.1](https://github.com/rizinorg/cutter/releases/tag/v2.4.1), aperto Cutter (finestra «Open File»), aggiornato allo ZIP [2.5.0](https://github.com/rizinorg/cutter/releases/tag/v2.5.0), riaperto e rimosso. **Dati veri:** il `rizin.exe` che sta nell'app ha analizzato un programma (copia di `find.exe` di Windows) e salvato il progetto `prova.rzdb` (971.266 byte, una funzione, `entry0`). Il file ha lo stesso SHA-256 prima e dopo l'aggiornamento e dopo la riapertura; il `rizin.exe` della 2.5.0 apre il progetto con `-p` e elenca la stessa funzione (`FUNCTIONS_LISTED_BY_NEW_RIZIN=1 SAME_AS_BEFORE=True`). Anche le impostazioni di Cutter (`%APPDATA%\rizin\cutter.ini`) restano uguali fino alla riapertura. La finestra di Cutter non carica il progetto (non l'ho pilotata): è la finestra «Open File» in entrambe le versioni ([prima](cutter/open-old.png) · [dopo](cutter/open-new.png)). Gli eseguibili di Cutter non dichiarano né FileVersion né ProductVersion (colonne vuote nei log): la versione rilevata viene dalla ricevuta del launcher.

**Perché la scheda torna «non verificata» per Windows.** La regola del censimento (la stessa applicata a Upscayl e Restic Browser nei cicli C) è confrontare lo SHA-256 con `SHA256SUMS` o con il digest che la release pubblica. La pagina della release 2.4.1 non pubblica né l'uno né l'altro per lo ZIP Windows: il valore di `7156882b…` è una misura mia, uguale su host e VM, ma senza una fonte indipendente (una ricevuta con quel valore sarebbe circolare). Il ciclo però parte da una versione precedente, quindi non c'è un ciclo con tutti i digest confrontati. Ho tolto Cutter per Windows dal codice e dall'elenco delle verificate; la scheda macOS non cambia. **Rimetterla:** basta una versione precedente della release con digest pubblicato, o una fonte upstream per il 2.4.1; con quella si rimettono le due righe tolte in `release.rs`, la regola in `platform.rs` e la riga in `verified-platforms.json`. Nota fuori da questo ticket: anche il `.dmg` macOS di Cutter 2.4.1 non ha digest sulla pagina.

## I minori

- **ProductVersion nei log.** La tabella dei processi (`Procs`) ora stampa FileVersion e ProductVersion: Material Maker `1.7.0.0` e `1.8.0.0`, Kopia `0.23.0.0` e `0.23.1.0`, Godot `4.7.1.stable.official` e `4.7.2.stable.official`; Cutter non ne espone.
- **Cutter con le versioni della ricetta:** i cicli usano esattamente `v2.4.1` e `v2.5.0`, le versioni della ricetta. La ricetta Windows poi è stata tolta (sopra).
- **Kopia nel percorso normale:** fatto, vedi sopra (`APP_DIR=C:\Users\Administrator\AppData\Local\ShiftAnything\apps\kopia` nel log).

## Problemi trovati

- La rimozione dopo un aggiornamento lascia cartelle vuote (`doc\_sources` di Material Maker, `lib\cmake\rz_bp` di Cutter) e nei log si vede (`APP_DIR_PRESENT=True`, righe `LEFT`): [#354](https://github.com/pampa-stack/shiftanything/issues/354), con la PR [#384](https://github.com/pampa-stack/shiftanything/pull/384) aperta. Conseguenza: una nuova installazione sulla cartella vuota si ferma con «occupied»: [#388](https://github.com/pampa-stack/shiftanything/issues/388). Prima del ciclo ho tolto a mano le due cartelle vuote lasciate dai cicli della #357 (percorso esatto, zero file dentro). Kopia e Godot non lasciano niente.

## Strumenti

In [strumenti](strumenti): `c363common.ps1` (passi comuni, parte da quello dei cicli C: finestra, cattura dal guest, `Proof`/`CompareProof` per i file dell'app, `Run` per gli strumenti dell'app), `make-jobs.py` (i job r/a/b/c/x di un'app), `cycle.sh` (un ciclo nel relay), `dati/<app>.ps1` (cosa scrive l'app e come si usa), `apps/<app>.json` (versioni, byte, SHA-256), `media-provenance.py`. Il verificatore si compila nella VM con lo stesso `build-job.ps1` dei cicli C (`cicli-windows-c-026/strumenti`) da un archivio del commit; i cicli di questa cartella sono girati sul commit del ramo con la modifica del verificatore.

## Limiti

Il disegno OpenGL nella VM è lento (3–5 FPS in Material Maker). Il launcher 0.26.0 era installato e in primo piano durante i cicli. Le funzioni delle app oltre quanto descritto non sono provate (non ho aperto progetti di Cutter, non ho collegato Kopia a un archivio remoto, non ho esportato materiali). Le catture sono state rilette a mano; il controllo automatico delle catture (`tools/controllo_catture.py`) è nella verifica della PR.
