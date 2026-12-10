# Design: sezioni nuove di Sh*ftAnything (App · AI · Explain · Creator · Prompticraft)

Tavole approvate da Pampa il 30 novembre 2026 (01-09, 01b, 03b, 07b).

Fase 2b della pipeline per [#119](https://github.com/pampa-stack/shiftanything/issues/119), con
[#114](https://github.com/pampa-stack/shiftanything/issues/114) (sezione AI),
[#118](https://github.com/pampa-stack/shiftanything/issues/118) (Starter kit) e
[#120](https://github.com/pampa-stack/shiftanything/issues/120) (Explain). Pampa ha guardato la tela
il 29 novembre 2026 e ha deciso due cose: la barra va in ordine **App · AI · Explain · Creator | Prompticraft**
e il nome della prima app di Prompticraft è **ExplainCraft** (prima di renderlo pubblico va finito il
controllo del marchio, vedi [Nome ExplainCraft](#nome-explaincraft)).

Questo file descrive le schermate. Il codice si scrive dopo, in PR separate, seguendo i passi di #114.

## Tela

Doop sul Pro: <http://localhost:4300/c/inr0FIufEi?page=M2aEbCIJbh>, tela «Sh*ftAnything — Promptica»,
pagina «Sezioni nuove · #119». Si apre solo dal Pro o da una macchina collegata al suo Doop. Le
schermate restano lì: nel repo non entra nessuna immagine.

Ogni schermata ha due frame: desktop a 1440 px (colonna di sinistra) e finestra stretta a 900 px
(colonna di destra).

| # | Schermata | Desktop 1440 | Stretta 900 |
|---|---|---|---|
| 01 | Barra delle sezioni, 5 stati | `cuZU1fL8SQ` | `5npwjtgbaX` |
| 02 | App com'è oggi | `XfGoQP6f3u` | `8Hmp0bYe8N` |
| 03 | AI: catalogo di repo, MCP e skill | `g7QttmDxeJ` (spiegazioni per principianti) | `qZOUTc30_4` (spiegazioni da esperto) |
| 04 | AI: finestra «dove installare» | `CIx58kGSuB` (in un progetto) | `FOZHSAb3us` (globale) |
| 05 | App: finestra di installazione, 3 casi | `pxYWImZukM` | `eCV95BZM57` |
| 06 | AI: Starter kit | `a-b7ctI9_f` (livello 1, con stato d'errore) | `q9lAemEwq0` (livello 2) |
| 07 | Explain: spiegazione di Handy | `ARw57P0JBv` (base) | `QdePO2CWeg` (avanzato) |
| 08 | Prompticraft con ExplainCraft | `0ibwk-ELcL` | `kA74gbLXpQ` |
| 09 | Creator, segnaposto | `HRRE5uDiAV` | `mF9y-gzd00` |

Link a un frame: `http://localhost:4300/c/inr0FIufEi?page=M2aEbCIJbh&frame=<id>`.

## Regole comuni

- **Nessuno stile nuovo.** Colori, caratteri, misure e componenti sono quelli di
  `apps/shiftanything-tauri-proof/frontend/design.css` e delle pagine `it.html` / `en.html`, generate
  dai file di design su VPS2 (`/mnt/dati/lavori/doop-design/`, versione in `media-provenance.json`).
- **Struttura uguale in ogni sezione:** barra delle sezioni (46 px), barra degli strumenti con le
  schede della sezione, colonna di sinistra da 214 px, contenuto, barra di stato (26 px).
- **Stesso catalogo unico e stessa sentinella notturna** per App, AI ed Explain (#114, #120).
- **Ogni azione che installa passa da una finestra di conferma.** Non parte niente con un solo clic
  sulla scheda.

## Barra delle sezioni (01)

- Voci in ordine: **App · AI · Explain · Creator | Prompticraft**. Le prime quattro sezioni sono attive;
  Prompticraft sta dopo una riga verticale perché sono le app di Promptica e non un catalogo di terzi,
  e tiene «In arrivo» finché ExplainCraft non ha una release firmata (#214, #215).
- La voce attiva ha tre segnali, non solo il colore: testo pieno, grassetto e linea d'accento da
  2 px sotto. Nel codice ha anche `aria-current="page"`.
- A destra restano «Collega agente · MCP» e Impostazioni, come oggi.
- A 900 px entrano ancora tutte le voci, senza menu nascosto. Sotto gli 820 px «Collega agente · MCP»
  diventa «MCP».
- Riusa: `.top`, `.brand`, `.word` e `.btn` di `design.css`. Il componente nuovo è la voce di sezione
  (motivo: oggi la barra in alto non ha voci di navigazione).

## App (02, 05)

- **02:** la sezione resta com'è oggi (591 app, gruppi di categorie, Tutte/Base/Avanzate, Autore,
  Categorie, Ordina per, Azzera filtri, vista a schede e a tabella, Preferiti con il cuore, schede
  Le mie app · SH*FTER · Trova app · Kit di lavoro). Cambia solo la barra in alto.
- **05: finestra di installazione delle App**, secondo la regola decisa da Pampa:
  1. **AppImage o app portatile:** si sceglie la cartella (di base `~/Applications`). Nessuna password;
     per un'AppImage si aggiunge anche la voce nel menu delle app.
  2. **Il pacchetto permette di scegliere** (per esempio un `.msi` per utente o per macchina):
     «Solo per me» (di base, nessuna password) oppure «Per tutti gli utenti» (il sistema chiede la
     password di amministratore).
  3. **Il pacchetto non lo permette** (per esempio un `.pkg` che installa sempre in Applicazioni):
     la scelta che non si può fare resta visibile ma spenta, bordo tratteggiato, con il motivo scritto
     sotto («Questo pacchetto installa sempre per tutti gli utenti»).
- Il testo del tasto dice cosa succede: «Installa», «Installa solo per me», «Installa per tutti».
- Riusa: `.install-confirm`, `.card`, `.btn`, `.btn.solid`. Il componente nuovo è la scelta a pallino
  (motivo: oggi la conferma non ha scelte, solo Annulla e Installa).

## AI (03, 04)

### Catalogo (03)

- Schede in alto: Catalogo · Preferiti · Installati (con il numero) · Starter kit · Classifica.
  Ricerca «Cerca repo, MCP o skill…», vista a schede e a tabella, Aggiornamenti.
- Contenuto: 100-150 voci tra repo, server MCP e skill, con oltre 1.000 stelle e commit negli ultimi
  6 mesi (#114). Nella tela ce ne sono 142, divise per tipo: 41 repo, 63 MCP, 38 skill.
- **Scheda:** la stessa della sezione App. Al posto dell'anteprima c'è un riquadro di spiegazione;
  «Alternativa a» diventa «Funziona con» (i programmi supportati); «Dimensione download» diventa
  «Si installa» (nel progetto o globale) oppure «Installato» con il posto e la versione. Il tasto
  principale ha gli stessi stati delle App: Installa, Installato · Gestisci (verde), Aggiorna a x.y (giallo).
- **Testo per principianti o da esperti:** un selettore «Spiegazioni: Principiante | Intermedio | Esperto» in alto
  a destra cambia il testo di tutte le schede insieme. Il livello della voce («Principiante»,
  «Intermedio», «Esperto») è un'altra cosa: è l'etichetta sulla scheda e uno dei filtri.
- **I 5 filtri** (in più c'è il segmento Tutto · Repo · MCP · Skill, come Tutte · Base · Avanzate nelle App):
  1. **Categoria**, per funzione o abilità: Ricerca e documentazione, Browser e automazione,
     Codice e revisione, Memoria e contesto, Git e GitHub, Database e dati, Documenti e file,
     Design e frontend, Deploy e cloud, Agenti e orchestrazione, Sicurezza. Sono anche la colonna di
     sinistra, come nelle App.
  2. **Autore.**
  3. **Stelle:** oltre 1.000, 5.000, 10.000, 50.000.
  4. **Livello:** Principiante, Intermedio, Esperto.
  5. **Programma supportato:** Claude Code, Codex, Cursor, VS Code, Windsurf, Zed, JetBrains (#114:
     l'elenco si prende dalla documentazione ufficiale di ciascuno).
  Poi Ordina per (Più stelle, Più recenti, Nome) e Azzera filtri. Un filtro impostato ha bordo e
  fondo d'accento, oltre al valore scritto.
- Le stelle e le versioni nella tela sono indicative, scritte a mano per il disegno: nel codice si
  leggono dal catalogo.

### Finestra «dove installare» (04)

- **Dove installarlo:** «In un progetto» (con il percorso della cartella e il tasto «Scegli cartella»)
  oppure «Globale, in tutti i progetti» (per l'utente su questo computer). Si sceglie una sola delle due.
- **In quali programmi:** una casella per ciascun programma. Quelli trovati sul computer sono
  attivi e scelti di base; quelli non trovati restano visibili, spenti e tratteggiati, con scritto
  «Non trovato».
- **Cosa succede:** un riquadro dice in una frase quali configurazioni vengono scritte e dove, e che
  la voce si toglie da Installati.
- Il tasto dice la destinazione: «Installa in sito-cliente», «Installa globale».
- Riusa le stesse parti della finestra delle App (05).

## Starter kit (06)

- Scheda «Starter kit» della sezione AI. La colonna di sinistra elenca i **percorsi per obiettivo**:
  Inizia con Claude Code, Automatizza la tua azienda, Agenti che lavorano da soli, Siti e pagine web,
  Documenti e ricerca, Codice più sicuro. A 900 px la colonna diventa il menu «Percorso per obiettivo».
- Ogni percorso ha **3 livelli** (Principiante, Intermedio, Esperto) e **da 3 a 5 voci in ordine**.
  Ogni voce mostra numero, icona, nome, tipo, perché serve e stato: «Da installare» oppure
  «✓ Già installato» (verde, con la spunta).
- **«Installa tutto il livello · n»** installa solo le voci mancanti, una alla volta, e usa la
  finestra «dove installare» della sezione AI.
- **Errore:** si ferma alla prima voce che fallisce e lo dice in un riquadro rosso con
  `role="alert"`: quale passo, perché, cosa è stato installato e cosa non è stato toccato, con il
  tasto «Riprova dal passo n».
- Colonna di destra: i tre livelli con le loro voci; quello che stai guardando ha il bordo
  d'accento; quello finito ha «fatto» in verde.
- Testi nostri (#118). Riusa: `.kits-panel`, `.kit-tabs`, `.seg`. Il componente nuovo è la riga del
  passo (motivo: oggi i kit sono una tabella di confronto, non una sequenza numerata).

## Explain (07)

- Schede: Spiega · Preferiti · Cronologia. **Ricerca per nome** di un'app, di un repo o di un link
  GitHub. I risultati sono divisi in «Dal catalogo · spiegazione pronta» e «Fuori dal catalogo · da
  generare».
- **Livello:** «Base · non tecnico» oppure «Avanzato · tecnico», per ogni spiegazione.
- **Esempio nella tela: Handy** (cjpais/Handy, licenza MIT), in tre parti:
  - **Logica:** cosa fa e in che ordine. Nel livello base ci sono 4 passi (scorciatoia, ascolto,
    riconoscimento, incolla); nell'avanzato la catena delle librerie (rdev, cpal, rubato, Silero VAD,
    whisper-rs o Parakeet, incolla).
  - **Codice:** di cosa è fatta (motore Rust e finestra React, tenuti insieme da Tauri); nell'avanzato
    le cartelle `src-tauri/`, `src/` e `Cargo.toml`.
  - **Design system:** come si presenta l'interfaccia.
  Il livello base aggiunge 3 domande frequenti. In fondo c'è la fonte: repo, licenza, «firmata con
  il catalogo». I testi della tela sono un esempio scritto da noi: prima di pubblicarli vanno
  ricontrollati sul codice della release.
- **Rimando a ExplainCraft:** «Vuoi spiegare un repo qualsiasi? Installa ExplainCraft da
  Prompticraft», con il tasto «Vai a ExplainCraft». Se DeepWiki ha già la pagina pubblica del repo,
  si apre prima quella (#120).
- Solo codice pubblico, tutto sul computer dell'utente. La spiegazione si rifà a ogni release, come
  per le app.

## Prompticraft (08)

- Le app open source di Promptica. Schede: App di Promptica · Le mie app · Community.
- **Prima app: ExplainCraft**, cioè deepwiki-open (`AsyncFuncAI/deepwiki-open`, MIT) preparato da noi.
  La scheda è quella del catalogo, con il riquadro «Cosa fa», le etichette «App desktop» e
  «Open source · MIT», e «Basata su · deepwiki-open di AsyncFuncAI (MIT)».
- **Attribuzione sempre visibile:** nella scheda, nella colonna di destra e nella finestra
  «Informazioni» dell'app, con il link al repo originale e la licenza.
- **«Installa con un clic»** fa tre cose: scarica l'app firmata (stesso controllo SHA256 del catalogo),
  prepara il motore (Ollama se c'è, altrimenti chiede la chiave dell'utente) e la collega a Explain.
- Il posto accanto resta vuoto, con la scritta «Prossima app di Promptica»: niente app inventate.
- **Community:** Discord è un tasto spento, tratteggiato, con scritto «In arrivo» e senza indirizzo.
  Reddit è stato tolto dall'app (PRO-437, 8 dic 2026).

## Creator (09 → #212)

Tavola 09 era il segnaposto iniziale. Con #212 la sezione è attiva nella barra (senza «In arrivo»),
popolata dai profili pubblici verificati in `crates/core/creator.json` (inclusi gli 11 creator italiani
verificati sull'AI, decisione di Pampa): stessa struttura delle altre sezioni (barra 46 px con Catalogo,
Preferiti e ricerca; colonna di sinistra da 214 px con Argomenti e Criteri verificati, nascosta a 900 px
dove i criteri restano accessibili sopra i filtri; 6 filtri Paese, Lingua, Tipo di contenuto, Argomento,
Livello, Seguaci + Ordina per e Azzera filtri; schede con nome, canali ufficiali con link, numeri con
fonte linkata e data, ultimo contenuto linkato al canale, paese dichiarato con fonte, Preferiti).

## Decisioni di Pampa del 30 novembre 2026

- **Livelli: tre ovunque.** Principiante, Intermedio ed Esperto, con gli stessi nomi, nel selettore
  delle spiegazioni della sezione AI, nel livello di ogni voce (etichetta e filtro) e nello Starter kit.
  Le tavole 03 su Doop mostrano solo Principiante ed Esperto: la variante Intermedio è da disegnare.
- **Classifica AI** (#134) e **voci AI nell'elenco firmato e in `search_apps`** (#133) vanno avanti
  come nella sezione App.
- **SH*FTER: la percentuale resta com'è**, anche con una sola funzione provata: la regola non
  cambia (#85).

## Stati vuoti ed errori

| Dove | Stato | Cosa si vede |
|---|---|---|
| Tutte le sezioni | Nessun risultato dai filtri | Il testo di oggi delle App («Nessuna voce corrisponde ai filtri») e il tasto Azzera filtri |
| Preferiti | Vuoto | «Salva una voce con il cuore per ritrovarla qui» (come le App) |
| AI · Installati | Vuoto | «Non hai ancora installato niente» e il tasto Starter kit |
| Finestra «dove installare» | Nessun programma trovato | Caselle tutte spente e un messaggio «Installa prima uno di questi programmi»; il tasto Installa è spento con il motivo |
| Finestra «dove installare» | Cartella non scrivibile | Messaggio rosso sotto il percorso; il tasto Installa resta spento |
| Starter kit | Errore a metà | Riquadro rosso con `role="alert"` (06) |
| Explain | Repo fuori dal catalogo, ExplainCraft non installato | Rimando a ExplainCraft (07) |
| Explain | Spiegazione non ancora pronta per la release nuova | Si mostra quella della release prima, con la data, e l'etichetta «In aggiornamento» |
| Creator | Nessun risultato / Preferiti vuoti | «Nessun creator corrisponde ai filtri» con Azzera filtri / «Salva un creator con il cuore per ritrovarlo qui» |

## Finestra stretta (900 px)

- La barra delle sezioni resta intera (01).
- **App:** colonna di 200 px e schede su 2 colonne; la barra degli strumenti va su due righe.
- **AI:** la colonna delle categorie sparisce e resta il filtro «Categoria», con le stesse voci nello
  stesso ordine; i filtri stanno su una griglia di 4 colonne; schede su 2 colonne.
- **Finestre di conferma:** larghe al massimo 600 px, con 16 px di margine. Le App mettono i tre casi
  su due colonne.
- **Starter kit:** il menu dei percorsi al posto della colonna; i tre livelli in fila sotto.
- **Explain:** la ricerca va nella barra degli strumenti; Codice e Design system affiancati sotto la Logica.
- **Prompticraft:** la scheda a sinistra, l'attribuzione a destra, la community in una riga sotto.

## Accessibilità

Calcolo WCAG fatto sui valori dei token:

| Coppia | Rapporto |
|---|---|
| testo `#EDEDEF` su scheda `#0E0F12` | 16,4:1 |
| testo secondario `#8A8D95` su scheda / finestra `#141619` | 5,8:1 / 5,5:1 |
| testo secondario `#8A8D95` su fondo d'accento `#102335` | 4,8:1 |
| testo terziario `#9297A0` su barre `#0A0B0D` | 6,7:1 |
| accento del testo `#78BAFF` su scheda / su fondo d'accento | 9,4:1 / 7,8:1 |
| link `#8EC7FF`, stelle `#DFBC73`, verde `#3ED598`, giallo `#E8B93B` su scheda | da 10,2 a 10,7:1 |
| rosso `#FF5A5A`, cuore `#FC86AB` su scheda | 6,3:1 / 8,3:1 |
| tasto pieno: `#08090A` su `#EDEDEF` | 17,0:1 |
| linea della sezione attiva `#0089FF` su barra | 5,6:1 |
| bordo di pallini e caselle `#5F6672` su finestra / scheda | 3,1:1 / 3,3:1 |

- **Da sistemare nel codice:** il bordo `#2E323A` di campi, menu e ricerca fa 1,5:1. Per i tasti va
  bene, perché li riconosce il testo; per campi e menu va usato `--color-control-line` (3,3:1).
- **Mai solo il colore:** la sezione attiva ha grassetto e linea; i filtri impostati hanno il valore
  scritto; lo stato di una voce è scritto («Già installato», «Non trovato», «Fermato al passo 3»);
  le scelte spente hanno il bordo tratteggiato e il motivo scritto.
- **Tastiera:** Tab segue l'ordine di lettura (barra delle sezioni, barra degli strumenti, colonna,
  filtri, schede). Le frecce si muovono dentro la barra delle sezioni, i segmenti e i gruppi di
  pallini. Esc chiude le finestre e il focus torna al tasto che le ha aperte; dentro una finestra il
  focus resta lì. Il focus ha un anello da 2 px con `:focus-visible`. Oggi l'app ne usa due colori
  (`#E9FF74` su segmenti, cuore e SH*FTER; `#0089FF` su impostazioni e gruppi di categorie) e il
  `.btn` generico non ne ha nessuno. Si uniforma tutto su `#E9FF74` (`--color-brand-star`): si vede
  anche sopra le voci selezionate, che sono blu. Sulla tela l'anello è ancora `#78BAFF`; nel codice
  vale questa regola.
- **Nomi accessibili:** barra delle sezioni `nav` con `aria-label="Sezioni"`; segmenti e schede
  `role="tablist"` / `aria-selected`; filtri come `label` + `select`; scelte della finestra in
  `role="radiogroup"`; finestre `role="dialog"` con `aria-modal` e `aria-labelledby` sul titolo;
  il cuore «Salva nei preferiti · <nome>» con `aria-pressed`; i tasti spenti hanno `aria-disabled`
  e il motivo in `aria-describedby`; il numero dei risultati è in una zona `aria-live="polite"`
  (esiste già nelle App).

## Testi IT / EN da tradurre

Testi nuovi principali; le schede e i testi già presenti in `it.html` / `en.html` restano. Le
spiegazioni delle voci (principiante, intermedio ed esperto) e quelle di Explain si scrivono in tutte e due le lingue
nel catalogo.

| Italiano | English |
|---|---|
| App · AI · Explain · Creator · Prompticraft | App · AI · Explain · Creator · Prompticraft |
| In arrivo | Coming soon |
| Installati · n | Installed · n |
| Starter kit | Starter kits |
| Cerca repo, MCP o skill… | Search repos, MCP servers or skills… |
| Spiegazioni: Principiante · Intermedio · Esperto | Explanations: Beginner · Intermediate · Expert |
| Tutto · Repo · MCP · Skill | All · Repos · MCP · Skills |
| Categoria · Autore · Stelle · Livello · Programma supportato | Category · Author · Stars · Level · Supported app |
| Oltre 1.000 stelle | Over 1,000 stars |
| Funziona con | Works with |
| Si installa: nel progetto o globale | Installs: in a project or globally |
| Installato · Gestisci | Installed · Manage |
| Dove installarlo | Where to install it |
| In un progetto · Scegli cartella | In a project · Choose folder |
| Globale, in tutti i progetti | Global, in every project |
| In quali programmi · Trovato · Non trovato | In which apps · Found · Not found |
| Installa in <cartella> · Installa globale | Install in <folder> · Install globally |
| Dove metterla · In questa cartella | Where to put it · In this folder |
| Per chi installarla · Solo per me · Per tutti gli utenti | Who to install it for · Just for me · For all users |
| Questo pacchetto installa sempre per tutti gli utenti | This package always installs for all users |
| Percorsi per obiettivo | Paths by goal |
| Principiante · Intermedio · Esperto | Beginner · Intermediate · Expert |
| Installa tutto il livello · n | Install the whole level · n |
| Fermato al passo n · Riprova dal passo n | Stopped at step n · Retry from step n |
| Spiega · Cronologia | Explain · History |
| Base · non tecnico · Avanzato · tecnico | Basic · non-technical · Advanced · technical |
| Logica · Codice · Design system | Logic · Code · Design system |
| Dal catalogo · spiegazione pronta · Da generare | From the catalog · ready · Not generated yet |
| Vuoi spiegare un repo qualsiasi? Installa ExplainCraft | Want to explain any repo? Install ExplainCraft |
| App di Promptica · Community | Promptica apps · Community |
| Basata su · Installa con un clic | Based on · Install in one click |
| Prossima app di Promptica | Next Promptica app |
| Avvisami quando apre | Notify me when it opens |

## Cosa resta segnaposto

- **Creator:** aperta con #212 (i dati pubblici di `crates/core/creator.json` sostituiscono il segnaposto della tavola 09).
- **Discord nella community di Prompticraft:** tasto spento, senza indirizzo, finché Pampa non dà
  l'ok. Il link Discord nella barra di stato di `it.html` è un'altra cosa: è un canale generale di
  Promptica, già pubblico, e resta dov'è (decisione del 29 nov 2026). Reddit è stato tolto dall'app
  il 8 dic 2026 (PRO-437), sia dalla barra di stato sia dalla community.
- **Icona di ExplainCraft:** non fatta, perché l'MCP Higgsfield non era autorizzato nella sessione di
  design. Sulla tela c'è il marchio Promptica al suo posto.
- **Stelle, versioni e date della sezione AI:** indicative.
- **«Prossima app di Promptica»:** posto vuoto finché non c'è un'app vera.

## Nome ExplainCraft

Controllo del 29 novembre 2026 secondo `standards/naming.md` di storytold/craft-contrib (regola 4):

| Fonte | Esito |
|---|---|
| Ricerca web «ExplainCraft» | Nessun prodotto, azienda o app con questo nome |
| Repo GitHub | Uno solo: `LDFei/Bohack-ExplainCraft`, progetto di hackathon con 1 stella; nessun prodotto |
| Ricerca web di marchi | Nessun marchio «ExplainCraft». I più vicini: EXPLICRAFT (domanda USA 98841705, classe 21, casalinghi) ed EXPLAIN (classe 41) |
| USPTO, EUIPO/TMview, WIPO Global Brand Database | **Non eseguiti.** Le API rifiutano gli script, e il browser senza finestra restituisce 0 risultati anche per «minecraft», quindi quel risultato non vale |
| Somiglianza con le «Craft» di ArtCraft | Rischio da valutare: il suffisso «-Craft» è quello della Craft App Suite di ArtCraft. `docs/brand/LICENSE-brand.txt` protegge il nome ArtCraft e vieta di far pensare che ArtCraft sostenga altri prodotti |

**Decisione:** ExplainCraft va bene come nome. Aggiornamento del 29 novembre 2026: la regia ha controllato ExplainCraft e Prompticraft su TMview e sono liberi. La sezione
che spiega app e repo si chiama **Explain** (scelta di Pampa): il nome lungo con cui era stata pensata è un marchio registrato di un terzo (EUIPO 018948686, Promethean Limited,
classi 9 e 42) e non va scritto in nessun testo visibile. Resta nella scheda dell'app una frase che dica che ExplainCraft non è un prodotto ArtCraft. Esito in `docs/feature-names.md`.

## Token e componenti nuovi della tela

### 38 token

Colonna «Nell'app»: **sì** = c'è già come variabile CSS in `design.css`; **valore** = il valore c'è
già ma scritto a mano, quindi va aggiunta la variabile; **no** = va aggiunto.

| Token | Valore | Nell'app |
|---|---|---|
| `--color-bg` | `#08090A` | sì, `--bg` |
| `--color-chrome` | `#0A0B0D` | valore (barre, colonna, barra di stato) |
| `--color-surf` | `#0E0F12` | sì, `--surf` |
| `--color-surf2` | `#141619` | sì, `--surf2` |
| `--color-surf3` | `#1A1C21` | sì, `--surf3` |
| `--color-icon-bg` | `#1C2027` | valore (`.product-icon`) |
| `--color-bd` | `#22252B` | sì, `--bd` |
| `--color-bd2` | `#2E323A` | sì, `--bd2` |
| `--color-control-line` | `#5F6672` | **no**: bordo di pallini, caselle e campi a 3:1 |
| `--color-tx` | `#EDEDEF` | sì, `--tx` |
| `--color-dim` | `#8A8D95` | sì, `--dim` |
| `--color-dim2` | `#9297A0` | sì, `--dim2` (valore finale di `design.css`) |
| `--color-on-light` | `#08090A` | valore (testo del tasto pieno) |
| `--color-acc` | `#0089FF` | sì, `--acc` (valore finale) |
| `--color-acc-soft` | `#78BAFF` | valore (`.bdg.acc`, focus dei campi di Trova app) |
| `--color-acc-line` | `#1E598C` | valore (`.bdg.acc`) |
| `--color-acc-tint` | `#102335` | valore (`.rail button.cat.on`) |
| `--color-link` | `#8EC7FF` | valore (`.source-link`) |
| `--color-star` | `#DFBC73` | valore (`.star-count`, anche nel blocco Explain) |
| `--color-brand-star` | `#E9FF74` | valore (`.word-star`, anello di focus) |
| `--color-ok` | `#3ED598` | sì, `--ok` |
| `--color-warn` | `#E8B93B` | sì, `--warn` |
| `--color-dang` | `#FF5A5A` | sì, `--dang` |
| `--color-fav` | `#FC86AB` | valore (cuore attivo) |
| `--color-scrim` | `rgba(4,5,6,.86)` | valore (`.ov`, `.install-confirm`) |
| `--font-display` | Archivo, Inter | valore (titoli e nomi, `font-stretch:118%`) |
| `--font-sans` | Inter | sì, `--sans` |
| `--font-mono` | Geist Mono | sì, `--mono` |
| `--text-micro` | 9,5 px | valore |
| `--text-xs` | 11 px | valore |
| `--text-sm` | 12,5 px | valore (testo base) |
| `--text-md` | 16,5 px | valore (`.c-name`) |
| `--text-lg` | 20 px | valore (`.mhead h1`) |
| `--text-xl` | 29 px | valore (`.detail-head h1`) |
| `--radius-sm` | 3 px | valore |
| `--radius-md` | 5 px | valore |
| `--radius-lg` | 9 px | valore (`.icoapp`) |
| `--spacing-cell` | 15 px | valore (margine di `.cell`) |
| `--space-1` | 4 px | valore (padding, margini e gap del blocco Explain) |
| `--space-2` | 8 px | valore (padding, margini e gap del blocco Explain) |
| `--space-3` | 12 px | valore (padding, margini e gap del blocco Explain) |
| `--space-4` | 18 px | valore (padding, margini e gap del blocco Explain) |
| `--space-5` | 24 px | valore (padding, margini e gap del blocco Explain) |

In sintesi: 15 esistono già come variabili, 22 hanno il valore già in uso ma senza variabile, 1 è
nuovo (`--color-control-line`). Nei file di design (`design.css` qui e i sorgenti su VPS2) vanno
aggiunte le 23 variabili mancanti con questi nomi; le 15 vecchie (`--bg`, `--surf`…) restano come
alias finché il codice le usa.

### 10 componenti

| Componente | Nell'app | Cosa fare |
|---|---|---|
| Tasto | sì, `.btn`, `.btn.solid`, `.btn:disabled` | aggiungere solo il tono «accent» (`.btn.accent`) per i rimandi (Vai a ExplainCraft) |
| Etichetta | sì, `.bdg` con `acc`, `ok`, `warn`, `dang` | niente |
| Voce sezione | **no** | nuovo: la barra in alto oggi non ha voci |
| Barra sezioni | in parte, `.top` | aggiungere la `nav` delle sezioni tra marchio e azioni |
| Voce categoria | sì, `.cat` / `.rail button.cat.on` | niente; il contatore non va a capo |
| Filtro | sì, `.catalog-filters label` + `select` | bordo con `--color-control-line`; stato «impostato» con fondo d'accento |
| Scheda catalogo | sì, `.cell` della griglia; le schede che arrivano dai dati le disegna `drawCell` in `cards.js` (#81) | aggiungere la variante AI (riquadro di spiegazione al posto dell'anteprima) in `drawCell`, non in una copia |
| Opzione (scelta a pallino) | **no** | nuovo: serve alle finestre «dove installare» e «per chi» |
| Passo kit | **no** | nuovo: riga numerata dello Starter kit (oggi i kit sono una tabella) |
| Barra di stato | sì, `footer.status` | niente |

Componenti davvero nuovi: 3 (Voce sezione, Opzione, Passo kit), ciascuno con il motivo scritto qui
sopra. Gli altri 7 esistono già e cambiano poco o niente.

## Fuori da questo documento

Il codice, le traduzioni complete e il catalogo AI si fanno nei passi di #114 (1 catalogo e schede,
2 installa / aggiorna / elimina con la finestra, 3 installati, 4 Starter kit), in #120 per Explain e in
un ticket da aprire per Prompticraft ed ExplainCraft.
