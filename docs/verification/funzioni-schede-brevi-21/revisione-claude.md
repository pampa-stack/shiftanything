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


---

# Seconda revisione: preselezione delle funzioni con prova (diff 26f611a4..bb5e0522)

Claude, sessione nuova (Opus), sola lettura, senza compilare. **Verdetto: nessun problema grave.** 3 rilievi medi e 6 bassi. Testo del revisore qui sotto; esito di cosa ho fatto dopo la sezione.

# Revisione: preselezione delle funzioni con prova (26f611a4..bb5e0522)

Verdetto: **nessun problema grave**. La regola è implementata come decisa; restano 3 rilievi medi (affermazioni sulle coperture non vere per tutti i profili, parità con l'automazione, test legato ai dati di oggi) e alcuni bassi.

Misure fatte in sola lettura con uno script Python su `crates/core/shifter.json` (HEAD) e sulla stessa sorgente al merge-base `11cedf5b` (base di `f/pro-371-next-verification`), applicando la stessa formula di `score_evidence`. Niente cargo.

## Rilievi

### Media 1. «Le coperture di oggi restano uguali» non vale per tutti i profili: per loom e granola salgono
- `docs/aggiornare-catalogo-shifter.md:127` («le coperture note non cambiano finché le prove non ci sono»), README `docs/verification/funzioni-schede-brevi-21/README.md:29`, titolo del commit bb5e0522.
- La regola tocca anche funzioni che esistevano già prima del #21 e non hanno mai avuto prove. Al merge-base, loom aveva 6 funzioni tutte spuntate e `share_browser_link` senza prove; granola 4 funzioni con `ask_notes` senza prove. Ora quelle funzioni partono non spuntate e le coperture visibili salgono: loom openscreen da 83 % a 100 %, recordly da 67 % a 80 %, obs da 50 % a 60 %, kooha da 33 % a 40 %; granola meetily e vibe-transcribe da 50 % a 67 %.
- Effetto (regola 15 di AGENTS.md): openscreen si vede «100 %» su Loom anche se una funzione di Loom nota e documentata non è confrontata. La selezione non spuntata è visibile nell'elenco, ma niente dice all'utente perché è non spuntata (`crates/ui-egui/src/shifter.rs:216-241`: nessuna etichetta «nessuna prova» accanto alla casella).
- Coperture che scendono comunque: acrobat (funzione `annotate` nuova, con prova per okular/xournal) passa per pdf4qt da 75 % a 60 % e per gli altri da 50 % a 40 %. Questo non dipende dalla preselezione ma smentisce il titolo del commit «le coperture di oggi non scendono» preso in generale.
- Da fare: correggere le frasi (la regola mantiene le coperture solo dove le funzioni nuove sono tutte senza prova, come AutoCAD; altrove possono salire o scendere) e decidere con la regia se le funzioni senza prova già presenti prima del #21 (loom, granola) devono restare spuntate. In più: un suggerimento o un'etichetta tradotta sulla casella non spuntata.

### Media 2. La preselezione esiste solo nella GUI egui: l'automazione non la conosce (regola 14)
- `crates/core/src/shifter.rs:105-118` (nuova `default_selection`), usata solo da `crates/ui-egui/src/shifter.rs:35`.
- Il server MCP (`tools/mcp_catalogo.py:65-72`, `comparison_profiles`) restituisce le funzioni di ogni profilo senza dire quali hanno prove, e `compare_apps` (`tools/mcp_catalogo.py:76-123`) richiede `selected_features` dal chiamante. Un agente che passa tutte le funzioni di AutoCAD ottiene ancora FreeCAD e LibreCAD 25 %, mentre la GUI mostra 100 %. Stessa domanda, due risposte diverse a seconda dell'interfaccia.
- L'app Tauri (`apps/shiftanything-tauri-proof/frontend/shifter.js:303`) parte con `selected: false`: confermato. Ma il pulsante «tutte» (`shifter.js:703-710`) spunta anche le funzioni senza prova, e `compare_shifter` (`apps/shiftanything-tauri-proof/src/shifter.rs:34`) non ha un equivalente di `default_selection`.
- Da fare: esporre il dato nell'automazione, per esempio un campo `default_selected` o `has_evidence` per funzione in `comparison_profiles` (e in `tools/shifter.py`), con un test di parità. `crates/core/examples/shifter_contract.rs` enumera tutti i sottoinsiemi e non dipende dalla selezione iniziale: va bene così.

### Media 3. Il test core è in parte tautologico e si romperà quando arriveranno le prove (regole 27-28)
- `crates/core/src/shifter.rs:295-305`: il ciclo ricalcola, parola per parola, la stessa condizione del codice (`candidates.iter().any(... state != State::Unverified)`) e la confronta con `default_selection`. Se la condizione fosse sbagliata (per esempio se dovesse escludere anche `Partial`), test e codice sbaglierebbero insieme. Questa parte non protegge nessun comportamento.
- `:308` `assert!(some_unchecked, ...)`: fallisce proprio quando il ticket #85 avrà scritto tutte le prove, cioè quando i dati migliorano. Lo stesso per `:313` (`default_selection().len() < features.len()` su AutoCAD) e `:316` (`Some(100)` per `free` e `librecad`): basta una prova `partial` per LibreCAD su `layers` per farlo fallire, anche se la regola è giusta. Sono valori dei dati di oggi, non relazioni.
- La parte utile c'è (`:314-321`: con la selezione di default la copertura non è minore di quella con tutte le funzioni). Proposta: un profilo fixture costruito con `serde_json::json!` (come `evidence_gaps_and_partial_support_never_become_confirmed_support`, `:324`), con una funzione `supported`, una solo `partial`, una solo `unsupported`, una con `unverified` esplicito e una senza nessuna voce; asserire le relazioni (le prime tre dentro, le ultime due fuori; copertura di default maggiore o uguale a quella con tutte). Così il test non dipende dal catalogo e cade se si sbaglia la regola.
- Il test fallirebbe senza la correzione? Sì solo in quanto la funzione non esisterebbe; il comportamento della UI senza la correzione è coperto dal test egui (rilievo 4), non da questo.

### Bassa 4. Asserzioni egui: reggono in IT e EN, ma non provano quello che dice il commento
- `crates/ui-egui/tests/ui.rs:5469-5472`. «1/1» e «1/4» sono numeri, uguali nelle due lingue: ok. Falsi positivi: l'unica altra etichetta «n/m» della pagina è il conteggio delle righe (`crates/ui-egui/src/shifter.rs:464`), che qui vale «2/2»; se un giorno resta una sola alternativa con copertura positiva diventerebbe «1/1» e conterebbe nel `>= 2`. Oggi non succede.
- `query_by_label("1/4").is_none()` è vacuo se la tabella non viene disegnata; lo copre il `>= 2` sopra, va bene.
- Il commento dice «the functions without proof are listed but unchecked», ma nessuna asserzione legge lo stato delle caselle (`Toggled` nell'albero di accessibilità) per «Disegno 2D» e per le altre tre. Proposta: asserire spuntata/non spuntata sulle caselle per nome.
- Anche qui `1/1` è legato ai dati di AutoCAD di oggi (stesso problema del rilievo 3, in misura minore).

### Bassa 5. 12 profili aprono con selezione vuota e un messaggio poco preciso
- Profili nuovi senza nessuna prova: conductor, sublime-text, notebooklm, okta, adobe-acrobat-reader, snagit, textsniper, quicktime-player, hubspot-crm, obsidian, openvpn-connect, tailscale. `selected.is_empty()` è gestito (`crates/ui-egui/src/shifter.rs:264-267`, nessuna percentuale, nessun panic).
- Il messaggio «Select at least one feature. No percentage is calculated.» invita a spuntare, ma spuntando qualsiasi funzione la risposta sarà comunque «No alternatives have documented full support…» (`:451`). Prima della correzione si arrivava a questo secondo messaggio, più vicino al vero. Meglio, per questi profili, dire che non ci sono ancora prove (regola 15). Serve una stringa nuova con le righe nei cataloghi `complete_menus`.

### Bassa 6. Il commento della funzione dice «catalog app», il codice guarda i candidati
- `crates/core/src/shifter.rs:105` dice «some catalog app has evidence», ma `:111-113` scorre `self.candidates`, mentre `compare` (`:129`) dà i punteggi a `curated::apps()`. Se un candidato con prova non fosse nel catalogo, la funzione sarebbe spuntata senza che nessuna riga lo mostri. Oggi i 269 id dei candidati non sono stati confrontati uno per uno con `curated.json` in questa revisione: da verificare, oppure filtrare sui candidati che stanno nel catalogo.

### Bassa 7. Regola della prova: corretta, da dichiarare
- `State::Unverified` esplicito conta come «nessuna prova» (`:113`, `!= State::Unverified`); una voce assente conta allo stesso modo (`is_some_and`). Due casi reali: `arq/backup_s3` e `arq/backup_s3_lock`, che hanno comunque altre prove e restano spuntate.
- `Partial` e `Unsupported` contano come prova e la funzione parte spuntata: giusto, perché sono fatti documentati. 8 funzioni sono in questo caso, per esempio `photoshop/genfill` (solo partial), `audition/audio_batch_effects`, `granola/templates`, `moom/layouts` (solo unsupported). Queste abbassano la copertura per scelta, e la doc a `docs/aggiornare-catalogo-shifter.md:127` («nessuna app ha ancora una prova») non lo dice. Basta una frase.

### Bassa 8. Regole 13 e 33
- Regola 13: `default_selection` non fa panic né usa `unwrap`; gli `unwrap()` stanno solo nel test (`:296`, `:312`, `:314`, `:320`). Nessun `allow` aggiunto.
- Regola 33: nel diff e nel README non è scritto quali controlli sono girati (`cargo fmt --all --check`, `cargo clippy -p artcraft-launcher-core -p artcraft-launcher-ui-egui --all-targets -- -D warnings`, `cargo test` dei due crate, `cargo xtask wasm`: `core` e `ui-egui` sono toccati). Va scritto nella PR, e chi non li ha fatti girare non deve dichiararli verdi. In questa revisione non sono stati lanciati.

### Bassa 9. Fuori dal perimetro dichiarato ma nel diff
- `apps/shiftanything-tauri-proof/src/discovery.rs:73-77` cambia un test esistente: da «ogni riga ha almeno un'app» a «righe ordinate e la prima non vuota». È un indebolimento di un test (regola 31): giustificato dai 12 profili nuovi senza prove, ma va detto nella PR. La parte «righe ordinate» dipende dall'ordinamento di `confirmed_alternatives` (`crates/core/src/shifter.rs:196-198`, «most first»): coerente.
- Il README (`:40`) mette «(after-it-cursor, before-en-cursor)» dopo i PNG egui: la parentesi si riferisce ai 2 PNG `digitato` del Tauri, ora è nel punto sbagliato della frase.


## Esito: cosa è stato corretto e cosa no (commit successivo a bb5e0522)

| Rilievo | Esito |
| --- | --- |
| Media 1: «le coperture non cambiano» non vale per Loom e Granola (salgono) né per Acrobat (scende) | Frasi corrette in `docs/aggiornare-catalogo-shifter.md` e nel README: la regola mantiene le coperture dove le funzioni nuove sono tutte senza prova (AutoCAD); dove una funzione già esistente era senza prova (Loom: openscreen da 83 % a 100 %; Granola) ora parte non spuntata e la copertura mostrata sale. **Da decidere** (regia): se quelle funzioni già esistenti devono restare spuntate. |
| Media 2: MCP e Tauri non conoscono la preselezione (regola 14) | **Non corretto**, scritto nella PR (regola 14 è SHOULD): il server MCP e l'app Tauri non applicano la regola; un agente che passa tutte le funzioni di AutoCAD vede ancora 25 %. Proposta di soluzione: campo `default_selected` per funzione in `comparison_profiles`, con test di parità. |
| Media 3: test core tautologico e legato ai dati di oggi | **Corretto**: ora un profilo di prova costruito nel test (funzione `supported`, `partial`, `unsupported`, `unverified` esplicito, nessuna voce) con le relazioni attese, un profilo senza prove (selezione vuota), e un test sul catalogo che asserisce solo la relazione «copertura con la selezione di default ≥ copertura con tutte». Tolte le asserzioni su AutoCAD che si sarebbero rotte con le prove del #85. 217 test di core verdi, clippy ok. |
| Bassa 4: le asserzioni egui non leggono lo stato delle caselle | Non corretto (le asserzioni `1/1` ≥ 2 e nessun `1/4` restano, più le catture lette). |
| Bassa 5: 12 profili aprono con selezione vuota e un messaggio poco preciso | Non corretto: serve una stringa nuova nei cataloghi di lingua. Scritto nella PR. |
| Bassa 6: «catalog app» nel commento | Nessun problema: il test esistente `imported_evidence_is_scoped_to_catalog_apps_and_declared_features` richiede che ogni candidato sia nel catalogo. |
| Bassa 7: dichiarare che `partial` e `unsupported` contano come prova | Corretto nei docs e nel README. |
| Bassa 8: regola 13 e 33 | Nessun `unwrap` fuori dai test; comandi eseguiti scritti nella PR. |
| Bassa 9: test cambiato in tauri-proof e parentesi sbagliata nel README | Già detto nella PR; parentesi corretta. |

**Aggiornamento dopo la decisione della regia (Media 1).** Le funzioni già presenti prima del #21 restano spuntate come prima: la regola «senza prove = non spuntata» vale solo per le 281 funzioni nuove, marcate con il campo `added` in `funzioni.json`. Loom (openscreen 83 %) e Granola tornano come prima; test di core: profili non toccati con tutte le funzioni spuntate, Loom con openscreen a 83 %, profilo di prova con funzioni vecchie, nuove con prova di ogni tipo e nuove senza prova.
