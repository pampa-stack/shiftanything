# Critica del piano (fase 4)

Due letture in sola lettura, il 29 nov 2026, sul piano prima del codice:

1. **Claude Opus in sessione nuova** (agente Plan, nessuno strumento di scrittura): 18 punti.
2. **Codex** (`codex-consultant`): **non ha risposto**, «limite d'uso esaurito, riprovabile il 3 dic 2026». L'agente ha ripiegato su una seconda lettura di Claude (11 punti). Quindi la critica di una casa diversa dall'autore **manca**: è un limite aperto, da coprire con una revisione di GLM o di Codex a quota tornata, prima del merge.

## Accolti (cambiati in `spec.md`)

| Punto | Gravità | Cosa è cambiato |
|---|---|---|
| `sign`/`verify` del catalogo non riusabili | Alta (entrambi) | Si riusano chiave, `Refused`, `check_public_key`; controllo del documento proprio. |
| Una chiave per due file senza separazione | Alta | Campo `kind` nei byte firmati; test: un file del catalogo non passa `verify` delle spiegazioni. |
| Firma di prova che aggira la chiave | Alta | Variabile diversa, `--prova` esplicito, rifiuto se la chiave di prova è quella di produzione. |
| Tag annotato, tag spostato | Alta | `^{}`, fetch del commit, verifica `HEAD == commit`, `rifare --rete`. |
| Path traversal e symlink | Alta | Citazioni lette dall'albero del commit (`ls-tree`, modo 100644/100755), regole sui percorsi, id e cartella di lavoro vincolati. |
| Prompt injection | Alta | Limite dichiarato (vedi sotto); scansione di segreti sull'uscita; clone senza esecuzione. |
| Tetti incoerenti | Alta | 256 voci × 32 KiB = 8 MiB; v2 (indice + file per app) da decidere prima di 100 voci. |
| Verifica solo di esistenza | Alta | `quote` letterale, parole in apici nelle righe citate, intervallo ≤ 200 righe, `blob` sha. |
| Testo in uscita (bidi, zero-width, HTML) | Media | Categorie Unicode Cc/Cf/Co/Cs, `<`, `>`, `www.`, `javascript:` rifiutati. |
| Sentinella senza regole | Media | `senza_release`, `senza_scheda`; tag dalla fonte o `versione`/`v`+`versione`. |
| `checked` è solo un sigillo | Media | Detto in spec; `build --ricontrolla` rifà la prova. |
| Cartelle GPL dentro un repo MIT | Media | Cartelle con licenza GPL/LGPL/AGPL tolte dal clone; citazioni lì rifiutate. |
| Testo copiato dal README | Media | Rifiuto di 10 parole uguali (testo `en`). |
| Criteri 6 e 7 non misurabili | Media | «Si prende la successiva»; esito per affermazione; regola di estensione del campione. |

## Non accolti o accolti a metà

- **Opus per scrivere invece di Haiku** (tabella modelli): l'ordine di Pampa e della regia è Haiku 5.5 per la quota; il modello è un parametro (`--modello`).
- **Generazione in coda con `scegli_host.py`**: la regia ha chiesto sotto-agenti Haiku in sola lettura dalla chat; sono letture, non cambiano codice. Registrato qui.
- **Sandbox bwrap o container per il modello**: i sotto-agenti dello strumento Agent non si lanciano in `bwrap`; vale per un runner a riga di comando (`--comando`), non per questa sessione. Limite dichiarato in spec.
- **Il tetto di spesa** (domanda aperta): la regia ha tolto il tetto del 45% con messaggio del 29 nov; la quota Claude non è spesa in dollari.
- **AGENTS.md punti 16 e 37** (solo inglese, unire il ramo base solo su richiesta): il formato porta `it` ed `en` perché le schede lo fanno già; il ramo base si unisce prima di «pronta» per ordine di SHIFTANYTHING - MAIN. Lo scrivo nella PR.
- **`sequence` senza lettore Rust**: oggi non protegge da niente finché l'app non incorpora un'edizione. Scritto in `docs/spiegazioni-ee.md`.
