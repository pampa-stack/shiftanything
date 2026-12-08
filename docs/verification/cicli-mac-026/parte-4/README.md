# Cicli Mac 0.26, parte 4

Stato corrente: cinque app hanno completato il ciclo nativo e restano contate, Mac179→184: Frescobaldi, TigerVNC, LibrePCB, Kid3 e LabPlot. **PR in bozza dopo la revisione #421: la pulizia ricorsiva delle cinque prove va riconfermata.** Le ricevute storiche usano lo snapshot al primo livello; non dimostrano assenza di modifiche profonde. Nessuna nuova candidata prima delle cinque riprove richieste dal MAIN.

[Controlli finali dopo main #418](main418-checks.txt): Air allineata allo SHA40 c0c53b67, fmt/Clippy/core/native/UI/wasm/Python/Node/guardie verdi. Conteggi correnti Mac184/Linux343/Windows108; la parte5 è preparata e sospesa fino alle cinque riprove.

Il MAIN ha riaperto le prove alle12:35UTC dell’8 dicembre, dopo la prova updater. Una sola app alla volta, solo app mai verificate, HOME/portachiavi/Cestino privati. Nessun tocco a ShiftAnything installato o al suo profilo. Nessuna immagine Mac: soltanto testo AX. Una finestra di sistema ferma la prova, senza clic o risposta.

Inventario A prima/durante/dopo: preferenze anche ByHost, Application Support, Caches, Saved Application State, HTTPStorages, WebKit e `~/.config`. Voci preesistenti modificate o rimosse: STOP. Le nuove voci vengono tutte salvate e verificate prima di rimuovere soltanto gli esatti percorsi pianificati; ricontrollo dopo10s. Il metodo non è una sandbox. La guardia aggiornata per #421 osserva ricorsivamente soltanto nomi e metadati, comprese le directory già presenti; non legge i contenuti personali e non segue i symlink. Le cartelle non leggibili per EPERM dentro Library ricevono soltanto l’eccezione precisa descritta sotto.

## Regola vigente dopo il secondo STOP: identificativi, MAIN b477

Il MAIN (`msg_b477a92bc981`) sostituisce le eccezioni al rumore una per una con un criterio unico. Il wrapper usa ora **`--identity-guard` esplicito**; le modalità precedenti e tutti i loro test restano disponibili, ma i referti storici sotto non descrivono questa nuova modalità. **Una ripetizione su cinque conclusa: Frescobaldi.** TigerVNC, LibrePCB, Kid3 e LabPlot restano da ripetere; nessun nuovo conteggio.

Prima del profilo si preparano gli identificativi delle **due** versioni, comprese entrambe le firme: bundle ID, nome catalogo/bundle, eseguibile, Team ID e nome del produttore nel verdetto Developer ID notarizzato. I nomi del produttore mancanti nelle ricette sono copiati dalle ricevute native già conservate, dopo confronto di identità/firma. Durante installazione e apertura si aggiungono soltanto i metadati dei bundle privati e dei helper (CFBundleIdentifier, CFBundleName, CFBundleExecutable, Team ID e produttore di codesign); si conservano anche dopo la rimozione. Il confronto cerca ogni identificativo come sottostringa senza distinzione di maiuscole, a qualsiasi profondità delle radici inventariate. Una corrispondenza già alla baseline, nuova o cambiata ferma la prova.

Qualunque nuova voce al primo livello delle radici è STOP e resta intatta. Una voce profonda estranea agli identificativi, dentro una cartella già presente alla baseline, viene elencata come AVVISO con percorso, tipo, dimensione e metadati prima/dopo, mai contenuti. Lo stesso vale per lo stat cambiato di una directory EPERM senza identificativi. Decisione MAIN779f successiva al primo STOP TigerVNC: socket e pipe ricreati in profondità sotto una cartella già presente, senza identificativi propri e con tipo invariato, sono AVVISO con nome/tipo/stat; nessuna lettura o scrittura sul socket/pipe. Socket/pipe nuovi al primo livello o con identificativi restano STOP. Restano STOP per collegamenti simbolici nuovi/cambiati, tipo cambiato, rimozione al primo livello, errori diversi da EPERM o cambio di leggibilità. Nessun permesso viene chiesto o modificato. La nuova modalità **non copia e non cancella alcuna voce personale**. Dopo la rimozione privata e un’attesa reale di10s, il controllo finale richiede zero nomi con gli identificativi accumulati.

Radici ricorsive: Library/Preferences (anche ByHost), Application Support, Caches, Saved Application State, HTTPStorages, WebKit, Containers, Group Containers, Logs, LaunchAgents, Cookies e `~/.config`. Il wrapper conserva anche l’inventario dei nomi al primo livello della HOME e di /Applications. Non si dichiara di aver osservato l’intero disco. Le directory EPERM restano opache: stat e nome non provano i contenuti; scritture senza identificativi possono restare AVVISO secondo il criterio del MAIN. Snapshot non atomici e modifiche tra campioni restano limiti.

I test della nuova modalità sono aggiunti alle guardie precedenti, senza tagliare o indebolire i79casi già verdi. La vecchia policy fallisce2assert e4casi della nuova suite; la nuova controlla identificativi profondi in tutte le forme, corrispondenze preesistenti, nuovi nomi al primo livello, metadati estranei senza lettura/rimozione, EPERM prima/dopo, link ed errori, identificativi dei helper conservati dopo uninstall e comparsa dopo l’attesa finale. Il test firme conserva il produttore precedente e rifiuta Team ID discordante; il collector dei bundle verifica nomi/helper/produttore e cache della sola firma.

[Ricevuta test89+27](identity-guard-checks.txt) e [prova a vuoto completa](identity-readonly-pass.txt):224.480voci,377directory EPERM elencate prima/dopo,attesa vera10s,total68,828s e soli AVVISO. Nessuna app,keychain o cleanup avviato. La prima prova senza `-B` ha osservato aggiornamenti della cache bytecode del nostro Python Apple, non di Frescobaldi ([#423](https://github.com/pampa-stack/shiftanything/issues/423)):il wrapper ora usa Python Apple `-B` per seed,keychain e figlio;anche i test/probe usano `PYTHONDONTWRITEBYTECODE=1`. La prova finale non osserva aggiornamenti a com.apple.python. Le cache già presenti sotto `~/Library/Caches/com.apple.python/<clone>/docs/verification/mac-ssh-keychain-280/` restano intatte,fuori dal worktree e fuori dagli elenchi di cancellazione autorizzati. Shellcheck non disponibile sull’Air; bash -n passa.

## STOP TigerVNC su socket e regola MAIN779f

[Primo tentativo](tigervnc-recursive-socket-stop.txt) fermato prima di install/apertura nativa: `~/Library/Group Containers/BJ4HAAB9B3.ZoomClient3rd/s.zoomclient` ricreato con nuovo inode. Profilo rimosso, keychain invariato, nessun processo privato e gateCG/AX finale PASS; nessuna attribuzione alla app, nessun contenuto letto/toccato. MAIN (`msg_779f7707ac71`) autorizza AVVISO soltanto per socket/pipe profondi estranei con tipo invariato sotto cartelle già esistenti. Tre test aggiunti: socket/pipe ricreati AVVISO, primo livello o identificativi STOP, nuovi/cambiati symlink STOP; due sottocasi falliscono con la vecchia guardia. Suite92guard+27helper PASS Air. [Ricevuta test](socket-guard-checks.txt) e [prova vuota reale](socket-readonly-pass.txt):224485voci/377EPERM,attesa10s,total69,245s,PASS senza app/keychain/cleanup. Entrambi i DMG TigerVNC restano in cache con byte/SHA identici; una nuova prova deve ripartire da zero.

## Ripetizioni con policy identificativi: 1/5

[Frescobaldi4.0.5→4.0.7](frescobaldi-recursive-native-pass.txt): install79,786s, aggiornamento normale76,628s, rimozione0,123s. Due vere finestre AX38nodi, zero prompt, copie Developer ID notarizzate e SHA identici alle ricevute. Al finale zero nomi con gli identificativi della app dopo10s, zero nuovi nomi al primo livello, portachiavi personale invariato, profilo rimosso e processi privati assenti. Le377directory EPERM sono elencate prima/dopo;3 hanno stat variato e AVVISO nominativo completo, senza contenuti. Le altre modifiche profonde estranee restano AVVISO secondo b477; non si dichiara assenza di ogni scrittura esterna. Ricevute statiche ripetute in `receipts/frescobaldi-recursive-v4.0.5.json` e `receipts/frescobaldi-recursive-v4.0.7.json`. Nessuna nuova qualifica.

Le sezioni successive conservano le decisioni e prove precedenti in ordine storico; una nuova prova deve dichiarare esplicitamente la policy effettivamente usata.

## Revisione #421: snapshot ricorsivo e cartelle EPERM

Il MAIN (`msg_5c4b69fd9bbf`, `msg_3454ffd7b660`) richiede una nuova istantanea di tutti i discendenti nelle radici sorvegliate: nome/percorso, device, inode, tipo/mode, dimensione, mtime e ctime nanosecondi. Si usa solo lstat/scandir, mai contenuti dei file preesistenti. File creati, modificati o rimossi in sottocartelle preesistenti causano STOP; una nuova voce dentro una cartella personale già presente non viene copiata o rimossa. Le sole eccezioni AVVISO esatte già autorizzate per sharedfilelist/helpd/cache di processi continuamente attivi elencano ora ogni file profondo cambiato, senza valori. Un’intera nuova cartella della app viene salvata una sola volta e verificata prima della rimozione; il piano contiene anche tutti i discendenti osservati.

La prima scansione reale ferma tutto su `~/Library/Application Support/CallHistoryDB`: EPERM, nessuna app aperta e nessun cambio permessi. Decisione MAIN successiva (`msg_69f78947db58`): soltanto una directory con errore EPERM dentro `~/Library` può restare opaca. Percorso, errno e stat della directory sono registrati alla baseline e al controllo finale; stato EPERM e tutti i metadati devono restare identici, altrimenti STOP anche nelle altre eccezioni AVVISO. Riga prevista: «non leggibile per TCC, invariata». Ogni altro errore, EPERM fuori Library, cambio di errore o directory divenuta leggibile causa STOP. Nessun tentativo di ottenere Accesso completo al disco o altri permessi.

Questa è un’eccezione operativa del MAIN, non una verifica dei contenuti delle directory opache: uno stat invariato non esclude modifiche interne. Il MAIN la ammette per le cartelle protette di macOS, insieme al filtro e allo STOP sui prompt di permesso. L’elenco completo delle cartelle saltate deve restare nel referto di ciascuna riprova. La prima scansione metadata completa dopo la regola osserva191.725 voci in7,129s e23 directory EPERM; il tempo di scansione si aggiunge alla cadenza nominale0,1s, quindi non si dichiara un campionamento effettivo ogni0,1s. Snapshot non atomici e file creati/rimossi tra campioni restano un limite.

Test solo su fixture nostre:6 nuovi casi falliscono in8 sottocasi con la vecchia guardia; guardie aggiornate76 test e helper parte4 27 test verdi su Python Apple Air. Le cinque riprove reali sono ancora da completare. MAIN (`msg_ba60fbe30e1a`) autorizza un nuovo download delle stesse coppie ufficiali, soltanto con byte e SHA-256 identici alle ricevute, da conservare da ora in `.prova/proof/prefetch/<id>` fuori dai profili; il backend e il seed della cache ricontrollano i digest. Nessun nuovo conteggio dalle riprove.

Il successivo test a vuoto trova davvero il file profondo `~/Library/Application Support/Stats/lldb/000057.log` cambiato: [STOP conservato](recursive-readonly-stats-stop.txt), nessuna app o pulizia personale avviata. Il MAIN (`msg_9658294ddcd6`) identifica Stats già attivo e autorizza la regola per cartelle al primo livello sotto Application Support, Caches, HTTPStorages e Containers: nome esattamente bundle ID, CFBundleName o CFBundleExecutable di una app già in esecuzione alla baseline, con stesso PID/percorso/avvio/etichetta e fuori dalla app provata. I nomi CF vengono letti solo dai metadati Info.plist del processo corrispondente; non diventano alias dei domini di preferenze. Processi nuovi, riavviati, nomi simili, domini propri, eseguibili nel profilo e altre radici restano STOP. Una nuova cartella di primo livello appartenente a un altro processo resta STOP, mai copiata/rimossa. Ogni file profondo esistente cambiato o nuovo nelle cartelle già esistenti ammesse viene nominato come AVVISO e non toccato.

Dopo i test rossi/verdi, [prova a vuoto reale con soli AVVISO](recursive-readonly-pass.txt):223.812 voci comprese Containers,268directory EPERM elencate con stat, baseline10,657s e baseline+check19,298s. StatsPID900 mantiene eseguibile e avvio osservati prima della baseline; il log profondo compare per nome, senza contenuto. Nessuna app, portachiavi o cleanup avviato. [Ricevuta dei test](recursive-guard-checks.txt). Le cinque riprove restano pendenti.

## Riprova Frescobaldi fermata sulla cache Sentry

La prima ripetizione con snapshot ricorsivo si ferma durante l’installazione, prima di aprire Frescobaldi: [quattro voci preesistenti io.sentry cambiate](frescobaldi-recursive-sentry-stop.txt). Nessuna attribuzione alla app, nessun contenuto personale letto o toccato. Profilo rimosso, processi privati assenti, gate CG/AX finale e portachiavi personale invariato; due DMG conservati fuori profilo. Zero ripetizioni complete su cinque.

Il MAIN (`msg_d8b8cb8a7150`) autorizza soltanto i discendenti di una cartella progetto `~/Library/Caches/io.sentry/<hash>` già presente alla baseline. Il helper restringe il nome a40cifre esadecimali e richiede device/inode/tipo originali di root e progetto: modifiche e nuovi discendenti sono AVVISO, con ogni nome elencato e senza lettura o pulizia. Nuova cache, nuova cartella hash o file nuovo direttamente in io.sentry sono STOP, mai copiati o rimossi. Rimozioni, symlink, sostituzione progetto, nomi simili e altre radici restano STOP. Questo è il criterio operativo autorizzato, non prova dell’autore delle scritture.

[Test rossi/verdi e prova a vuoto](sentry-guard-checks.txt):79guardie e27helper PASS sul solo Air; lettura reale con268directory EPERM invariati e soli AVVISO, nessuna app o portachiavi avviato. Prima di altre candidate resta obbligatorio ripetere da zero tutte e cinque le app; nessuna qualifica aggiunta.

La [seconda riprova Frescobaldi](frescobaldi-recursive-metadata-stop.txt) apre e chiude4.0.5 con una finestra AX38nodi e nessun prompt, poi si ferma durante l’aggiornamento: sharedfilelist opaca con stat variato, WAL networkserviceproxy, container SafariPlatformSupport.Helper, WAL HTTPStorages akd e directory Preferences/ByHost preesistenti cambiati. Portachiavi invariato, profilo rimosso, processi privati assenti e gateCG/AX finale PASS; nessun contenuto personale letto/toccato. Il log non contiene lo stat successivo della directory opaca: si conserva questo limite, senza dichiararla invariata. Aperture ferme,MAIN avvisato; zero ripetizioni complete su cinque.

## Eccezione precisa per gli elementi recenti di macOS

Dopo lo STOP OpenRA, il MAIN (`msg_8d058d3f73c2`) autorizza **soltanto** la cartella reale `~/Library/Application Support/com.apple.sharedfilelist` e i suoi file: `sharedfilelistd` aggiorna gli elementi recenti quando LaunchServices apre una app. Una modifica osservata a questa voce già esistente viene registrata come **«modificata dal sistema, non toccata»**. Il helper non ne legge i valori, non cancella e non ripristina nulla. Non si attribuisce la scrittura alla app provata.

L’eccezione usa il percorso dell’account reale, non il suo prefisso né un nome simile. Symlink, cartelle omonime in altre radici e rimozione della voce restano STOP. Una nuova cartella degli elementi recenti non viene salvata o rimossa automaticamente: STOP. Le altre eccezioni ai soli plist Apple già approvate sono in `system_preferences.py`; ogni altra voce preesistente cambiata resta STOP. I cicli storici osservavano solo il primo livello. Dopo #421 i nomi e metadati dei file discendenti leggibili entrano nello snapshot e negli AVVISO; per una cartella EPERM si conserva soltanto lo stat opaco con i limiti espliciti sotto.

Due casi nuovi falliscono sulla vecchia versione del helper; la suite aggiornata richiede anche conservazione dei file sintetici, rifiuto di nomi vicini/symlink/altre radici, STOP per rimozione e per cartella nuova. Le fixture sono nostre, sotto cartelle temporanee; nessun test tocca una Library personale.

La ripresa OpenRA riparte dall’inizio con baseline nuova soltanto dopo questa decisione del MAIN e il passaggio dei test. I tentativi falliti restano nel referto. Una qualifica richiede installazione precedente, apertura AX, aggiornamento normale senza scelta della versione, nuova apertura AX, chiusura/rimozione e controlli finali del profilo/portachiavi.

Verifica Air: [due regressioni rosse sulla vecchia policy](sharedfilelist-red.txt), [24 casi cleanup verdi](sharedfilelist-green.txt) e [22 casi keychain/guardia verdi](sharedfilelist-keychain-green.txt). Nessuna apertura reale durante questi test sintetici.

## Apertura e finestre senza albero AX

Il MAIN (`msg_3fc19c348c19`) ammette, per app SDL/OpenGL o giochi senza albero AX, una ricevuta testuale `CGWindowListCopyWindowInfo`: almeno una finestra a schermo appartenente al PID della app, con larghezza e altezza maggiori di zero. Non serve un’immagine e non si usa il titolo delle finestre di altri processi. Questo criterio alternativo non rimuove il controllo delle finestre di sistema e dei permessi. OpenRA resta esclusa dopo tre tentativi; nessuna ripetizione adesso e nessuna qualifica retroattiva.

[Probe finestre](window-info.swift): solo PID positivo, dimensioni finite e positive delle finestre a schermo di quel PID; nessun titolo, nome proprietario o pixel. Usa le API metadata [CGWindowListCopyWindowInfo](https://developer.apple.com/documentation/coregraphics/cgwindowlistcopywindowinfo(_:_:)) e [optionOnScreenOnly](https://developer.apple.com/documentation/coregraphics/cgwindowlistoption/optiononscreenonly). [Selezione della prova](open-evidence.py): prima finestra AX, poi ruoli AX con finestra, infine metadata CG dello stesso PID. La sola barra menu AX non basta. Un observer non autorizzato o un errore inatteso resta STOP. Test con sole fixture nostre, nessuna app aperta dai test. Il wrapper non ammette Clipy, già esclusa per richiesta di permessi.

## Preferenze di altri agenti launchd già caricati

Il MAIN (`msg_76922daef734`) controlla l’Air dopo lo STOP Frescobaldi: `us.zoom.updater.plist` è stato scritto alle13:50:01 CET e risultano caricati gli agenti `us.zoom.updater` e `us.zoom.updater.login.check`. Lo identifica come aggiornamento programmato di Zoom e autorizza la regola seguente, senza toccare quel file.

Una **preferenza preesistente modificata** è NOTICE soltanto se il suo dominio coincide esattamente con un’etichetta di `launchctl list`, già caricata alla baseline e ancora caricata al momento del controllo, e non coincide né condivide il prefisso di un dominio della app in prova o dei suoi helper. Il dominio viene riconosciuto solo in Preferences e ByHost; servono file regolare e nome valido, senza symlink. Non basta un’etichetta simile. Etichetta, ora della modifica e ora di osservazione UTC sono scritte nel referto; il file non viene letto nei valori, cancellato o ripristinato. La coincidenza è il criterio autorizzato, non una prova generale di chi ha scritto.

Rimozioni, domini della app o dei suoi helper anche dopo la disinstallazione, agenti non caricati, nomi simili, altre directory e ogni altra modifica rimangono STOP. Una nuova voce non riceve questa eccezione. Il helper legge solo le etichette dei job, senza argomenti o variabili dei processi. Un errore nel loro elenco ferma la prova. La ripartenza Frescobaldi è dall’inizio con baseline nuova dopo i test; il tentativo fermato resta conservato.

Verifica della regola launchd sull’Air:26 test cleanup e23 guardia/keychain verdi (49 totali), con il caso nuovo rosso prima della correzione. Le fixture confermano STOP per dominio proprio/helper, nome simile, rimozione e agente non più caricato. `launchctl list` reale è stato letto e il formato accettato, senza pubblicarne l’elenco. La prova di apertura ha7 test sintetici verdi e il probe Swift passa le sue fixture; non viene dichiarata verificata una finestra reale con il criterio CG prima di una sua ricevuta.

## Frescobaldi — prima nuova qualifica

[Ciclo completo](frescobaldi-native-pass.txt): installa4.0.5 in137,207s, apre con AX38nodi, chiude; il controllo normale senza scelta della versione offre4.0.7, aggiorna in136,401s, riapre con AX e chiude; Rimuovi nativo in0,131s. Entrambe le copie hanno firma, notarizzazione e permessi nuovamente controllati prima dell’apertura ([4.0.5](receipts/frescobaldi-native-v4.0.5.json), [4.0.7](receipts/frescobaldi-native-v4.0.7.json)). Nessun prompt TCC o finestra di sistema. Cestino privato e sentinella conservati, zero nuove voci fuori dopo10s, portachiavi personale invariato e profilo rimosso. **Questo commit porta le app Mac verificate da179 a180**. La ricetta conserva le versioni MSI già verificate su Windows; il vecchio Team ID Mac è ammesso solo per il pacchetto4.0.5 misurato.

Verifiche della ricetta isolata sul solo Air: fmt, clippy core/native con `-D warnings`, core432+2 (1ignored preesistente), native684+18 (7ignored preesistenti), core wasm, tools Python47 senza skip e Node11 verdi. Le prime aspettative dei test Windows-only sono aggiornate per l’avvenuta qualifica Mac, mantenendo i controlli su tutti gli altri sistemi; edizione catalogo rigenerata26 e verifica release/funzioni valide.

## TigerVNC: secondo ciclo completo della parte 4

[Prova nativa](tigervnc-native-pass.txt): 1.15.0→controllo normale che offre
1.16.0, segnalando1.16.2 senza pacchetto Mac→apertura nuova→rimozione.
Install95.672s, update62.852s, rimuovi0.131s. Entrambe le copie superano firma
stretta/notarizzazione/filtro permessi; entrambe le finestre AX lette. Nessun
prompt TCC o clic; zero nuovi nomi dopo10s, preferenze personali del portachiavi
invariate e profilo rimosso. Ricetta, conteggio181 e ricevute vengono conservati
subito, senza attendere le altre tre app del lotto.

Il controllo di sistema ora interroga anche CGWindowList sui PID dei quattro
agenti già monitorati: conta la finestra a schermo con dimensioni positive,
non la presenza del processo. AX resta la prova testuale complementare. Nessun
titolo di altre app, nessun pixel o cattura. Errore CG inatteso resta STOP.
[Regressione sintetica](system-cg-tests.txt): dialogo CG con AX vuoto arresta;
processo presente senza finestre consentito. Prima di ogni nuovo ciclo gate
CG+AX, e lo stesso controllo durante le aperture. TigerVNC era già in corso
quando è arrivata questa direttiva, quindi la sua ricevuta conserva il solo
gate AX effettivamente eseguito; non viene dichiarato CG retroattivamente.

## LibrePCB: terza qualifica nuova

[Ciclo reale](librepcb-native-pass.txt):2.1.0 installata75.776s,aperturaAX;controllo normale offre2.1.1 senzaPIN,aggiorna48.717s,secondaAX;rimozione0.109s. La finestra letta è WorkspaceSetup:non sono provate funzioni di disegno o completamento del wizard. Firma/notarizzazione/permessi ricontrollati sulle due copie,quattro serviziTCCsilenziosi e0prompt,nessun dialogo di sistema cliccato.0nuovinomipost10s,keychainpersonali invariati,profilorimosso. Mac181→182,ricetta e ricevute conservate subito.

GRASS è **non provata, scaricamento lento**: [timeout920s prima dell’apertura](grass-native-help-cache-timeout.txt),ultima misura22.510.575/684.857.655byte. Il MAIN (`msg_de4d12f56ee9`) autorizza a fine lotto una nuova prova con pacchetti scaricati prima e SHA-256 controllato,senza allargare il budget installa/apri. Un timeout del download non è un difetto della app. ResticBrowser0.3.3: [ZIP→TAR reale](receipts/restic-browser-plain-tar.json),universal/firma/notarizzazionePASS,AppSandboxSTOP;mai aperta.

## Pacchetti scaricati prima della riprova finale

Per le sole GRASS e JASP il MAIN autorizza un predownload in `.prova/proof/prefetch/<id>/`,fuori dal tempo installa/apri. Il helper usa esclusivamente i due nomi/byte/SHA-256 della coppia già misurata:verifica entrambi prima di copiare qualcosa,rifiuta link/traversal e destinazioni già esistenti,poi ricontrolla SHA-256 delle copie nella cache del profilo nuovo. Il backend nativo ricontrolla ancora il digest e conserva firma/notarizzazione/permessi prima dell’apertura. Nessun file personale usato come cache. `package_bytes` nella ricevuta indica la dimensione del pacchetto verificato,anche quando la cache evita il download. I pacchetti preparati restano privati e sono inseriti nell’elenco di pulizia.

[Test predownload](test_prefetch.py):3 test su byte nostri (copia delle due versioni,secondo pacchetto cambiato senza copia parziale,link/traversal/destinazione preesistente). Eseguiti sul Python Apple dell’Air:PASS;11 test apertura/timeout ancoraPASS. [Una misura del download Air](air-download-speed.txt),senza attribuire quella velocità al server GRASS.

## Sola attesa della verifica iniziale macOS

Nuova regola MAIN `msg_8dfeb31ec6d2`,precisata da `msg_12ce013477a7`:dopo lo [STOP JASP](jasp-native-system-verification.txt) è ammessa solo l’attesa senza clic della verifica di prima apertura. Il MAIN estende poi la stessa eccezione a ogni app in prova (`msg_0cf15a70834a`), sempre soltanto dopo la sua richiesta Apri e con il suo nome esatto;il controllo iniziale prima del ciclo resta STOP su qualsiasi finestra.

[Observer](verification-window.swift) solo lettura:proprietario con PID coincidente con `kCGWindowOwnerPID` e percorso eseguibile esatto `/System/Library/CoreServices/CoreServicesUIAgent.app/Contents/MacOS/CoreServicesUIAgent` letto con `proc_pidpath`,un’unica finestra AX completa,testo esatto `Verifico <nome app>…` o `Verifying <nome app>…`,una barra di avanzamento e un solo Annulla/Cancel/«interrompi progresso». Un pulsante senza nome passa soltanto se AXCloseButton/AXMinimizeButton/AXZoomButton. Altri pulsanti,testi,app,finestre o letture incomplete restano STOP. Si continuano a controllare tutti gli agenti di sistema durante l’attesa;scadenza300s e poi STOP. Nessun controllo viene premuto. Il tempo stampato va dalla prima osservazione completa fino alla scomparsa;non è una misura del momento esatto in cui macOS ha iniziato la verifica.

[Test](test_verification_window.py):solo avanzamento→NOTICE/scomparsa→continua;altro pulsante(anche senza nome)→STOP;300s→STOP;owner/app/albero/finestra aggiuntiva invalidi→STOP.4 test Python Apple AirPASS,11 aperture e3 prefetch ancoraPASS;Swift compilatoAir e prova sul nostro PID rifiutata77 senza richieste permessi. Un solo nuovo tentativo JASP autorizzato;nessuna qualifica dal primo STOP.

Tracciamento regola Gatekeeper:[#409](https://github.com/pampa-stack/shiftanything/issues/409). Guardie portachiavi/preferenze57PASS anche dopo la nuova regola;nessuna modifica alle condizioni STOP sui file personali.

Seconda prova JASP: [NON PROVATA, osservatore non funzionante](jasp-native-observer-stop.txt). Il bundle ID reale Apple è `com.apple.coreservices.uiagent`, diverso dal valore erroneamente atteso dal primo observer. Nessun difetto attribuito a JASP. Il controllo owner ora usa PID CG e percorso esatto; fixture dal PID645/percorso registrati e negativi percorso/PID/assenza CG. Il vecchio AX non registrava i subrole dei tre pulsanti vuoti: non vengono inventati. La classificazione AVVISO dell’intero albero reale è stata poi provata nelle due aperture LabPlot: JSON completo e attese0.767s/0.756s nella ricevuta sotto. JASP resta non provata, con il solo ultimo tentativo autorizzato a fine lotto.

Correzione owner ed eccezione generale:Swift compilato su Air,fixture proprietario645/percorso positivo e percorso/PID/assenza CG negativi PASS;6 test policy e11 aperture e3 prefetch PASS su PythonAppleAir. La prima compilazione del fix usava la macro C `PROC_PIDPATHINFO_MAXSIZE` non importabile in Swift;corretta alla sua definizione SDK `4 * MAXPATHLEN` e ricompilata con exit0. Nessuna finestra reale dichiarata AVVISO da questi test.

## Kid3, quarta nuova app Mac

[Ciclo completo](kid3-native-pass.txt):3.10.1 install222.410s/32.617.885B,aperturaAX96nodi e chiusura;controllo normale SourceForge offre3.10.2 (`newer_without_package=None`),aggiorna37.720s/33.712.917B,riapreAX96 e chiude;rimozione nativa0.111s. Entrambe le copie DeveloperID/notarizzazione5433B4KXM8/arm64/permessiPASS prima di Apri ([precedente](receipts/kid3-native-v3.10.1.json),[corrente](receipts/kid3-native-v3.10.2.json)). Nessun promptTCC:6servizi in preflight,zero richieste mostrate;nessun clic o finestra sistema. Zero nuove voci esterne dopo10s,preferenze portachiavi personali invariate,profiloMNICCB46rimosso. Non sono state aperte tracce audio personali o provate funzioni di modifica tag. Mac182→183.

La ricetta usa la fonte ufficiale SourceForge con indice RSS limitato256KiB senza redirect e link/versioni canonici;non inventa repository GitHub. I byte/SHA e URL dei due pacchetti sono pin esatti,nuove versioni non misurate restano visibili senza asset installabili. Il percorso Flathub Linux è conservato. Il commit abilita soltanto Kid3;Scribus/LabPlot/Wireshark/JASP/GRASS restano preparatorie fuori dal codice abilitato.

[Controlli finali Kid3](kid3-checks.txt) su Air:fmt/clippy core-native-ui all-targets,core452+2,native730+20+3,intera suite UI e lingue,wasm core/UI e `cargo xtask wasm` core/web,Pythontools63 senza skip,Node11,aperture11 e prefetch3 PASS. Ignored preesistenti1core/8native. Generatoribuild/check e funzioni genera/verifica PASS;edizione pubblicata33 conservata. Nessuna app aperta dai test.

## Scribus non verificata e prova della finestra

[Ciclo fermato](scribus-native-no-window.txt):1.6.6 install105.361s,solaAXMenuBar insufficiente;controllo normale offre1.6.7 e aggiorna68.584s,ma la corrente non mostra finestra AX/menu/CG. Nessuna qualifica,nessuna ulteriore riprova. Entrambe le copie passano il filtro statico;profilo7TVXQtL1rimosso,processi propri assenti e preferenze personali portachiavi invariate. CleanupSTOP su cookie CleanMyMac preesistente,mai letto/toccato/non attribuito a Scribus. Zero nuovi nomi;non si dichiara PASS del controllo modifiche esterne.

[#411](https://github.com/pampa-stack/shiftanything/issues/411):il MAIN richiede almeno una finestra della app. La barra menu da sola passa ora al controllo CG e non dà successo;errore observer resta STOP. [Due regressioni rosse e12test verdi](menu-window-checks.txt). La vecchia prova Scribus con sola barra menu resta NONVERIFICATA;nessuna qualifica precedente ottenuta così viene dedotta senza finestra.

## Cache e cookie di app già attive

MAIN `msg_f354a33ccdf1`,[#412](https://github.com/pampa-stack/shiftanything/issues/412):NOTICE soltanto per modifica di file preesistente inHTTPStorages il cui nome è il bundle ID esatto o seguito da punto,oppure voceCaches col nome bundle ID esatto. Servono processo già nella baseline e ancora identico perPID/percorso/ora avvio/etichetta;dominio proprio/helper escluso. Rimozioni,link,processi nuovi/riavviati,altre radici e nomiCache simili restano STOP. Nuovi storage di altra app già attiva non vengono copiati o rimossi. Nessun contenuto personale letto,cancellato o ripristinato. La coincidenza è il criterio autorizzato,non una prova generale di chi scrive.

Login item con label identica al bundleID può sostituire il proprio nome processo:il percorso reale viene letto con`proc_pidpath`,confrontato di nuovo e accoppiato alla data avvio;le app con label application conservano anche il confronto pgrep sul percorso. [61test guardia/cleanup e confronto reale del solo processo CleanMyMacPID863](other-app-storage-checks.txt) PASS. Questo controllo successivo non cancella lo STOP della vecchia baseline Scribus.

Mainc9753524unita in867c1d84 eAirriallineata9550359e SHA40controllato. [Verifiche postmerge](main341-checks.txt):fmt/core454+2/native730+20+3/UIlingue/wasm/Python63noskip/Node11/guard61/helper27PASS. ClippyROSSOanche [mainpuro](main341-clippy-baseline.txt),ServicesGuard campo0mai lettoMac,ticket[#414](https://github.com/pampa-stack/shiftanything/issues/414),fixPR[#413](https://github.com/pampa-stack/shiftanything/pull/413)delMAIN. Nessunallow o testindebolito. MAINd568autorizza altritest eLabPlot;clippydaripetereappena413unita. Nuovi storage di altra appbaseline:STOPanchealprimocontrollo,61testguardieripetutiPASS. Conteggi183Mac/341Linux/108Windows.

## Cache dei demoni già attivi

Il MAIN `msg_a1a2bc347122` estende #412 a processi launchd senza bundle `.app`, come `com.apple.remindd`. Una voce **preesistente modificata** Caches con nome esatto bundle ID o etichetta, oppure file HTTPStorages con quel nome o suffisso separato da punto, è AVVISO solo se il processo esisteva alla baseline e conserva PID, percorso eseguibile, ora di avvio ed etichetta. Per i demoni il percorso kernel deve coincidere con il percorso osservato; serve un file eseguibile regolare. Un eseguibile dentro il profilo della app provata non dà mai l'eccezione, anche con etichetta diversa. Nessun contenuto personale letto, toccato o ripristinato. Nuove voci, rimozioni, symlink, nomi simili, processi nuovi o riavviati restano STOP.

[Regressione e63test Air](remindd-storage-checks.txt). Il [primo tentativo LabPlot](labplot-native-remindd-stop.txt) resta NON PROVATO: vecchia finestra AX reale, ma aggiornamento interrotto e controllo modifiche esterne non passato. Nessuna attribuzione della cache a LabPlot; profilo rimosso e portachiavi invariato. Il MAIN autorizza un solo nuovo ciclo da zero dopo questi test.

Main #413 unita in `aef741ab`: [fmt e Clippy Mac core/native/UI all-targets verdi, guard63 e helper27 verdi](main413-checks.txt). La vecchia controprova rossa di main resta storica; nessun lint silenziato. La sonda ignorata viene allineata al codice prima delle verifiche. La finestra Verifico ammessa registra ora anche il JSON AX completo, già limitato dalla policy al testo esatto della app, progress e pulsante Annulla; nessun clic.

## LabPlot, quinta nuova app Mac

[Ciclo completo](labplot-native-pass.txt):2.12.0 installata in433.736s, vera finestra AX Project414nodi e chiusura; controllo normale KDE offre2.12.1 (`newer_without_package=None`), aggiornamento111.003s, seconda finestra AX Project414 e chiusura; rimozione nativa0.120s. Entrambe le copie arm64 sono firmate Developer ID e notarizzate5433B4KXM8, permessi staticiPASS ([precedente](receipts/labplot-native-v2.12.0.json),[corrente](receipts/labplot-native-v2.12.1.json)). Quattro servizi TCC in preflight, zero prompt. Le due verifiche macOS esatte spariscono spontaneamente in0.767s/0.756s: ricevuta JSON AX completa, nessun clic o risposta.

La nuova preferenza UserFeedback viene salvata e rimossa per percorso esatto; il backup resta privato fuori Git. Zero nuove voci esterne dopo10s, portachiavi personale invariato, profiloPh48rOoO rimosso e processi propri assenti. Il primo STOP remindd rimane NON PROVATO nella sua ricevuta storica. Non sono stati aperti dati personali o provate funzioni di analisi. Mac183→184.

La fonte è la directory stabile ufficiale KDE, limitata256KiB senza redirect; i soli pacchetti misurati hanno URL, dimensione e SHA esatti, con la precedente nell’archivio Attic. Versioni nuove restano visibili senza asset installabili finché non misurate. Link estranei, traversal, Intel e prerelease non passano; Flathub Linux conservato. Questo commit aggiunge soltanto LabPlot alle ricette già verificate.

[Controlli finali LabPlot](labplot-checks.txt):fmt/clippy core-native-UI all-targets, core454+2, native731+20+3, UI170 e tutte le lingue, wasm core/web, Python63 senza skip, Node11, guard63 e helper27 PASS Air. Primo interprete Python privo di cryptography: errore dichiarato, poi ripetizione completa su Homebrew già dotato della dipendenza. Sorgenti e sonda pubblica identici a quelli testati; generatori PASS, edizione33 invariata.
