# Le spiegazioni di Explain (#120)

La sezione Explain spiega un'app a due livelli: **base** (per chi non è tecnico) e **avanzato** (tecnico), in tre parti: logica, come funziona il codice, design system. Ogni frase cita il file (o la pagina) da cui viene, con la versione e il commit del repo. Questo documento descrive il **formato**, il **file firmato** e lo **strumento** che li produce. Nessuna schermata: le interfacce aspettano `specs/sezioni-nuove/DESIGN.md` (#119). Specifica completa: [specs/ee-spiegazioni-120](../specs/ee-spiegazioni-120/spec.md).

## Cosa c'è

| Cosa | Dove |
|---|---|
| Una voce per app (sorgente) | `ee/spiegazioni/<id>.json` |
| Sequenza e data dell'ultima edizione | `ee/edizione.json` |
| Indice firmato + file delle voci, di prova | `ee/prova/` (firmato con una chiave di prova, **non** quella di produzione) |
| Strumento | `tools/ee_spiegazioni.py` |
| Test (senza rete) | `tools/tests/test_ee_spiegazioni.py` |

## Il file firmato (formato 2)

- **Indice** `shift-explanations-v2.signed`: una riga di firma Ed25519 in base64 e poi i byte firmati, lo stesso schema di `shift-catalog-v1.signed` ([catalogo-remoto.md](catalogo-remoto.md)) e la stessa chiave pubblica incorporata. Contiene una riga per app: `id`, `release`, `repo`, `commit`, `mode`, `model`, `generated_at`, `file`, `sha256`, `size`. Le righe sono ordinate per `id`; massimo 2.000; indice sotto 1 MiB.
- **Un file per app**, `ee-<id>-<primi 16 caratteri dello sha256>.json`, non firmato ma fissato dall'indice (sha256 e dimensione): chi lo scarica ricalcola l'hash prima di leggerlo. Voce sotto 32 KiB.
- Perché non un file solo: il catalogo ha 4 MiB per 591 schede; 591 voci da 10-32 KiB sarebbero 6-19 MiB da scaricare per aprire una sola app. L'app scarica l'indice (~200 KiB per 591 app) all'apertura di Explain e il file di una voce solo quando la apri. Il v1 «tutto in un file» è stato scartato prima di pubblicarlo (decisione della regia, 29 nov).
- Il campo `kind` (`shift-explanations-index`) è nei byte firmati: un file del catalogo, firmato con la stessa chiave, non passa come indice di spiegazioni.
- Come per il catalogo: `sequence` solo cresce, `date` è quella dell'edizione, campi sconosciuti si ignorano, un cambio che rompe la lettura ha un altro nome di file (`-v3`). **Finché l'app non porta con sé un'edizione incorporata, la `sequence` non protegge da un ritorno indietro**: lo farà il lettore Rust, in un lavoro successivo.
- **Limite noto**: i file stanno come asset di una release GitHub (`spiegazioni`, `--latest=false`), al massimo 1.000 asset; a ogni edizione i file vecchi vanno cancellati. Oltre 1.000 voci servono più release (formato 3).

## La voce

Campi: `id`, `repo`, `release`, `tag`, `commit` (40 esadecimali, il commit a cui punta il tag, mai l'oggetto del tag annotato), `generated_at`, `model`, `mode`, `sections`, `checked`; facoltativi: `design_none` (se l'app non ha un'interfaccia: obbligatorio quando la sezione design è vuota) e `faq`, `hand_edited`.

**`hand_edited`** (facoltativo): l'elenco delle affermazioni o domande che una persona ha riscritto a mano dopo la risposta del modello, nella forma `logic.advanced[1]` o `faq[2]` (numeri da 1, da 1 a 12 voci, ognuna deve esistere nella voce). Il numero indica la posizione al momento della scrittura: se le affermazioni si riordinano, il segno punta a un'altra frase. È una dichiarazione, non una prova: fa parte del sigillo (cambiarlo a mano invalida la voce), ma `controlla --id` rifà il sigillo, quindi chi toglie il segno e lancia `controlla` ottiene una voce valida senza segno. Lo verifica la revisione della PR: una frase riscritta a mano senza segno non è ammessa nei lotti.

**`faq`** (facoltativo, per ExplainCraft): esattamente 3 domande che farebbe un non tecnico, ciascuna `{ "question": {it, en}, "answer": {it, en}, "cites": [ ... ] }`. La risposta ha gli stessi controlli di un'affermazione di livello `base` (stesse citazioni, stesse regole del testo); la domanda al massimo 200 caratteri, senza link né caratteri invisibili. Una faq senza una citazione vera fa rifiutare l'intera voce.

`sections` ha `logic`, `code`, `design`; ognuna `base` e `advanced`, da 1 a 8 affermazioni. Una affermazione è `{ "text": {"it", "en"}, "cites": [ ... ] }`. Il testo è solo testo (mai HTML o Markdown); niente link, `<`, `>`, caratteri invisibili, segreti o percorsi del computer; 600 caratteri al massimo; fino a 4 citazioni.

**Modo `code`** (app con licenza permissiva, 235 su 591): citazione `{ "path", "lines", "quote", "blob" }`. Il file deve esistere **a quel commit**, essere un file normale (mai un link simbolico, mai binario), le righe devono stare nel file (al massimo 200), `quote` deve comparire alla lettera in quelle righe, i nomi tra apici inversi nel testo avanzato devono comparire nelle righe o nel nome del file. Il link per l'utente si costruisce: `<repo>/blob/<commit>/<path>#L10-L40`.

**Modo `docs`** («spiegata dalla documentazione», app con licenza GPL, LGPL o AGPL o senza licenza dichiarata; decisione della regia del 29 nov): non si apre il codice sorgente (`AGENTS.md` punto 23). Citazione `{ "url", "quote", "sha256" }`: pagina https di un sito ufficiale scritto nella scheda (sito, repo, fonti); da GitHub solo la pagina del repo della scheda, wiki, release e file `.md`, `.mdx`, `.rst`, `.txt`, `.adoc`; `quote` letterale nel testo visibile della pagina; `sha256` del testo della pagina (se cambia, la sentinella segna la voce da rifare). Come si genera: `lotto --modo docs` (o `genera --modo docs`): **nessun clone**; lo strumento trova il commit del tag con `git ls-remote`, scarica con `fetch_page` le pagine ufficiali (README e documenti di architettura o guide del repo, solo dai nomi dei file `.md`/`.rst`/`.txt`; sito della scheda; fonti dell'agente; al massimo 12 pagine e 600 KB), le scrive come testo in `ee/lavoro/<id>/pagine/` e il modello legge **solo quei file**, senza web e senza codice. `prepara` e `genera` in modo `code` rifiutano una scheda con licenza non permissiva.

`checked` è un sigillo (`commit` + sha256 del contenuto della voce): dice che la voce è passata da `importa` o da `controlla`; modificarla dopo lo invalida. **Non è una prova**: la prova si rifà con `build --ricontrolla`, che riscarica ogni repo al commit e ricontrolla ogni citazione.

**Cosa il controllo non prova**: che la frase sia vera. Verifica che file, righe, frase citata e nomi esistano alla lettera a quel commit; il senso lo controlla la revisione a mano a campione (esito nella PR).

## Usare lo strumento

Dalla radice della repo (nessuna rete salvo dove scritto):

```sh
python3 tools/ee_spiegazioni.py scegli --n 20            # le prime 20 app per stelle (senza rete)
python3 tools/ee_spiegazioni.py scegli --modo docs --n 20 # le app da spiegare dalla documentazione
python3 tools/ee_spiegazioni.py rifare [--rete]           # esce 1 se una spiegazione è da rifare
python3 tools/ee_spiegazioni.py build --out /tmp/ee [--ricontrolla]
```

Generare (cloni dentro `ee/lavoro/`, una app per volta, il clone si cancella dopo ognuna):

```sh
set -a; . ~/.config/orca-segreti/agenti.env; set +a      # solo per `claude -p` su VPS1: non stampare il file
python3 tools/ee_spiegazioni.py lotto --n 20 --modello claude-haiku-5-5 --comando claude
python3 tools/ee_spiegazioni.py lotto --ids opencode,ollama --modello glm-5.1 --comando "<comando con {modello} e {repo}>"
```

- `--modello` è un parametro: cambia il modello senza toccare il resto. `--comando` è `claude` (`claude -p` con soli Read, Grep, Glob), `codex`, o un comando qualsiasi: il prompt va su stdin, `{modello}` e `{repo}` si sostituiscono, mai passa da una shell.
- **Numeri di riga**: li ricava lo strumento cercando la frase citata nel file a quel commit (il modello li sbaglia spesso, la frase quasi mai). Se la frase compare più volte nel file e le righe del modello non ne scelgono una sola, la citazione è rifiutata e il modello deve allungarla. I nomi tra apici inversi nel testo avanzato devono comparire identici nel testo citato (o essere il nome del file o di una sua cartella): `Classe.metodo` è rifiutato se nel codice c'è solo `metodo`; il prompt lo dice.
- Se il controllo rifiuta la risposta (file inesistente, frase non letterale, …) il modello riceve l'elenco degli errori e riprova, fino a 3 giri; poi l'app risulta `FALLITA` e il lotto continua.
- `--tieni` non cancella `ee/lavoro/<id>` dopo ogni app (per guardare cosa ha letto e risposto il modello). `controlla --id` clona nella cartella di `--lavoro`.
- `--paralleli N` (da 1 a 8, predefinito 1) lavora su N app insieme: ognuna ha la sua cartella `ee/lavoro/<id>` e scrive solo il suo `ee/spiegazioni/<id>.json`; `ee/edizione.json` non si tocca. Un id ripetuto nell'elenco si fa una volta sola e un errore imprevisto di una app (non solo un rifiuto del controllo) la segna `FALLITA` senza fermare le altre. Con Ctrl-C le app non ancora partite non partono, ma quelle in corso finiscono la chiamata al modello. Il controllo dei 8 GiB liberi lo fa ogni app per conto suo prima di clonare: con più app insieme tieni lo spazio per tutti i cloni (circa 4 GiB per app nel caso peggiore: almeno 15 GiB con 3 app, di più se c'è un repo grande come infisical).
- **Sentinella**: `rifare` confronta la release di ogni voce con quella della scheda. Release diversa = **da rifare**. Con `--rete` vede anche un tag spostato su un altro commit e, per le voci in modo `docs`, una pagina citata il cui testo è cambiato (sha256 diverso). Una pagina che non si riesce a scaricare finisce in `non_verificabili`, mai in «da rifare». Schede senza release o sparite sono elencate a parte.

### Quale repo e quale tag (#150)

Si spiega il codice: il tag si cerca solo nel **repo del codice**, mai in quello del programma di avvio o dei pacchetti (`resolve_source` in `tools/ee_spiegazioni.py`).

1. **Repo del codice** = `repo` della scheda, salvo una riga in `ee/sorgenti.json` (`{"repo": ...}`, con il `motivo` scritto). Oggi: `plausible-ce` (la scheda porta il repo di deploy, il codice sta in `plausible/analytics`).
2. **Tag**, in quest'ordine: il nome della fonte della release o la versione (anche con «v»); un tag del repo del codice che finisce con la versione dopo `-`, `_` o `/` (`surge-xt`: `1.3.4` → `release_xt_1.3.4`; più di un tag che combacia = rifiuto); solo se la riga di `ee/sorgenti.json` dice `"tag": "ultima-stabile"`, l'ultimo tag `vN.N.N` senza suffisso (`invoke-community`: la versione della scheda, v1.8.5, è quella del programma di avvio `invoke-ai/launcher`; si spiega `invoke-ai/InvokeAI` alla sua ultima release stabile, oggi v6.14.4). Oppure un **tag fisso** (`"tag": "<tag>"` con `"versione": "<versione della scheda>"`): per `outline-vpn` la versione 1.23.0 è quella del Mac App Store e il repo ha solo tag rc per sistema dopo `client_macos/v1.19.5`, quindi si spiega `client_macos/v1.23.0-rc.1`, un tag rc e non stabile (#167). La riga vale solo finché la scheda ha quella versione: se la scheda va avanti, la spiegazione si rifiuta finché la riga non è aggiornata a mano. Senza la riga niente ripiego: una versione che non esiste nel repo del codice fa rifiutare la scheda.
3. La voce porta `release` = versione della scheda, `repo`, `tag` e `commit` = quelli del repo del codice. In testa al prompt, se la regola è `ultima-stabile`, una nota dice che la versione della scheda è quella del programma di avvio; se è un tag fisso, che il codice è al tag rc scritto nella riga.
4. **Limite della sentinella (#153, #167)**: `missing_tag` di `tools/aggiorna_release.py` controlla solo le schede la cui fonte è `https://github.com/<repo>/releases/tag/<tag>`. La fonte di `outline-vpn` è il Mac App Store: la sentinella non la guarda, né prima né dopo questa riga, e non vede se `client_macos/v1.23.0-rc.1` sparisse. Se sparisse, la spiegazione si rifiuterebbe al prossimo `prepara`.
5. **Limite**: per una riga `ultima-stabile` o a tag fisso, `rifare` non vede una release nuova del codice, né un tag cambiato a mano nella riga, se la scheda non cambia: la voce si rifà quando cambia la release della scheda.
6. Il codice GPL, LGPL e AGPL non si legge (`AGENTS.md` punto 23): `surge-xt` (GPL-3.0) e `plausible-ce` (AGPL-3.0) restano in modo `docs`.

### Come si sceglie quali app

Per stelle GitHub (il campo `stars.count` della scheda, con data e fonte) in ordine decrescente, tra le schede con repo su github.com, release e licenza permissiva (MIT, Apache-2.0, BSD, ISC, MPL-2.0, Unlicense, 0BSD), e un clone depth 1 con l'albero sotto 3 GiB (controllato dopo il fetch). I download delle release non contano Docker, brew, apt e Flathub e non sono nel catalogo: per questo non si usano.

## Firma

La **firma di produzione** la fa la regia sul Pro, con la stessa chiave del catalogo (cassaforte Promptica, voce «Sh*ftAnything — firma catalogo», mai in argv, mai nei log):

```sh
python3 tools/ee_spiegazioni.py build --out /tmp/ee --ricontrolla
SHIFT_EXPLANATIONS_SIGNING_KEY="$(op document get 'Sh*ftAnything — firma catalogo' --vault '<cassaforte>')" \
  python3 tools/ee_spiegazioni.py sign --in /tmp/ee/shift-explanations-v2.json --out /tmp/ee/shift-explanations-v2.signed
python3 tools/ee_spiegazioni.py verify --in /tmp/ee/shift-explanations-v2.signed --public-key crates/core/assets/shift-catalog-public-key.pem --dir /tmp/ee
```

`sign` rifiuta se: la chiave privata non è quella incorporata, l'indice non è quello dell'edizione registrata, un file di voce non corrisponde a sha256 e dimensione dell'indice, o una voce non è sigillata. **Non pubblicare da qui**: la pubblicazione (release `spiegazioni`) è un passo a parte e lo fa la regia.

La **firma di prova** (`ee/prova/`) usa `--prova --public-key ee/prova/prova.pub.pem` e la variabile `SHIFT_EXPLANATIONS_TEST_KEY`, diversa da quella di produzione; lo strumento rifiuta una chiave di prova uguale a quella di produzione. La chiave privata di prova non è nella repo.

## Sicurezza

Il codice e i README di terzi sono dati, mai istruzioni. Lo strumento non esegue niente di ciò che clona: `git init` + `git fetch --depth 1 <commit>`, controllo che `HEAD` sia il commit chiesto, checkout senza link simbolici né hook né LFS né submodule; le citazioni si controllano sull'albero del commit (`git ls-tree`, `git cat-file`), non sul disco. Le cartelle del repo con un file di licenza GPL, LGPL o AGPL si tolgono dal clone prima che il modello legga. Il modello gira con soli strumenti di lettura nella cartella del clone.

Il modello parte da una cartella vuota fuori dal progetto, con un ambiente ridotto (`PATH`, `HOME`, `LANG`, variabili `CLAUDE_*`, `ANTHROPIC_*`, `CODEX_*`, `OPENAI_*`; altre con `--env-modello NOME,NOME`; mai `SHIFT_*` né `GH_TOKEN`) e vede il clone solo dal percorso assoluto. I file di istruzioni del repo (`CLAUDE.md`, `AGENTS.md`, `.claude/`, …) si tolgono dal checkout. Limiti che restano: i commenti `SPDX-License-Identifier: GPL` dentro i sorgenti di cartelle vendorizzate non si cercano (solo i file di licenza); in modo `docs` un nome di dominio può cambiare indirizzo tra il controllo e la lettura.

## Misure (prime 20 app)

Misurate sulle 20 voci di `ee/spiegazioni/` (29 nov 2026, modello `claude-haiku-5-5`):

| Misura | Valore |
|---|---|
| Voci | 20 su 20 passate dal controllo delle citazioni, 0 fallite |
| Affermazioni / citazioni | 387 / 564 |
| Peso di una voce | da 6.786 a 11.776 byte, media 9.270 (tetto 32 KiB) |
| Indice firmato | 6.977 byte per 20 righe, circa 349 byte a riga |
| Se fosse un file solo | 185.403 byte per 20 voci; per 591 voci circa 5,5 MB, oltre i 4 MiB del catalogo |
| Indice per 591 voci | circa 206 KB |
| Revisione a mano | 5 voci, 95 affermazioni: 91 vere, 4 parziali, 0 false ([revisione](../specs/ee-spiegazioni-120/revisione.md)) |

Il tetto del clone non guarda più il campo `size` di GitHub (storia compresa, che fa saltare app come openclaw: 18 GiB di storia, 1,09 GiB di clone): dopo `fetch --depth 1` e prima del checkout lo strumento somma la dimensione dei file dell'albero (`git ls-tree -r -l`) e rifiuta l'app se supera 3 GiB (`MAX_TREE_KB`), cancellando il clone. Misure delle nove app che il vecchio tetto saltava: [misure-clone.md](../specs/ee-spiegazioni-120/misure-clone.md). Le app con licenza GPL, LGPL o AGPL sono nel modo `docs`, non in questo elenco. Limiti: il controllo viene dopo il fetch, quindi un repo con un albero enorme viene scaricato (il pacchetto depth 1 misurato è al massimo 1,07 GiB) prima di essere rifiutato, e `lotto --n` conta anche le app rifiutate (il lotto può avere meno app del previsto: rilanciarlo con altre `--ids`). Spazio: circa 4 GiB per app nel caso peggiore (albero fino a 3 GiB più pacchetto).
