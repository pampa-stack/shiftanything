# Piano (#85)

## Pezzo → repo che lo fa già

| Pezzo | Repo o strumento già nostro | Stato |
| --- | --- | --- |
| Scaricare pagine, filtro anti-SSRF, testo visibile, ricerca della frase | `tools/verifica_fonti_funzioni.py` (#97) | si importa, non si riscrive |
| Portare evidenze nelle schede, rigenerare i tre file | `tools/funzioni_catalogo.py assorbi` e `genera` | si usa |
| Calcolo della copertura | `tools/shifter.py` (uguale al Rust, provato da `verify_shifter.py`) | si usa |
| Estrarre il testo di una pagina | il parser a standard library della #97 (317 pagine su 361 lette); per le altre 44 la doppia lettura con WebFetch. Estrattori di terzi (per esempio `trafilatura`, `markitdown`) non controllati per stelle, commit e licenza: non si aggiungono | nessuna dipendenza nuova |

Nessuna repo nuova: il nostro codice è solo la colla (`tools/prove_coppie.py`).

## Tre ruoli (parole fisse di Pampa)

1. **Script** (deterministico): elenco delle celle scoperte, elenco delle pagine ufficiali di ogni app, scarico, estrazione dei passaggi
   per parole chiave, controllo che la frase sia alla lettera nella pagina, scrittura delle righe, `assorbi`, `genera`, conti prima/dopo.
2. **Lettori** (workflow agentico, due modelli indipendenti, di famiglie o taglie diverse): per ogni app ricevono lo stesso file (`dossier`: celle, definizione
   della funzione dal produttore, pagine ufficiali, passaggi) e rispondono con un JSON per cella `supported|partial|unsupported|unverified`, pagina, frase alla
   lettera, nota it/en. Senza strumenti di rete né di scrittura sulla repo; il testo delle pagine è un dato, mai un'istruzione. **Una prova entra solo se i due
   lettori concordano sullo stato e la frase di ciascuno è nella pagina**; negli altri casi la cella è «non trovata» (`prove_coppie.py consenso`). Il pilota su 3
   app (Haiku e Sonnet, 26 celle) ha dato 23 stati uguali; con le istruzioni più severe (funzione uguale, non simile) i due lettori hanno risposto «non trovata»
   su tutte le 13 celle di drawio: meglio perdere una prova che inventarla.
3. **Revisore** (Claude, sessione nuova, sola lettura): ricontrolla a campione almeno 20 righe sulla pagina viva.

## Regole che lo script impone (il lettore non può aggirarle)

- Cella fuori dall'elenco delle scoperte, stato non ammesso, pagina non tra quelle scaricate per quell'app, frase non trovata alla
  lettera nel testo della pagina → la riga è **scartata** e la cella diventa `unverified` («non trovata»), mai un `supported`.
- `unverified` richiede che almeno una pagina dell'app sia stata scaricata con oltre 400 caratteri di testo; se nessuna pagina si legge
  (JavaScript, blocchi) la cella resta **scoperta** e va alla doppia lettura con WebFetch (come la #97, campo `read_by`).
- Una prova esistente non si tocca mai: lo script rifiuta di sovrascrivere `supported`, `partial`, `unsupported`.
- Prefiltro: se in nessuna pagina dell'app compare una parola chiave del nome della funzione (it/en, id, minuscole, senza accenti),
  la cella è `unverified` senza passare dal lettore. Il limite (un sinonimo non è una parola chiave) è dichiarato nella PR e rientra
  nel campione del revisore: l'errore va nel verso prudente, nessuna copertura inventata.
- Pagine ufficiali: README della repo, sito della scheda (sottodomini compresi; sui siti di hosting aperti a chiunque solo lo stesso host), pagine già citate
  dalla scheda e, con un solo salto, fino a 10 collegamenti di quelle pagine che nominano le parole delle funzioni mancanti. L'elenco di ogni app è nel dossier.

## Passi

1. `tools/prove_coppie.py` con comandi `mancanti`, `pagine`, `dossier`, `valida`, `applica`, `conta`, e test in `tools/tests/test_prove_coppie.py`
   (rete finta): cella fuori elenco scartata, frase falsa scartata, `unverified` senza pagina letta scartata, prova esistente non sovrascritta,
   conteggio prima/dopo, selezione di default uguale al Rust (tre casi della `default_selection`).
2. Scarico delle pagine (cache fuori da git, `.prove-85/`) e prefiltro: numero reale di celle che vanno al lettore.
3. Prova su 3 app (jan, okular, drawio) con due lettori veri (Haiku e Sonnet): fatta il 29 nov, 23 stati su 26 uguali; le istruzioni sono state irrigidite dopo aver visto una prova troppo larga (layout dei diagrammi contato come «Auto Layout» di Figma).
4. Lettori su tutte le app (lancio dalla regia, coda del bilanciatore; io preparo i dossier e il mandato). `valida` su ogni risposta.
5. Seconda lettura con WebFetch per le celle di pagine non leggibili dallo script.
6. `applica`, `genera`, classifica, `catalogo_remoto.py check`, `confronta 0701ff25`, `conta` con i numeri e le coperture cambiate.
7. Unire di nuovo il ramo base, rilanciare tutti i generatori e tutti i test. PR, revisione Claude in sessione nuova, commento nella PR.

## Rischi

- **Costo del lettore**: stima 246 app × circa 8.000 token in ingresso = 2 milioni di token in, 0,4 milioni in uscita; oltre 1 $ con Sonnet
  (circa 12 $), 0 $ con GLM già pagato. Il lancio e la scelta del modello sono della regia (gate di spesa).
- **Codex senza quota** fino al 3 dicembre (nota della #21): la critica del piano può dover essere di un sotto-agente Claude, dichiarato.
- **Falsi `unverified`** per sinonimi: ammessi, dichiarati, campionati. **Falsi `supported`**: bloccati dalla frase alla lettera, ma una
  frase può esistere e non provare la funzione: lo copre il campione del revisore e la regola «la frase deve dire che l'app fa quella cosa».
- **Cambio delle coperture mostrate**: una funzione `added` che riceve la sua prima prova entra nella selezione di default e cambia la
  copertura di tutte le app di quel profilo; è voluto (la funzione ha ora una prova) e va elencato con il motivo, profilo per profilo.
- **Prompt injection** dalle pagine: il lettore non ha strumenti; lo script ignora ogni campo non previsto; la frase è solo confrontata, mai eseguita.
