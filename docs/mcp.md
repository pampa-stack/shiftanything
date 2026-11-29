# Sh*ftAnything: collegare un agente locale

Apri **Collega agente** nel launcher. Scegli JSON (Claude Desktop, Cursor, LM Studio), VS Code oppure TOML (Codex), quindi **Copia configurazione** e incolla nelle impostazioni MCP del client. Il launcher prepara il server e il catalogo soltanto nel proprio profilo; non modifica le configurazioni dei client e non li riavvia. Richiede [uv](https://docs.astral.sh/uv/getting-started/installation/). Il launcher risolve un eseguibile assoluto dal PATH o dalle directory utente `.local/bin`, `.cargo/bin` e dalle directory di sistema Homebrew/Unix: la configurazione funziona anche con client avviati dal Finder senza PATH della shell. La prima esecuzione di uv risolve la dipendenza fissata `mcp==1.30.0`.

Il client avvia il server con trasporto stdio e con `--automation-read-root`, `--automation-write-root` e `--bridge-root` limitati alla cartella `automation` di Sh*ftAnything. Non rimuovere queste opzioni. Per usare soltanto il catalogo dal checkout:

```sh
uv run tools/mcp_catalogo.py --automation-read-root "$PWD" --automation-write-root "$PWD"
```

Nel catalogo, `agent` di ogni app è un elenco: voci `api`, `cli`, `mcp` con fonte, data del controllo e tipo di accesso. Un elenco vuoto significa «non ancora controllato», mai «non esiste»; una sola voce `none` significa «controllato, niente trovato». `search_apps` filtra con `control`: `mcp`, `cli`, `api`, `none`, `unchecked` (`unknown` resta come sinonimo di `unchecked`). Ogni app porta anche `agent_label`, ciò che la sua scheda mostra: «MCP disponibile» per un MCP ufficiale; «MCP della community · ★ 120 · GPL-3.0» per un MCP della community con almeno 5 stelle, sempre con la licenza (se manca: «licenza non indicata»); sotto 5 stelle la voce resta in `agent` ma non dà etichetta, e `control: mcp` non la conta. Poi vengono CLI e API. La forma di `agent` è cambiata rispetto a `{kind, source}`; formato e regole in [agent-control](agent-control/README.md).

`kit_rankings` (sola lettura) dà la classifica della pagina Kit → Classifica, con le stesse righe nello stesso ordine. `ranking` vale `confirmed` (predefinito: una riga per software a pagamento di SH*FTER, con quante app del catalogo hanno almeno una funzione confermata da una fonte; conta alternative documentate, non misura popolarità né qualità) oppure l'id di un sondaggio pubblicato (`design-it`, `architecture-aibd`, `companies-moss`: cifre del sondaggio, con `publisher` e `source`). Ogni riga ha `position`, `paid`, `value` (`unit`: `count` o `percent`), `apps` (id da leggere con `get_app`) e `compare_profile` (da passare a `compare_apps` come `profile_id`); i testi arrivano come `{it, en}`. Un id sconosciuto restituisce l'elenco valido in `available`. Il tool non conta né ordina nulla: legge `classifica.json`, che il core del launcher genera con `cargo run -p artcraft-launcher-core --example classifica > crates/core/classifica.json`. Un test del core fallisce se il file non è ciò che il core calcola, e un test della finestra legge lo schermo e fallisce se numeri o ordine differiscono dal file.

Senza `--bridge-root` sono disponibili soltanto `catalog_filters`, `search_apps`, `get_app`, `comparison_profiles`, `compare_apps` e `kit_rankings`. Il server rifiuta l'avvio senza entrambe le root. Non espone shell, script, argomenti di avvio, percorsi o URL forniti dall'agente.

## Comandi reali del protocollo

Questi sono nomi di tool e relativi argomenti JSON da chiedere al client MCP, non comandi shell:

```text
catalog_filters {}
search_apps {"query":"Granola","level":"base"}
search_apps {"query":"Linear"}
search_apps {"query":"OCR"}
get_app {"app_id":"handy"}
kit_rankings {}
kit_rankings {"ranking":"design-it"}
get_inventory {}
request_action {"operation":"install","app_ids":["handy"]}
get_request_status {"request_id":"<ID restituito dalla richiesta>"}
```

Con bridge attivo, il launcher deve rimanere aperto. **Verifica connessione** controlla la presenza di uv e un tool realmente chiamato nell'ultimo minuto. Senza una chiamata recente mostra un risultato negativo; non simula una connessione. La verifica riguarda questo server e questo profilo, non certifica che un particolare client sia configurato.

`request_action` ammette `install`, `update`, `open`, `remove`, `update_all` e `cancel`, esclusivamente per ricette native curate e identità repository corrispondenti. Una scheda informativa non basta. `update_all` richiede una lista esplicita di app installate con aggiornamento disponibile. La UI rivalida lo stato all'approvazione; il backend conserva separatamente la presenza attesa per installazione e aggiornamento. Aggiornare un'app assente viene rifiutato.

Ogni richiesta va approvata o rifiutata nella UI. Le conferme native di destinazione/rimozione rimangono operative. Chiudere la conferma interrompe l'azione. La coda su disco ha capienza uno: il server pubblica un JSON già chiuso con hard link atomico esclusivo. Una richiesta occupata o un link inatteso non viene sovrascritto.

## Esiti e storico

`queued` e `approved; native operation requested (not completed)` non significano completamento. `get_request_status` restituisce l'esito nativo per ciascuna app in `outcomes`. Un avvio riuscito significa che la richiesta nativa di avvio è stata accettata; non certifica che la finestra dell'app sia rimasta aperta. Errori e annullamenti rimangono distinti. Inventario e risultati riportano anche se lo snapshot è scaduto. ID sconosciuti non diventano installazioni.

Lo storico della finestra **Collega agente** appartiene alla sessione aperta, con limite di 256 voci. Non è un registro persistente di audit. I tool di sicurezza presenti nel catalogo restano metadati: non vengono esposte funzioni di attacco.

## Prove riproducibili

```sh
uv run tools/verify_mcp.py
cargo test -p artcraft-launcher-core automation --lib
cargo test -p artcraft-launcher-native approved_update --lib
cargo test -p artcraft-launcher-ui-egui agent_approval --lib
```

Lo script stdio usa directory IPC temporanee e distingue esplicitamente i fixture dagli esiti di esecuzione nativa. Le prove complete attraverso MCP, UI e motore con un pacchetto ufficiale restano da completare: vedi [registro PRO-371](verification/pro-371.md).


### Ciclo con fixture macOS proprio

Il test `scoped_mcp_egui_approval_executes_native_fixture_lifecycle` usa un client stdio reale, il bridge a file nativo e pulsanti egui interrogati tramite AccessKit. L'adapter di test esegue le primitive native su due DMG unsigned propri (0.6.0 → 0.7.0), controlla l'esecuzione reale del binario e sposta la copia nel cestino temporaneo. Non è una certificazione di firma/download ufficiali o della coda lavori di produzione. Non apre finestre sul desktop e non tocca installazioni esistenti.

```bash
PATH="$HOME/.cargo/bin:$PATH" \
CARGO_TARGET_DIR=/Users/pampa/Documents/shiftanything/target CARGO_BUILD_JOBS=2 \
SHIFTANYTHING_FIXTURE_LANG=it \
SHIFTANYTHING_MCP_FIXTURE_SCREENSHOTS=/tmp/shift-mcp-fixture-it \
cargo test -p artcraft-launcher-native scoped_mcp_egui_approval_executes_native_fixture_lifecycle -- --nocapture
```

Richiede macOS e `uv`; il catalogo e il server sono materializzati sotto un nuovo profilo `tempfile`, eliminato alla fine. `SHIFTANYTHING_FIXTURE_LANG=en` ripete i pulsanti inglesi. Gli screenshot restano nella cartella indicata. L'esito va letto nel registro: la sola presenza del test non ne certifica il passaggio.
