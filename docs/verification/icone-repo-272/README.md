# Icone delle 460 schede AI — #272

**BOZZA: suite Python non verde.** Il blocco è descritto sotto; questa PR non è dichiarata pronta.

Le schede repo, MCP e skill usano il campo `logo` e il rendering locale delle
app: griglia, tabella e dettaglio. Il riquadro continua a mostrare le spiegazioni
(#275), senza trasformare il logo in una finta anteprima.

## Immagini e provenienza

- 30 loghi del progetto da file della repo a commit fisso su raw.githubusercontent.com.
- 430 avatar del proprietario da github.com/<owner>.png; nessun ripiego generato necessario.
- 460 PNG ottimizzate da 64×64: **2.405.273 byte**, oppure **4.810.546 byte**
  comprendendo le copie identiche nel frontend.
- [Manifest completo](../../../assets/ai-icons/SOURCES.json): URL, commit/data,
  hash originale e finale, autore, licenza dichiarata o assenza esplicita,
  trasformazione e tentativi falliti. La licenza del codice è registrata a parte
  e non viene attribuita al logo o all’avatar.
- Acquisizione: 460 letture delle pagine per i metadati e 466 tentativi di
  immagine (6 loghi non utilizzabili, seguiti dall’avatar), una volta per fonte
  con pausa di 0,5 secondi. Nessuna API per le fonti, nessun retry o polling,
  nessun sorgente delle repo letto, nessun servizio a pagamento.

## Prova Linux

Le PNG `ai-icons-linux-1440.png` e `ai-icons-linux-900.png` mostrano solo l’area
applicativa a 1440×1000 e 900×1000, su Linux VPS2 con Xvfb e Chrome 156 con
finestra, senza desktop o pixel provenienti da Mac. Gli alberi accessibili
completi sono i file `*-accessibility.json.gz`. Il file
`media-provenance.json` registra data, metodo e SHA-256 delle catture.

Comando di prova, dalla radice del worktree, con un display Xvfb disponibile:

```sh
DISPLAY=:276 TMPDIR=.cache-272/tmp \
  XDG_CONFIG_HOME="$PWD/.cache-272/config" \
  XDG_CACHE_HOME="$PWD/.cache-272/cache" \
  AI_ICONS_PIPE=1 AI_ICONS_XVFB=1 REQUIRE_CHROME=1 \
  AI_ICON_CAPTURE_DIR="$PWD/docs/verification/icone-repo-272" \
  node --test --test-name-pattern='tutte le icone AI' tools/tests/test_sezioni_ai.mjs
```

Il banco usa CDP pipe perché il sandbox impedisce a Chrome di aprire il
listener TCP DevTools. I contenuti arrivano dallo stesso server locale di prova,
tramite `Fetch.fulfillRequest`; i permessi del sandbox restano invariati.
`--no-first-run` e la pausa iniziale consentono alla prima finestra di avviarsi
prima del primo comando CDP. Il browser non viene eseguito in modalità headless.

## Controlli

`tools/ai_icone.py verify` controlla tutte le voci, le dimensioni PNG, gli hash,
le fonti, i commit fissi, gli eventuali ripieghi e le copie del frontend. Il test
Node decodifica anche le immagini fuori schermo in entrambe le lingue e alle due
larghezze: una PNG mancante non può passare inosservata grazie alle iniziali HTML.

Il test del generatore verifica repo, MCP e skill con logo e spiegazione nella
stessa scheda; è stato eseguito senza la correzione #275 (rosso) e con la
correzione (verde). Non sono stati eliminati, ignorati o indeboliti test.

Rigenerazione dopo aver unito `origin/main` a `8d087c7e`:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 tools/export_tauri_proof.py \
  /mnt/dati/lavori/doop-design-09dbec27 --catalog-only
python3 tools/ai_icone.py verify
python3 tools/catalogo_remoto.py check
python3 tools/funzioni_catalogo.py verifica
```

La copia Doop corrisponde agli hash già registrati nel progetto. Le 618 schede
app sono conservate. Le catture finali sono state rilette dopo il merge: tre colonne a 1440 px,
due a 900 px, icone allineate e nessuna immagine mancante. Gli alberi hanno
30.320 e 30.024 nodi; i nomi delle repo sono presenti, il pulsante AI mantiene il
focus e le regioni di stato espongono `live: polite`. Il sommario riproducibile
è `accessibility-summary.json`. Il classificatore delle catture accetta entrambe
le PNG come finestre Linux.

Peso delle due catture: **331.949 byte**. Totale PNG aggiunte, comprese le due
copie di ogni icona e le catture: **5.142.495 byte (4,90 MiB)**. Gli alberi
accessibili completi compressi aggiungono 1.205.232 byte.

I controlli Rust core sono verdi: fmt workspace, clippy core all-targets con
`-D warnings`, 416 test unitari e 2 di integrazione; un test è `ignored` già sul
ramo base. Nessun file Rust è cambiato e non è stata eseguita una build wasm.

Sulla prima integrazione di main (`86a3cdc9`) sono verdi tutti i **19 test Node della sezione AI** (0 errori,
0 skip), comprese decodifica delle 460 immagini in IT/EN a entrambe le
larghezze, tastiera, contrasto, filtri, ricerca, preferiti e catalogo guasto.
Sono verdi anche **23 test Node** su numeri, ricerca e attese. Le altre suite
browser Node non sono state eseguite nel controllo finale.


## Blocco Python da risolvere prima di pronta

La suite globale ha eseguito 723 test in 1.239,8 secondi, con 8 skip già
previsti (pacchetto MCP assente, prova Creator live e verifica solo-container).
Ha avuto un errore di setup in `test_schede_dai_dati.PageTests`: headless-shell
supera il limite **invariato di 120 secondi** durante `--dump-dom` di una pagina.

Sono stati provati cache/config nel worktree e caricamento differito per tutte
le icone AI, comprese le righe nascoste. Il timeout resta. La stessa baseline
senza le icone, letta da `origin/main` 8d087c7e, passa sul medesimo headless-shell
in 46,2 s (IT) e 16,0 s (EN). Il caricamento differito evita richieste superflue,
ma **non viene presentato come soluzione del timeout**.

Con Google Chrome 156 e il selettore `SHIFT_CHROME` già previsto dal banco,
setup e diversi casi passano, ma `test_a_card_that_cannot_be_drawn_leaves_the_others_and_is_named`
scade anch’esso a 120 secondi: 25 test eseguiti, un errore. Con headless-shell
predefinito il rilancio termina con 17 test eseguiti e un errore nel setup.
I 14 test mirati icone/schede sono verdi. Nessun test, timeout o asserzione è
stato eliminato, ignorato o indebolito per ottenere un verde.

Come richiede AGENTS.md §36 dopo tentativi distinti non risolutivi, la PR resta
in bozza: la causa del timeout richiede ulteriore diagnosi da parte del MAIN e
della revisione prevista. Le immagini e le prove UI restano disponibili e
verificabili. La quota API condivisa ha impedito l’aggiornamento del corpo PR e
l’apertura delle ulteriori segnalazioni: il rapporto privato contiene i testi pronti.


Sull’ultima base `8d087c7e` e con tutte le immagini AI lazy, il controllo mirato
finale Node è **2/2 verde, 0 skip, 104,1 s**, compreso lo spegnimento del browser:
nessuna richiesta di icone AI nella sezione App iniziale, poi decodifica di tutte
le 460 PNG in IT/EN a 1440 e 900 px. Le catture e i rispettivi alberi sono stati
riletti prima del commit. Una coda CDP su target già chiuso è gestita nel helper;
non vengono nascoste le richieste fallite di pagine ancora vive.

`cargo clean` ha rimosso 2.203 file / 1.000,6 MiB dal target dichiarato nel
worktree. Nessuna VM è stata accesa; gli Xvfb delle prove finali sono spenti.
Il blocco Python resta aperto e impedisce di dichiarare pronta la PR.
