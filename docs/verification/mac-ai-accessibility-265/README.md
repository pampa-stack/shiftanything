# I controlli AI e l’albero AX su Mac — #265

7 dicembre 2026, Air assegnato dal MAIN, macOS26.6.2 arm64, WebKit21624.
Build Tauri main8d087c7e, poi eaff9cd1 (AI invariata), 4job; nessuna immagine.
Il difetto resta aperto. Nessuna correzione del prodotto in questa PR.
La causa precisa non è stata isolata: i risultati non provano un bug generale di WebKit.

| Funzione / confronto | Esito |
| --- | --- |
| Catalogo prima del modal, foreground | AX dal primo window raggiunge il limite3000nodi del probe |
| AI → Installa superpowers | FAIL: 11nodi, AXWebArea senza figli anche foreground; main-modal-root.txt |
| Risalita dal controllo focalizzato | Legge54nodi, compresi43del modal; main-modal-focus.txt |
| Chiudi modal | Ripristina la lettura del catalogo, osservazione annotata; output integrale3000nodi non incluso |
| DOM durante il difetto | Un solo dialogo modal, focusINPUT, nonhidden/displayblock; dom-state.txt |
| role dialog e aria-modal true espliciti | FAIL identico; explicit-aria-root.txt; variante scartata |
| focused true nel builder prima dell’avvio | FAIL identico; start-focused-root.txt; variante scartata |
| Riappendi il dialogo al body prima di showModal | FAIL identico; reappend-root.txt; variante scartata |
| Avvio diretto child senza processo wrapper | FAIL identico; direct-child-root.txt; ambiente privato e marker propri |
| incognito false, sempre HOME/directory webview private | FAIL identico; persistent-root.txt; variante scartata |
| WKWebView propria, markup/CSS del dialogo | PASS dopo la prima query AX, che inizializza il supporto WebKit |
| WK propria, tutta la pagina/script e backend simulato | PASS54nodi anche aprendo il modal tramite AXPress |
| Stessa pagina mock, NSView contenitore1440x900 e schema tauri locale | PASS54nodi; wk-mocked-root.txt |

Il controllo WK usa esclusivamente codice della nostra pagina e dati sintetici per
le risposte Rust. Non prova installazioni, backend reale o VoiceOver. Varianti
minime con dialogo creato in ritardo, inizialmente chiuso o seguito da altri dialoghi
chiusi hanno mantenuto i figli AX. Queste prove escludono solo quelle configurazioni;
non rendono equivalente l’harness Swift all’app Tauri. Le ricevute degli altri
confronti minimi sono rimaste nella cartella di prova, da eliminare, non in questa PR.

Il probe incluso legge soltanto AXWindows/AXChildren e metadati AX; non preme,
non focalizza, non richiede permessi e non cattura immagini. Il probe interattivo
separato usato per i click era limitato ai nostri eseguibili nel worktree Air.
La risalita dal focus è una via di lettura alternativa, non una correzione della UI.
La diagnostica DOM temporanea ha riutilizzato record_visual_metrics: qui sono
conservate soltanto le stringhe, non le coordinate fittizie di quel canale.
Nessuna di queste modifiche diagnostiche resta nei file del prodotto.

Limiti e tentativi esclusi: focus via helper su un bottone non era supportato dal
probe, non è un difetto del prodotto. Un tentativo AXFocused sulla finestra ha
restituito errore AppleScript e una lettura transitoria autoreferenziale, esclusa.
Un secondo avvio sul profilo già esistente è stato rifiutato, nessuna nuova app.
Il primo harness minimale è stato avviato erroneamente senza HOME privata;
fermato subito e ripetuto in bundle con filtro permessi pulito, HOME/CFFIXED private
e WKDataStore.nonPersistent. Possibile cache fuori profilo senza baseline,
non verificabile e non rimossa fuori worktree; MAIN informato.

Il ticket [WebKit302351](https://bugs.webkit.org/show_bug.cgi?id=302351) descrive
problemi del cursore VoiceOver nei dialoghi su macOS26; qui non abbiamo attivato
VoiceOver e il sintomo misurato è diverso. È un riferimento per proseguire,
non una causa stabilita. La [documentazione WebKit](https://webkit.org/blog/12209/introducing-the-dialog-element/)
assegna già al dialogo nativo ruolo e modalità: ARIA duplicata non ha risolto questa prova.

Sono stati compilati ed eseguiti i confronti sopra. Nessun test automatico o
controllo visuale viene dichiarato passato da queste letture AX. La PR aggiunge
soltanto referti a testo; il codice speculativo è stato ripristinato.
