# Revisione indipendente, ramo f/shifter-funzioni-21 (#21), base 6b726dad

Revisore: Claude, sessione nuova, sola lettura. Data 2026-11-29. Nessun file della repo modificato, cargo non eseguito.

## Verdetto

**Nessun problema grave.** 19 righe su 20 del campione reggono (5% non regge, sotto la soglia del 10%). Le frasi ci sono tutte (20 su 20). Ho riletto con lo script tutte le fonti: 317 su 317 righe `script` ritrovate, 62 su 62 evidenze ritrovate. I numeri dichiarati tornano. I rilievi sono di gravità Media e Bassa: circa 8 funzioni hanno un nome che la nota stessa dice non coperto dalla pagina, il filtro anti-SSRF lascia passare la rete 100.64.0.0/10, il controllo sulle pagine uniche si aggira.

## 1. Ricontrollo delle fonti a campione

Metodo: `random.seed(21112026)`, poi `random.sample` di 12 righe `read_by=script` e 4 righe `doppia-lettura-agenti` da `fonti.json`, e di 4 righe da `evidenze.json`. Le pagine le ho scaricate io con `curl -sL` (UA browser; helpx.adobe.com senza UA). Il PDF Avid l'ho convertito con `pdftotext`. Le pagine Zendesk sono protette da Cloudflare («Just a moment...», 403), quindi le ho lette dall'API pubblica dello stesso sito: `/api/v2/help_center/en-us/articles/<id>.json`, corpo dell'articolo. Confronto senza maiuscole, spazi e virgolette tipografiche.

| # | Tipo | Profilo / funzione (nome EN) | URL | Esito | Motivo |
|---|---|---|---|---|---|
| 1 | script | audirvana-origin / smart-playlist (Smart playlists) | help.audirvana.com/.../202000050836-how-to-create-a-smart-playlist- | OK | La frase c'è; la pagina vale per Studio e Origin, solo le playlist manuali e streaming sono riservate a Studio. |
| 2 | script | plex-pass / films (Play films locally or as a stream) | support.plex.tv/articles/200392226-plex-web-app-player/ | OK, con riserva | La frase c'è. La pagina descrive il player web generico, gratuito, non una funzione di Plex Pass, e non nomina i film. La nota lo ammette. |
| 3 | script | final-cut-pro / editing (Video editing) | support.apple.com/guide/final-cut-pro/intro-to-the-magnetic-timeline-... | OK | Pagina della guida Apple sulla timeline magnetica. |
| 4 | script | adobe-indesign / pdf-export (PDF export for print) | helpx.adobe.com/indesign/using/exporting-publishing-pdf.html | OK | Frase presente, pagina specifica. |
| 5 | script | aseprite / onion-skinning | aseprite.org/docs/onion-skinning/ | OK | Documentazione ufficiale. |
| 6 | script | eztitles / timecode (Subtitle timing and timecode) | eztitles.com/Webhelp/EZTitles/enter_and_modify_timecode.htm | OK | Guida ufficiale. |
| 7 | script | tailscale / exit-nodes | tailscale.com/docs/features/exit-nodes | OK | La pagina dice «available for all plans». |
| 8 | script | autodesk-recap-pro / export-formats (E57, PTS, RCP) | help.autodesk.com/cloudhelp/ENU/Reality-Capture/files/project_save_export.html | OK | I formati nominati ci sono tutti. |
| 9 | script | hubspot-crm / tasks | knowledge.hubspot.com/tasks/create-tasks | OK | Frase presente. |
| 10 | script | serum / design (Design sounds) | xferrecords.com/web-manual/serum-2/creating-a-new-sound | OK | Manuale di Serum 2. |
| 11 | script | hubspot-marketing-hub / campaigns («Manage campaign flows», «Gestire i flussi di campagne») | knowledge.hubspot.com/campaigns/create-campaigns | **Funzione descritta male** | La pagina parla dello strumento campagne, che raccoglie i materiali di una campagna, non di «flussi». La nota in fonti.json:164 lo dice, ma il nome in funzioni.json non è stato corretto. |
| 12 | script | cursor / rules (Project rules) | cursor.com/docs/context/rules | OK | Documentazione ufficiale. |
| 13 | doppia | quizlet-plus / test (Practice test mode) | help.quizlet.com/hc/en-us/articles/360030642972-Studying-with-Test | OK | Letta via API Zendesk; Test è indicato come funzione Plus. |
| 14 | doppia | typeform / export (Export responses) | help.typeform.com/hc/en-us/articles/360029253572-Export-your-responses | OK | Letta via API Zendesk. |
| 15 | doppia | pro-tools / midi (MIDI sequencing) | resources.avid.com/.../Pro_Tools_Reference_Guide_2026.11.pdf#page=110 | OK | Frase presente nel PDF (pdftotext). |
| 16 | doppia | resilio-sync-home / one-way (One-way sync) | help.resilio.com/hc/en-us/articles/204754279-Is-one-way-synchronization-possible | OK | Letta via API Zendesk. |
| 17 | evidenza | lm-studio → osaurus / model-download, supported | docs.osaurus.ai/models | OK | La pagina descrive il download dei modelli; supported è giusto. |
| 18 | evidenza | lm-studio → jan / local-api-server, supported | jan.ai/docs/desktop/api-server | OK | Server compatibile OpenAI integrato; supported è giusto. |
| 19 | evidenza | cursor → aiderdesk / rules, supported | aiderdesk.dev/docs/configuration/project-specific-rules | OK | File di regole di progetto e globali; supported è giusto. |
| 20 | evidenza | cursor → zed / rules, supported | zed.dev/docs/ai/instructions | OK | La pagina dice che le Rules sono state sostituite da Instructions e Skills, ma che i file `.rules` restano supportati. Supported regge. |

Risultato: 19 righe OK su 20, una sola che non regge (n. 11). Frasi alla lettera: 20 su 20. Fonti del produttore: 20 su 20. Nessuna è una home.

Controlli completi oltre il campione:
- `verifica_fonti_funzioni.py controlla` su tutte le righe: `{"letta": 317, "non-leggibile": 44}`. L'insieme `letta` coincide esattamente con le righe `read_by=script` (differenza vuota).
- `controlla --fonti evidenze.json`: `{"letta": 62}`.

## 2. Coerenza dei dati

- `python3 tools/funzioni_catalogo.py verifica`: «i tre file coincidono col catalogo», rc 0.
- `python3 tools/verifica_fonti_funzioni.py coerenza`: 361 righe, 0 problemi, rc 0.
- `python3 tools/funzioni_catalogo.py confronta 6b726dad`: coppie 274→371, perse 0, evidenze cambiate 0; Trova app 133→133; Kit 167→167 opzioni, nessuna fase cambiata.
- Il mio conteggio: profili 103→118; funzioni 208→489; profili sotto le 3 funzioni 76→0; evidenze in `functions.compare` 456→518 (+62, pari a evidenze.json). Tutti come dichiarato.

## 3. Dieci funzioni nuove, da profili diversi (seme 2026112904)

arcgis-pro/editing, chatgpt/progetti, autocad/layers, notebooklm/fonti-del-notebook, apple-compressor/effects, final-cut-pro/proxy-media, adobe-after-effects/expressions, okta/workflows, bluebeam-revu/page-scale, microsoft-powerpoint/transitions. In tutte e 10 il nome IT/EN corrisponde alla frase. Unico caso debole: autocad/layers, dove la frase parla di nascondere oggetti, non di layer in sé; il resto della pagina è sui layer, quindi regge.

Funzioni di marketing o fatturazione: nessuna funzione di fatturazione o prezzi del produttore. Le funzioni di marketing (hubspot-marketing-hub/marketing-email, workflows; mailchimp/automation-flows) appartengono a prodotti di marketing, quindi sono pertinenti. typeform/calculations («Score and price calculations») è una funzione del prodotto, non un listino.

## 4. Rilievi

### Media

1. **Nomi di funzione che la fonte non copre, con la nota che lo ammette e il nome rimasto uguale.** In `fonti.json` circa 8 righe hanno una nota che dice che la pagina non prova il nome dato in `crates/core/funzioni.json`:
   - hubspot-marketing-hub/campaigns: «flussi» è sbagliato (fonti.json:164; funzioni.json:3074 e 6324).
   - istat-menus/processes: «l'elenco dei processi... è descritto solo nelle pagine di marketing», e la pagina parla della memoria per app (fonti.json:764; funzioni.json:3126).
   - istat-menus/system: il nome è «CPU, memoria e rete», ma la pagina prova solo la CPU (fonti.json:753).
   - plex-pass/films: è una funzione gratuita di Plex, non di Plex Pass (fonti.json:2384).
   - magnet/spaces: il nome è «Windows across Spaces», ma la nota dice «non funziona tra Spaces diversi». Il nome dice il contrario della fonte (fonti.json:494; funzioni.json:3470).
   - softplan/bim: la nota dice che il sito non usa mai la parola BIM, eppure il nome è «Modello BIM» (fonti.json:2985).
   - archicad/bim: la nota dice che il nome è generico.

   Proposta: rinominare queste funzioni (per esempio «Campagne», «Uso di memoria per app», «Monitoraggio CPU», «Finestre in ogni Space attivo», «Modello 3D dalla pianta»), oppure toglierle e sostituirle con altre. Poi `genera`.
2. **magnet: una home come fonte e un negozio di terzi.** magnet/snap-edges usa `https://magnet.crowdcafe.com/`, la home, contro il criterio della specifica (fonti.json:504). magnet/windows usa la scheda di apps.apple.com, che è il negozio di Apple e non il sito del produttore (fonti.json:485). Il test sulle pagine uniche non vede né l'uno né l'altro caso.
3. **Filtro SSRF a lista nera.** `tools/verifica_fonti_funzioni.py:83` controlla `is_private/is_loopback/is_link_local/is_reserved/is_multicast` invece di `not ip.is_global`. Così 100.64.0.0/10 passa: è il CGNAT ed è anche lo spazio di Tailscale, presente sulle nostre macchine (provato: `100.100.100.100` → non bloccato, Python 3.12.3). Inoltre il nome si risolve una volta in `_host_pubblico` e una seconda volta in urllib, quindi un DNS rebinding passa (TOCTOU, righe 78 e 116). Il rischio è limitato, perché gli URL vengono da un file della repo, ma il controllo dichiara una protezione che non dà.

### Bassa

4. **Il controllo sulle pagine uniche si aggira.** `crates/core/src/funzioni.rs:130-135` e `tools/tests/test_verifica_fonti.py:111` normalizzano solo il frammento `#`. Basta una query (`?a=1`), uno slash finale, `www.` o una maiuscola nell'host per far passare la stessa pagina due volte. In più `#page=N` rende «diversa» ogni pagina di un PDF: pro-tools usa lo stesso PDF per 4 funzioni. Questo contraddice il criterio 1 della specifica («fonte diversa dalle altre funzioni»), che non menziona l'eccezione. `tools/applica_funzioni_21.py:94` confronta gli URL grezzi, quindi è ancora più debole del test Rust.
5. **Le esenzioni dei profili non datati.** In `funzioni.rs:120-128`, un profilo senza nessun `checked` salta tutti i controlli su pagina e data (oggi sono 27 profili). Basta togliere i `checked` da un profilo per uscire dalla regola. Il test non fissa quali profili sono esenti.
6. **Messaggio di errore fuorviante.** In `funzioni.rs:138`, `checked.len() == 10 && day <= oggi` esce con «data nel futuro» anche quando la data ha la lunghezza sbagliata. Inoltre il test Rust usa la data UTC (`funzioni.rs:138`) e quello Python la data locale (`test_verifica_fonti.py:115`): vicino a mezzanotte possono dare esiti diversi.
7. **`read_by` predefinito a «script».** `tools/applica_funzioni_21.py:92` mette `"script"` quando il lotto non lo dichiara, senza incrociarlo con il report di `controlla` (`--report` serve solo a scartare le righe `frase-assente`). Una pagina `non-leggibile` diventerebbe «letta dallo script». Oggi i dati sono giusti, come ho verificato (317 = 317), ma lo strumento non lo garantisce. Proposta: `read_by = "script"` solo se l'esito nel report è `letta`, altrimenti errore.
8. **Le evidenze non entrano in `coerenza` né in `controlla` per impostazione predefinita.** `evidenze.json` dichiara `read_by: script`, ma nessun comando documentato lo ricontrolla: serve `controlla --fonti .../evidenze.json`, che `docs/aggiornare-catalogo-shifter.md` non cita. Il report di `controlla` non è salvato nella repo, quindi `read_by` non si può verificare senza rete.
9. **Due fallback discutibili in `scarica`.** `tools/verifica_fonti_funzioni.py:102-109` ripete la richiesta fingendo l'User-Agent di curl dopo un 403 o un 429. Su un 429 il rate limit viene ignorato invece di essere rispettato (AGENTS.md regola 7, per analogia). Inoltre il 429 si riprova subito, senza pausa.
10. **`applica_funzioni_21.py:102`.** `next(iter(nomi[normalize(nome)]))` sceglie un profilo a caso se un nome del Kit corrisponde a più profili, e dà KeyError se un nome del Kit non ha profilo. Le fasi (`phase`) si scrivono solo per i profili che avevano 1 funzione (riga 103): i 4 profili che ne avevano 2 non ricevono `phase`. Il Kit oggi non cambia (lo conferma `confronta`), ma perché quei profili non sono nei Kit, non per costruzione.
11. **Specifica incoerente.** `specs/funzioni-schede-brevi-21/spec.md:35` dice «nessuna evidenza di app cambia (456 prima e dopo)», mentre il punto 4 (riga 22) e i dati portano a 518. La riga 35 va allineata.
12. **AGENTS.md regola 30.** Il test Rust nuovo è dentro `crates/core/src/funzioni.rs` e non in `tests/it/main.rs`. Il modulo esistente segue già questo schema, quindi è uno scostamento ereditato e non nuovo; va detto nella PR.
13. **AGENTS.md regola 33.** La PR deve dire che `cargo fmt`, `clippy` e `cargo test` di core non sono stati eseguiti in questa revisione. Va verificato che il builder li abbia davvero eseguiti: la specifica, criterio 2, li richiede. Io non li ho lanciati, per ordine ricevuto.
