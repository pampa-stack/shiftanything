# Primo lotto AppImageHub: 500 schede con Installa su Linux x64

Il feed pubblico di AppImageHub (`https://appimage.github.io/feed.json`, 4.893 voci, letto il 13 dicembre 2026) serve solo
da indice: nome, repository GitHub e categorie. `robots.txt` del sito non vieta niente e il feed è pensato per la lettura
automatica. Tutto il resto viene dal progetto: stelle, licenza, release, nome del file, dimensione e digest SHA-256 che GitHub
pubblica per quel file. Il generatore è `tools/catalogo_appimagehub.py`; le schede passano da `tools/schede_installabili.py`,
lo stesso dei lotti precedenti, con le ricette già su main (AppImage, hash del digest di GitHub, nessuna elevazione).

| `install_key_counts` | Prima | Dopo |
| --- | ---: | ---: |
| Linux x64 | 768 | 1.268 |
| Mac con chip Apple | 240 | 240 |
| Windows x64 | 564 | 564 |
| Schede uniche con Installa | 1.003 | 1.503 |

Le schede del catalogo passano da 1.570 a 2.070 (vedi «Il tetto dei 2.000» sotto).

## Da 4.893 voci a 500 schede

| Passo | Voci |
| --- | ---: |
| Voci del feed | 4.893 |
| Con un repository GitHub (senza doppioni nel feed) | 4.454 |
| Già a catalogo o riservate da #617, #630, #631, #634 (repository, nome o sito) | 287 |
| Senza release, release non letta, instabile, tag mobile, più vecchia di 1.095 giorni | 923 |
| Senza AppImage x86_64 del componente giusto o senza digest pubblicato | 675 |
| Solo `.deb`, `.tar.gz`, `.zip`, `.flatpak`… senza ricetta generica su main | 50 |
| Licenza non libera, non riconosciuta o senza file di licenza al tag | 541 |
| Repository archiviato (14), README assente (12), nome che comincia per `ai-` (2) | 28 |
| Contenuti per adulti (`wlib`, gestore per F95Zone: un sito che il filtro non conosceva, ora aggiunto) | 1 |
| Accesso da fuori (MCP, CLI, API) segnalato dal README: da accertare | 1.166 |
| **Candidati pronti** | **783** |
| **Promossi in questo lotto** (i 500 con più stelle) | **500** |

I 283 pronti che restano sono elencati in `scarti.json` (`pronti_per_il_lotto_successivo`) per il lotto 2. Tra le prime 504 per stelle, 4 voci non hanno
ottenuto un testo accettato: 3 rifiutate dal controllo anticopia (`hashcat-reactor`, `paint-software`, `nowcaption`) e 1 omessa
da chi ha scritto i testi (`dbi-backend`, senza descrizione). Sono sostituite dalle voci successive.
Il motivo di ogni voce scartata è in `scarti.json`, un motivo per repository.

## Regole applicate (docs/catalogo-remoto.md, decisioni del 13 dicembre)

- **Nessuna soglia di stelle** (fonte tipo store): le 500 schede vanno da 14 a 16.153 stelle.
- **File dalla release GitHub del progetto**, con l'hash che GitHub pubblica per quel file. Lo standard è
  `standard_installabile.evaluate`: release stabile degli ultimi 1.095 giorni, file del componente della scheda, x86_64, digest.
  Il launcher riscarica il file, verifica l'hash in streaming e lo cancella (ricetta AppImage già su main).
- **Solo licenza gratuita**: SPDX del repository nell'elenco dei progetti liberi e file di licenza letto **al tag della release**.
  La licenza è scritta sulla scheda con il link al file.
- **Filtro contenuti sessuali** attivo su nome e descrizione del feed, descrizione e topic GitHub; l'autore dei testi
  aveva omesso `wlib`, per adulti, che il filtro non riconosceva: ora lo riconosce.
- **Una sola scheda per app**: controllo per repository (senza maiuscole), nome normalizzato e sito, contro main e contro le schede di
  #617, #630, #631 e #634; il catalogo AI è controllato da `schede_installabili.py`.
- **Testi**: scritti da sotto-agenti Sonnet del piano a quota, a partire solo da nome, categoria e descrizioni brevi (feed e GitHub),
  mai dai README; il controllo anticopia di `schede_importate.prevent_copy` li confronta con feed, descrizione GitHub e README
  e ne ha scartati 3. I testi sono in `redazione.json`.
- **Prezzo**: la scheda dice solo che il download della release indicata è gratuito; servizi esterni citati dai progetti possono avere costi.

## Controllo agente: come è fatto e cosa non dice

Ogni scheda ha `agent: none` con fonte `<repository>#readme`. Il generatore lo scrive **solo** se il README non nomina MCP, CLI, API
HTTP/REST/locali, GraphQL, JSON-RPC, webhook, `--help`, OpenAPI. I 1.166 con uno di questi segnali **non entrano**: l'accesso va
accertato a mano, come nei lotti precedenti. Il controllo non ha letto la documentazione oltre il README: `none` qui vuol dire
«nessun accesso nominato nel README», non «nessun accesso esiste». Parole sole come «plugin», «command line» o «API» (spesso la
compilazione o un servizio usato dall'app) non bastano a escludere.

## Campione di 20 e riproduzione

`campione.json` confronta 20 schede (ordinate per hash dell'id) con la fonte ufficiale per un'altra strada da quella del generatore:
voce nel feed, release per tag dalla REST API di GitHub (nome, dimensione, digest), file di licenza al tag, licenza SPDX del
repository e risposta HTTP del file scaricabile. Risultato: 20/20 coincidono. `python3 campione.py` lo ripete.

Riproduzione di dati e schede, dalla radice del repository, con `jsonschema` e un checkout di `62f58f7d` (main prima del lotto):

```sh
lotto=docs/verification/schede-da-script-579/appimagehub-1
work=$(mktemp -d)
git worktree add --detach "$work/base" 62f58f7d
python3 "$lotto/confronti.py" "$lotto/candidati.json" "$work/confronti.json"
python3 tools/schede_installabili.py "$lotto/candidati.json" \
  --controls "$lotto/controlli-agente.json" --redazione "$lotto/redazione.json" \
  --confronti "$work/confronti.json" --baseline "$work/base" --limit 500 --out "$work/generati"
cmp "$work/generati/evidence.json" "$lotto/evidence.json"
cmp "$work/generati/curated.json" crates/core/curated.json
cmp "$work/generati/auto-checked-platforms.json" apps/shiftanything-tauri-proof/auto-checked-platforms.json
```

`confronti.py` si ferma se README (fissato al commit citato in `documentation.source`) o descrizione GitHub sono cambiati rispetto alle
impronte registrate. La rigenerazione dei candidati dal feed (`tools/catalogo_appimagehub.py candidati`) dipende dal feed e da GitHub di
oggi e non si ripete byte per byte; per questo `candidati.json` conserva i dati usati.

## Deb e rpm

Su main nessuna ricetta generica installa `.deb` o `.rpm` (solo le app della lista `LINUX_ARCHIVE_WINDOWED`, lette una per una).
Per questo il lotto riguarda solo AppImage. Nel feed, 50 progetti con una release valida hanno **solo** `.deb`, `.tar.gz`,
`.zip`, `.flatpak` o `.pkg.tar.zst`: non entrano e sono contati sopra. Una ricetta `.deb`/`.rpm` per utente senza elevazione è un
lavoro a parte, non fatto qui.

## Il tetto dei 2.000

Il file firmato v2 ammette al massimo 2.000 schede (`MAX_CARDS`, Rust e Python). Con questo lotto sono 2.070, quindi il tetto passa a
2.500 in `crates/core/src/shift_catalog.rs` e `tools/catalogo_remoto.py`. Il v2 pesa circa 3,1 MB su 4 MiB: il limite di dimensione
finisce a circa 2.700 schede, oltre servono un altro formato (`-v3`) o un altro modo di spezzare il file. Le app con il tetto vecchio
rifiutano un file con più di 2.000 schede e restano sull'elenco salvato o incorporato. Tutte le PR aperte che aggiungono schede
(#617, #630, #631, #634) portano insieme a questo lotto oltre il tetto vecchio: la decisione sul formato spetta al MAIN.
