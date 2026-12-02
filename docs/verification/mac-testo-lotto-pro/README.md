# Lotto Mac a testo sul MacBook Pro: quattro app in più su Apple Silicon

Prove del 29 novembre 2026 sul MacBook Pro (macOS 26.4, Apple Silicon, Gatekeeper attivo), solo a testo: nessuna cattura dello schermo, nessuna immagine nel repo. L'Air non c'è più, quindi i cicli girano sul Pro, un Mac usato ogni giorno da una persona: solo in background, dopo almeno 5 minuti senza tastiera né mouse (`HIDIdleTime`), con ogni app di prova chiusa e tolta appena letto il suo stato.

## Come si prova

Strumento: [lotto-cycle.rs](lotto-cycle.rs) e [run.sh](run.sh), copiati da quelli di [mac-testo-105-104](../mac-testo-105-104) con queste differenze:

- La cartella di prova è dentro il worktree del lavoro (`.prova/proof`, fuori dal repo): profilo usa e getta con `HOME`, `CFFIXED_USER_HOME`, cartella dei dati del launcher, `Applications`, Cestino e un Keychain vuoto creato nel profilo e scelto come predefinito solo per le preferenze del profilo. Il Keychain predefinito e l'elenco dei Keychain della persona sono letti prima di tutto, ricontrollati subito dopo aver creato quello del profilo (il ciclo si ferma se sono cambiati) e ancora all'uscita, dove verrebbero rimessi com'erano.
- Lo script parte solo con almeno 300 secondi di inattività e lo ricontrolla prima di aprire l'app; se la persona torna al Mac si ferma senza aprire niente.
- Al posto della cattura scrive i processi avviati dal bundle e il testo della finestra letto dall'albero di accessibilità con `orca computer list-windows` e `get-app-state --no-screenshot`.
- Controllo a testo del bundle dopo installazione e aggiornamento: architetture (`lipo`), firma (`codesign --verify --deep --strict`), squadra del produttore, Gatekeeper (`spctl`), versione.
- A ogni uscita dello script, anche dopo un errore: nessun processo rimasto, profilo cancellato, e nessun nome nuovo al primo livello (mai il contenuto) in `~/Library` (Preferences, Application Support, Caches, Containers, Group Containers, Saved Application State, HTTPStorages, Logs, WebKit, LaunchAgents, Cookies), in `~` e in `/Applications` rispetto a prima. Non si vedono file aggiunti dentro cartelle che c'erano già (per esempio i rapporti di crash), file già esistenti modificati, la registrazione dell'app in LaunchServices né le righe del TCC. Lo script lo controlla da solo da Locally Uncensored in poi (riga `PASS NOTHING LEFT OUTSIDE THE PROFILE` nel suo log; nella versione finale dello script `PASS NO NEW NAME OUTSIDE THE PROFILE`); per Geany, fre:ac e Jitsi Meet il confronto è stato fatto a mano subito dopo il ciclo. fre:ac e Jitsi Meet hanno lasciato fuori dal profilo i resti descritti sotto, tolti a mano.
- Filtro prima dell'apertura (dopo Atomic Chat, sotto): [permission-keys.sh](permission-keys.sh) legge l'Info.plist dell'app e di ogni bundle che contiene, le autorizzazioni firmate, le estensioni di sistema, gli elementi di login e gli helper privilegiati del bundle installato, e l'app non si apre se trova una chiave di permesso del suo elenco (eventi Apple, accessibilità, schermo, microfono, fotocamera, cattura audio, rete locale, Bluetooth, posizione, contatti, calendari, promemoria, foto, cartelle Scrivania, Documenti e Download, volumi, monitoraggio dell'input, riconoscimento vocale, estensioni di sistema e di rete, App Sandbox), anche se l'app la usa solo più avanti. L'elenco è nel file: una chiave che non c'è non viene vista. Test: [permission-keys-test.sh](permission-keys-test.sh) su bundle finti, 1 pulito aperto e 8 rifiutati. Dopo l'apertura lo script controlla anche che UserNotificationCenter, SecurityAgent e universalAccessAuthWarn non abbiano finestre, e si ferma se non riesce a leggerle; se ne trova una non risponde, chiude l'app e si ferma.
- Richieste di permesso: dal registro di sistema (`log show`, sottosistema `com.apple.TCC`) lo script elenca i servizi che l'app ha chiesto dopo l'apertura, distinguendo il controllo silenzioso (`preflight`) dalla richiesta, e si ferma se il sistema ha mostrato una finestra di permesso, se il registro non si legge o se non contiene nessuna riga dell'app. A nessuna richiesta si risponde. Il registro arriva fino a pochi secondi dopo l'apertura: una richiesta più tardiva (come quella di Atomic Chat, 11 secondi dopo) può sfuggire, per questo c'è il filtro prima dell'apertura.
- Le prime righe `PASS OFFICIAL` di ogni log confrontano la lista delle versioni messa nella cache del profilo con lo stesso file da cui è stata scritta: dicono solo che il launcher legge quella lista. La prova sul file vero è l'installazione e l'aggiornamento (origine GitHub, dimensione e SHA-256 del DMG scaricato uguali alla ricevuta nel codice).
- I log non vengono tutti dalla versione finale di [run.sh](run.sh), che è cresciuta durante il lotto: Geany e fre:ac dal primo script (niente righe `ARCHS` e `TCC`), Jitsi Meet con il controllo TCC senza la distinzione `preflight`, Locally Uncensored con il confronto automatico dei nomi. Nessuno ha il filtro dei permessi: con lo script finale Jitsi Meet e Locally Uncensored si fermerebbero a `FAIL permission keys` prima dell'apertura.

Il ciclo per ogni app: lista delle versioni (le due release ufficiali messe nella cache del profilo), installa la precedente, controllo normale degli aggiornamenti (`CheckForUpdates`, nessuna versione scelta), aggiorna, apre, legge la finestra, chiude, rimuove nel Cestino del profilo; il file di dati sintetici resta uguale dall'inizio alla fine. Il motore confronta dimensione e SHA-256 di ogni DMG scaricato con la ricevuta della ricetta (`reviewed_assets` in `crates/core/src/release.rs`), scritta dal digest di GitHub quando c'è o da uno scaricamento a parte.

## App verificate

| App | Passi | Firma | Esito |
|---|---|---|---|
| Geany | 2.0.0 → controllo normale → 2.1.0 | Developer ID `SJQ2ZZ5SLU` (Jiri Techet), notarizzata, arm64 (dalla prova di firma; nel log `lipo -verify_arch arm64`) | DMG di 28.263.619 e 29.839.998 byte con SHA-256 uguali alle ricevute; finestra «senza_nome - Geany» aperta in 2.1; rimossa. [Log](geany/cycle.log) |
| fre:ac | 1.1.6 → controllo normale → 1.1.7 | Developer ID `EY3MGX8Y96` (Robert Kausch), notarizzata, universale (arm64 e x86_64, dalla prova di firma; nel log il controllo è `lipo -verify_arch arm64`) | DMG `macos11` di 30.477.632 e 30.827.211 byte con SHA-256 uguali alle ricevute; finestre «fre:ac - free audio converter v1.1.7» e «Suggerimenti» aperte; rimossa. Ha creato due cartelle vuote fuori dal profilo (`~/Library/Preferences/freac`, `~/Library/Caches/freac`), tolte dopo il ciclo. [Log](freac/cycle.log) |
| Jitsi Meet | 2026.8.0 → controllo normale → 2026.10.0 | Developer ID `FC967L3QRG` (8x8), notarizzata, universale | DMG di 219.563.606 e 227.227.387 byte con SHA-256 uguali alle ricevute; finestra «Jitsi Meet» aperta; nessuna finestra di permesso: il registro TCC del log elenca accessibilità, ascolto degli eventi, registrazione schermo e DeveloperTool senza nessuna finestra (lo script di quel ciclo non distingueva ancora i controlli silenziosi); microfono e fotocamera solo in una chiamata, mai aperta. Ha scritto `~/Library/Preferences/org.jitsi.jitsi-meet.plist` fuori dal profilo (tre impostazioni di avvio), tolto dopo il ciclo. [Log](jitsi-meet/cycle.log) |
| Locally Uncensored | 3.1.2 → controllo normale → 3.1.3 | Developer ID `LYJNXS4YGD` (David Drobnitza), notarizzata, arm64 | DMG di 33.050.189 e 34.061.898 byte con SHA-256 uguali alle ricevute; finestra «LU» con «LU by LU Labs» e il pulsante «Get Started»; nessuna finestra di permesso (solo controlli silenziosi, microfono compreso); niente fuori dal profilo; rimossa. [Log](locally-uncensored/cycle.log) |

Jitsi Meet (microfono e fotocamera) e Locally Uncensored (microfono) hanno chiavi di permesso nell'Info.plist: sono state verificate prima del filtro descritto sopra, all'avvio non hanno mostrato nessuna finestra di permesso e la regia ha deciso di tenerle; con il filtro di oggi non verrebbero aperte.

## Perché 4 e non 10

Il lotto voleva 10 app. Le schede candidate sono tutte quelle del catalogo (`crates/core/curated.json`) per il desktop, con oltre 1.000 stelle e non ancora verificate su Mac Apple Silicon al commit `78c596be`: 171, una per riga con il motivo in [candidate-171.tsv](candidate-171.tsv). Le 12 schede entrate nel catalogo dopo, con il ramo base, non sono state esaminate. Per ognuna si sono lette le ultime release stabili su GitHub; quelle con un DMG o uno zip per Mac sono state scaricate una alla volta nella cartella di prova, montate in sola lettura senza Finder e controllate a testo (firma, Gatekeeper, architetture, licenza nel DMG, chiavi di permesso), poi cancellate. Il ciclo vero è partito solo per quelle passate. Dopo il filtro dell'Info.plist la riserva è finita a 4.

| Motivo | Schede |
|---|---:|
| Nessun DMG o zip Mac nelle ultime release stabili su GitHub | 77 |
| Firma Developer ID assente, di sviluppo o rifiutata da Gatekeeper | 30 |
| Permessi di sistema per natura (accessibilità, schermo, rete o VPN, driver, estensioni), non scaricate | 23 |
| Più app nello stesso DMG, oppure un archivio dentro l'archivio | 8 |
| Una sola release stabile con pacchetto Mac, o solo pre-release | 7 |
| Verificate in questo lotto | 4 |
| Installer o PKG, non un bundle da copiare | 4 |
| Ultime release Mac del 2019-2021, non provate | 3 |
| DMG con licenza da accettare, che il launcher non monta (ticket della regia) | 3 |
| Pacchetto oltre 500 MB (tetto di 3 GB occupati sul Mac di prova) | 3 |
| Solo Intel (x86_64) in una delle due versioni | 3 |
| Chiavi di permesso (microfono, fotocamera) o App Sandbox, scartate dal filtro | 2 |
| Versione del bundle con suffisso di build (#141) | 1 |
| Nome del bundle diverso a ogni versione | 1 |
| L'ultima release del repo è un'altra edizione (Logseq DB) | 1 |
| Finestra di permesso dopo l'apertura | 1 |
| **Totale** | **171** |

Dettagli dei casi provati:

- Senza firma Developer ID valida o rifiutati da Gatekeeper: Dust3D, Nuclear, PeaZip, NotepadNext, Caesium (anche solo Intel), Drawpile, RapidRAW, Xournal++, nomacs, QOwnNotes, FontForge, Pixelorama, Synfig Studio, darktable, Filee, chaiNNer, LeoCAD, Mister Download Manager, Angry IP Scanner, DOSBox-X, Parabolic, Furnace, Mandelbulber (firma di sviluppo), LibreCAD, FamiStudio, Hydrogen, RSS Guard, Carla; Goxel 0.15.1 è firmata ma la 0.15.0 ha solo una firma di sviluppo; OpenHands dalla prova del 27 novembre.
- Solo Intel (x86_64) pur firmati: OpenRefine 3.10.1; GanttProject 3.2; Pencil2D 0.7.2 (la 0.7.1 è arm64: il ciclo si è fermato al controllo dell'architettura dopo l'aggiornamento).
- DMG con licenza da accettare all'apertura, che il launcher non monta (`hdiutil: attach canceled`): Money Manager Ex 1.9.3, PDFsam Basic 6.0.10 (ciclo fermato all'installazione); UltiMaker Cura 5.13.0 e 5.14.0 (licenza vista dalla prova con `hdiutil imageinfo`, nessun ciclo). Il launcher deve imparare a montarli: ticket aperto dalla regia.
- Versione del bundle con un suffisso di build (`2.5.0-HEAD-a6f6ad7`) che il controllo della versione rifiuta: Cutter, firmata e senza chiavi di permesso. La modifica è del launcher e va in una PR sua: [#141](https://github.com/pampa-stack/shiftanything/issues/141).
- Nome del bundle con la versione dentro (`MeshLab2025.07.app`), che il rilevamento con un nome fisso non ritrova dopo l'aggiornamento: MeshLab, firmata.
- Chiavi di permesso o App Sandbox, scartate dal filtro prima di qualsiasi ricetta: Bespoke Synth (microfono, fotocamera), Celestia (App Sandbox: il suo contenitore nascerebbe nella `~/Library` vera).
- Più app o archivi annidati: OpenRA (tre giochi nello stesso DMG), RawTherapee (DMG dentro lo zip), mpv (tar.gz dentro lo zip), Seamly2D (due DMG dentro lo zip), Restic Browser (tar dentro lo zip), Czkawka e Sioyek (nessun bundle `.app`), Nicotine+ (installer dentro lo zip).
- Atomic Chat 2.4.7 → 2.5.2: installazione e aggiornamento riusciti (firma `UT6WGPGTGR`, DMG uguali alle ricevute), ma dopo l'apertura ha chiesto di controllare «System Events» e macOS ha mostrato la finestra di permesso, che il controllo del registro TCC non ha visto in tempo. Su indicazione della regia è stato premuto «Non consentire» alle 21:24:32 senza risposta positiva: nel TCC dell'utente resta una riga `kTCCServiceAppleEvents` negata per `chat.atomic.app` (decisione della regia di lasciarla). Da qui nasce il filtro dell'Info.plist: Atomic Chat ha `NSAppleEventsUsageDescription` e oggi non verrebbe aperta. Non verificata.
