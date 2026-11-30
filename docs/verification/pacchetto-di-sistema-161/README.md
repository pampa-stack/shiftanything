# Prova dal vivo di #161: il pacchetto della distribuzione con lo stesso nome

Il 30 novembre 2026 (binari costruiti dal commit di unione con la base 37eafe86), in un guest Ubuntu 24.04.5 usa e getta (QEMU/KVM, 2 vCPU, utente senza privilegi, `pkexec` con una regola polkit che esiste solo lì), con **il pacchetto `input-remapper` 2.0.1-1 che Ubuntu offre** (`apt-cache madison`: `archive.ubuntu.com noble/universe`) e il launcher di questo ramo. Il guest è stato cancellato a fine lavoro.

**Cosa non è il prodotto.** Input Remapper non è nel catalogo (la ricetta è stata tolta con #160). Per questa prova l'albero di prova ha la ricetta rimessa (`strumento/proof-tree.patch`, l'inverso del commit che l'ha tolta); la correzione sotto prova (rilevamento, decisione, registro, guardia, interfaccia) è il codice del ramo, senza modifiche.

## Cosa si vede

| Passo | Prova | Esito |
|---|---|---|
| 1-2 | [`guest/prova-a.log`](guest/prova-a.log): rilevamento e stato con la release 2.2.1 dell'autore (`input-remapper-2.2.1.deb`, 222.972 byte, SHA-256 `6ad397c5…`, ricevuta in `linux_lot`) | `left_alone=FromSources { origin: "noble/universe · archive.ubuntu.com" }`, `window-offers=Installed`, `installable=false`: **nessun «Aggiorna»** |
| 3 | tentativo di aggiornamento dal motore nativo | `Err("Input Remapper is installed from your system's software sources (noble/universe · archive.ubuntu.com). ArtCraft Launcher leaves it to apt: update or remove it there.")` in 160 ms; `dpkg` dice ancora `2.0.1-1`; nessuna password chiesta |
| 4 | tentativo di rimozione | stesso rifiuto; `dpkg` ancora `2.0.1-1` |
| 5 | elenchi di apt tolti (`apt update` mai eseguito): `madison` non stampa nulla | `UnknownOrigin(NoIndex)`: il launcher **non** dice «della distribuzione» e non lo prende in carico; il testo dice «apt has no package lists here … Run apt update»; `dpkg` ancora `2.0.1-1` |
| 6 | elenchi rimessi | di nuovo `FromSources` |
| 7-8 | [`guest/prova-b.log`](guest/prova-b.log): tolto il pacchetto di Ubuntu con apt, il **launcher** installa 2.2.1 | installato in 4 s, registro `system_packages = {input-remapper, 2.2.1}`; il rilevamento lo dà del launcher (`left_alone=None`) **anche se apt elenca un'altra versione dello stesso nome** (`madison`: solo `2.0.1-1`) |
| 9 | si perde il registro (un'installazione fatta prima di questo lavoro) | `UnknownOrigin(OtherVersion)`: non si aggiorna in silenzio, con il motivo |
| 10 | si salva la lista delle release (come il pannello delle versioni), poi un controllo degli aggiornamenti | **adozione**: 2.2.1 è una release pubblicata con un `.deb` che il launcher installa → registro riscritto, `left_alone=None` |

Finestra del launcher (build di debug sotto Xvfb senza gestore di finestre, ritaglio alla sola finestra, lette una per una: nessun nome di persona, file o cartella, nessuna barra di sistema):

- [`card-from-sources.png`](card-from-sources.png): la scheda «V2.0.1 · From your system's software sources» con «Open» e senza «Update».
- [`menu-uninstall-off.png`](menu-uninstall-off.png): il menu «…» con «Uninstall…» spento e, al passaggio, il motivo con l'origine («noble/universe · archive.ubuntu.com»).
- [`card-origin-unknown.png`](card-origin-unknown.png): senza elenchi di apt la scheda dice «Origin can't be told», non «from your system's software sources».

Provenienza di ognuna in [`media-provenance.json`](media-provenance.json). Il testo e la lingua sono quelli inglesi (la chiave); le righe nei `*.tsv` sono provate dai test del catalogo, non da una cattura per lingua.

## Strumenti

[`strumento/proof-161.rs`](strumento/proof-161.rs) (sonda sul motore nativo di sistema: `detect`, `status`, `install`, `remove`, `versions`, `check`), [`guest-a.sh`](strumento/guest-a.sh) e [`guest-b.sh`](strumento/guest-b.sh) (i passi sopra), [`gui-shots.sh`](strumento/gui-shots.sh) (le catture), [`proof-tree.patch`](strumento/proof-tree.patch). Per leggere le catture la sonda usa `tools/xwd_a_png.py`.

## Cosa non è provato qui

- **Il rifiuto della guardia prima di `apt-get`** (rilevamento fallito, nome vero del `.deb`): è nei test (`foreign_package_guard_tests`), non nel guest: in questa prova il piano d'installazione rifiuta già prima di scaricare.
- **«Un archivio offre la stessa versione che il launcher ha installato»**: nel guest nessun archivio offre 2.2.1; il caso è nei test (`the_launchers_record_comes_before_what_apt_offers`, `a_copy_the_launcher_installed_stays_its_own…`).
- **RPM**: limite dichiarato, nessun guest Fedora o openSUSE. **Arch**: già coperto da `is_release_arch_package`, non provato qui.
- Il prima (il codice senza la correzione, che sostituiva il pacchetto) non è rifatto qui: è il ciclo del 29 novembre in `docs/verification/cicli-linux-lotto-ax42/input-remapper/` e il test rosso senza la decisione (`the_distributions_package_with_the_apps_name_gets_no_update_and_a_reason`).
- Il controllo degli aggiornamenti dell'intero catalogo nel guest consuma il budget GitHub del launcher (60 richieste l'ora): l'adozione chiede prima la lista salvata, per questo il passo 10 salva prima la lista. Il passo 10 di `guest-b.sh` cancella il file di budget del guest (una cache sua).
