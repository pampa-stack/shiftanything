# Sentinella degli aggiornamenti delle app

Ticket: pampa-stack/shiftanything#16. Ordine di Pampa del 28 novembre 2026: uno script (mai un agente) che ogni giorno guarda release e documentazione delle app del catalogo e, solo se qualcosa cambia, apre o aggiorna una issue che il Manager Sh*ftAnything legge per lanciare il lavoro di aggiornamento.

## Pezzi che esistono già

| Pezzo | Repo che lo fa già | Stelle | Ultimo commit | Licenza | Scelta |
|---|---|---|---|---|---|
| Leggere release e tag | `tools/aggiorna_release.py` (questa repo) | n/d | in `main` | MIT/Apache-2.0 | Si estende. |
| Chiamate GitHub e issue | [cli/cli](https://github.com/cli/cli) (`gh`) | 47.304 | 27 nov 2026 | MIT | Già usato dallo script e dal workflow. Nessun client nuovo. |
| Cambi di una pagina web | [dgtlmoon/changedetection.io](https://github.com/dgtlmoon/changedetection.io) | 36.110 | 28 nov 2026 | Apache-2.0 | Non adottato: è un servizio con database e interfaccia propri. Qui basta un hash in un file di repo, letto da uno script di 40 righe. |
| Cambi di una pagina web | [thp/urlwatch](https://github.com/thp/urlwatch) | 3.145 | 25 nov 2026 | licenza non dichiarata (NOASSERTION), non letto | Non adottato: licenza non verificata e stato fuori dalla repo. |
| Issue da un file in un workflow | [peter-evans/create-issue-from-file](https://github.com/peter-evans/create-issue-from-file) | 179 | 24 nov 2026 | MIT | Non adottato: sotto le 1.000 stelle e non sa aggiornare una issue sola per etichetta. Basta `gh issue`. |

Nessun sorgente GPL, LGPL o AGPL è stato letto.

## Cosa fa

1. `tools/aggiorna_release.py` (esteso): oltre a release e changelog, legge la pagina indicata in `agent[].source` di ogni app e ne calcola un hash. Per i file GitHub (`blob`, `tree`, pagina principale) l'hash è lo `sha` che GitHub dà al contenuto, per tutte le altre pagine è lo SHA-256 del testo visibile (senza script, stili, commenti, spazi ripetuti). Lo confronta con `tools/doc-hashes.json`. Una pagina vista per la prima volta, o con fonte cambiata nel catalogo, non è un cambio.
2. `tools/apri_issue_aggiornamenti.py` (nuovo): legge `release-report.json`. Se non c'è nessuna app con versione nuova o pagina cambiata, non fa niente e non chiama GitHub. Altrimenti apre o aggiorna **una sola** issue aperta con etichetta `aggiornamenti-app`.
3. La issue contiene solo: id dell'app, versione prima e dopo, URL, hash. Ogni campo passa da una lista di caratteri ammessi; ciò che non la passa diventa `n/d`. Il testo dei changelog non entra mai.
4. Se l'elenco non è cambiato rispetto al giorno prima (stesso digest nel commento in testa) la issue non viene toccata.

## Cosa non fa

- Non esegue, non interpreta e non copia testo di terzi.
- Non guarda il campo `website` (591 pagine di prodotto, quasi tutte rumore): solo le 170 pagine di documentazione degli agent.
- Non aggiorna il catalogo e non apre PR: lo fa il lavoro lanciato dal Manager, che nella sua PR aggiorna anche `tools/doc-hashes.json` con l'hash indicato nella issue.
- Non guarda repo senza release (restano in `skipped`).
- Non modifica `.github/workflows/`. Le Actions sono spente su questa repo: il giro gira con un timer systemd su VPS1 (`deploy/`), deciso dalla regia il 28 novembre 2026.

## Criteri di finito

- App di prova con release nuova finta → la issue nomina quell'app con versione prima e dopo.
- Nessun cambio → nessuna chiamata a GitHub.
- Changelog con testo ostile → il testo non compare nella issue; ogni riga della issue rispetta il formato ammesso.
- Stessa issue aggiornata, mai una seconda.
- Pagina di documentazione con hash diverso → compare; stessa pagina con solo script o nonce diversi → non compare.
