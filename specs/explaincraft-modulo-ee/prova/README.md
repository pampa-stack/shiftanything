# Prova di qualità dei prompt di Explain (#120, compito 4)

Cosa si misura: se un modello da 1,4 GB (`qwen3:1.7b`), dietro il motore e la sua guardia, segue il formato `IT/EN/FILE/LINE` delle nove domande di Explain e se ciò che il modulo tiene dopo il controllo delle citazioni è vero. La prova usa il **modulo vero** (`crates/native/examples/explain_try.rs`: gli stessi prompt, la stessa lettura delle risposte, lo stesso controllo di ogni citazione sul sorgente), non una copia in Python.

**Soglia, scritta prima dei giri (29 nov, critica punto 20).** Su due repo *tenuti da parte* (non usati per scrivere i prompt), ogni affermazione tenuta si legge a mano contro il sorgente: **vera** (la frase è sostenuta dal file), **parziale**, **falsa**.
- almeno il **90 %** delle tenute è vera;
- **nessuna falsa** nel livello base e nelle domande frequenti;
- almeno una affermazione tenuta per ogni parte e livello (altrimenti la voce non si salva: è l'esito giusto, ma va contato come fallimento di qualità).
Se la soglia non è raggiunta lo scrivo nella PR con i numeri: non si abbassa e non si cambiano le regole del v2 per farla passare.

**Repo.** Per scrivere i prompt: `sharkdp/hexyl` al commit `6ecc29b9c8c84d08a7e860f7f69c22b113b480ea` (22 file). Per giudicare: due repo scelti dopo che i prompt sono fissati, uno con interfaccia e stili. **Giri:** almeno due sul primo (il modello non è deterministico).

**Cosa non è questa prova.** Non è la qualità del prodotto: un modello, repo piccoli, un lettore solo (chi ha scritto i prompt; il revisore della fase 7 è un'altra sessione). Il prototipo del motore (deepwiki-open al commit `327da973`, Ollama v0.40.19, la guardia di `specs/explaincraft/prova/`) sta fuori dal repo, in `lavoro-prova/`.

**Come si rifà.** Come `specs/explaincraft/prova/README.md` per il prototipo, con `--allow-model qwen3:1.7b` nella guardia; poi
`cargo run -p artcraft-launcher-native --example explain_try -- --port 18001 --key-file <chiave> --source <cartella> --owner O --repo R --commit SHA --data <cartella> [--only logic.base,…]`.
La cartella del sorgente deve chiamarsi `<id>-<commit12>` (`owner--repo-6ecc29b9c8c8`) perché il motore tiene un indice per nome di cartella.
