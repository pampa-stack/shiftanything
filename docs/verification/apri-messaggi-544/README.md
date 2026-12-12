# Messaggi di Apri sulla punta della #544

Base richiesta: `2e542109e8a6e422e886e8521151ceff13df0377`.
Host: VPS1 (`vps-builder`), Linux x86_64. Avvio verificabile: 2026-12-10T16:09:45Z;
avvio della prima prova Cargo: 2026-12-10T16:11:48Z.

## Verifica dei rilievi e ricerca preventiva

Letti la PR #544 e il suo commento di revisione del 10 dicembre, e controllati i
punti nel codice prima di modificarli. `is_launch_opening` include il messaggio
senza finestra e `on_job_finished` lo sostituisce con una conferma di apertura,
perdendo l'indirizzo. Il controllo Linux osserva il processo: accetta anche una
terminazione con codice zero; non osserva finestre. Gli altri percorsi di avvio
non offrono una verifica della finestra. Il precedente test UI inserisce una
richiesta accettata e pretende una conferma di apertura: protegge l'affermazione
errata invece del comportamento desiderato.

Ricerca GitHub su PR aperte e chiuse (`apri`, `289`, `service launch`) e issue
(`apri`), elenco delle PR aperte, lettura della punta remota #544 e della storia
dei due file su `origin/main` (`9600cd89af83df00690603b389eb1d95ca2887f0`).
Controllati i commit dei rami aperti che modificano i file interessati:
#551, #544, #541, #537, #517 e #328. Nessuna correzione equivalente trovata.
Il fetch del riferimento Dependabot Actions ha rifiutato un aggiornamento non
fast-forward; quel ramo riguarda workflow e non la correzione dei messaggi.
#546 esclusa dal lavoro, nessuna modifica o scrittura sulla PR del proprietario.
Nessun commento di rivendicazione aggiunto: incarico di implementazione già
assegnato come unico dal coordinatore, su ramo isolato.

## Correzione e prova

La UI conserva il messaggio riuscito restituito dal backend. Un servizio mantiene
sia l'indicazione senza finestra sia l'indirizzo. I percorsi generico e Flathub
confermano soltanto `Launch request accepted`. Errori iniziali e durata del
controllo esistente rimangono invariati; non si aggiunge osservazione di finestre.
La nuova chiave di messaggio passa dal sistema i18n, con inglese nei cataloghi
completi; le traduzioni restano al progetto dedicato.

Il caso sintetico di Memos, scritto qui senza dati o applicazioni esterne, passa
un normale `Event::JobFinished` con `127.0.0.1:5230` attraverso `LauncherUi::handle`.
Controlla messaggio e indirizzo nel toast e nel risultato di automazione. Il test
della richiesta è corretto per impedire che una semplice accettazione diventi
un'apertura. Il test nativo esistente avvia soltanto uno script temporaneo che
scrive un marcatore e termina normalmente dopo sei secondi: nessuna finestra.

Si usa il ciclo di regressione della skill diagnosing-bugs: ipotesi multiple e
strumentazione non servono per questa trasformazione esplicita del messaggio;
la prova attraversa direttamente il punto difettoso, prima della correzione.

## Banco e limiti

Cargo serializzato sul target del banco Linux già esistente, senza pulizie,
`CARGO_BUILD_JOBS=2`, `nice -n 10`, lock
`/mnt/dati/tmp/regia028-vps1-cargo.lock` e lock nativo del target Cargo.
Nessuna installazione di app, VM, Mac, merge, deploy o nuova dipendenza.
Le prove sono sintetiche: non dimostrano l'apertura di una finestra reale né
l'avvio reale di Memos. Il controllo dell'indirizzo protegge il messaggio di un
servizio che il backend ha già dichiarato avviato.

## Esiti sulla base

Con sole modifiche ai test e logica produttiva alla punta richiesta:

```sh
cargo test --locked -p artcraft-launcher-ui-egui --lib app::tests::a_ -- --test-threads=1
```

Terminato prima di 2026-12-10T16:19:58Z, exit 101: 10 passati e 2 falliti.
I due fallimenti sono esattamente le regressioni cercate:

```text
a_launch_request_stays_a_request ... FAILED
a_service_launch_keeps_its_address_and_windowless_status ... FAILED
[("Memos is open", false)]
```

La patch dei soli test usata per la prova UI è conservata nel banco in
`/mnt/dati/tmp/regia028-544-evidence/regression-tests.patch`, SHA-256
`0d9b0a705bbfa0db79a75e361f3bbaf9d98266a336939ba2fac591d67105f49c`.
I log completi del banco sono in `/mnt/dati/tmp/regia028-544-evidence/`;
sono prove temporanee e non vengono aggiunti al repository.

Backend ancora alla base (UI già corretta), prova nativa:

```sh
cargo test --locked -p artcraft-launcher-native --lib launching_returns_before_the_startup_watch_ends -- --test-threads=1
```

Avvio 2026-12-10T16:19:41Z, conclusione prima di 2026-12-10T16:24:46Z,
exit 101: un fallimento, con `MaterialCraft is open`. Il marcatore temporaneo
prova l'esecuzione dello script; nessuna finestra è creata dal programma.

La suite nativa completa (970 test di libreria più integrazioni) non è eseguita
per questa correzione di messaggi: sul banco Linux condiviso si eseguono i test
filtrati `launch`, compresi controllo asincrono, errori iniziali e avvio lento,
oltre a Clippy su tutti i target dei due crate e alla suite UI completa.
È una deroga al SHOULD della suite completa, per contenere il lavoro sul banco
condiviso mantenendo la copertura del comportamento modificato.

## Esiti sulla correzione

```sh
cargo fmt --all --check
cargo test --locked -p artcraft-launcher-ui-egui -- --test-threads=2
```

Entrambi verdi. Suite UI avviata alle 2026-12-10T16:24:28Z e terminata prima di
2026-12-10T16:29:45Z: 184 test di libreria, tutti i test di integrazione (compresi
151 test di rendering), nessun fallimento o test ignorato. I due test di
regressione UI prima rossi passano, così come il test dell'errore iniziale.

```sh
cargo clippy --locked -p artcraft-launcher-native -p artcraft-launcher-ui-egui --all-targets -- -D warnings
```

Verde, concluso prima di 2026-12-10T16:30:35Z. I messaggi Cargo sui tre patch
`egui_*` inutilizzati sono preesistenti; nessuna soppressione di lint aggiunta.
La suite UI completa totalizza 354 test passati.

```sh
cargo xtask wasm
```

Verde, concluso prima di 2026-12-10T16:35:02Z: `artcraft-launcher-core` e
`artcraft-launcher-web` compilano per `wasm32-unknown-unknown`, includendo la UI
condivisa. Nessuna modifica ai workflow o agli strumenti di compilazione.

```sh
cargo test --locked -p artcraft-launcher-native launch -- --test-threads=2
```

Verde, avvio 2026-12-10T16:34:28Z, conclusione prima di
2026-12-10T16:36:59Z: 51 test di libreria e un test di integrazione passati,
nessun fallimento o test ignorato. I test fuori dal filtro non sono eseguiti.
Passano il test asincrono che sulla base falliva, i due casi di chiusura con
errore all'avvio (immediata e dopo sei secondi) e il test del servizio sintetico
esistente che verifica quale processo risponde e il suo arresto su richiesta.
Nessuna app di terzi è stata installata o avviata dai casi di prova.

## Consegna

Un solo commit su `fix/544-launch-messages`, figlio diretto della punta richiesta,
a disposizione del proprietario per il cherry-pick; nessuna PR nuova o modifica
alla PR #544. SHA finale e UTC del push sono nel referto di consegna al
coordinatore. Nessun merge, rilascio o deploy. Il target condiviso e i log del
banco restano disponibili, senza alcuna pulizia. `cargo xtask ci` e la suite
nativa completa non eseguiti; nessuna verifica reale di finestre o app esterne.
