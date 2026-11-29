# Spec: Windows x64 verificate da 58 a 73 (lotto AX42)

## Cosa

`verified-platforms.json` dà 58 app verificate su Windows x64 (dopo la #126). Si portano a 73 con 15 app che hanno fatto il ciclo vero nella VM Windows 11 dell'AX42: scaricata la versione vecchia dalla release ufficiale con la sua ricevuta (nome, byte, SHA-256), installata, aperta con la cattura della finestra letta, aggiornata alla nuova, riaperta, rimossa con i dati sintetici ancora al loro posto.

Escluse in partenza: le 58 già verificate, Sunshine, Bespoke Synth e UltiMaker Cura (provate in #126 e non passano), Sniffnet, Deskflow e NormCap (provate in #89 e non passano), Nuclear (vedi sotto).

## Pezzo → repo che lo fa già

| Pezzo | Repo | Stelle · ultimo commit · licenza | Dove |
|---|---|---|---|
| Ciclo installa, apri, aggiorna, riapri, rimuovi con la ricevuta | storytold/craft-launcher (`NativeBackend`, esempio `verify_windows_msi`, #126) | nostro | `crates/native/examples/verify_windows_msi.rs`: niente da rifare, solo i comandi `install <tag>`, `update <tag>`, `uninstall` |
| Cattura della sola finestra nella VM | strumenti di #103 (QMP `screendump` + `DwmGetWindowAttribute`) | nostri | `docs/verification/cicli-windows-103/strumenti/`, ripresi in `docs/verification/cicli-windows-lotto-ax42/strumenti/` |
| Ricevuta (nome, byte, SHA-256) delle release | digest che GitHub pubblica per ogni file (`gh api repos/<repo>/releases`) | GitHub | misura propria fatta due volte, vedi sotto |
| Elenco di app con un MSI x64 | `microsoft/winget-pkgs` (manifest con `InstallerType: msi`) e `ScoopInstaller/Main`/`Extras` | MIT · attivi | non usati: non dicono se il file è nelle release GitHub della stessa repo, che è la sola origine che il motore accetta (`download_prefix`). La scansione è `gh api` + GraphQL sui repo con più di 1.000 stelle |
| Installazione di `.exe` NSIS/Inno o zip di terzi | — | — | **il motore non li installa** (`PackageKind` ha per Windows solo `Msi` e `PortableZip`, e lo zip vale solo per i nomi `-portable.zip` delle app Craft). Fuori da questo lotto, come da mandato |

## Criterio di scelta

1. **Pacchetto**: due release stabili di fila su GitHub (non prerelease) con un solo MSI x64 ciascuna nella repo che la scheda indica, tag che il launcher legge senza cambiare `version::parse` (`v1.2.3` o `1.2.3`, o con una regola per repo come quelle di `sv_` e `v1.7.1.0` della #126). Esclusi: due MSI x64 nella stessa release che il launcher non sa distinguere, tag con `@`, `/` o prefissi variabili, MSI che non si installano per tutto il computer.
2. **App**: desktop vera per il pubblico del catalogo (niente librerie, demo, strumenti da sviluppatore di nicchia, driver, servizi, interfacce a riga di comando), più di 1.000 stelle, un commit negli ultimi 6 mesi, licenza letta nel file `LICENSE` della repo e scritta nella scheda.
3. **Ciclo**: l'app si apre nella VM (senza scheda video, senza rete personale) e mostra una finestra; prima, durante e dopo non resta niente (voce di disinstallazione, eseguibile) tranne il file sintetico in `%APPDATA%\ShiftQaAx42\<app>.txt`.
4. Prima le tre schede già nel catalogo (Logseq, Mumble, Headlamp), poi schede nuove fino a 15. Le schede nuove valgono solo su Windows x64 (test come quello delle 4 della #126): su Linux e Mac non hanno ancora una prova.

La scansione e le 176 candidate fuori dal catalogo sono nel README della PR.

## Non si fa

- Nuclear: i tag sono `player@1.56.4` e GitHub scrive l'indirizzo di download con `%40`; `reviewed_windows_msi_asset` confronta l'indirizzo carattere per carattere con `<prefisso>/<tag>/<nome>`. Leggerlo vuol dire toccare il controllo dell'indirizzo, non solo la regola del tag: fuori.
- Installare `.exe`, cambiare i controlli di installazione, la firma o l'avviso di ricetta mancante.
- Prove su un utente standard: valgono quelle dei cicli verso 50 (UAC sul MSI per tutto il computer).

## Criteri di finito

1. Per ognuna delle 15 app: `cycle.log` con le righe `VERIFIED` (byte e SHA-256 misurati sul file) e `PASS` di installa, aggiorna, rimuovi; due catture della sola finestra, lette; controllo finale con file sintetico intatto, eseguibile assente, nessuna voce di disinstallazione.
2. Ricette e ricevute in `crates/core/src/release.rs` solo per le app che hanno passato; `verified-platforms.json` con 73 voci per `windows.x64`; edizione 5 del catalogo (la 4 è della base) (`tools/catalogo_remoto.py build`).
3. Un test copre le app nuove: scelgono solo gli MSI con ricevuta su Windows x64 e non sono verificate altrove.
4. App che non passano: tolte con motivo e log, come Sunshine in #126; se ne provano altre fino a 15.

## Limiti dichiarati (scritti anche nel README)

- Il runner gira come Administrator: niente UAC (come nei cicli verso 50).
- Funzioni delle app oltre l'apertura non provate; app che chiedono un account o la rete mostrano la schermata di accesso.
- Licenze GPL/AGPL: il launcher scarica e installa i pacchetti ufficiali; il loro codice sorgente non è stato letto.
