# Cicli Windows C (0.26)

Cicli sulla VM Windows A (Windows 11 x64, Administrator, relay locale; la VM B è del lotto B) delle candidate MSI e ZIP del [censimento](candidate.md). I setup `.exe` restano fuori finché il launcher non ha una ricetta per installarli.

**Esito: 9 provate, 0 verificate, 9 non contate** ([elenco](non-verificate/README.md)). Windows x64 resta a 108. I cicli di **Upscayl** (2.11.5 → 2.15.0) e **Restic Browser** (0.3.2 → 0.3.3) passano tecnicamente, anche ripetuti sul codice finale, ma non sono contati: per quattro dei loro cinque pacchetti non esiste una fonte upstream del digest (vedi sotto). Le altre sette sono escluse per motivi di funzionamento. L'obiettivo di 10 non è raggiunto: le altre candidate MSI/ZIP si fermano prima di aprirsi, e il grosso del censimento (59 setup `.exe`, 31 `.exe` di tipo da accertare) richiede prima una ricetta per i setup.

| App | Versioni | Esito |
|---|---|---|
| [Upscayl](upscayl/cycle.log) | 2.11.5 → 2.15.0 (ZIP) | ciclo passato, non contata: nessun digest upstream |
| [Restic Browser](restic-browser/cycle.log) | 0.3.2 → 0.3.3 (ZIP) | ciclo passato, non contata: nessun digest upstream per 0.3.2 |
| Nuclear, GanttProject, HandBrake, FamiStudio, Sioyek, eSearch, DBeaver Community | | [escluse](non-verificate/README.md) |

## Il digest: fonte upstream

La regola è confrontare il SHA-256 di ogni pacchetto con `SHA256SUMS` o con il digest che la release pubblica. Ho riletto le pagine delle release: **Restic Browser 0.3.3** ha il digest sulla pagina (`1a5315992e58…`, uguale alla misura). **Upscayl 2.11.5 e 2.15.0 e Restic Browser 0.3.2** non hanno né digest né `SHA256SUMS` (Upscayl pubblica `latest.yml` di electron-builder, che elenca solo il setup `.exe`, non lo ZIP). I loro valori sono misure fatte da me su host e VM, uguali tra loro ma senza una fonte upstream indipendente: una ricevuta con quel valore sarebbe circolare (i file release dei job, `strumenti/make-jobs.py`, riportano lo stesso hash della ricevuta, perché servono solo a far leggere al motore il pacchetto giusto). Per questo i due cicli non sono contati e la tabella ZIP è vuota: l'infrastruttura (`windows_zips.rs`) resta per le prossime app con un digest pubblicato.

## Spazio liberato nella VM A

Prima di cominciare il disco `C:` della VM aveva 1,48 GB liberi. Con l'autorizzazione del MAIN ho cancellato, per percorso esatto e senza glob, solo ciò che avevano messo i cicli precedenti e il lavoro di release (elenco in questo file; la rimozione è registrata dalla VM con le dimensioni):

| Cosa | GB |
|---|---|
| Cartelle di build NSIS della 0.25 (3) e della 0.26 (2): `C:\sq\nsis025-deb9691a-20261207214120`, `…214247`, `…214414`, `C:\sq\nsis026-72ad5684-20261208051553`, `C:\sq\nsis026b-a13ec7cf-20261208060217` | 8,84 |
| Cartelle di preparazione dell'aggiornamento 0.26 e prova 0.25: `C:\sq\upd026-20261208062419`, `…062458`, `…062641`, `C:\sq\rel025-proof` | 0,19 |
| Archivi sorgente già usati dai cicli A, copiati dal relay: 8 file `base*.tar.gz` in `C:\sq\ct026-third`, `base.tar.gz` in `C:\sq\ct026-second`, `a-base.tar`, `duplicati-base.tar`, `main.tar`, `main.tar.gz` in `C:\sq\ct025` | 1,56 |
| Pacchetti MSI dei cicli A già chiusi in `C:\sq\ct025`: KeePassXC 2.7.12, ksnip 1.10.0, Transmission 4.1.3 | 0,07 |

Liberati in tutto **10,09 GB**; dopo la pulizia `C:` ha **11,58 GB** liberi. Non ho toccato cartelle di sistema, altri profili, il launcher 0.26.0 installato, né `C:\sq\target`, `C:\sq\w50` e le cartelle `*-probe`. Sull'host, le copie `c026-*` in `relay/files` si tolgono quando il ciclo relativo è chiuso; ogni ciclo cancella il proprio pacchetto nella VM alla fine.


## Cosa è cambiato nel codice

Gli ZIP portabili erano una funzione per app in quattro punti (`release.rs`, `platform.rs`, `install.rs`, `portable.rs`). Ora c'è una tabella (vuota: nessuna app è contata), [`crates/core/src/windows_zips.rs`](../../../crates/core/src/windows_zips.rs): per app repository, se l'eseguibile dichiara la versione con uno `.0` finale (`2.15.0.0`) e il nome dell'eseguibile se non è `<id>.exe`, più le ricevute (nome, byte, SHA-256) di ogni versione provata. Il percorso è lo stesso degli MSI: l'asset si sceglie solo se coincide con una ricevuta, e il legame fra tag e artefatto vale in installazione. Un'app nuova è una riga della tabella e due ricevute; `strumenti/add-zip-app.py` le scrive. Il test `table_windows_zips_require_the_reviewed_bytes_and_x64` scorre la tabella (oggi vuota) e controlla versioni ricevute, solo x64 e byte cambiati rifiutati. Il verificatore `verify_windows_msi` ora prova anche gli ZIP della tabella.

## Come sono fatti i cicli

Per ogni app: installa la versione precedente, apri, aggiorna alla nuova, riapri, rimuovi, tramite il motore del launcher (`NativeBackend`) compilato nella VM dal codice della punta `13aaed2b` (il ramo con `origin/main` unito: il verificatore è stato ricostruito da quel codice e i due cicli ripetuti dopo l'unione; i giri esplorativi con codice precedente non sono qui). Ogni passo termina con errore se il motore rifiuta. Le catture sono della sola finestra dell'app, fatte dal guest (`CopyFromScreen`) e lette una a una; la finestra dell'app viene portata in primo piano per la cattura (il launcher 0.26.0 era in primo piano e la copriva), senza toccare il launcher.

**Dati veri dell'app (regola #363).** L'app stessa crea i suoi file aprendosi la prima volta (non un file nostro): Upscayl 37 file in `%APPDATA%\Upscayl` (impostazioni, `Preferences`, `Local State`, `databases\Databases.db`, cache), Restic Browser 145 in `%APPDATA%\org.restic.browser` e `%LOCALAPPDATA%\org.restic.browser` (`.window-state`, `logs\App.log`, profilo WebView2). Il log registra nome, byte e SHA-256 di ciascuno dopo la prima apertura, dopo l'aggiornamento (prima di riaprire) e dopo la rimozione: dopo l'aggiornamento l'elenco è **identico** (`DATA_AFTER_UPDATE_SAME=True`) e dopo la rimozione l'app lascia i suoi dati dove li ha messi (`DATA_AFTER_REMOVE_SAME=True`). Dopo la riapertura della versione nuova alcuni file cambiano (`DATA_AFTER_REOPEN_SAME=False`: cache, database, log che l'app riscrive): non è un'affermazione sulla conservazione, che si legge dal confronto prima della riapertura. I file sono un'istantanea di ciò che l'app scrive nei suoi profili, non una prova che tutte le funzioni leggano ancora i dati vecchi.

**Misure.** Il verificatore stampa `VERIFIED` con byte e SHA-256 misurati sul file scaricato nella VM. Restic Browser 0.3.3 ha il digest sulla pagina della release (`1a531599…`, uguale); per gli altri quattro il valore è la misura fatta sull'host con `curl` e `sha256sum`, uguale a quella della VM, senza una fonte upstream. Upscayl 2.11.5 `48733847…` (266.427.610 byte), 2.15.0 `6aa2f137…` (304.247.780), Restic Browser 0.3.2 `62603e46…` (2.623.106), 0.3.3 `1a531599…` (4.137.452).

## Upscayl: ciclo passato, non contata

Il motore ha installato lo ZIP Windows x64 [2.11.5](https://github.com/upscayl/upscayl/releases/tag/v2.11.5), aperto Upscayl, aggiornato a [2.15.0](https://github.com/upscayl/upscayl/releases/tag/v2.15.0), riaperto e rimosso l'app. Prima cattura: la finestra principale con la versione 2.11.5; dopo l'aggiornamento: la schermata di benvenuto di 2.15.0 sopra la finestra principale, con la versione 2.15.0. L'eseguibile dichiara `2.11.5.0` e `2.15.0.0`: per questo la tabella ha il flag dello `.0`. Non è stata elaborata nessuna immagine. Licenza della scheda: AGPL-3.0; il sorgente non è stato letto. [Prima](upscayl/open-old.png) · [Dopo](upscayl/open-new.png) · [Log](upscayl/cycle.log).

## Restic Browser: ciclo passato, non contata

Il motore ha installato lo ZIP Windows x64 [0.3.2](https://github.com/emuell/restic-browser/releases/tag/v0.3.2), aperto l'app, aggiornato a [0.3.3](https://github.com/emuell/restic-browser/releases/tag/v0.3.3), riaperto e rimosso l'app. Nella VM manca il programma `restic`: l'app mostra il suo avviso «Restic Binary Missing», visibile nella prima cattura. Nella seconda ho confermato l'avviso con un clic su OK e annullato la finestra di scelta di `restic` che ne segue, così da leggere la finestra principale; non è stato aperto nessun archivio, quindi le funzioni oltre l'apertura non sono provate. La versione 0.3.3 non compare nell'interfaccia: la prova è il log (`VERIFIED … v0.3.3`) e il confronto del pacchetto. Licenza della scheda: MIT. [Prima](restic-browser/open-old.png) · [Dopo](restic-browser/open-new.png) · [Log](restic-browser/cycle.log).

## Strumenti

In [strumenti](strumenti): `c026common.ps1` (passi comuni: verificatore, finestra, cattura dal guest, dati dell'app), `make-jobs.py` (i job a/b/c e i file release di un'app), `cycle.sh` (un ciclo nel relay), `build-job.ps1` (compila il verificatore nella VM), `add-zip-app.py` (riga e ricevute nella tabella) e le configurazioni in `apps/`.

## Limiti

Nella VM non ci sono .NET né `restic`, e il disegno OpenGL non compare: le app che li richiedono sono escluse. Il launcher 0.26.0 era installato e in primo piano durante i cicli. Le funzioni delle app oltre l'apertura non sono provate.
