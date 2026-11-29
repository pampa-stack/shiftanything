# Piano: spiegazioni EE (#120)

Tabella «pezzo → repo che lo fa già»: in `spec.md`. Qui l'ordine dei lavori.

## File

| File | Cosa |
|---|---|
| `tools/ee_spiegazioni.py` | strumento (sottocomandi in `spec.md`); importa `catalogo_remoto` per firma, chiave e `Refused` |
| `tools/tests/test_ee_spiegazioni.py` | test senza rete: repo git finto in cartella temporanea, comando-modello finto, chiave effimera |
| `docs/spiegazioni-ee.md` | formato, tetti, misure, come si fa girare, come firma la regia |
| `ee/spiegazioni/<id>.json` | una voce per app (un file a PR, niente conflitti) |
| `ee/edizione.json` | sequenza, data, hash dei dati e del file (come `catalog-edition.json`) |
| `ee/prova/` | indice `shift-explanations-v2.signed` firmato con chiave di prova, i file delle voci, `prova.pub.pem`; la chiave privata di prova **non** entra nella repo |
| `ee/lavoro/` | cloni e prompt: in `.gitignore`, si cancella dopo ogni app |
| `pr-da-aprire/` | testo della PR se l'hook dei ticket Linear blocca `gh pr create` |

## Passi

1. Test rossi: citazione falsa, release nuova, firma/tetti/sequenza, modello a parametro, clone riga di comando con repo finto, criterio di scelta.
2. `ee_spiegazioni.py` fino al verde. Riusa `catalogo_remoto` senza cambiarne il comportamento.
3. `scegli --n 20` → elenco in `docs/spiegazioni-ee.md`.
4. Prova su 1 app (la prima dell'elenco): clone, prompt, sotto-agente Haiku in sola lettura, `importa`. Misura byte e token, correggi il prompt.
5. Le altre 17, **una per volta**: `lotto --n 20 --modello claude-haiku-5-5 --comando claude` (prepara → `claude -p` Haiku in sola lettura → importa → cancella il clone). Una citazione falsa rimanda al modello l'elenco degli errori (3 giri), poi l'app fallisce e si prende la successiva dell'elenco.
6. `build`, firma di prova, `verify`, misura del file.
7. Revisione a campione: 5 su 20 (scelte con un seme scritto, `random.Random(120)`), ricontrollate a mano leggendo il codice citato.
8. Unione del ramo base, rilancio di tutti i test e generatori, push, PR con «Refs #120».
9. Dopo le 20: lotti oltre le 20 su ordine di Pampa/regia (messaggio delle 29 nov: «tutto a pieno ritmo, niente tetto di quota»), stesso giro, cambio modello con `--modello` se la quota Claude finisce (GLM, poi Codex).

## Spazio e tempi

Cloni dentro `ee/lavoro/`, uno alla volta, cancellati dopo l'import; tetto 10 GB sul totale (controllo con `du` prima di ogni clone). Disco libero all'inizio: 27 GB su `/mnt/dati`.

## Rischi e ritorno indietro

- Rischio: Haiku inventa un riferimento → il controllo lo ferma (test). Rischio: Haiku scrive una frase vera ma non provata dal file citato → il controllo automatico non lo vede; lo copre solo la revisione a campione (5 su 20) e va detto nella PR.
- Ritorno indietro: tutto è nuovo (nessun file esistente cambia salvo `.gitignore`), basta chiudere la PR.
