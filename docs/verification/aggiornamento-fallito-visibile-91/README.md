# Prova dal vivo: il controllo aggiornamenti fallito si vede (#91)

29 nov 2026, VPS2. Le sei catture e la prova MCP sono sul ramo unito con la base fino a `77ce7be8` (#122); dopo l'ultima unione (base `948c3006`, #124, testa `50b57f78`) ho rifatto da capo i controlli e due casi dal vivo (IT rete staccata, EN rete attiva: stesso esito, barre rilette). App Tauri **non isolata** in debug, costruita con l'indirizzo vero
degli aggiornamenti (`https://github.com/pampa-stack/shiftanything/releases/latest/download/latest.json`; la 0.22.0 è l'ultima) e con
`SHIFT_UPDATE_CHECK_PROOF=1` (solo build di debug: salta il controllo «installata come pacchetto»; l'installazione resta rifiutata).
Xvfb 1440×900, HOME usa e getta, dentro `bwrap`: **rete staccata** = nessuna interfaccia di rete (certificati e resolver presenti, come
su un computer con la rete caduta); **rete attiva** = `--share-net`. Una cartella nuova per ogni prova. Script in `prova-dal-vivo/`.
Le catture intere sono lette una per una; `barra-*.png` è il ritaglio della barra in basso, ingrandito 2×. Nessuna cattura è di un Mac.

| Caso | Barra in basso (letta) | `launcher_update` nello snapshot per agenti |
|---|---|---|
| IT, rete staccata (`it-rete-staccata.png`) | «Controllo aggiornamenti non riuscito · rete non raggiungibile» | `status: error`, `last_check: {outcome: failed, reason: network}` |
| IT, rete attiva (`it-rete-attiva.png`) | «Aggiornamenti controllati · nessuna novità» | `status: idle`, `last_check: {outcome: up_to_date}` |
| EN, rete staccata (`en-rete-staccata.png`) | «Update check failed · network unreachable» | come sopra |
| EN, rete attiva (`en-rete-attiva.png`) | «Checked for updates · nothing new» | come sopra |
| IT, finestra larga 1200 px, rete staccata (`it-1200-rete-staccata.png`) | la riga resta intera, con «PRONTO», la riga dell'elenco e il marchio | come sopra |

La riga sta accanto a quella dell'elenco verificato e non nasconde né l'una né il marchio Promptica. La fascia in alto non compare in nessuno
dei casi (non c'è nessuna novità da installare). L'ora del controllo sta nel `title` della riga, non nel testo.

**Larghezza.** A 1000 px e anche a 1200 px la grafica intera esce dalla finestra (filtri, bottoni dell'intestazione): è un limite che c'era già,
non della barra. A 1200 px la riga dell'aggiornamento resta intera e la riga dell'elenco si accorcia con i puntini (testo intero nel `title`).
A 1000 px il piè di pagina è tagliato dal bordo come il resto della pagina; non l'ho corretto perché è tutta la pagina a non ridursi.

## Agenti

`prova-dal-vivo/mcp-get-inventory.txt`: con l'app in esecuzione e senza rete, il vero server MCP (`mcp_catalogo.py`, `mcp==1.30.0`) risponde a
`get_inventory`, due volte di seguito, con `stale: false` e `launcher_update.last_check = {outcome: failed, reason: network}`. Una prova precedente sotto
carico (VPS2 a load 30) aveva dato `stale: true` per lo snapshot più vecchio di 10 s: è il comportamento previsto, ripetuta a macchina meno carica.
`/v1/inventory` è provato dal test `an_agent_reading_the_inventory_sees_that_the_launcher_update_check_failed` (stesso snapshot).

## Trovato dalle prove e corretto

1. Il primo giro dava «GitHub non risponde» senza rete: il sandbox non aveva i certificati (errore di costruzione del client). Ora un client che non si costruisce è `other`.
2. Il testo «GitHub non risponde» era falso per un 404/5xx (GitHub ha risposto): ora «risposta di GitHub non valida».
3. Il test di un corpo troncato ha mostrato che per reqwest è un errore di decodifica, come un JSON sbagliato: si distingue guardando se fra le cause c'è l'errore del parser JSON.
4. A finestra stretta «PRONTO» toccava la riga dopo e il marchio andava a capo: spazio di 14 px e marchio che non si restringe.

## Controlli sul codice unito

fmt e clippy `-D warnings` (core, native, ui-egui, app Tauri) senza avvisi; test Rust dei 4 crate 1414 su 1414 (`--test-threads=2`); test Python 225 su 225 (con `mcp==1.30.0`);
test node 25 su 25; `catalogo_remoto.py check` senza differenze. `export_tauri_proof.py` non rilanciato: legge la cartella di design di Regia e rigenera le pagine HTML,
che questo lavoro non tocca (cambiano solo `native.js`, `numbers.js`, `proof.css`).

## Cosa non è provato qui

- I motivi `server` (GitHub risponde male) e `release` (firma mancante, indirizzo del pacchetto non fidato) sono provati dai test con errori veri del client, non dal vivo.
- Windows e macOS: stesso codice, non rifatto sul Mac né sulla VM Windows (e nessuna cattura di Mac nel repo, per la regola nuova).
- Screen reader: la regione `role=status` non è stata provata con uno screen reader.
