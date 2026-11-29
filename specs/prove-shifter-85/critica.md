# Critica del piano (#85), 29 nov 2026

**Chi.** Codex non risponde: la guardia dice che il piano Codex è esaurito e riapre il 3 dicembre 2026 (stesso blocco della #21).
La critica è di un sotto-agente Claude Haiku 5.5, sessione separata, sola lettura, stessa famiglia dell'autore: dichiarato. Ha letto
`verifica_fonti_funzioni.py` e `shifter.rs`; non ha letto `funzioni_catalogo.py`, `shifter.py`, `evidenze.json` e la procedura (i rilievi che
li riguardano li ho ricontrollati io). La revisione finale (fase 7) è un'altra sessione Claude che rilegge le fonti sulle pagine vive.

## Rilievi e cosa ne ho fatto

| Gravità | Rilievo | Esito |
|---|---|---|
| Alta | La frase alla lettera prova che la frase c'è, non che parli di quella funzione | `valida` scarta la riga se la frase non contiene una radice delle parole della funzione, ha meno di 5 parole, o (per `unsupported`) non ha una negazione o un «non ancora». Il revisore campiona per stato (vedi sotto). Resta un limite: una frase giusta nelle parole ma su un altro prodotto; lo copre il campione. |
| Alta | `unverified` pesa nel denominatore e una funzione nuova con una prova abbassa le altre app | Non è un difetto del piano: è la regola della #97 (`default_selection`). La spec ora lo dice: la formula non cambia; la prima prova di una funzione nuova la mette nella selezione e cambia le coperture di quel profilo; `conta` le elenca una per una con il motivo. |
| Alta | 400 caratteri contano anche menu e cookie | `leggibile`: oltre 400 caratteri e, sotto 1.500, niente avvisi su JavaScript, cookie, captcha o «just a moment». Una pagina non letta lascia la cella scoperta. |
| Alta | `coerenza` della #97 non regge le chiavi (profilo, app, funzione) | Non la uso: `controlla` lavora per riga (profilo, funzione, pagina, frase) e funziona sulle righe nuove; lo estendo per `unverified` (nessuna frase, ogni pagina letta). La coerenza di `prove_coppie.py` è per cella. |
| Media | «Stesso dominio» non distingue `github.io`, `readthedocs.io`, `netlify.app` | Lista di host dove chiunque pubblica: lì serve lo stesso host del sito della scheda. |
| Media | Fallback con User-Agent di curl su 403 | È codice della #97, già unito e già letto dal revisore; non lo tocco in questo lavoro. Lo dichiaro nella PR. |
| Media | DNS rebinding, testo nascosto (`display:none`) conta come visibile | Limiti della #97, non nuovi. Dichiarati nella PR; il campione del revisore legge le pagine con un browser vero per le righe sospette. |
| Media | Frasi corte | Minimo 5 parole e 25 caratteri. |
| Media | `partial` e `unsupported` senza criterio, roadmap | Criteri scritti nell'istruzione del lettore e nella spec: `partial` = la pagina scrive un limite o una parte; `unsupported` = la pagina scrive che non c'è oggi o non ancora; una roadmap di una pagina ufficiale dell'app vale solo con «non ancora»/«planned» nella frase. |
| Media | Due significati di `Unverified` (mai letta / letta e non trovata) | La riga di `evidenze.json` ha `pages_read` e `page_sha256`; la cella senza riga è scoperta; `conta` li separa. |
| Media | App senza documentazione: «repo letta» o «pagina»? | Il README della repo è una pagina ufficiale (letta con `raw.githubusercontent.com` della stessa repo); scritto nella spec. |
| Media | Campione di 20 troppo piccolo | Il mandato dice almeno 20: la revisione fa **almeno 40**, stratificati (10 `supported`, 10 `partial`, tutte le `unsupported` fino a 10, 10 `unverified`), con app grandi e piccole. |
| Media | Asserzioni Rust fisse (`shifter.rs:288,340,347,457`) | Se una cambia, la PR la elenca con il motivo; nessun test si indebolisce. |
| Media | Due implementazioni della copertura | `shifter.py` è già provato uguale al Rust da `verify_shifter.py`; per la selezione di default aggiungo il confronto Python-Rust su tutti i profili (esempio Rust che stampa le selezioni). |
| Media | Modello del lettore non misurato; costi senza fonte | Pilota su 3 app con 2 modelli e controllo a mano (gold set); i prezzi si citano dalla fonte del bilanciatore (`orchestratore/config/modelli.json`) prima del lancio; stime del piano segnate «da confermare». |
| Bassa | Rollback, scrittura atomica | Scrittura con file temporaneo e rinomina; il rollback è git (tag prima del merge, a cura di Pampa). |
| Bassa | «Alla lettera» è anche NFKC, minuscole, virgolette | Scritto nella spec: confronto senza maiuscole, spazi e virgolette tipografiche. |
| Bassa | Termini d'uso dello scarico | Pagine pubbliche, 1 richiesta al secondo per host, nessun login; `robots.txt` non controllato (dichiarato). |

## Domande di Haiku e le mie risposte

1. `unverified` pesa come prima (come la #97). 2. Pagina di un altro prodotto: no. 3. Roadmap: solo con «non ancora» nella frase. 4. README sì.
5. Fallback curl: fuori da questo lavoro. 6. Campione 40 stratificato. 7. Pilota con 2 modelli su 3 app.
