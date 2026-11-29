# Risultati della prova di qualità (30 nov 2026)

**Soglia del 90 % non raggiunta.** Con `qwen3:1.7b` il modulo non produce, da solo, spiegazioni che si possano presentare come affidabili. La soglia (scritta prima dei giri, [README.md](README.md)): almeno il 90 % delle affermazioni tenute vere, nessuna falsa nel livello base e nelle domande frequenti, almeno una affermazione per parte e livello.

## Condizioni

AX42 con tetto di 2 CPU e altri lavori in corso (una domanda dura da 51 s a 363 s a parità di modello: i tempi non sono una misura). Motore di upstream `327da973` dietro la guardia di `specs/explaincraft/prova/`, Ollama v0.40.19, `qwen3:1.7b` con `num_thread 2` (il tag è stato copiato da `qwen3-2t`: stessi pesi; digest diverso da quello pinnato, il rilevamento di Ollama non è nella prova). Il **modulo vero** (`explain_try`, esempio di `artcraft-launcher-native`) con i suoi prompt (`PROMPT_VERSION` 1), fino a 2 tentativi per domanda. Un solo lettore (chi ha scritto i prompt), un solo modello, due repo piccoli: è un'indicazione, non una misura. Dati grezzi: `risultati/*.out` (una voce per domanda: tenute con la citazione, scartate con il motivo) e `*.err` (tempi).

| Giro | Repo | Prompt | Note |
|---|---|---|---|
| `hexyl-giro1` | sharkdp/hexyl `6ecc29b9…` (messa a punto) | prima versione, **senza** filtro di pertinenza | la base di partenza: 12 tenute; molte citano la riga `License: Apache-2.0 or MIT` per frasi che non c'entrano; `it` in inglese |
| `hexyl-giro2` | idem | con pertinenza, `it`≠`en`, «cita i sorgenti» | 8 tenute |
| `fd` | sharkdp/fd `c74413f5…` (**tenuto da parte**) | giro 2 | 8 tenute |
| `css` | sindresorhus/github-markdown-css `7f38dcb9…` (**tenuto da parte**, ha stili) | giro 2 | 4 tenute |

## Letto a mano contro il sorgente

*Vera* = la frase è sostenuta dal file; *parziale* = in parte o la riga la sostiene poco; *falsa* = non sostenuta o contraria.

| Giro | Domande con almeno 1 tenuta | Tenute | Vere | Parziali | False | Dove le false |
|---|---|---|---|---|---|---|
| hexyl giro 2 | 5 su 9 | 8 | 3 (di cui 2 fuori tema: la licenza data come risposta a «cosa serve per usarlo») | 4 | 1 | faq.2: «il software è un pacchetto Debian» (lo fa la CI) |
| **fd** | 5 su 9 | **8** | **6** | **1** | **1** | `code.base`: «area per le richieste di contributo e i test» citando una riga di `CONTRIBUTING.md` sull'uso dell'IA |
| **css** | 4 su 9 | **4** | **1** | **1** | **2** | `code.base`: «è composta dalla libreria GitHub Markdown CSS» (riga: «The CSS is generated…»); `faq.3`: «il repository legge README.md per le istruzioni di installazione» (riga: `# github-markdown-css`) |
| fd + css (tenuti da parte) | — | 12 | 7 (58 %) | 2 | 3 | 2 nel livello base, 1 nelle domande frequenti |

- **Nessuna voce completa**: su nessun repo tutte le nove domande hanno dato almeno una affermazione verificata (fd: mancano `code.advanced`, `design.base`, `design.advanced`, `faq.2`; css: cinque domande vuote). Il modulo **non salva nulla** in quel caso: è il comportamento voluto, e la misura che conta.
- **Il difetto è del modello, non del formato.** Il modello segue il formato `IT/EN/FILE/LINE` (quasi sempre), ma copia righe vere che non sostengono la frase; scrive spesso `IT` in inglese; inventa file (`README.md` maiuscolo, `tests.rs`) o righe. I controlli del modulo scartano la maggior parte di questi: dopo i filtri di pertinenza (giro 2) la quantità di tenute scende e la qualità sale, ma non abbastanza.
- **Cosa il controllo non può fare**: una frase falsa con una citazione che esiste e condivide una parola con la frase passa (le tre false sopra). Per questo la spiegazione dichiara il modello e l'interfaccia dovrà dire «scritta da un modello piccolo, verifica».
- **Rimane da misurare**: lo stesso giro con un modello più grande (ticket a parte), uno stesso repo più volte (il modello non è deterministico: non fatto per fd e css), un secondo lettore.

Riassumere un `.out`: `python3 -I riassumi.py risultati/fd.out`.
