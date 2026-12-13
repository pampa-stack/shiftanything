# La sezione App mostra solo le app con «Installa» sul tuo sistema (#642)

Richiesta di Pampa del 13 dicembre 2026: in App compaiono solo app con «Installa» per il sistema di chi guarda; le altre
restano nei rispettivi sistemi o vanno nel feed Repo; niente «Rilasci GitHub» come azione principale in App.

## Pezzo → chi lo fa già

| Pezzo | Chi lo fa già | Qui |
|---|---|---|
| Quali app hanno «Installa» su un sistema | `Active::offered_ids` (`crates/core/src/shift_catalog.rs`), poi `has_package_for` sulla release di oggi (#662) | un solo comando Rust, `cargo run -p artcraft-launcher-native --example installabili -- --feed shift-releases-v1.json` (`crates/native/src/installabili.rs`): stesse funzioni del launcher, nessuna copia della regola. `tools/installabili_sistema.py` lo chiama e scrive `frontend/installabili.json`. La regola in Python (`controllo_automatico.offered_sets`) resta solo per i rapporti di quello script; `test_il_comando_rust_offre_a_ogni_sistema_le_stesse_app_della_regola_in_python` confronta gli insiemi |
| Filtro «Si installano qui» | `catalog.js`, `native.js` (#473, #477) | riuso: resta il filtro in più (toglie anche chi oggi ha un motivo o un download manuale); sotto c'è ora il filtro fisso della sezione |
| Feed Repo firmato | `tools/catalogo_repo.py`, `tools/catalogo_remoto.py`, `docs/catalogo-repo.md` (#582) | riuso: stesso formato; `tools/sposta_schede_repo.py` scrive le righe in `data/repo/spostate-da-app.jsonl` |
| Pannello Explain, filtri, `index.html` | `tools/sezioni_tauri.py` | riuso: lo script lo richiama dopo lo spostamento |
| File di SH*FTER, kit e Trova app | `tools/funzioni_catalogo.py genera` | riuso: lo script lo richiama |

## Come funziona

1. **Filtro per sistema.** `catalog.js` mostra nella sezione App solo gli id dell'elenco del sistema corrente. Nella Tauri l'elenco
   è quello vivo del launcher (`native-installable`, campo `base`: le app offerte da `Active::offered_ids` più quelle già installate,
   senza guardare la lettura delle release di oggi); sulla pagina web è
   `installabili.json`, scelto dal sistema del visitatore (`navigator.userAgentData.platform` o `userAgent`). Un sistema non
   riconosciuto (telefono, FreeBSD) vede le app con «Installa» su almeno uno dei tre sistemi. Finché non c'è un elenco la sezione
   resta vuota, così nessuna scheda senza «Installa» compare per un istante.
2. **Schede senza «Installa» su nessun sistema.** `python3 tools/sposta_schede_repo.py`:
   - scrive la loro riga nel feed Repo (descrizione italiana e inglese della scheda riusate; il pubblico dice la categoria;
     linguaggio e ultimo aggiornamento sono letti da GitHub e salvati in `data/repo/spostate-github.json`);
   - toglie dal catalogo dell'app (`curated.json`, le tre pagine, i controlli automatici) quelle che nessuno cita;
   - tiene nel catalogo, nascoste in App dal filtro, quelle che SH*FTER (confronti, kit, domande), Explain o `ee/sorgenti.json` citano
     per id: sono 153 su 548. Toglierle ha fatto fallire 8 test del core (passi di kit e domande di Trova app senza app, confronti di SH*FTER con meno alternative) e lasciava 85 spiegazioni di Explain senza scheda.
   - lascia dov'è `yakuake`: il suo repository è su invent.kde.org e il feed Repo descrive solo repository GitHub; il filtro lo nasconde.
3. **Feed.** `catalogo_repo.py` esclude dal feed i repository delle app che App mostra (`installabili_sistema.shown_ids()`), non più
   tutti quelli di `curated.json`:

```sh
python3 tools/catalogo_repo.py data/repo/repo-verificati.jsonl data/repo/spostate-da-app.jsonl > shift-repo-v1.json
```

## Riprodurre

```sh
python3 tools/installabili_sistema.py --feed shift-releases-v1.json            # riscrive installabili.json (elenco del launcher + release di oggi)
python3 tools/installabili_sistema.py --feed FILE --report numeri.json         # e scrive per sistema le app tolte, con la release e perché
python3 tools/installabili_sistema.py --numeri --feed FILE                     # app con «Installa» per sistema
python3 tools/installabili_sistema.py --check --feed FILE                      # installabili.json coincide con il calcolo di oggi (fallisce se gli esiti sono scaduti)
python3 tools/installabili_sistema.py --check                                  # senza feed: il file è contenuto nell'elenco del launcher di oggi
python3 tools/sposta_schede_repo.py --check        # nessuna scheda da togliere, tutte nel feed
python3 -m unittest tools.tests.test_solo_installa
node --test tools/tests/test_solo_installa.mjs     # Chrome: 0 app senza Installa in App per Mac, Linux e Windows, IT ed EN
```

`installabili.json` va rifatto quando cambiano i controlli automatici (ogni esito scade dopo 30 giorni) o il feed delle release:
senza, la pagina web mostra l'elenco della data scritta nel file. `FILE` è il `shift-releases-v1.json` del generatore
(`tools/feed_rilasci.py build`) o il `.signed` pubblicato.

La release di oggi viene dal feed, e il verdetto è quello che il launcher darebbe con quel feed: il feed tiene poche release per
repo (finestra del generatore), e la ricerca di una release più vecchia con un pacchetto (#105) si ferma a quella finestra, come nel
launcher. Un'app che il feed non ha, o che ha una via propria (Flathub, indice dell'editore), resta com'è e si legge in `--report`
alla voce `unjudged`.

## Numeri prima e dopo (13 dicembre 2026, `installabili_sistema.py --numeri`)

| | Mac arm64 | Linux x64 | Windows x64 |
|---|---|---|---|
| Schede in App prima (la sezione le mostrava tutte) | 1.728 | 1.728 | 1.728 |
| con «Installa» | 556 | 768 | 564 |
| senza «Installa» e visibili in App prima | 1.172 | 960 | 1.164 |
| **Visibili in App dopo** | **556** | **768** | **564** |
| **senza «Installa» e visibili in App dopo** | **0** | **0** | **0** |

Schede senza «Installa» su nessun sistema: 549. Di queste 548 sono nel feed Repo (righe in `spostate-da-app.jsonl`; il feed con il primo lotto
e le righe spostate ha 1.547 schede: 999 + 548), 395 non sono più nel catalogo dell'app e 153 restano nel catalogo, nascoste in
App. `yakuake` (repository su invent.kde.org) non entra nel feed e il filtro lo nasconde. Schede nel catalogo dell'app: da 1.728 a 1.333.

## «Aggiorna» ed «Elimina» (lettura del codice, non prova dal vivo)

Per ogni pacchetto che il launcher sa installare esistono il percorso di aggiornamento e quello di rimozione: AppImage
(`remove_appimage`), cartella (`remove_tree`), Flatpak, immagini disco e zip Mac (`install::uninstall`), setup NSIS e Inno
(`uninstall_args`), MSI (`remove_msi`), zip portatile (`remove_zip`). Nessun tipo offerto da «Installa» manca di uno dei due.
«Elimina» resta spento per le copie che il launcher non ha installato lui (`left_alone`, #161): un pacchetto di sistema, un Flatpak
non adottato (`can_remove: managed`), NAPS2 gestito altrove. «Aggiorna» compare solo se la release è più nuova (`update_available`).
Le installazioni vere per sistema le prova il MAIN dopo la PR.

## Un'app offerta ma bloccata oggi (regola cambiata nella revisione della 651)

In App stanno tutte le app che l'elenco offre per il sistema, anche quelle che oggi non si possono installare. Il filtro non guarda
`install_blocked`: la prova dal vivo (Linux 113 nascoste, Windows 71) ha mostrato che nasconderle toglieva dalla sezione app
che hanno «Installa» per l'elenco. Un'app offerta ma bloccata mostra **«Installa» spento con il motivo scritto** e mai «Rilasci GitHub» né
«Fonte ufficiale» (`primaryAction`, `native.js`). Per questo `test_motivo_installa.mjs` è stato riscritto: la regola è cambiata, non
è stato indebolito (le app *non* offerte hanno ancora il motivo e niente «Installa»).

**Limite di GitHub.** Senza login GitHub dà 60 richieste l'ora. Quando la lettura della release non riesce per il limite
(`resolve` in `crates/native/src/source.rs`: «GitHub's request limit was reached», o il limite riportato dall'ultimo controllo),
il blocco ha il suo codice, `github_limit`, e la frase «Limite di richieste di GitHub raggiunto: riprova più tardi, questo pulsante si
riattiva da solo quando il limite scade». Alla scadenza (`rate_limited_until` di `CheckFinished`) la sessione rilegge le release da sola
(`session.rs`); se il controllo non ha riportato l'ora, vale il controllo ogni 15 minuti già esistente. Il limite come causa delle 113
dei guest non è provato da un log: è la lettura del codice e l'indizio del MAIN.

Un'unica fonte per l'elenco (comando Rust al posto della copia Python): #662, per la 0.30.

## Con il feed vero firmato (13 dicembre 2026, sequenza 1, sha256 `04313e49…`)

`installabili.json` rifatto dal `shift-releases-v1.signed` pubblicato (con `latest` e la regola della terza release ordinaria).

| | Mac arm64 | Linux x64 | Windows x64 |
|---|---|---|---|
| Elenco del launcher (prima della release di oggi) | 556 | 768 | 564 |
| `installabili.json` prima (feed di prova) | 519 | 734 | 526 |
| **`installabili.json` dopo (feed vero)** | **520** | **737** | **532** |
| Tolte perché né la release di oggi né una più vecchia del feed ha un pacchetto | 36 | 31 | 32 |

Il feed tiene fino alla terza release ordinaria di ogni repo: una app il cui unico pacchetto provato è più indietro viene tolta, mentre il
launcher con GitHub vivo (30 release per pagina) lo troverebbe. Caso noto: `wordcraft` su Windows (v0.21.0 ha l'MSI x64 ma la ricevuta rivista
è v0.19.1, la quarta ordinaria). Si risolve con una ricevuta della v0.21.0 o con una finestra di quattro ordinarie, non qui.

Le schede senza «Installa» su nessun sistema passano al feed Repo (`tools/sposta_schede_repo.py`): 35 escono dal catalogo, 158 restano nel
catalogo nascoste in App perché SH*FTER, Explain, `ee/sorgenti.json` o `verified-platforms.json` le citano (un'app provata resta provata anche
se oggi il feed non le dà un pacchetto). Le righe di un repository che `repo-verificati.jsonl` ha già non si riscrivono (due righe diverse per
lo stesso repository fanno rifiutare il feed). Schede nel catalogo: 1.333 → 1.298.

## Con il feed sequenza 2 (14 dicembre 2026, `shift-releases-v1.json` sha256 `066077e7…`, ricevute e indice leggero)

`installabili.json`: Mac arm64 **533**, Linux x64 **750**, Windows x64 **547** (sequenza 1: 520, 737, 532). Nessuna app tolta rispetto alla
sequenza 1; tornate 13 su Mac, 13 su Linux, 15 su Windows, tra cui `wordcraft` su Windows (la ricevuta v0.19.1 ora è nel feed). Nessuna scheda
in più da spostare nel feed Repo: restano 153 nascoste in App e nel feed, 1.298 schede nel catalogo.

## Nessun pacchetto, nessuna scheda (regola cambiata dopo la prova dal vivo su Windows, 14 dicembre)

La prova del candidato 5dd49771 su Windows ha mostrato 558 schede in App contro le 547 di `installabili.json`: nel launcher l'elenco di App era
«offerte + installate» e non guardava il motivo di blocco, quindi 11 schede stavano in App con «Installa» spento (nessun pacchetto: localsend,
godot-engine, appflowy; file approvato sparito: openshot-video-editor, natron, sioyek; release non ancora controllata: doop, voice-studio,
deeptutor, openhands-canvas, karing; con magpie, che è nel file, sono 12 spente). Ora `native.js` toglie da App, su quel sistema, la scheda offerta il
cui stato è spento per un motivo che non passa da solo (`install_blocked` o `install_reasons` con qualunque codice). Resta, con «Installa» spento e il
motivo, solo con `github_limit`, che si riattiva da solo. Un'app già installata resta con il suo stato («Apri»/«Aggiorna»). La pagina web usa
`installabili.json` e non cambia. Prove: `test_solo_installa.mjs` (scheda senza pacchetto fuori, `github_limit` dentro e poi riattivata, fuori elenco
mai), `test_filtro_installa.mjs`, `test_motivo_installa.mjs` (riscritti: la regola è cambiata, non sono indeboliti).
