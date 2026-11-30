# Test che danno lo stesso esito su ogni macchina (#144)

## Perché

Gli stessi test di `tools/tests` danno esiti diversi a seconda di dove girano: Pro (macOS), VPS1, VPS2, AX42 e l'immagine dei controlli PR (`deploy/controlli-pr/Dockerfile`). Un rosso che dipende dalla macchina fa perdere tempo e nasconde i rossi veri. Un test saltato nell'immagine dei controlli non è un esito verde: il controllo non è stato fatto.

## Misura di partenza (VPS2, 30 nov 2026, ramo base `6dd76794`)

| Dove | Test | Rossi | Saltati |
|---|---|---|---|
| VPS2, fuori dall'immagine | 630 | 0 | 4 |
| VPS2, dentro l'immagine (stessi limiti di `controlli_pr.py`: sola lettura, `/tmp` 3 GB, senza rete) | 628 | 6 FAIL + 5 ERROR | 46 |
| VPS2 «povero» (senza `jsonschema` e `cryptography`, `core.hooksPath` globale che risponde) | 630 | 2 FAIL + 34 ERROR | 37 |

I 46 saltati nell'immagine: 33 per `cryptography` assente, 8 per Chromium (`SHIFT_CHROME`), 4 per `mcp` (girano nel passo `verifica-mcp`), 1 per la cartella di design `doop-design` (dato esterno).

## Casi e causa

1. `core.hooksPath` globale risponde dentro i repo temporanei di `test_controllo_catture` (2 rossi) e `test_controlli_catture_pr` (4 rossi). Causa: i test lanciano `git` senza isolarlo dalla configurazione dell'utente.
2. `cryptography` assente: `test_ee_spiegazioni.RevisioneTests.test_verify_con_firma_rotta_alza_refused` va in errore (manca lo skipIf che hanno i `SigningTests`); nell'immagine saltano anche 33 test di firma.
3. `jsonschema` assente: 29 test (`test_agente_schema` 15, `test_unisci_controlli` 14) vanno in errore.
4. Disco piccolo nell'immagine (`/tmp` è un tmpfs da 3 GB): `ee_spiegazioni.prepara` rifiuta sotto 8 GiB liberi (5 test), e il controllo del disco di `controlli_pr.py` (soglia 4 GB di stop) ferma i passi finti dei test del giro (3 test). Poi: `node` assente nell'immagine, `test_sezioni_tauri` va in errore.
5. Rossi già noti sul ramo base nei controlli VPS2: `test-python` (le cause del punto 4 più `node`) e `windows-clippy` (dead_code in `shiftanything-tauri-proof`, codice).
6. `ui-egui --test german` (`german_switches_persists_and_keeps_install_actions`): da classificare, ambiente o codice (se codice: lo fa il #172).

## Criteri di finito

- C1. Con `core.hooksPath`, `user.*` e altro nella configurazione globale di git dell'utente, i test che usano git danno lo stesso esito che senza: i test si isolano da soli (nessuna variabile da impostare a chi li lancia).
- C2. Nessuna soglia di disco dell'ambiente decide l'esito di un test: nei test le soglie si sostituiscono; resta un test che prova che il rifiuto per disco scarso esiste.
- C3. Un pacchetto o programma assente per un test salta il test con il motivo scritto (e come installarlo), mai errore. Le dipendenze dei test sono dichiarate in `tools/tests/requirements.txt` (separate da quelle del prodotto).
- C4. L'immagine dei controlli PR ha `node` e `cryptography` a versione fissa: nel passo `test-python` dell'immagine i test che ne hanno bisogno girano davvero (saltati dal motivo `cryptography` e dal motivo `node`: 0). Restano saltati, con il motivo scritto in `docs/controlli-pr.md`, quelli per Chromium, `mcp` e `doop-design`.
- C5. Giro completo di `tools/tests` PRIMA e DOPO, fuori e dentro l'immagine, con i conteggi nella PR. Rossi dopo: 0 (fuori e dentro). Saltati dentro l'immagine dopo: 13 (8 Chromium + 4 mcp + 1 design) o meno.
- C6. `windows-clippy`: se la correzione è di poche righe, PR a parte con la sua prova; altrimenti ticket.
- C7. `german`: classificato con la prova. Se è di codice non si tocca qui e si scrive nella PR (lo fa il #172).
- C8. La modifica all'immagine è provata con un giro a mano dei controlli su una PR (`--solo <n> --dry-run`) senza toccare il timer né l'unità systemd, né il blocco, né l'immagine in uso dal timer.

## Fuori scope

Timer e unità systemd dei controlli PR. Aggiungere Chromium all'immagine (8 test; proposta di ticket a parte). I test `.mjs` (non girano con `unittest`). Il codice di `german`.

## Regole del repo che contano

AGENTS.md punto 31: nessun test tolto o indebolito, `skipIf` solo per un programma assente, sempre col motivo. Punto 26: nuove dipendenze solo con licenza ammessa (`cryptography` Apache-2.0 OR BSD-3-Clause, `jsonschema` MIT, Node.js MIT: tutte e tre nella lista). Punto 33: nella PR si dice cosa è girato e cosa no.

## Esito del caso 6 (`german`)

`cargo test -p artcraft-launcher-ui-egui --test german` su VPS2 (30 nov 2026): `german_switches_persists_and_keeps_install_actions` fallisce a `crates/ui-egui/tests/german.rs:262` con `a row below MaterialCraft's` (`.expect` su una riga che non c'è sotto quella di MaterialCraft). Non dipende dalla macchina: il test cerca la riga seguente a MaterialCraft nel catalogo vero, ed è lo stesso difetto del #172 (i test usano app vere come esempio). Causa: di dati/codice, non d'ambiente. Non si tocca qui.
