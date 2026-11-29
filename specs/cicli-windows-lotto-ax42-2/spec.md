# Spec: Windows x64 verificate da 73 a 88 (secondo lotto AX42)

## Cosa

`verified-platforms.json` dà 73 app verificate su Windows x64 (dopo la #145). Si portano a 88 con 15 app che fanno il ciclo vero nella VM Windows 11 dell'AX42: scaricata la versione vecchia dalla release ufficiale con la sua ricevuta (nome, byte, SHA-256), installata, aperta con la cattura della sola finestra letta, aggiornata alla nuova, riaperta, rimossa con i dati sintetici ancora al loro posto.

Le 15 vengono dalle 44 candidate «valida, non provata» di `docs/verification/cicli-windows-lotto-ax42/candidate-176.tsv` (commento della #145). Sono tutte schede nuove: nessuna è già nel catalogo.

## Pezzo → repo che lo fa già

| Pezzo | Repo | Stelle · ultimo commit · licenza | Dove |
|---|---|---|---|
| Ciclo installa, apri, aggiorna, riapri, rimuovi con la ricevuta | storytold/craft-launcher (`NativeBackend`, esempio `verify_windows_msi`, #126) | nostro | `crates/native/examples/verify_windows_msi.rs`: niente da rifare, solo i comandi `install <tag>`, `update <tag>`, `uninstall` |
| Passi nella VM (installa, apri, cattura, aggiorna, rimuovi, controllo) | `docs/verification/cicli-windows-lotto-ax42/strumenti/` (#145) | nostro | copiati in `docs/verification/cicli-windows-lotto-ax42-2/strumenti/` con l'elenco delle app nuove (`apps-ax42.json`); stessi nomi dei dati (`ShiftQaAx42`, `C:\sq\wax`) |
| Cattura della sola finestra | QMP `screendump` + `DwmGetWindowAttribute` (#103, #145) | nostro | `qmpshot-ax42.py` |
| Ricevuta (nome, byte, SHA-256) | digest che GitHub pubblica per ogni file | GitHub | misura propria con `curl` + `sha256sum` sull'AX42, confronto col digest; i due devono coincidere |
| Scheda e ricetta di una app nuova | schede della #145 (`curated.rs`, `curated.json`, `release.rs`, `platform.rs`) | nostro | stessa forma, una scheda per app |
| Installazione di `.exe` NSIS/Inno, zip, MSI per utente | — | — | **il motore non li installa** (solo MSI per tutto il computer con ricevuta): fuori da questo lotto |

## Criterio di scelta

Quello della #145, più le prove di questo lotto:

1. Due release stabili di fila con **un solo MSI x64** ciascuna nella repo della scheda; tag che `version::parse` legge (`vX.Y.Z`, `X.Y.Z`, `X.Y`).
2. App desktop vera per il pubblico del catalogo; più di 1.000 stelle; push negli ultimi 6 mesi (verificato il 29 novembre 2026: scartate pomatez, apiark, dataset-viewer, PicSharp); licenza letta nel file `LICENSE` della repo e scritta nella scheda (scartata smoothcsv3: nessun file di licenza).
3. **Sonda nella VM** prima di tutto (`probe-ax42.ps1`, 22 MSI nuovi): l'MSI si installa per tutto il computer sotto Program Files e si toglie senza lasciare voci. La sonda installa e toglie; che l'app si apra e che la versione vecchia e la nuova si registrino allo stesso modo lo prova il ciclo. Scartate dalla sonda: Komi-Store, HatchZip, NeeView e SquirrelDisk (installano per l'utente sotto AppData), Oink (servizio e agenti di sistema).
4. Scartate per area grigia o natura: client non ufficiali di servizi (WebCord, KugouMusic.NET, Piko), scaricatori (youwee), anti-detect browser (ShardBrowser), strumenti per agenti (Kai, nezha, tongflow), tunnel per aggirare la censura (Aether-GUI), CAD che chiede OpenGL (dune3d), app per acquisti di biglietti (tickets), sincronizzatori e VPN di nicchia (vnt, ClipCascade con due release identiche).
5. Categoria che c'è già; testi della scheda nostri; alternative che non coincidono con un profilo di SH*FTER (il test `every_app_is_in_every_shifter_profile_its_rule_puts_it_in` lo fa vedere).
6. Le schede valgono **solo su Windows x64** finché non c'è una prova su Mac o Linux.
7. Persone fisiche: il nome del firmatario o dell'editore non si scrive nei log né nel README; nel codice resta solo la stringa che Windows registra come editore, che la ricetta deve confrontare.

## Non si fa

- Installare `.exe`, MSI per utente, cambiare i controlli di installazione, la firma o l'avviso di ricetta mancante.
- Nuclear (`player@1.56.4`, indirizzo con `%40`): fuori, come nella #145.
- Prove su un utente standard: valgono quelle dei cicli verso 50.
- Immagini fatte su un Mac: solo catture della VM, della sola finestra, lette prima del commit.

## Criteri di finito

1. Per ognuna delle 15 app: `cycle.log` con le righe `VERIFIED` (byte e SHA-256 misurati sul file) e `PASS` di installa, aggiorna, rimuovi; due catture della sola finestra, lette; controllo finale con file sintetico intatto, eseguibile assente, nessuna voce di disinstallazione.
2. Ricette e ricevute in `crates/core/src/release.rs` solo per le app che hanno passato; `verified-platforms.json` con 88 voci per `windows.x64`; edizione dell'elenco rigenerata con `tools/catalogo_remoto.py build` dopo l'unione col ramo base (niente firma).
3. Il test `apps_added_for_their_windows_msi_install_from_github_only_on_windows_x64` e `windows_x64_selects_only_reviewed_msi_receipts` coprono le app nuove.
4. App che non passano: tolte con motivo e log (come Sunshine in #126); se ne prova un'altra dalla riserva (Koharu, già sondata) fino a 15. [Fatto: Ferrite non passa, Koharu la sostituisce.]

## Limiti dichiarati (scritti anche nel README)

- Le ricevute invecchiano: tre app (MarkerOn, Mimi, kensaku) pubblicano una release ogni pochi giorni; il launcher offre la versione provata, che oggi è la più nuova stabile.
- Il nome dell'editore registrato da un MSI può essere quello di una persona fisica: sta solo nella ricetta (dove il codice lo confronta), non in log, README o PR.

- Il runner gira come Administrator: niente UAC (come nei cicli verso 50).
- Funzioni delle app oltre l'apertura non provate; le app che chiedono un account o la rete mostrano la schermata di accesso. La VM non ha scheda video.
- Licenze GPL/AGPL (DashBeam, Game Save Manager, Open DroneLog, ReadAny, gmpublisher): il launcher scarica e installa i pacchetti ufficiali; il loro codice sorgente non è stato letto, solo il file di licenza.
- Gli MSI sono quasi tutti non firmati: la garanzia è lo SHA-256 della ricevuta.
