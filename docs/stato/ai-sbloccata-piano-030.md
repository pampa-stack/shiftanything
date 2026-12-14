# Scheda AI 0.30: piano in PR piccole (13 dic 2026, prima di costruire)

Base origin/main b97aa5f3. Ordine di Pampa: Repo si unisce ad AI; 10.000+ voci; Installa/Aggiorna/Elimina veri; tasto bianco; via gli «In arrivo». Misure di partenza in `docs/stato/ai-sbloccata-fase1.md`.

## Conti dell'unione (letti dai file, 13 dic)

- AI 458 voci; feed Repo di main 999 schede (1.000 righe di partenza, 1 già tra le app); spostate dalla PR 651 548 (ramo `shift-solo-installa`, file `data/repo/spostate-da-app.jsonl`).
- Stesso repo in più elenchi: AI∩Repo 16, AI∩spostate 0, Repo∩spostate 0.
- Dopo l'unione: 458 + 999 + 548 − 16 = **1.989 voci AI**, una per repo GitHub; per i 16 doppi si tiene la scheda più completa (quella AI ha testi su 3 livelli e «Compatibile con»).
- La 651 va unita prima della PR di unione; le 548 le leggo dal suo file, non dal ramo.

## Cosa è un Installa vero, per tipo (regola di Pampa)

| Tipo | Installa | Aggiorna | Elimina | Dove non si può |
|---|---|---|---|---|
| Repo | sorgente di un tag fisso, con hash SHA-256, scaricata (archivio del tag, non `git clone` del ramo) in una cartella dell'utente | si passa al tag nuovo se l'hash cambia | solo la cartella con il marcatore `.shiftanything-install.json` | repo senza tag o senza release: motivo scritto sulla scheda, nessun Installa |
| MCP | server aggiunto al file di configurazione del programma (Claude Code, Codex, Cursor, VS Code), con copia di riserva | riscrive la voce se cambia il comando | toglie solo la sua voce | comando non verificato o con segnaposto: motivo scritto |
| Skill | copia della cartella con `SKILL.md` in `.claude/skills`, `.agents/skills`, `.cursor/skills`, `.github/skills` | nuova copia del tag | solo con marcatore | nessuna cartella `SKILL.md` trovata: motivo scritto |

Differenza dal codice di oggi: il repo oggi si installa con `git clone` del ramo (nessun tag né hash). Cambia in PR 3.

## PR (una cosa per PR) e prove

| # | Cosa | Prova | Ore |
|---|---|---|---|
| 1 | Tasto Installa bianco come in App (`solid` + regola per `[data-ai-install]`) | Playwright IT/EN: stesso colore del tasto App; cattura prima/dopo letta | 1,5 |
| 2 | Via gli «In arrivo» che non funzionano: Prompticraft, Preferiti e Cronologia di Explain, tasti AI spenti | test pagina: 0 «In arrivo», 0 `aria-disabled`; catture del menu prima/dopo | 2 |
| 3 | Installa per tag fisso con hash per i repo (core + native) | test Rust su cartella temporanea: tag, hash sbagliato rifiutato, Aggiorna, Elimina solo con marcatore | 8 |
| 4 | Dati d'installazione per tutte le voci: skill e repo con tag e hash, MCP dal registro o dal README; le voci senza modo sicuro portano il motivo scritto | per sistema: voci con Installa = voci con install riuscito nel controllo; 0 Installa finti | 8 |
| 5 | Aggiorna e Elimina sul tasto della scheda AI (come le App) | Playwright IT/EN + PNG; prova su Mac di 3 voci (la fa la regia del Mac) | 6 |
| 6 | Unione Repo→AI: 1.547 repo del feed e delle spostate entrano come voci AI, via il pannello e la scheda Repo dal menu (restano App, AI, Explain, Creator), feed e conteggi uno solo | conteggio prima/dopo: 458 → 1.990, 16 doppioni tolti, 0 id persi; catture del menu prima/dopo | 10 |
| 7 | Catalogo AI come feed firmato (oggi `ai.json` è incorporato: 458 voci = 24.000 righe, 10.000 = oltre 500.000) | firma verificata, 10.000 voci sotto 16 MiB, caricamento misurato | 8 |
| 8 | Fonti gratuite verso 10.000+: GitHub per topic, registro MCP ufficiale, liste awesome, Hugging Face; tetto 500 e soglia 1.000 stelle da rivedere | conteggio per fonte e per tipo; filtri; 0 doppioni | 12 |
| 9 | AI senza censura (tipo Heretic): regola editoriale cambiata, badge che le segnala; restano fuori solo quelle che aggirano piattaforme o copiano il lavoro altrui | test: voci con badge; testo della regola aggiornato in `docs/sezione-ai.md` | 3 |

Totale circa 58 ore. Ordine di costruzione: 1, 2, 3, 4, 5 (subito, non dipendono dalla 651), poi 6 (dopo la 651), 7, 8, 9. Vanno in 0.30; nessuna tocca la 0.29.

## Rischi

- Licenze: le voci GPL/LGPL/AGPL (35 oggi) restano con il badge Copyleft; non si copiano testi dai README.
- Aprire a 10.000 voci porta repo che installano codice non letto: l'hash dice che i byte sono quelli del tag, non che il codice sia sicuro. Proposta: avviso nella finestra «Dove installare» e solo tag con hash.
- Il pezzo «repo senza tag»: da misurare in PR 4 quante delle 1.989 non hanno tag; se sono la maggioranza, il motivo scritto sarà il caso comune e va detto a Pampa.
- PR 7 e 8 non si provano senza rete e senza token GitHub: servono ore di scoperta (stimate in 20 minuti per 5.400 repo, `docs/sezione-ai.md`).

## Correzione di Pampa al tipo Repo (13 dic)

Le Repo si installano dentro i progetti dell'utente: Installa chiede (o ricorda) la cartella del progetto e vi mette il sorgente del tag fisso con hash; Aggiorna = tag nuovo; Elimina = toglie quella cartella (solo con marcatore). Nel codice la scelta del progetto per le repo c'è già (`ai-install.js`: per `kind === 'repo'` l'ambito è sempre «progetto» e l'ultima cartella è ricordata); cambia solo il contenuto (tag con hash al posto del `git clone` del ramo), dentro la PR 3.
