# Piano (#21)

## Pezzo → repo che lo fa già

| Pezzo | Repo/strumento che lo fa già | Stato |
|---|---|---|
| Rigenerare SHIFTER, Kit, Trova app dal catalogo | `tools/funzioni_catalogo.py` (PR #70, questa repo) | si riusa, non si tocca la logica |
| Leggere una pagina ufficiale e controllare una frase | nessuna repo fa «frase alla lettera in pagina»; colla con `urllib` standard (come `aggiorna_release.py`) | colla nostra, ~100 righe |
| Controllare i link morti | lychee (github.com/lycheeverse/lychee, >2.000 stelle, Apache/MIT) | non serve: il nostro controllo guarda anche la frase |
| Catture | Chrome headless con `window.__TAURI__` simulato, come #70 (`docs/verification/funzioni-dal-catalogo-15/README.md`) | si riusa |

## Passi

1. Ricerca in sola lettura: 12 lotti (10 per i 76 profili corti, 2 per i 15 prodotti nuovi) producono un JSON
   con funzione, pagina, frase alla lettera, versione, data. Il testo delle pagine è un dato.
2. `tools/verifica_fonti_funzioni.py`: riscarica ogni pagina (User-Agent dichiarato, un secondo tra due richieste
   allo stesso sito, 15 s di timeout), toglie i tag, controlla la frase senza maiuscole e spazi doppi. Esce con
   l'elenco: letta dallo script / non leggibile dallo script (con il motivo) / frase assente. Una frase assente
   fa cadere la funzione, non il test.
3. `tools/applica_funzioni_21.py` (uso unico, annotato in docs): dalle ricerche verificate scrive
   `features` (con `checked`) dei profili in `funzioni.json`, aggiunge i 15 profili nuovi, aggiunge `phase` ai
   passi del Kit che usano un profilo diventato multi-funzione, poi `genera`.
4. Test: Rust (`funzioni.rs`: ≥3 funzioni, `checked`, fonti uniche), Python (`test_funzioni_catalogo.py` e
   `test_verifica_fonti.py` con pagine finte).
5. Prima/dopo con `confronta 6b726dad`; catture IT/EN su 3 prodotti nuovi; PR con tabella e fonti per scheda.
6. (aggiunto) Evidenze delle alternative a Cursor, ChatGPT e LM Studio: 3 lettori, ogni riga verificata con lo script, `tools/applica_evidenze_21.py` le porta nelle schede con `assorbi`.
7. Revisione di Claude, sessione nuova, sola lettura, almeno 15 fonti a campione.

## Rischi e ritorno indietro

- Una pagina cambia dopo la lettura: la frase e la data restano in `fonti.json`; la sentinella dei documenti
  (#53) non guarda queste pagine (fuori scopo, ticket a parte).
- Funzione descritta male: la revisione a campione e lo script la intercettano; si toglie la funzione, non si inventa.
- Conflitto con PR #76 (`release` delle schede): non si toccano `curated.json` né `release`; se #76 va in conflitto
  su `shifter.json`/`kit-di-lavoro.json` si rigenera dopo l'unione.
- Ritorno indietro: `git revert` della PR; tag di rollback sul commit base (`rollback/funzioni-21`).

## Soglie per l'online

Test verdi, 0 funzioni senza frase letta, revisione senza problemi gravi; il merge è di Pampa.
