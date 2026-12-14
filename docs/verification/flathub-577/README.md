# Flathub per Linux x64 (#577)

Rilevazione del 13 dicembre 2026 a partire da `97271850`. Sono stati letti l’indice e le schede dell’API Flathub v2, il riepilogo delle architetture e i ref OSTree stabili. I dati delle schede sono associati al repository sorgente tramite il link AppStream. La disponibilità pubblica del repository è stata verificata con Git senza autenticazione. Il launcher usa il remote Flathub ufficiale, richiede il commit registrato nel catalogo e installa per utente.

Per le nuove schede, `tools/schede_importate.py` elabora i sommari AppStream. Quando l’API omette la licenza del sommario, l’importatore richiede una corrispondenza con il file MetaInfo CC0 distribuito nel commit stabile x86_64. Le schede registrano pagina Flathub, commit, URL dell’oggetto MetaInfo e SHA-256 dell’XML. Per l’italiano, viene usato il sommario localizzato se disponibile, altrimenti una descrizione originale basata su tassonomia e categorie AppStream. Le fonti testuali sono i sommari e le categorie AppStream.

Il filtro applica la licenza libera dichiarata, il tipo desktop e la valutazione AppStream sui contenuti per adulti, integrata dal filtro lessicale del catalogo. Il filtro è indipendente dalle stelle. Per le nuove schede il formato firmato richiede un repository GitHub. Il lotto riserva capienza per la #627 sotto il tetto di 2.000 schede. Fra le nuove idonee hanno precedenza gli editori verificati su Flathub. A parità di precedenza, l’ordinamento usa lo SHA-256 dell’identificatore Flathub.

## Misura

Passano **968 ID su 3.444**. Il lotto offre **309** nuovi tasti, su **9 schede esistenti** e **300 nuove**. Delle altre 659 idonee, 173 sono riservate alla #627 per corrispondenza di nome o repository e 486 restano per un lotto successivo. Il catalogo firmato resta sotto il limite di 2.000 schede.

| Sistema | `install_key_counts` prima | Dopo | Delta |
|---|---:|---:|---:|
| Linux x64 | 602 | 911 | +309 |
| Mac | 240 | 240 | 0 |
| Windows | 461 | 461 | 0 |

Prime cinque cause fra i 2.476 ID esclusi, una per ID.

| Causa | ID |
|---|---:|
| Repository sorgente assente o forge non supportata | 826 |
| Licenza CC0 del sommario non attestata | 478 |
| Repository non supportato dall’importatore delle schede | 427 |
| Licenza libera non attestata | 367 |
| Installa Linux già presente | 218 |

Il filtro sui contenuti per adulti ha escluso 37 ID. Il filtro per tipo ha escluso 53 runtime, estensioni o componenti senza avvio desktop.

## Campione Flathub

Cinque schede esistenti e quindici nuove, scelte per SHA-256 dell’ID in ciascun gruppo. Per tutte e 20 le pagine sono stati confrontati ID canonico, versione, licenza AppStream, repository sorgente e disponibilità x86_64.

| Scheda | Pagina Flathub | Versione |
|---|---|---|
| `pixieditor` | [net.pixieditor.PixiEditor](https://flathub.org/en/apps/net.pixieditor.PixiEditor) | 2.1.2.5 |
| `buzz-2` | [io.github.chidiwilliams.Buzz](https://flathub.org/en/apps/io.github.chidiwilliams.Buzz) | 1.4.5 |
| `mailspring` | [com.getmailspring.Mailspring](https://flathub.org/en/apps/com.getmailspring.Mailspring) | 1.26.2 |
| `manuskript` | [ch.theologeek.Manuskript](https://flathub.org/en/apps/ch.theologeek.Manuskript) | 0.17.0 |
| `xbmc` | [tv.kodi.Kodi](https://flathub.org/en/apps/tv.kodi.Kodi) | 21.3-Omega |
| `flathub-io-github-picocrypt-picocrypt` | [io.github.picocrypt.Picocrypt](https://flathub.org/en/apps/io.github.picocrypt.Picocrypt) | 1.49 |
| `flathub-org-v1993-nxdumpclient` | [org.v1993.NXDumpClient](https://flathub.org/en/apps/org.v1993.NXDumpClient) | 1.1.4 |
| `flathub-io-github-dfandrich-gpscorrelate` | [io.github.dfandrich.gpscorrelate](https://flathub.org/en/apps/io.github.dfandrich.gpscorrelate) | 2.4 |
| `flathub-it-mijorus-collector` | [it.mijorus.collector](https://flathub.org/en/apps/it.mijorus.collector) | 1.0.3 |
| `flathub-com-markdeepwell-gity` | [com.markdeepwell.GitY](https://flathub.org/en/apps/com.markdeepwell.GitY) | 2026.8 |
| `flathub-org-tibirna-qgit` | [org.tibirna.qgit](https://flathub.org/en/apps/org.tibirna.qgit) | 2.12 |
| `flathub-de-halaszovich-pmbrowser` | [de.halaszovich.PMbrowser](https://flathub.org/en/apps/de.halaszovich.PMbrowser) | 2.5.3 |
| `flathub-io-github-ggalya1-riscvadventure` | [io.github.GGalya1.RiscvAdventure](https://flathub.org/en/apps/io.github.GGalya1.RiscvAdventure) | 0.8.6 |
| `flathub-xyz-ketok-speedtest` | [xyz.ketok.Speedtest](https://flathub.org/en/apps/xyz.ketok.Speedtest) | 1.4.0 |
| `flathub-io-github-hafmed-water-hammer-simulation` | [io.github.hafmed.Water-Hammer-Simulation](https://flathub.org/en/apps/io.github.hafmed.Water-Hammer-Simulation) | 4.8.1 |
| `flathub-dev-ftb-ftb-app` | [dev.ftb.ftb-app](https://flathub.org/en/apps/dev.ftb.ftb-app) | 1.30.0 |
| `flathub-com-kgurgul-cpuinfo` | [com.kgurgul.cpuinfo](https://flathub.org/en/apps/com.kgurgul.cpuinfo) | 1.10.0 |
| `flathub-io-github-hkdb-aerion` | [io.github.hkdb.Aerion](https://flathub.org/en/apps/io.github.hkdb.Aerion) | 0.3.6 |
| `flathub-app-xmcl-voxelum` | [app.xmcl.voxelum](https://flathub.org/en/apps/app.xmcl.voxelum) | v0.76.0 |
| `flathub-dev-edfloreshz-calculator` | [dev.edfloreshz.Calculator](https://flathub.org/en/apps/dev.edfloreshz.Calculator) | 0.2.1 |

## Riproduzione

Dalla base della PR, salva il catalogo della #627 al commit `18b2c4a6` e passa quel file al generatore per evitare duplicati fra i due lotti. I dati pubblici sono conservati nella directory `--cache`. L'indice osservato aveva SHA-256 `9a0588e28ef85c1e902afcfff2d596b8e5bc2b85cc3053324f437f9f7b818c3c`.

```sh
python3 tools/flathub_catalogo.py --date 2026-12-13 --cache CACHE --report REPORT.json \
  --limit-new 300 --reserve-catalog CATALOGO-627.json --apply
python3 tools/export_tauri_proof.py DESIGN --catalog-only
```

Per l'origine dei testi e la struttura dei file di prova, vedi le [linee guida MetaInfo di Flathub](https://docs.flathub.org/docs/for-app-authors/metainfo-guidelines) e la [specifica di serializzazione GVariant](https://raw.githubusercontent.com/ostreedev/gvariant-rs/master/docs/gvariant-serialisation.pdf).

## Verifiche

Su AX42 sono passati i test Python mirati dell’importatore e degli esiti Flathub, i test Rust mirati dei percorsi Flathub e dell’automazione, e la prova `test_i_conti_di_python_sono_quelli_dell_app`. Le pagine IT, EN e index contengono i 309 pulsanti nativi del lotto. La suite completa è riservata al MAIN.
