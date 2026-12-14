# Portachiavi privato nelle prove Mac da SSH — #280

7 dicembre 2026, Air assegnato dal MAIN, macOS26.6.2 arm64. Nessuna immagine.
Il metodo precedente non creava Library/Preferences e non dimostrava quale
portachiavi usasse un'app avviata da LaunchServices. Una CLI sbloccata in SSH
non dimostra che lo sia anche nella sessione grafica.

| Funzione | Esito e prova |
| --- | --- |
| Crea portachiavi di prova | PASS: percorso nel profilo marcato, rifiuta riuso e symlink |
| Password | Casuale 256bit, soltanto memoria, stdin di security-i e socket Unix600; mai argv/env/file/log |
| Preferenze isolate | PASS: Library/Preferences presente, default/lista user esattamente il portachiavi privato |
| Portachiavi personale | Default e lista reali letti prima/dopo e invariati; i nostri helper non leggono elementi, non scrivono né sbloccano portachiavi personali |
| Verifica CLI indipendente | PASS: Security.framework vede default privato sbloccato e lista effettiva privata+System.keychain di sistema |
| Avvio grafico senza broker | FAIL atteso: l'app propria via LaunchServices vede il portachiavi privato bloccato; nessun dialogo, interazione Security.framework disabilitata |
| Broker nella sessione grafica | PASS: app nostra senza chiavi permesso, sblocca solo il percorso privato; password ricevuta in memoria e buffer azzerato |
| Seconda app via LaunchServices | PASS: processo separato conferma default privato, lista privata+System, sblocco |
| Chiusura broker | PASS: EOF sul socket termina il processo; nessun broker rimasto |
| Koharu / Doop | PASS: due cicli completi con broker, ricevute sotto; nessun dialogo di sistema |

`./keychain-session.py <profilo-assoluto> -- <comando> [argomenti]` avvia il Python Apple con
`-B` e richiede il marker `.shift280-profile`. Chi invoca l'interprete esplicitamente deve usare
`/usr/bin/python3 -B keychain-session.py` perché Python può scrivere bytecode già durante l'avvio.
Prima del comando esegue entrambe le verifiche
Security.framework; il broker resta vivo solo durante la prova. I tre helper
compilati e `launch-probe.sh` devono essere nella cartella padre del profilo.
`run-air.sh`/`run-air-inner.sh` riprendono il ciclo precedente, aggiungendo questo
controllo; una finestra di sistema ferma la prova, senza alcuna risposta.

Su Mac, dalla radice del clone, eseguire i test mirati con:

```sh
/usr/bin/python3 -B docs/verification/mac-ssh-keychain-280/test_keychain_session.py
/usr/bin/python3 -B docs/verification/mac-ssh-keychain-280/test_proof_bytecode.py
/usr/bin/python3 -B docs/verification/mac-ssh-keychain-280/test_identity_entry_guard.py
/usr/bin/python3 -B docs/verification/cicli-mac-026/parte-4/test_native_tcc.py
```

I sorgenti sono nostri: AX e ciclo derivano dai nostri strumenti
`mac-testo-lotto-pro` e dal ramo cicli7dic; nessun sorgente delle app letto.
Le API SecKeychain sono deprecate da Apple: il compilatore lo segnala e non
nascondiamo le segnalazioni. Non è un cambiamento del prodotto distribuito.

Verifica iniziale: 6 test Python PASS, comprese password oscurata negli errori e
blocco dell’avvio se il processo Security.framework indipendente fallisce.
Cicli app, generatori e conteggi saranno dichiarati solo dopo l'esecuzione.

## Due cicli reali con il metodo corretto

| Funzione | Koharu | Doop desktop |
| --- | --- | --- |
| Versioni ufficiali | 0.116.3 / 0.117.0 dalla cache sintetica | desktop-v0.15.1 / desktop-v0.15.2 dalla cache sintetica |
| Installa precedente | PASS: DMG208934305 byte | PASS: DMG272215933 byte |
| Controllo normale | PASS: offre0.117.0, senza selezione manuale | PASS: offre desktop-v0.15.2, senza selezione manuale |
| Aggiorna | PASS: DMG208938776 byte, manifest0.117.0 | PASS: DMG272268008 byte, manifest0.15.2 |
| Digest | La ricevuta riporta il digest atteso, non il digest ricalcolato del file scaricato | La ricevuta riporta il digest atteso, non il digest ricalcolato del file scaricato |
| Firma / Gatekeeper | PASS entrambe: N5PLXFL6MK, notarizzata, arm64 | PASS entrambe: N29YR8ZK97, notarizzata, universal con arm64 |
| Info.plist ed entitlements | PASS: nessuna chiave bloccante in tutti i bundle, prima di Apri | PASS: nessuna chiave bloccante in tutti i bundle, prima di Apri |
| Apri | PASS: processo12255 e AXWindow Koharu | PASS: processo17799 e AXWindow doop, dopo un'attesa AX |
| Richieste di sistema | Nessuna finestra; 4 preflight TCC, prompted=none | Nessuna finestra; 6 preflight TCC, prompted=none |
| Chiudi | PASS: processi del bundle fermati prima di Rimuovi | PASS: processi del bundle fermati prima di Rimuovi |
| Rimuovi | PASS: manifest vuoto, Cestino privato, sentinella invariata | PASS: manifest vuoto, Cestino privato, sentinella invariata |
| Default e lista personali | PASS: invariati all'uscita | PASS: invariati all'uscita |
| Pulizia profilo | PASS: profilo tolto dal trap | PASS: profilo tolto dal trap |

[Ricevuta Koharu](koharu-air-cycle.txt), [ricevuta Doop](doop-air-cycle.txt),
[pacchetti Koharu](koharu.tsv), [pacchetti Doop](doop.tsv), [repos](repos.tsv).
I byte sono quelli trasferiti dal motore; PASS OFFICIAL verifica i metadati
attesi. Il motore termina installazione e aggiornamento, ma il log non stampa
il digest ricalcolato: questa ricevuta specifica manca. Nessuna API GitHub
interrogata per elencare le versioni: cache di due release ufficiali già lette.

L'AX contiene titolo e cornice della finestra: non prova la resa visiva né le
funzioni interne delle due app. Il profilo HOME non è una sandbox del sistema:
il confronto esterno vede soltanto nuovi nomi al primo livello, non modifiche
in cartelle già esistenti o stato di LaunchServices/TCC. Non abbiamo tracciato
tutte le chiamate Keychain delle app; i processi indipendenti provano default,
lista e stato del portachiavi nella stessa sessione grafica. Doop è AGPL3:
nessun suo sorgente letto, soltanto metadati e comportamento osservato.

La base main8d087c7e ha173 Mac; queste due qualifiche portano il ramo a175.
SoloMD è nella PR278 separata: dopo entrambi i merge il totale previsto è176.
DashBeam resta esclusa (#276). Riferimenti: #277, #279, #280.

Verifiche: [ricevute comandi](verifiche.txt), core417+2 PASS/1 ignorato feed
preesistente, Python48+6 PASS, fmt/clippy/generatori/Bash PASS. Nessuna pagina
toccata, nessun export frontend necessario. Workspace completo e wasm non
eseguiti sul Mac per la disposizione MAIN sui carichi: nessun esito attribuito.
[Pulizia Air](cleanup-air.txt): nessun processo, profili ciclo assenti, nessun
DMG montato; rimosso l’intero scratch Air da percorso scritto prima. Lo scratch
Pro con il target è conservato per i successivi265/266; cargo clean a fine lavoro.

## Revisione e riallineamento dopo SoloMD (#278)

Origin/main eaff9cd1 unito: 176 Mac arm64 (173 iniziali più SoloMD, Koharu e Doop),
311 Linux, 88 Windows, sempre618schede. I conflitti conservano tutte e tre le ricette;
catalog-edition rigenerato dai dati uniti.

La guardia legge default e lista personali prima di qualunque scrittura, rifiuta
una baseline non ripristinabile, rilegge subito ogni preferenza privata scritta.
In caso di variazione personale, ripristina entrambi i valori letti prima e li
verifica, poi interrompe la prova anche se il ripristino riesce. Non legge né
sblocca elementi personali. Il processo imposta umask077 prima di creare file o
socket. 9 test Python, inclusi ripristino, errore di ripristino e baseline vuota;
queste nuove condizioni di errore sono simulate, non provocate sul Mac personale.

Limiti delle ricevute rilevati in revisione: helper-gui.txt e cleanup-air.txt sono
riassunti manuali; manca l’output originale che provi il primo FAIL senza broker
e la seconda lettura processi a chiusura. Le affermazioni iniziali corrispondenti
sono osservazioni annotate, non ricevute grezze. Manca anche una riga di output
mkdir Library/Preferences. I quattro SHA sono quelli attesi della cache sintetica:
manca un digest misurato conservato per quei DMG, come già dichiarato nella tabella.
I test di altre ricevute non coprono questa lacuna.

Il test password usa mock: non è una scansione dei log/profili reali. None in Python
non azzera la stringa password; solo il buffer Swift viene azzerato. Non è stato
eseguito un test del modo del socket o del ciclo gui_unlock/pulizia. Bash PASS
significa esclusivamente bash-n, non shellcheck. Il broker Swift controlla il
percorso sotto HOME ma non il marker, controllato dal chiamante Python. La guardia
Doop tratta gli altri sistemi diversamente da Koharu, senza cambiare qualifiche
attuali. Nessuno di questi limiti è presentato come nuova verifica riuscita.

## Arresto sulle preferenze esterne — #323

La parte 4 aggiunge un controllo dei metadati in `Library/Preferences` e
`ByHost` della home dell'account, ricavata dal database utenti anziché da
`HOME`. Non legge i valori. File nuovi, rimossi o modificati fanno fallire la
prova con `STOP`, exit nonzero e l'elenco dei percorsi. Fa eccezione la sola modifica
di un dominio `com.apple.*` già esistente, annotata come `NOTICE` se non appartiene
alla app o a uno dei suoi helper. Le identità sono lette soltanto dai bundle
privati, compresi login item e helper; un nuovo dominio Apple resta bloccante. Le
directory non leggibili o symlink
impediscono il lancio. La guardia controlla prima, durante e dopo il comando,
ferma il gruppo dei processi di prova e i processi nella sola `Applications`
privata. Non cancella i residui personali. Il confronto e l'eventuale ripristino
di default/lista del portachiavi restano attivi anche in caso di errore.

Il campionamento avviene ogni 0,1 secondi: non impedisce la prima scrittura
e può perdere un file creato e cancellato interamente fra due letture. Una
modifica contemporanea estranea alla prova può comunque provocare uno STOP;
il rilevatore non attribuisce la scrittura all'app. Non è una sandbox né una
prova dell'assenza di modifiche nel resto della home. La sola importazione di
CFPreferences/NSUserDefaults non prova una scrittura esterna e non esclude un'app
dal ciclo. Il filtro conserva questi metadati, poi la guardia controlla le scritture
reali. Qt con il backend nativo QSettings non isolato resta escluso prima dell'apertura.

[Regressioni e limiti della prova](../cicli-mac-026/parte-4/preflight.md):
quattro nuovi casi, inclusa una scrittura sintetica esterna da un vero processo
figlio arrestato dalla guardia; nessuna scrittura di prova nelle preferenze
personali. I 20 test complessivi del helper passano sull'Air, compreso il fallimento della
CLI dopo un figlio che crea un nuovo plist esterno ed esce con successo.

Clipy 1.4.2 ha dimostrato il limite anche con esecuzione diretta del binario e
`HOME`/`CFFIXED_USER_HOME` privati: nuove preferenze nella Library reale, rilevate
dalla guardia, ciclo fallito e processo chiuso. [Ricevuta testuale](../cicli-mac-026/parte-4/clipy-preliminary-direct.txt).
La regia ha poi autorizzato il metodo A esplicito sotto; nessuna nuova qualifica da questa prova.
Il profilo e il portachiavi privati non costituiscono una sandbox di CFPreferences.


## Metodo A esplicito: backup e pulizia dei soli nuovi percorsi

La regia ha autorizzato `--cleanup-new-entries` dopo la dimostrazione che HOME e
CFFIXED_USER_HOME non isolano CFPreferences. Senza il flag rimane lo STOP sui nuovi
file. Con il flag, per il solo ciclo di prova: baseline persistente di nomi e
metadati dei plist Preferences/ByHost e delle voci al primo livello di Application
Support, Caches, Saved Application State, HTTPStorages, WebKit e `~/.config`; i nuovi percorsi
sono registrati e ammessi. Una voce già presente modificata o cancellata ferma la
prova. Le modifiche a plist Apple preesistenti estranei ai bundle privati sono
NOTICE: `com.apple.*`, `systemgroup.com.apple.*` e la lista chiusa ContextStoreAgent,
TokenBucketRateLimiter, diagnostics_agent, familycircled, knowledge-agent, pbs,
siriknowledged, mbuseragent, sharedfilelistd, loginwindow. Nomi simili, domini
app/helper e cancellazioni restano STOP. Questo elenco deriva dal mandato MAIN,
non dall'attribuzione automatica del processo che scrive.

Dopo la chiusura dei processi privati: scrive prima il piano dei percorsi, copia
**tutte** le nuove voci nel backup privato e verifica le copie prima della prima
rimozione. Invalida con `defaults delete` soltanto domini assenti nella baseline,
con HOME reale e senza CFFIXED/XDG privati, poi rimuove i soli percorsi esatti
salvati. Un dominio ByHost presente in baseline, alias globali, symlink di radice,
mount o errore di copia impediscono la rimozione. L'unico errore defaults ammesso
è `Domain (<dominio esatto>) not found` insieme a `Defaults have not been changed`:
può restare un plist vuoto sul disco. Altri errori fermano tutto lasciando backup
ed eventuali originali. Attende dieci secondi e fallisce se restano o ricompaiono
voci nuove. Anche il ciclo fallito tenta la pulizia dei soli nuovi percorsi.

Il wrapper conserva backup, baseline e piano fuori Git, poi rimuove il profilo.
Non stampa valori personali o contenuti dei backup. Il metodo può perdere
scritture transitorie fra campioni e modifiche ai file dentro directory personali
già esistenti: non è una sandbox né un tracciamento completo. Non attribuisce
alla app ogni nuovo percorso. I test sintetici usano soltanto directory temporanee
nostre; la prova reale Clipy è nella [ricevuta A](../cicli-mac-026/parte-4/clipy-cleanup-pass.txt).


I moduli `system_preferences.py` e `new_entry_cleanup.py` devono stare accanto al
helper quando lo si copia nello scratch. I domini delle app/helper osservati sono
conservati per tutta la sessione: Rimuovi non deve trasformarli in rumore di sistema
solo perché il bundle privato non esiste più (#355). Due regressioni rosse e39test
verdi sono conservati nel referto parte4. Il periodo di0,1s è l'attesa fra controlli,
alla quale si aggiunge il tempo delle letture dei soli metadati e dei bundle privati.


## Elementi recenti macOS, decisione MAIN 8 dicembre

La prova OpenRA si è fermata correttamente sulla directory preesistente `~/Library/Application Support/com.apple.sharedfilelist`. Il MAIN autorizza ora una NOTICE limitata a quel percorso reale e ai suoi file: «modificata dal sistema, non toccata». Nessuna lettura dei valori, nessuna cancellazione o ripristino; nomi simili, altre radici, symlink, rimozioni e altre voci preesistenti restano STOP. Una directory degli elementi recenti nuova non viene rimossa automaticamente. Motivazione, limiti dello snapshot e regressioni nel [README del lotto](../cicli-mac-026/parte-4/README.md).

## Domini di altri agenti launchd caricati

Dopo lo STOP Frescobaldi su `us.zoom.updater.plist`, il MAIN autorizza una NOTICE per il dominio esatto di un altro agente launchd caricato: etichetta presente alla baseline e ancora caricata durante il controllo, mai dominio della app o dei suoi helper. Il file preesistente deve essere una preferenza regolare in Preferences/ByHost; non viene letto nei valori, cancellato o ripristinato. Il referto include etichetta, mtime e osservazione UTC. Rimozioni, nomi simili, domini propri, label scaricate e altre directory restano STOP. La regola vale per entrambe le guardie; non esenta le nuove voci. [Decisione, caso Zoom e ricevute dei49 test](../cicli-mac-026/parte-4/README.md).

## App estranee già attive — autorizzazione MAIN 8 dicembre, 14:36 CET

Una preferenza **preesistente**, regolare, modificata può essere NOTICE anche
quando il dominio coincide esattamente con il CFBundleIdentifier pubblico di
un’altra app già in esecuzione prima della baseline. Il helper legge solo i
metadati del bundle del processo caricato da launchd: label
`application.<bundle-id>.*`, PID, percorso eseguibile e ora di avvio (`ps comm`,
`ps lstart`). `pgrep` sul percorso ancorato deve confermare quel PID. Al momento
della modifica ripete questi controlli: PID, percorso, avvio e label devono
coincidere con la baseline. Registra percorso della preferenza, mtime e ora UTC,
PID e percorso eseguibile; non legge valori né rimuove o ripristina il file.

Restano STOP domini della app/helper in prova, nomi simili, nuove preferenze,
rimozioni, symlink, processi terminati o sostituiti, label assenti e percorsi non
riconoscibili. L’associazione non prova chi abbia scritto il file. Non amplia
le altre eccezioni Apple già documentate. La regia ha identificato Tailscale
attivo dal boot come scrittore del plist che aveva fermato Jellyfin; nessun
riavvio della prova per ignorare quella modifica.

Verifica Air: 61 test PASS (53 helper e 8 apertura), soltanto fixture proprie.
I nuovi casi coprono PID/percorso/avvio/label diversi, processo assente, dominio
simile o della prova e la continuità in entrambe le guardie. Nessuna app avviata
per questi test. Jellyfin resta esclusa (#399): il ciclo ora interrompe anche
l’errore AX noto sulla cartella Applications privata prima dell’aggiornamento;
una finestra presente da sola non dimostra l’avvio riuscito dell’applicazione.

## Cache Aiuto Apple esatta — decisione MAIN 8 dicembre, 14:58 CET

La sola cartella **preesistente** `~/Library/Caches/com.apple.helpd` e i suoi
file regolari possono cambiare con NOTICE, come il percorso esatto degli
elenchi recenti. È la cache Aiuto che MAIN ha associato al demone Apple helpd;
la guardia non attribuisce da sola una scrittura. Legge soltanto metadati,
non contenuti; non copia, cancella o ripristina questo percorso. Nuovi percorsi
con questo nome fermano la pulizia prima del backup. Rimozioni, symlink,
dominio posseduto dalla app e qualunque altra **cartella** in Caches restano
STOP, anche `com.apple.helpd.extra` o `com.apple.other`.

[Test sintetici Air](../cicli-mac-026/parte-4/help-cache-tests.txt): caso positivo
senza aprire file, altre cartelle STOP, symlink/dominio posseduto/rimozione STOP,
nuova cartella mai copiata o rimossa. Il totale helper/finestre è67PASS.
Nessun dato della cache personale letto. La prima GRASS si è fermata correttamente
su questa modifica prima dell’apertura: [ricevuta](../cicli-mac-026/parte-4/grass-native-existing-cache-stop.txt).
MAIN autorizza una baseline nuova e **un solo** nuovo tentativo GRASS; un altro
arresto la lascia esclusa. Questo non aggiunge una qualifica.

Correzione del referto precedente (#402): `0f51f343` era stato pushato dopo
66PASS e1FAIL, non67PASS. Il nuovo test mostrava che una cartella con nome
**esattamente** uguale al dominio della app non era protetta (il confronto
riconosceva soltanto `.plist` e suffissi). Ora anche il nome esatto appartiene
alla app: resta STOP e non può ottenere NOTICE. Nessuna apertura dopo quel
commit; nuova esecuzione Air:67PASS in0.314s, prima dell’unico ritentativo GRASS.


## EPERM modificato: confronto TCC obbligatorio (#431)

Decisione MAIN `msg_1ca20f2201f0`, 8 dicembre: nella modalità `--identity-guard`,
una directory già opaca con stat variato può ottenere NOTICE soltanto dopo
il confronto con `tcc_permissions.py`, da copiare accanto agli altri moduli.
Nessun identificativo della app può comparire nel percorso, anche nei genitori.
La tabella `SERVICE_FOLDERS` associa esattamente servizio e cartelle relative
alla home: Contatti→AddressBook, Calendario→Calendars/iCal, Promemoria→Reminders,
Foto→Photos, FileProvider/iCloud→CloudDocs/CloudStorage, e Desktop/Documenti/Download
alle rispettive directory. Le varianti Containers/Group Containers sono esplicite;
il confronto rispetta i componenti, mai un semplice prefisso del nome.

Concessioni Full Disk/App Data, Accessibilità o Automazione fermano ogni directory
opaca cambiata. Una concessione del servizio proprietario ferma la sua cartella;
servizio concesso sconosciuto o cartella fuori tabella con qualsiasi concessione
sono STOP. Recenti sharedfilelist, loginwindow, CloudDocs e gli altri archivi Apple
elencati esplicitamente non ereditano una concessione Contatti. Questo non prova
chi ha scritto: la guardia non legge, copia, cancella o ripristina quelle cartelle.

Il lettore usa solo il log unificato TCC dal momento precedente alla baseline,
senza TCC.db e senza cambiare permessi. Legge tutte le righe TCC dell’intervallo, senza prefiltro `identifier=` o
`AUTHREQ_ATTRIBUTION`: comprende anche una richiesta nota soltanto dal soggetto.
Confronta bundle ID, percorso sotto Applications privata e PID propri osservati
con `ps pid,comm` durante i controlli; conserva i PID anche dopo la chiusura e
ricava inoltre PID dalle identità nel log. Considera soggetto, responsabile e
accesso; un ruolo soltanto richiedente senza altra attribuzione resta incompleto.
Un helper Apple con app responsabile conta; AX del nostro osservatore con altro
soggetto/responsabile non diventa una concessione della app. 0/1 non sono concessioni,
2/3 lo sono; prompt, risultato mancante/ambiguo, valore ignoto, query fallita,
diagnostica, budget superato o nessuna richiesta recuperata fermano il controllo.

Il log osservato non è l'inventario dei permessi preesistenti. L'interno EPERM resta
non verificato anche con stat invariato: “zero identificativi” riguarda soltanto
i percorsi leggibili. [Riesame delle quattro app](../cicli-mac-026/parte-4/tcc-four-app-review.md).
Le prove del filtro usano fixture nostre; il riesame storico non riapre app.

Decisione MAIN3a6a sul limite dell’Air, senza aggirarlo: «le concessioni già presenti prima del ciclo non sono leggibili sull’Air; per queste 4 app non ce ne possono essere di date dall’utente, perché l’app non era mai stata installata fuori dai cicli e ogni richiesta di permesso ferma il ciclo; restano possibili solo concessioni per diritto di firma, che compaiono nei registri del ciclo». Questo presupposto sulle quattro app è attestato dal MAIN; il helper non inventaria concessioni preesistenti.
