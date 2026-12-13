# Prova delle schede generate (#579)

Il lotto contiene 100 cask reali esclusi dal catalogo incorporato, distribuiti fra i sei gruppi delle pagine App. La selezione ha privilegiato la copertura dei gruppi e la possibilità di confrontare ogni scheda con il README e la descrizione del suo repository. Le percentuali del lotto descrivono la prova tecnica.

## Generazione

```sh
python3 tools/schede_importate.py data/importatore/candidati/*.jsonl \
  --esiti /percorso/esiti.json --confronti /percorso/confronti.json --out /percorso/staging
```

Il comando usa solo la libreria standard e lavora offline. Le opzioni `--esiti`, `--confronti` e `--redazione` sono indipendenti. `schede.jsonl` è l'uscita di redazione e `rapporto.json` contiene conteggi e motivi per i candidati scartati. `campione.jsonl` contiene fino a 50 schede ordinate per hash di `fonte:id_fonte`. L'hash del file nel rapporto lega la revisione ai testi e ai dati del giro. Il codice di uscita è 1 se la generazione fallisce o se il lotto è privo di schede.

- `--esiti` legge l'output di `controllo_automatico.py candidati` (#583). Un esito positivo mantiene la scheda in catalogo. «Installa» richiede il flag `offered`. Solo Repo richiede la presenza in `repo_ids` e un link GitHub valido. Gli altri candidati restano in verifica.
- `--confronti` legge un oggetto JSON con chiavi URL GitHub in minuscolo e valori con `readme` e `github_description`. Per la redazione originale di progetti GitHub servono entrambe le chiavi. Usare `null` per una fonte di cui si è verificata l’assenza. Il generatore misura la copertura dei due riferimenti e rifiuta coincidenze nei testi o nelle frasi dopo aver normalizzato Unicode, maiuscole e punteggiatura. Prima della revisione verificare la copertura delle schede GitHub nel rapporto.
- `--redazione` legge un oggetto JSON con chiavi `fonte:id_fonte` e valori con `category`, `description` e `audience` (questi ultimi entrambi con `it` e `en`). Si può aggiungere un prezzo (`free`, `freemium`, `paid`, `unknown`) con il relativo `price_source` HTTPS. Una voce con i soli campi del prezzo o della licenza conserva il testo generato dal sommario. Per una licenza verificata del pacchetto, `release_license` porta `tag`, `license` e `source` HTTPS. Il tag deve coincidere con `ultima_release.tag`. Una versione marcata `LicenseRef-Proprietary` resta nel lotto di revisione con disponibilità `excluded` anche se il controllo precedente la dava idonea. I sommari ammessi vengono classificati per espressioni e usati per scegliere testi originali dalla tabella bilingue. I sommari privi di categoria univoca passano alla redazione originale. Per scrivere testi nuovi si usa un agente Orca col piano a quota.
- Il prezzo rimane «da verificare» in assenza di evidenza. La licenza `freeware` indica gratuità. Una licenza open source da sola non stabilisce il prezzo del pacchetto distribuito.
- Per la pubblicazione Repo si passano a `tools/catalogo_repo.py` (#582) le righe Solo Repo selezionate dopo revisione e con `repo_blockers` vuoto. La licenza e le stelle si completano nel candidato con i metadati pubblici del progetto, perché il referto #583 non riporta questi campi. Il feed #582 mostra una gratuità fissa e riceve solo schede con prezzo gratuito attestato. `category` è la sottocategoria già usata dai filtri, e `category_group` è il gruppo a cui appartiene. Il campo `language` usa un trattino quando manca il dato. `updated` indica l'ultimo aggiornamento del repository se fornito.

## Provenienza

`candidati.jsonl` deriva dall'API Homebrew Cask del 13 dicembre 2026, adattata con il codice di #584 a `8bef78ec`. Il registro principale si trova a https://formulae.brew.sh/api/cask.json. I sommari di cask sono distribuiti sotto BSD-2-Clause con l'avviso in [LICENSE.homebrew-cask](LICENSE.homebrew-cask). Ogni scheda generata riporta il permalink del cask e la sua licenza dei metadati. Il lotto conserva i fatti utilizzati dalla redazione. I riferimenti ai pacchetti sono nel giro dell'importatore e nell'eventuale esito di verifica.

`fonti-github.jsonl` identifica l'HEAD del README e le impronte dei riferimenti usati per il confronto del 13 dicembre. GitHub fornisce inoltre licenza SPDX, stelle, linguaggio e data di push. I riferimenti testuali sono stati letti per il confronto e rimangono nelle fonti. Basta ripetere il comando con `candidati.jsonl` e `--esiti esiti.json --redazione prezzi.json` per rigenerare testi e campione. Il referto conservato contiene i soli esiti positivi usati dal generatore, estratti dal giro #583 su tutti e 100 i candidati con i pacchetti di #584. Il giro ha usato 3 query/punti GraphQL e ha ottenuto 51 candidati che superano lo standard, 49 in verifica e 0 Solo Repo. Nessun tasto Installa è attestato dal referto sui candidati. Ripetere anche il confronto e la verifica d'installazione richiede i rispettivi file forniti come input.

`schede.jsonl` e `campione.jsonl` sono dati di staging per la verifica, con lo stesso schema che produce il comando. L'esito della rilettura indipendente è registrato nella PR.

## Correzioni dalla rilettura Muse

- Container PS ha un testo redazionale basato sulle operazioni documentate per i container. Il sommario del cask descrive erroneamente le immagini. [README del progetto](https://github.com/Toinane/container-ps#usage)
- Il cask Palmier Pro distribuisce v1.0.5 con licenza proprietaria. Il repository conserva il codice storico fino a v0.7.6 e distribuisce anche i binari successivi. La scheda v1.0.5 resta esclusa da catalogo e Solo Repo. [Licenza dei binari](https://github.com/palmier-io/palmier-pro/blob/main/BINARY_LICENSE.md), [release v1.0.5](https://github.com/palmier-io/palmier-pro/releases/tag/v1.0.5)
- I metadati di SourceGit provengono dal repository dell'app. L'audit aggiornato usa gli asset di quel repository. [Repository di SourceGit](https://github.com/sourcegit-org/sourcegit)
- La regola editoriale per i client di chat Twitch descrive le conversazioni nei canali. [Documentazione di Chatty](https://chatty.github.io/)
- macSVG v1.2 indica MIT nella scheda. Il controllo d'installazione rimane in verifica. [Licenza dichiarata dal progetto](https://github.com/dsward2/macSVG#macsvg-13)

## Primo lotto Linux e Windows

`linux-windows.json` raccoglie la preselezione di AX42 e le evidenze del 13 dicembre 2026. Per ripetere la generazione, passa a `--baseline` un checkout di main precedente al lotto (per questa prova, `c8013e8e`). Servono Python e `jsonschema`, già usato dalla verifica dei controlli agente.

```sh
python3 tools/schede_installabili.py \
  docs/verification/schede-da-script-579/linux-windows.json \
  --controls docs/verification/schede-da-script-579/controlli-agente-linux-windows.json \
  --baseline /percorso/al/checkout-di-base --out /tmp/shift585-rigenerato
```

Il comando scrive le due liste del launcher e `evidence.json` con licenza, fonte, formato, hash, conteggi e campione. Il referto a monte `final-warm.json` ha SHA-256 `f7c564180a617f6faec10466e09aea35a1eb43d132ce76c12845f2dd05dcb5c8`. Ogni testo deriva da una frase originale della tassonomia, scelta tramite il sommario Homebrew Cask. Il riepilogo delle fonti è nel rapporto.

Il generatore legge dalla stessa base anche `crates/core/ai.json`. Scarta i repository già presenti nella sezione AI senza distinzione di maiuscole, riserva gli ID della sezione e verifica il tetto prima della promozione. CC Switch rimane nella sezione AI. AIRI rimane tra le app differite.

`controlli-agente-linux-windows.json` associa le identità dell'importatore alle fonti dei controlli agente del 13 dicembre. Le voci indicano gli accessi documentati oppure `none` quando la consultazione delle fonti riportate non ha individuato API, CLI o MCP per pilotare l'app. Il giro parte dai README ufficiali e approfondisce i riferimenti tecnici individuati. Le schede con un accesso o un metodo di autenticazione ancora da accertare restano nel file dei candidati. Il generatore convalida i controlli con lo schema del catalogo prima di aggiungere una scheda e il suo esito d'installazione.

La licenza GitHub viene riscontrata nel file di licenza al tag. AppStream vale quando indica lo stesso progetto, la stessa release ufficiale e una licenza libera compatibile. Le release sono pubbliche e gli URL sono stati verificati senza account. La gratuità si riferisce al download dell'edizione indicata. I servizi facoltativi possono prevedere costi.

Per AppImage il controllo ha confrontato dimensione e URL con il digest pubblicato da GitHub. I file Windows sono stati letti senza eseguirli e il loro SHA-256 è stato ricalcolato in streaming. Gli eseguibili sono stati classificati con il rilevatore del launcher. Gli ZIP vengono letti per individuare il programma alla radice o nell'unica cartella esterna. Per gli MSI sono state lette le proprietà del pacchetto con lo stesso controllo già in uso per Windows. Il launcher presenta tutti questi esiti come controlli automatici. La prova d'installazione dal vivo è un passaggio distinto.
