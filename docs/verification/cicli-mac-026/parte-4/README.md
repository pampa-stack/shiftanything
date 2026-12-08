# Cicli Mac 0.26, parte 4

Stato corrente: cinque nuove app Mac qualificate, Mac179→184: Frescobaldi, TigerVNC, LibrePCB, Kid3 e LabPlot. Le ricevute sotto distinguono cicli conclusi, tentativi fermati e preparazioni.

[Controlli finali dopo main #418](main418-checks.txt): Air allineata allo SHA40 c0c53b67, fmt/Clippy/core/native/UI/wasm/Python/Node/guardie verdi. Conteggi correnti Mac184/Linux343/Windows108; i cicli delle altre candidate proseguono nella parte5.

Il MAIN ha riaperto le prove alle12:35UTC dell’8 dicembre, dopo la prova updater. Una sola app alla volta, solo app mai verificate, HOME/portachiavi/Cestino privati. Nessun tocco a ShiftAnything installato o al suo profilo. Nessuna immagine Mac: soltanto testo AX. Una finestra di sistema ferma la prova, senza clic o risposta.

Inventario A prima/durante/dopo: preferenze anche ByHost, Application Support, Caches, Saved Application State, HTTPStorages, WebKit e `~/.config`. Voci preesistenti modificate o rimosse: STOP. Le nuove voci vengono tutte salvate e verificate prima di rimuovere soltanto gli esatti percorsi pianificati; ricontrollo dopo10s. Il metodo non è una sandbox e non osserva le modifiche dentro directory già presenti.

## Eccezione precisa per gli elementi recenti di macOS

Dopo lo STOP OpenRA, il MAIN (`msg_8d058d3f73c2`) autorizza **soltanto** la cartella reale `~/Library/Application Support/com.apple.sharedfilelist` e i suoi file: `sharedfilelistd` aggiorna gli elementi recenti quando LaunchServices apre una app. Una modifica osservata a questa voce già esistente viene registrata come **«modificata dal sistema, non toccata»**. Il helper non ne legge i valori, non cancella e non ripristina nulla. Non si attribuisce la scrittura alla app provata.

L’eccezione usa il percorso dell’account reale, non il suo prefisso né un nome simile. Symlink, cartelle omonime in altre radici e rimozione della voce restano STOP. Una nuova cartella degli elementi recenti non viene salvata o rimossa automaticamente: STOP. Le altre eccezioni ai soli plist Apple già approvate sono in `system_preferences.py`; ogni altra voce preesistente cambiata resta STOP. Lo snapshot attuale osserva la cartella al primo livello: la funzione di policy riconosce anche i suoi file, ma non aggiunge una scansione ricorsiva dei contenuti personali.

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
