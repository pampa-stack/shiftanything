# La sezione AI del catalogo (#114, #115)

La sezione AI elenca 461 repo, server MCP e skill per l'AI, con le stesse schede della sezione App (stessi componenti, altri dati).
Questa è la **parte dati** del passo 1 (#115): catalogo, programmi, testi, script con i filtri, sentinella e il test che ogni voce
genera la sua scheda. Le schermate (barra delle sezioni, schede e filtri a schermo, tasto Installa «in arrivo») seguono
`specs/sezioni-nuove/DESIGN.md` e arrivano con la seconda PR; nessuna pagina cambia in questa.

## File

| File | Cosa è | Chi lo scrive |
|---|---|---|
| `crates/core/ai.json` | Le 461 voci, lette dal modulo `crates/core/src/ai_catalog.rs` e incorporate nell'app | `tools/ai_catalogo.py costruisci` (mai a mano) |
| `crates/core/ai-testi.json` | Per ogni voce: tipo, categoria, livello e i testi (principiante, intermedio ed esperto, IT ed EN); le quote per categoria e le voci escluse con il motivo | noi, a mano |
| `crates/core/ai-programmi.json` | I programmi e la pagina ufficiale che dice che supportano MCP o skill | noi, a mano, con la data di verifica |
| `crates/core/ai-categorie.json` | Le 15 categorie «per funzione o abilità» | noi |
| `tools/ai-baseline.json` | Data dell'ultima scoperta e numero di link letti da ogni elenco | la sentinella (si aggiorna con la PR del Manager) |

## Regole

- **Filtro**: oltre 1.000 stelle (1.000 esatte no), ultimo commit del ramo principale negli ultimi 6 mesi, né archiviato né
  fork. È la stessa funzione (`passa_filtro`) per `scopri`, `aggiorna` e `check`.
- **Tetto**: 500 voci; la selezione è per quote per categoria (`quote` in `ai-testi.json`, somma 461 il 30 nov 2026), così
  `costruisci` riproduce la stessa scelta. Il filtro, letto alla fonte il 30 nov 2026, dava 942 repo sopra soglia.
- **Fuori per regola editoriale**: le repo il cui scopo principale è aggirare le regole di una piattaforma (download senza
  watermark, raccolta massiva di dati, anti-bot, CAPTCHA solver, bypass di verifiche) o copiare il lavoro altrui (clonare
  siti, design o video) restano fuori con il motivo in `ai-testi.json` (`esclusi`), anche se passano il filtro.
- **Senza filtri (Pampa, 13 dic)**: i modelli e gli strumenti che tolgono i filtri di rifiuto di un modello (es. Heretic, modelli
  «abliterated», «uncensored») **entrano**. Non è una ragione di esclusione: lo scopo è un uso diverso dello stesso modello, non
  aggirare una piattaforma altrui. In `ai-testi.json` la voce porta `"senza_filtri": true`; `costruisci` lo copia in `ai.json` e la
  card mostra il badge «Senza filtri» (`data-ai-unfiltered`) con la nota sul rischio. Restano fuori, come prima, le voci il cui scopo
  è aggirare le regole di un sito o di un servizio (anti-bot, CAPTCHA, bypass di verifiche) o copiare il lavoro altrui. Il segno
  `senza_filtri` si mette a mano, guardando descrizione e argomenti dell'API (parole come `uncensored`, `abliterated`, `heretic`),
  mai il README: oggi nessuna delle 458 voci lo ha, le prime arrivano con la scoperta a più fonti (PR 8).
- **Fonti per scoprire**: le 7 liste awesome in `crates/core/ai.json` (`sources`), la ricerca GitHub per topic e i nomi
  espliciti dei ticket. Se ne estraggono solo i link `github.com/proprietario/repo`; il testo delle liste è un dato e non
  entra nelle schede. Il README di punkpeye è di 1,8 MB: l'API «raw» lo taglia a 512.000 byte, lo script lo legge dal blob git.
- **Testi nostri**: scritti dalla sola descrizione e dagli argomenti dell'API e dai nomi dei file, mai dal README. Tre livelli:
  principiante (90 caratteri: la card ne mostra due righe), intermedio (200) ed esperto (420). Per le voci con licenza
  copyleft o non dichiarata il testo esperto è una frase sola. La licenza non si nomina nei testi: è già un campo della
  scheda. Ogni expert dice qualcosa di tecnico sulla voce (come funziona, su cosa gira, un limite pratico). I controlli,
  uguali in Python e in Rust, rifiutano: beginner nella forma «nome: categoria» (`E_BEGINNER_STAMPO`), parole italiane
  senza l'accento dovuto (`E_ACCENTI`), expert non in una frase sola dove serve (`E_ESPERTO_FRASI`), le frasi stampo
  per tipo, prese anche dentro la frase (`E_KIND_TESTO`), le parole tagliate a metà (minuscole, prima di «,» o fine
  frase, fuori dal vocabolario ma prefisso di una sua parola: `E_TRONCATO`, vocabolario in `crates/core/ai-vocabolario.txt`),
  qualunque frase ripetuta su più di 3 voci
  (`E_FRASE_DOPPIA`), qualunque ossatura di frase (senza nome della voce e senza parole-dato: licenze, numeri) uguale
  su più di 3 voci (`E_OSSATURA`) e due frasi incollate senza punto (minuscola/cifra + parola che apre frase, `E_PUNTO`).
  Un controllo automatico rifiuta anche un testo che ripete 8 parole di fila di
  descrizione, nome o argomenti (non prova ciò che un modello ricorda: è un limite dichiarato).
- **Licenze**: GPL, LGPL e AGPL hanno il badge «Copyleft» e sono elencate dal rapporto di `costruisci` (35 voci il 30 nov 2026).
  Licenza assente o non standard: «Nessuna licenza dichiarata», mai «libera» (61 voci).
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
python3 -m unittest tools/tests/test_ai_scheda.py                  # ogni voce genera la sua scheda (con i file di design, se ci sono)
python3 -c "import json,re;ai=json.load(open('crates/core/ai.json'));w=set();[w.update(m.lower() for m in re.findall(r'[A-Za-zÀÈÉÌÒÙàèéìòù]+',v['text'][l][g])) for v in ai['entries'] for l in ('beginner','intermediate','expert') for g in ('it','en')];open('crates/core/ai-vocabolario.txt','w').write('\n'.join(sorted(w))+'\n')"
                                                                    # rigenera il vocabolario di E_TRONCATO (solo se una parola legittima è rifiutata)
```

`tools/ai_scheda.py` porta una voce nella forma di app che il generatore delle pagine di Regia già conosce. I file di design
(`doop_build.py`, `doop_catalogo.py`, `doop_catalogo.js`) non sono nella repo: il test li legge da `SHIFT_DOOP_DIR` o da
`/mnt/dati/lavori/doop-design` e, se non ci sono, salta la prova sul generatore e lo dice.

## La sentinella

`tools/aggiorna_release.py --ai-baseline tools/ai-baseline.json` (lo stesso timer e la stessa issue `aggiornamenti-app`) segnala
ogni notte le voci che escono dal filtro, le licenze cambiate e i repo rinominati; dopo 7 giorni dall'ultima scoperta anche i
repo nuovi sopra la soglia di stelle dell'ultima voce. La data dell'ultima scoperta sta in `tools/ai-baseline.json`, che
cambia solo con la PR del Manager (come `doc-hashes.json`): finché non si unisce, la scoperta gira ogni notte e la issue non
ripete le stesse righe (stesso digest). Le stelle che cambiano da sole non sono un cambio. Come per le app, la sentinella segnala:
aggiorna `ai.json` il lavoro che il Manager lancia.

Cosa ferma le voci AI senza fermare le release delle app (il motivo va nel rapporto e nella riga «voci AI saltate»):
un elenco che rende meno della metà dei link dell'ultima volta; una risposta di GitHub a metà (un repo che manca senza «non
trovato») o con un errore; 10 o più voci, e più di una su cinque, che escono nella stessa notte. Un ultimo commit con data
futura non passa il filtro. Se le righe superano 200, si tagliano per prime quelle delle voci AI e la issue lo dice.

## Installare una Repo o una skill: tag fisso e hash (#578)

Una voce di tipo Repo o skill si installa solo da un **tag fisso** e solo se l'archivio del tag ha l'**hash SHA-256** scritto nel
catalogo. Il formato è uno solo, quello di `crates/core/ai-install.json` (`source`):
`{"tag": "v1.2.3", "commit": "…40 cifre…", "archive": "https://codeload.github.com/<o>/<r>/tar.gz/refs/tags/<tag>", "sha256": "…64 cifre minuscole…", "bytes": 12345}`.
Non esiste più il `git clone` del ramo: un ramo cambia, un tag con hash no.

- **Fonte**: solo l'indirizzo `archive`, su codeload.github.com, scaricato su HTTPS (tetto 64 MiB). Il codice lo ricostruisce
  da repo e tag della voce (`SourceSpec::archive_for`) e rifiuta una riga del catalogo che punta altrove. L'hash è quello dei
  byte del `.tar.gz`: si ricalcola con `curl -L <archive> | sha256sum`.
- **Prima di scrivere**: se l'hash non coincide, non si scrive niente e l'errore dice atteso e ricevuto. L'archivio si apre in
  una cartella accanto alla destinazione e si sposta al suo posto solo quando è intero. Si rifiutano percorsi che escono
  dalla cartella, link (simbolici o fisici) e file speciali, più cartelle in cima, troppi file (20.000) o più di 512 MiB
  spacchettati.
- **Repo, dove**: dentro la cartella del progetto scelta, con il nome del repo. Il file `.shiftanything-install.json`
  (marcatore) porta voce, repo, tag, commit e hash.
- **Skill, dove**: lo stesso archivio si apre nella cartella `ai-cache/<voce>` del launcher (con lo stesso marcatore) e se ne
  copiano nella cartella del programma **solo** le cartelle elencate in `skills` del catalogo.
- **Aggiorna** (Repo): porta la cartella al tag e all'hash che il catalogo indica ora; se la cartella è già identica
  all'elenco scritto nel marcatore, non tocca niente. Se l'utente ha aggiunto, cambiato o tolto un file nella cartella,
  Aggiorna rifiuta con l'elenco dei primi file e non cambia niente su disco (come Elimina): i file dell'utente non si
  perdono mai in automatico.
- **Elimina**: toglie solo una cartella con il marcatore della stessa voce, e solo se è identica all'elenco scritto nel
  marcatore; ogni altra cartella resta.
- **Senza tag con hash**: la voce sta in `unavailable` con il motivo scritto in `ai-install.json` (`reasons`, IT e EN);
  non ha Installa e quindi nessun tasto.
- **Avviso**: l'hash dice che i byte sono quelli del tag, non che il codice sia sicuro. La finestra «Dove installare» deve dire
  «codice non verificato da noi» sulle voci con `verified_by_us = false` (PR 5).

## Cosa non c'è ancora

Le schermate (PR 2); Installa, aggiorna, elimina (passo 2); gli installati già presenti (passo 3); Starter kit (passo 4); le voci AI
nel tool MCP `search_apps` e nel catalogo firmato remoto; la Classifica AI (serve una misura decisa da Pampa); il launcher egui.
