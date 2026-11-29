# Lotto Mac a testo sul MacBook Pro: dieci app in più su Apple Silicon

Prove del 29 novembre 2026 sul MacBook Pro (macOS 26.4, Apple Silicon, Gatekeeper attivo), solo a testo: nessuna cattura dello schermo, nessuna immagine nel repo. L'Air non c'è più, quindi i cicli girano sul Pro, che è il computer personale di Pampa: solo in background, dopo almeno 5 minuti senza tastiera né mouse (`HIDIdleTime`), con ogni app di prova chiusa e tolta appena letto il suo stato.

## Come si prova

Strumento: [lotto-cycle.rs](lotto-cycle.rs) e [run.sh](run.sh), copiati da quelli di [mac-testo-105-104](../mac-testo-105-104) con queste differenze:

- La cartella di prova è dentro il worktree del lavoro (`.prova/proof`, fuori dal repo): profilo usa e getta con `HOME`, `CFFIXED_USER_HOME`, cartella dei dati del launcher, `Applications`, Cestino e un Keychain vuoto creato nel profilo e scelto come predefinito solo per le preferenze del profilo. Il Keychain di Pampa resta quello di prima (controllato prima e dopo con `security default-keychain`).
- Lo script parte solo con almeno 300 secondi di inattività e lo ricontrolla prima di aprire l'app; se Pampa torna al Mac si ferma senza aprire niente.
- Al posto della cattura scrive i processi avviati dal bundle e il testo della finestra letto dall'albero di accessibilità con `orca computer list-windows` e `get-app-state --no-screenshot`.
- Controllo a testo del bundle dopo installazione e aggiornamento: architetture (`lipo`), firma (`codesign --verify --deep --strict`), squadra del produttore, Gatekeeper (`spctl`), versione.
- Dopo ogni ciclo: nessun processo rimasto, profilo cancellato, e l'elenco dei nomi (mai il contenuto) in `~/Library` (Preferences, Application Support, Caches, Containers, Group Containers, Saved Application State, HTTPStorages, Logs, WebKit, LaunchAgents, Cookies), in `~` e in `/Applications` uguale a quello di prima. Da Jitsi Meet in poi lo script lo controlla da solo (`LEFT OUTSIDE THE PROFILE` ferma il ciclo); fre:ac e Jitsi Meet hanno lasciato fuori dal profilo i resti descritti sotto, tolti a mano subito dopo.
- Filtro prima dell'apertura (dopo Atomic Chat, sotto): [permission-keys.sh](permission-keys.sh) legge l'Info.plist, le autorizzazioni firmate e le estensioni di sistema del bundle installato e l'app non si apre se ha una qualsiasi chiave di permesso che macOS potrebbe chiedere (eventi Apple, accessibilità, schermo, microfono, fotocamera, monitoraggio dell'input, riconoscimento vocale, estensioni di sistema e di rete), anche se l'app la usa solo più avanti. Test: [permission-keys-test.sh](permission-keys-test.sh) su bundle finti, 1 pulito aperto e 6 rifiutati. Dopo l'apertura lo script controlla anche che UserNotificationCenter, SecurityAgent e universalAccessAuthWarn non abbiano finestre; se ne trova una non risponde, chiude l'app e si ferma.
- Richieste di permesso: dal registro di sistema (`log show`, sottosistema `com.apple.TCC`) lo script elenca i servizi che l'app ha chiesto dopo l'apertura, distinguendo il controllo silenzioso (`preflight`) dalla richiesta, e si ferma se il sistema ha mostrato una finestra di permesso. A nessuna richiesta si risponde.

Il ciclo per ogni app: lista delle versioni (le due release ufficiali messe nella cache del profilo), installa la precedente, controllo normale degli aggiornamenti (`CheckForUpdates`, nessuna versione scelta), aggiorna, apre, legge la finestra, chiude, rimuove nel Cestino del profilo; il file di dati sintetici resta uguale dall'inizio alla fine. Il motore confronta dimensione e SHA-256 di ogni DMG scaricato con la ricevuta della ricetta (`reviewed_assets` in `crates/core/src/release.rs`), scritta dal digest di GitHub quando c'è o da uno scaricamento a parte.

## App verificate

| App | Passi | Firma | Esito |
|---|---|---|---|
| Geany | 2.0.0 → controllo normale → 2.1.0 | Developer ID `SJQ2ZZ5SLU` (Jiri Techet), notarizzata, arm64 | DMG di 28.263.619 e 29.839.998 byte con SHA-256 uguali alle ricevute; finestra «senza_nome - Geany» aperta in 2.1; rimossa. [Log](geany/cycle.log) |
| fre:ac | 1.1.6 → controllo normale → 1.1.7 | Developer ID `EY3MGX8Y96` (Robert Kausch), notarizzata, universale (arm64 e x86_64) | DMG `macos11` di 30.477.632 e 30.827.211 byte con SHA-256 uguali alle ricevute; finestre «fre:ac - free audio converter v1.1.7» e «Suggerimenti» aperte; rimossa. Ha creato due cartelle vuote fuori dal profilo (`~/Library/Preferences/freac`, `~/Library/Caches/freac`), tolte dopo il ciclo. [Log](freac/cycle.log) |
| Jitsi Meet | 2026.8.0 → controllo normale → 2026.10.0 | Developer ID `FC967L3QRG` (8x8), notarizzata, universale | DMG di 219.563.606 e 227.227.387 byte con SHA-256 uguali alle ricevute; finestra «Jitsi Meet» aperta; nessuna finestra di permesso: all'avvio chiede in silenzio (preflight) se ha accessibilità, registrazione schermo e ascolto degli eventi, senza mostrare richieste; microfono e fotocamera solo in una chiamata, mai aperta. Ha scritto `~/Library/Preferences/org.jitsi.jitsi-meet.plist` fuori dal profilo (tre impostazioni di avvio), tolto dopo il ciclo. [Log](jitsi-meet/cycle.log) |
| Locally Uncensored | 3.1.2 → controllo normale → 3.1.3 | Developer ID `LYJNXS4YGD` (David Drobnitza), notarizzata, arm64 | DMG di 33.050.189 e 34.061.898 byte con SHA-256 uguali alle ricevute; finestra «LU» con «LU by LU Labs» e il pulsante «Get Started»; nessuna finestra di permesso (solo controlli silenziosi, microfono compreso); niente fuori dal profilo; rimossa. [Log](locally-uncensored/cycle.log) |

## Candidati scartati

Prova di firma a testo sul DMG o sullo zip più recente (montato in sola lettura, senza Finder), prima di scrivere qualsiasi ricetta:

- Senza firma Developer ID valida o rifiutati da Gatekeeper: Dust3D, Nuclear, PeaZip, NotepadNext, Caesium (anche solo Intel), Drawpile, RapidRAW, Xournal++, nomacs, QOwnNotes, FontForge, Pixelorama, Synfig Studio, darktable, Filee, chaiNNer, LeoCAD.
- Solo Intel (x86_64) pur firmati: OpenRefine 3.10.1; Pencil2D 0.7.2 (la 0.7.1 è arm64: il ciclo si è fermato al controllo dell'architettura dopo l'aggiornamento).
- DMG con licenza da accettare all'apertura, che il launcher non monta (`hdiutil: attach canceled`): Money Manager Ex 1.9.3, PDFsam Basic 6.0.10.
- Versione del bundle con un suffisso di build (`2.5.0-HEAD-a6f6ad7`) che il controllo della versione rifiuta: Cutter.
- Atomic Chat 2.4.7 → 2.5.2: installazione e aggiornamento riusciti (firma `UT6WGPGTGR`, DMG uguali alle ricevute), ma dopo l'apertura ha chiesto di controllare «System Events» e macOS ha mostrato la finestra di permesso, che il controllo del registro TCC non ha visto in tempo. Su indicazione della regia è stato premuto «Non consentire» alle 21:24:32 senza risposta positiva: nel TCC dell'utente resta una riga `kTCCServiceAppleEvents` negata per `chat.atomic.app` (decisione della regia di lasciarla). Da qui nasce il filtro dell'Info.plist: Atomic Chat ha `NSAppleEventsUsageDescription` e oggi non verrebbe aperta. Non verificata.
