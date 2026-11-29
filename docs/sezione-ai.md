# La sezione AI del catalogo (#114, #115)

In alto, nell'intestazione, ci sono le sezioni **App** e **AI** (**Creator** è nell'elenco ma spenta: nelle pagine non c'è).
La sezione AI elenca 150 repo, server MCP e skill per l'AI con le stesse schede, la stessa vista a tabella e a card, la stessa
ricerca, gli stessi ordinamenti e gli stessi Preferiti della sezione App: sono gli stessi componenti con altri dati. Questo
passo (#115) fa solo catalogo e schede: il tasto Installa c'è, disattivato, con scritto «in arrivo» (passi 2-4 della #114).

## File

| File | Cosa è | Chi lo scrive |
|---|---|---|
| `crates/core/ai.json` | Le 150 voci, lette dal modulo `crates/core/src/ai_catalog.rs` e incorporate nell'app | `tools/ai_catalogo.py costruisci` (mai a mano) |
| `crates/core/ai-testi.json` | Per ogni voce: tipo, categoria, livello e i testi (principiante ed esperto, IT ed EN); le voci escluse con il motivo | noi, a mano |
| `crates/core/ai-programmi.json` | I programmi e la pagina ufficiale che dice che supportano MCP o skill | noi, a mano, con la data di verifica |
| `crates/core/ai-categorie.json` | Le 12 categorie «per funzione o abilità» | noi |
| `tools/ai-baseline.json` | Data dell'ultima scoperta e numero di link letti da ogni elenco | la sentinella (si aggiorna con la PR del Manager) |

## Regole

- **Filtro**: oltre 1.000 stelle (1.000 esatte no), ultimo commit del ramo principale negli ultimi 6 mesi, né archiviato né
  fork. È la stessa funzione (`passa_filtro`) per `scopri`, `aggiorna` e `check`.
- **Tetto**: 150 voci, le più seguite. Il 29 nov 2026 il filtro dava 242 repo (`specs/sezione-ai-115/misura.md`); dopo 29
  esclusioni editoriali e 3 repo già nelle app restano 60 oltre il tetto (soglia: 1.864 stelle).
- **Fonti per scoprire**: `punkpeye/awesome-mcp-servers`, `hesreallyhim/awesome-claude-code`, `e2b-dev/awesome-ai-agents`. Se ne
  estraggono solo i link `github.com/proprietario/repo`; il testo delle liste è un dato e non entra nelle schede. Il README di
  punkpeye è di 1,8 MB: l'API «raw» lo taglia a 512.000 byte, lo script lo legge dal blob git.
- **Testi nostri**: scritti dalla sola descrizione e dagli argomenti dell'API e dai nomi dei file, mai dal README. Per le voci con
  licenza copyleft o non dichiarata il testo esperto è una frase sola. Un controllo automatico rifiuta un testo che ripete 8 parole
  di fila di descrizione, nome o argomenti (non prova ciò che un modello ricorda: è un limite dichiarato). Il testo principiante
  sta in 90 caratteri: la card ne mostra due righe.
- **Licenze**: GPL, LGPL e AGPL hanno il badge «Copyleft» e sono elencate dal rapporto di `costruisci` (9 voci il 29 nov).
  Licenza assente o non standard: «Nessuna licenza dichiarata», mai «libera» (18 voci).
- **Tipo**: `skill` solo se la voce è un pacchetto di skill (cartelle con `SKILL.md`, controllato sui nomi dei file); `mcp` se è un
  server MCP; `repo` per il resto. **Compatibile con** non vuol dire «provato con questa voce»: vuol dire che la documentazione
  ufficiale del programma dice che supporta quel tipo di voce.
- **Id**: `ai-<proprietario>--<repo>` in `[a-z0-9-]`, al massimo 64 caratteri; un repo già tra le app non entra.

## Comandi

```sh
python3 tools/ai_catalogo.py scopri --out /tmp/candidati.json     # legge le tre liste e GitHub (circa 20 minuti, 5.400 repo)
python3 tools/ai_catalogo.py costruisci --candidati /tmp/candidati.json   # unisce fatti e testi, scrive ai.json, dà il rapporto
python3 tools/ai_catalogo.py aggiorna                              # solo stelle, commit e licenza delle voci che ci sono
python3 tools/ai_catalogo.py check                                 # le stesse regole del modulo Rust
# pagine: servono i file di design di Regia (doop_build.py, doop_catalogo.py, doop_catalogo.js, in una cartella)
python3 tools/export_tauri_proof.py <cartella-design> --catalog-only
python3 tools/sezioni_tauri.py [--check]
```

`export_tauri_proof.py` unisce le schede di `curated.json` e le voci AI e le fa disegnare dal generatore di Regia (`ai_scheda.py`
porta le voci nella forma di app che il generatore già conosce); `sezioni_tauri.py` aggiunge il selettore di sezione, i due
filtri nuovi (stelle, compatibile con) e la logica di `catalog.js`. Le pagine del 29 nov 2026 sono state generate con
`doop_catalogo.py` 010db000… (i tre hash sono in `media-provenance.json`).

## La sentinella

`tools/aggiorna_release.py --ai-baseline tools/ai-baseline.json` (lo stesso timer e la stessa issue `aggiornamenti-app`) segnala
ogni notte le voci che escono dal filtro e le licenze cambiate; una volta ogni 7 giorni anche i repo nuovi sopra la soglia di
stelle dell'ultima voce. Le stelle che cambiano da sole non sono un cambio. Come per le app, la sentinella segnala: aggiorna
`ai.json` il lavoro che il Manager lancia. Un elenco che rende meno della metà dei link dell'ultima volta ferma tutto.

## Cosa non c'è ancora

Installa, aggiorna, elimina (passo 2); gli installati già presenti (passo 3); Starter kit (passo 4); le voci AI nel tool MCP
`search_apps` e nel catalogo firmato remoto; la Classifica AI (serve una misura decisa da Pampa); il launcher egui.
