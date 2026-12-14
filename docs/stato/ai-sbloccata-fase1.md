# Scheda AI: rapporto fase 1 (13 dic 2026, sola lettura, struttura corretta da Pampa)

Base origin/main b97aa5f3. Nessuna build (disco VPS1 91%). La PR 651 (ramo `shift-solo-installa`) non è toccata.
Nuova struttura voluta: la scheda AI esiste e resta com'è (Tutto/Repo/MCP/Skill, nessuna fusione o rinomina).

## 1. Misure per sistema (Mac, Linux, Windows: stesso numero)

| | Voci | Installa attivo | «Installa · in arrivo» spento |
|---|---|---|---|
| Scheda AI (`ai.json`, 458 oggi; 459 era sull'Air il 12 dic) | 458 | 111 (24%) | 347 (76%) |
| MCP | 119 | 29 | 90 |
| Skill | 73 | 30 | 43 |
| Repo (tipo di voce AI) | 266 | 52 | 214 |

Perché spenti: il tasto è attivo solo se l'id è in `crates/core/ai-install.json` (111 voci, controllato il 30 nov). Fuori dal file:
- 90 MCP: il comando di avvio viene solo dal registro MCP ufficiale o dal README; senza abbinamento o con segnaposto la voce resta spenta.
- 257 skill e repo: il generatore `tools/ai_install_dati.py` le metterebbe tutte nel file (skill = copia cartella, repo = `git clone`, nessun altro dato), ma il file ne ha solo 82. Perché le altre siano fuori non è scritto da nessuna parte: da capire prima di sbloccarle.
- Non provato: quante delle 458 si installano davvero per sistema (serve un controllo con install vero; fase 2).

Copyleft: 35 voci (badge già presente). Senza licenza dichiarata: 59.

## 2. La scheda «Repo» separata su main (cosa è, quando è nata)

- È un pannello nuovo (`repo.js`, `data-repo-panel`): legge il feed firmato `shift-repo-v1.signed`, 999 schede (il file di partenza ha 1.000 righe, 1 è già tra le app; per categoria sulle 1.000 righe: 540 sviluppo, 221 dati, 105 infra...), con ricerca e filtri categoria/linguaggio/licenza, 30 per pagina. Ha solo descrizione e link: nessun Installa.
- Nata il 13 dic (commit 414b3060, ticket #578, poi 93d5d156, a1e4a1a8, 91269ca3), cioè il giorno dopo la scheda AI sull'Air (12 dic). La scheda AI è del 1 dic (#209).
- È un doppione di scopo: stessa idea (elenco di repo GitHub), fonte diversa (GraphQL, non liste awesome), schema diverso. Stesso repo in entrambe: 16 su 999.
- La PR 651 ci aggiunge altre 548 schede tolte dalle App (1.547 in tutto). Quindi la 651 rafforza il doppione. Non l'ho toccata.
- Decisione per Pampa: che fine fa. Proposta: le 999 schede del feed diventano voci della scheda AI (tipo Repo, con Installa = git clone) e il pannello separato si spegne; il feed e la firma si riusano come fonte di voci.

## 3. Cosa manca per i quattro punti

1. Crescere verso 10.000+ voci. Oggi il tetto è 500 (`ai_catalogo.py`), filtro oltre 1.000 stelle, ultimo commit entro 6 mesi, esclusi i repo che aggirano piattaforme. Il filtro dava 942 repo il 30 nov; per arrivare a 10.000 bisogna abbassare la soglia stelle o aprire altre fonti gratuite (GitHub search per topic, registro MCP ufficiale, Smithery, liste awesome, Hugging Face). Un'AI senza censura tipo Heretic cade nella regola editoriale scritta in `docs/sezione-ai.md`: è una decisione sua, non mia (vedi domanda sotto). Anche il formato: 10.000 voci in `ai.json` (24.000 righe oggi per 458) pesano circa 520 000 righe, quindi serve un feed firmato come quello di Repo (tetto 10.000 schede, 16 MiB) invece del file incorporato nell'app.
2. Installa funzionante su TUTTE con Aggiorna/Elimina. Installa ed Elimina esistono nel core (MCP: voce nel file di config con copia di riserva; skill: copia cartella; repo: `git clone`; Elimina solo se c'è il marcatore `.shiftanything-install.json`). **Aggiorna non esiste per nessuna voce AI.** Manca anche il tasto Elimina sulla scheda (c'è solo nella finestra «Gestisci»).
3. Tasto Installa nero. Causa: i tasti delle App prendono la classe `solid` da `native.js` e la regola bianca è `proof.css:30` `.btn[data-native-app].solid:enabled`. Il tasto AI ha solo `class="btn"` (`ai_pagine.py:pulsante_installa`) e `data-ai-install`, nessuna regola. Fix: classe `solid` e regola gemella per `[data-ai-install]`. Piccolo.
4. Nascondere gli «In arrivo». In `it.html` ci sono il pannello Prompticraft (`prompticraft.js`) e le schede spente (Preferiti e Cronologia in Explain; Starter kit, Classifica e Installati non li ho trovati come elementi nella pagina: sono previsti ma non esistono ancora, quindi basta non crearli). Fix: togliere il pannello e le schede `soon-tab`.

## 4. Piano in PR piccole (una cosa per PR)

| PR | Cosa | Prova | Ore |
|---|---|---|---|
| 1 | Tasto Installa bianco come nelle App | Playwright IT/EN: colore del tasto AI = colore del tasto App; PNG letto | 1,5 |
| 2 | Togliere gli «In arrivo» non pronti (Prompticraft, Preferiti/Cronologia di Explain) | test pagina: nessun testo «In arrivo» né tasto `aria-disabled` nelle quattro schede | 2 |
| 3 | Chiarire e sbloccare le 257 skill/repo: rigenerare `ai-install.json`, test che ogni voce abbia id valido e URL clonabile | `cargo test -p` core + conteggio voci con Installa per sistema | 5 |
| 4 | MCP: leggere il comando da README/registro per i 90 mancanti; quelli senza comando sicuro si nascondono (non spenti) | stesso conteggio; 0 voci spente | 6 |
| 5 | Aggiorna per le voci AI (core, comando, tasto) | test Rust su cartella temporanea: installa, cambia la sorgente, aggiorna, contenuto nuovo | 8 |
| 6 | Tasti Aggiorna/Elimina sulla scheda AI come nelle App | Playwright IT/EN + PNG | 5 |
| 7 | Repo separato: spostare le sue 999 schede nella scheda AI e spegnere il pannello (se Pampa conferma) | 0 doppioni, nessun id perso, feed firmato valido | 8 |
| 8 | Crescere a 10.000+: nuove fonti e feed firmato per la scheda AI (con la regola Heretic decisa) | conteggio per fonte, filtri, bench caricamento 10.000 schede | 20+ |

Fase 2 prima, nell'ordine 1, 2, 3, 4, 5, 6; le PR 7 e 8 dopo la risposta di Pampa. Circa 55 ore in tutto. Va in 0.30 senza toccare la 0.29. Prova finale: conteggio per sistema voci AI visibili = voci con install riuscito; 3 voci su Mac (installa, apri, aggiorna, elimina) con screencapture letto, la fa la regia del Mac.

## 5. PR 651

Fa: filtro «solo con Installa» per sistema nelle App; sposta 548 schede nel feed Repo. Non tocca la scheda AI. Per la PR 7 va coordinata: essa aggiunge 548 righe al feed Repo che poi andrebbe nella scheda AI.
