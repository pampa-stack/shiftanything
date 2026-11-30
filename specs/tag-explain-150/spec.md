# Le spiegazioni cercano il tag nel repo sbagliato (#150)

Base: `f/pro-371-next-verification` (47a6e8f7).

## Pezzo → repo/strumento che lo fa già
| Pezzo | Chi lo fa già | Nota |
|---|---|---|
| Trovare il commit di un tag | `resolve_commit` in `tools/ee_spiegazioni.py` (`git ls-remote`) | si tiene |
| Elenco dei tag di un repo | `git ls-remote --tags` (stessa chiamata git già usata) | nessuna libreria |
| Confronto di versioni | nessuna libreria: regex `^v?N.N.N$` e confronto di tuple | 10 righe; `packaging` non è nelle dipendenze dello strumento (solo libreria standard) |

## Misura di partenza (tag provati con `git ls-remote`, 29 nov 2026)
| Scheda | `repo` della scheda | Versione della scheda | Dove esiste il tag |
|---|---|---|---|
| invoke-community | invoke-ai/InvokeAI (codice) | v1.8.5 | solo in invoke-ai/launcher (il programma di avvio). In InvokeAI l'ultima release stabile è v6.14.4 (`gh api repos/invoke-ai/InvokeAI/releases/latest`); v7.0.0-beta.3 è prerelease. |
| surge-xt | surge-synthesizer/surge (codice) | 1.3.4 | in releases-xt (pacchetti); nel codice il tag è `release_xt_1.3.4` |
| plausible-ce | plausible/community-edition (solo docker compose, 0 tag) | v3.2.2 | in plausible/analytics (il codice) |
godot-engine, nextcloud-desktop e nextcloud-calendar oggi funzionano perché il tag ha lo stesso nome nel repo della scheda; devono continuare a funzionare uguali.

## Regola (rimpiazza «il tag preso dalla scheda, cercato nel repo della scheda»)
Si spiega il codice, quindi il repo è quello del codice e la versione è quella del codice:
1. Repo del codice = `repo` della scheda, salvo una riga in `ee/sorgenti.json` (id → repo del codice, con il motivo). Oggi una sola riga di repo: plausible-ce → plausible/analytics, perché la scheda porta il repo di deploy e dice di sé che il codice è un altro (`review.edition`). Il file è un elenco rivisto a mano; il test controlla che ogni riga sia un repo GitHub valido e un id esistente.
2. Tag: prima i candidati di oggi (nome dalla fonte della release, versione, «v»+versione) nel repo del codice. Se non esistono:
   a. un tag del repo del codice che finisce con la versione preceduta da `-`, `_` o `/` (e un «v» facoltativo): surge-xt → `release_xt_1.3.4`. Più di un tag che combacia: si rifiuta;
   b. solo se la riga di `ee/sorgenti.json` dice `"tag": "ultima-stabile"` (oggi solo invoke-community), l'ultimo tag `vN.N.N` senza suffisso del repo del codice: InvokeAI → v6.14.4. Per ogni altra scheda nessun ripiego: una versione che non esiste nel repo del codice la fa rifiutare (mai un'altra versione di nascosto: nextcloud-desktop ha un v35.0.4 più recente del suo v35.0.3 e non deve mai essere preso al suo posto).
3. La voce dice release = versione della scheda (così `rifare` continua a funzionare), tag e commit = quelli del repo del codice, repo = repo del codice. `check_card_match`, `rifare`, `scegli`, le pagine di documentazione e i siti ammessi usano lo stesso repo del codice (`code_repo`). In testa al prompt, se la regola è `ultima-stabile`, una nota dice che la versione della scheda è quella del programma di avvio (il prompt altrimenti avrebbe release v1.8.5 e tag v6.14.4 senza spiegazione).
4. L'«ultima stabile» si deduce dai tag (`git ls-remote`, la stessa chiamata del resto dello strumento); la fonte di riferimento è `releases/latest` di GitHub, che oggi dà lo stesso v6.14.4 (provato).

## Criteri di finito
- Test (repo git locali veri, senza rete) per: tag esatto (come oggi), tag con prefisso (surge), più tag che combaciano = rifiuto, ultima stabile saltando prerelease e tag strani solo con la riga scritta (InvokeAI), rifiuto senza la riga, riga di `sorgenti.json` (plausible), fonte non GitHub (Flathub), confronto della scheda e sentinella con il repo del codice, righe vere di `ee/sorgenti.json`. Senza la correzione falliscono.
- Prova dal vivo (sola lettura, `ls-remote`): la funzione dà per le 3 schede reali: v1.8.5→`v6.14.4` di InvokeAI, `release_xt_1.3.4` di surge, `v3.2.2` di plausible/analytics; per le altre 3 schede dà lo stesso tag di prima.
- Test Python di `tools/tests` verdi con jsonschema da wheel con sha256 verificato.
- Regola scritta in `docs/spiegazioni-ee.md`; la decisione per InvokeAI scritta nella PR.

## Limite dichiarato
Per InvokeAI la scheda segue il programma di avvio: quando esce una v6.15.0 del codice senza che la scheda cambi, `rifare` non se ne accorge. Si rifà quando cambia la release della scheda. Ticket da aprire se serve di più.
AGENTS.md 23 resta: nessun sorgente GPL/LGPL/AGPL letto; surge-xt (GPL-3.0) e plausible-ce (AGPL-3.0) restano in modo `docs`.
