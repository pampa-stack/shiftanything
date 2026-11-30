# Spec: Windows x64 verificate da 88 a 98 (terzo lotto AX42)

## Cosa

`verified-platforms.json` dà 88 app verificate su Windows x64
(dopo i lotti #145 e AX42-2). Si portano a 98 con 10 app che fanno
il ciclo vero nella VM Windows 11 dell'AX42: scaricata la versione
vecchia dalla release ufficiale con la sua ricevuta (nome, byte,
SHA-256), installata, aperta con la cattura della sola finestra
letta, aggiornata alla nuova, riaperta, rimossa con i dati
sintetici ancora al loro posto. Altre 2 app di riserva, sondate,
sostituiscono chi non passa il ciclo.

Vincolo di precedenza (MAIN, 30 novembre 2026): finché la VM
serve alla build e alle prove della 0.23, nessun job al relay e
nessun tocco al checkout `C:\sq`. La preparazione (candidate,
pacchetti e hash sull'host, bozze di schede e ricette) procede
fuori dalla VM; sonde, build e cicli partono solo a «VM libera».

## Pezzo → repo che lo fa già

| Pezzo | Repo | Dove |
|---|---|---|
| Ciclo installa, apri, aggiorna, riapri, rimuovi con la ricevuta | storytold/craft-launcher (`NativeBackend`, esempio `verify_windows_msi`, #126) | `crates/native/examples/verify_windows_msi.rs`: comandi `install <tag>`, `update <tag>`, `uninstall` |
| Passi nella VM (installa, apri, cattura, aggiorna, rimuovi, controllo) | `docs/verification/cicli-windows-lotto-ax42-2/strumenti/` (lotto 2) | copiati in `docs/verification/cicli-windows-lotto-ax42-3/strumenti/`; stessi nomi dei dati (`ShiftQaAx42`, `C:\sq\wax`) |
| Cattura della sola finestra | QMP `screendump` + `DwmGetWindowAttribute` (#103, #145) | `qmpshot-ax42.py` |
| Ricevuta (nome, byte, SHA-256) | digest che GitHub pubblica per ogni file | misura propria con `curl` + `sha256sum` sull'AX42, confronto col digest; i due devono coincidere |
| Scheda e ricetta di una app nuova | schede del lotto 2 (`curated.rs`, `curated.json`, `release.rs`, `platform.rs`) | stessa forma, una scheda per app, solo nel commit del ciclo passato |
| Installazione di `.exe` NSIS/Inno, zip, MSI per utente | — | **il motore non li installa** (solo MSI per tutto il computer con ricevuta): fuori da questo lotto |

## Criterio di scelta

Quello dei lotti 1–2:

1. Due release stabili di fila con **un solo MSI x64** ciascuna
   (altri MSI per altre architetture o ruoli sono ammessi solo se
   la ricevuta fissa il file x64 esatto, come Mumble nel lotto 1);
   tag che `version::parse` o la regola per-repo già presente in
   `release_tag_version` legge.
2. App desktop vera per il pubblico del catalogo; più di 1.000
   stelle vere; push negli ultimi 6 mesi; licenza letta nel file
   della repo e scritta nella scheda (solo il file di licenza:
   mai sorgente GPL/LGPL/AGPL — AGENTS.md §23).
3. **Sonda nella VM** prima di tutto (`probe-ax42.ps1`): l'MSI si
   installa per tutto il computer sotto Program Files e si toglie
   senza lasciare voci. Che l'app si apra e che vecchia e nuova
   versione si registrino allo stesso modo lo prova il ciclo.
4. Fuori: aree grigie dei termini di servizio (client non
   ufficiali, scaricatori, anti-detect, aggiramento della
   censura), strumenti per agenti, driver/servizi di sistema,
   app che chiedono OpenGL (VM senza scheda video).
5. Categoria che c'è già; testi della scheda nostri; alternative
   che non coincidono con un profilo di SH*FTER.
6. Le schede nuove valgono **solo su Windows x64** finché non c'è
   una prova su Mac o Linux.
7. Persone fisiche: nome del firmatario o dell'editore registrato
   mai in log, README, PR o bozze; resta solo la stringa che la
   ricetta confronta, in `release.rs`.

## Non si fa

- Installare `.exe`, MSI per utente, cambiare i controlli di
  installazione, la firma o l'avviso di ricetta mancante.
- Job alla VM o tocchi a `C:\sq` prima del «VM libera» di MAIN.
- Immagini fatte su un Mac: solo catture della VM, della sola
  finestra, lette prima del commit.
- Push di tag, release, spese. Prima di ogni push:
  `git merge-base --is-ancestor 5985503dd6012ce5c09af3492381c9230fde0f5c HEAD`
  deve fallire.

## Criteri di finito

1. Per ognuna delle 10 app: `cycle.log` con le righe `VERIFIED`
   (byte e SHA-256 misurati sul file) e `PASS` di installa,
   aggiorna, rimuovi; due catture della sola finestra, lette;
   controllo finale con file sintetico intatto, eseguibile
   assente, nessuna voce di disinstallazione (`verdetto.py`: 10
   su 10).
2. Ricette e ricevute in `crates/core/src/release.rs` solo per le
   app che hanno passato; `verified-platforms.json` con 98 voci
   per `windows.x64`; edizione dell'elenco rigenerata con
   `tools/catalogo_remoto.py build` dopo l'unione col ramo base
   (firma della regia).
3. I test `apps_added_for_their_windows_msi_install_from_github_only_on_windows_x64`
   e `windows_x64_selects_only_reviewed_msi_receipts` coprono le
   app nuove; `cargo fmt --all --check`, clippy `-D warnings`,
   test `--no-fail-fast` dei crate toccati, test tools Python e
   node, `cargo xtask wasm` (si tocca `core`) verdi.
4. App che non passano: fuori con motivo e log; subentra una
   riserva sondata fino a 10.
5. Una PR per lotto, base `f/pro-371-next-verification`, revisione
   in sola lettura di un modello di altra famiglia; nel rapporto
   finale: quante app Windows in più (atteso +10: 88 → 98).
6. A fine lavoro: `cargo clean`, rimozione dei soli guest e
   cartelle propri da un elenco di percorsi scritto prima (mai
   glob, mai in `/mnt/dati/tmp`), dichiarazione di cosa resta da
   cancellare.

## Limiti dichiarati

- Il runner gira come Administrator: niente UAC (come nei cicli
  verso 50). La VM non ha scheda video né Steam.
- Funzioni delle app oltre l'apertura non provate; le app che
  chiedono account o rete mostrano la schermata di accesso.
- Gli MSI possono essere non firmati o con firma non fidata: la
  garanzia è lo SHA-256 della ricevuta.
- Le ricevute invecchiano: il launcher offre la versione provata
  finché un nuovo ciclo non aggiorna scheda e ricevute (#105).
