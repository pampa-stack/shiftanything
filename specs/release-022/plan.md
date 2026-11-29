# Piano: Sh*ftAnything 0.22.0, Mac, Linux e Windows

Fase 4/9, rivisto dopo [critica.md](critica.md). Spec: il mandato `2026-11-29-mandato-release-022.md` di SHIFTANYTHING - MAIN (resta in `.git/handoffs/` della cartella MAIN). Modello: [specs/beta-021/plan.md](../beta-021/plan.md). Nessuna migrazione di dati; il ritorno indietro è il tag `rollback/pre-0.22.0` e la release 0.21.0, che resta pubblicata.

## Pezzo → chi lo fa già

| Pezzo | Chi lo fa già (in questo repo, o fuori) |
|---|---|
| Note e conteggio | `packaging/release-notes.py` (+ Windows x64 in questa PR) |
| App, DMG firmato e notarizzato | `packaging/macos/local-app.sh`, `packaging/macos/release-dmg.sh` (`--check`, `--resume`) |
| Setup Windows NSIS non firmato, ricevuta | `packaging/windows/release-nsis.ps1 -Authenticode off` (PR #17) |
| Firme updater, `latest.json` a 3 piattaforme, `.tar.gz` Linux | `packaging/package-tauri-updater.sh` (versione a 9 argomenti della PR #17), `packaging/linux/portable-tar.sh` |
| Controllo identità del setup | `packaging/windows/check-setup.py` (PR #17) |
| DEB Ubuntu | `packaging/linux/local-deb.sh` profilo `release` |
| Tauri CLI sul Pro senza cargo | pacchetto npm ufficiale `@tauri-apps/cli` 2.12.6 (binario precompilato, MIT/Apache-2.0) in una cartella temporanea; `--app-version` presente, provato il 29 nov |
| Servire i file di prova in HTTPS | `tailscale serve` sull'AX42 (`ax42.tail680f56.ts.net`); per il guest Windows, se non raggiunge il nome ts.net, il tunnel `cloudflared` già in `/var/tmp/shift-win-ax42.QUvioO8u/tunnel` |
| Guest Windows | VM `/var/tmp/shift-win-ax42.QUvioO8u` (Rust MSVC, VS 2022, SDK 26100, Tauri CLI 2.12.6, NSIS 3.13), oggi del lavoro #14 |
| Revisione | Claude in sessione nuova in sola lettura (eccezione di Pampa del 23 nov) su piano e note |

Codice nuovo: Windows x64 in `release-notes.py` con un test (`tools/tests/test_release_notes.py`, rosso senza la correzione, provato), versione 0.22.0, riga Windows nei README IT/EN come chiede `packaging/RELEASE.md` della PR #17; dopo la #17, nel primo paragrafo di `RELEASE.md` le verifiche si sommano su Mac, Linux e Windows.

## Macchine

| Macchina | Ruolo | Stato al 29 nov, 06:30 UTC |
|---|---|---|
| Air (`ssh air`) | build `release` arm64 della 0.22.0 e della 0.21.0 di prova; prova Gatekeeper e aggiornamento | 17 GB liberi, 8 GB RAM; il target della 0.21 occupava 4,5 GB. `~/shift-14` è del lavoro #14: non si tocca |
| Pro (questa chat) | solo `codesign`, notarizzazione, `package-tauri-updater.sh`; niente cargo | 18 GB liberi; Developer ID presente; profilo `shiftanything-notary` risponde; `spctl` attivo |
| AX42 | DEB e `.tar.gz` nel guest Ubuntu; setup NSIS nella VM Windows; `tailscale serve` | 214 GB liberi, 41 GB RAM disponibile; nessun `tailscale serve` attivo; il guest Linux della 0.21 è stato cancellato |

## Ordine e SHA

1. MAIN ha unito la #17 (`6b726dad`, 29 nov). Note, README e `RELEASE.md` si chiudono e si rileggono **prima** di fissare `R`: ogni cambio dopo `R` rifà le tre build e la notarizzazione.
2. Si unisce il ramo predefinito in `f/release-022`. La punta di quella PR si chiama `R`; da `R` escono i tre pacchetti. Da quel momento MAIN non unisce altro sul ramo predefinito fino al tag.
3. Le catture della 0.22 non entrano nella PR della release (come per la 0.21).
4. Prima del tag: `git diff R M` vuoto (M = commit di merge) e `R^{tree} = M^{tree}`, nelle prove. Se non è vuoto, si ricostruisce da `M`.

## Passi

Ogni passo parte con i suoi controlli; se uno fallisce ci si ferma lì e si scrive a MAIN.

1. **Ramo.** `f/release-022` ← ramo predefinito con la #17. Controlli: `Cargo.toml`, `Cargo.lock` (8 pacchetti del workspace) e `tauri.conf.json` a 0.22.0; `windows.x64` = 50; test `test_release_notes.py` verde; `cargo fmt --all --check`. Clippy e test di core, native e tauri-proof nel guest Linux (`cargo test --no-fail-fast`), fallimenti già presenti su `main` elencati a parte.
2. **Note.** `python3 packaging/release-notes.py R --previous v0.21.0 --changes specs/release-022/novita.md > release-notes.md`; uscita 0; atteso Mac +0, Linux +0, Windows +42 = 42/20. Le note dicono «Codice usato per la build: R».
3. **Linux 0.22.0 (AX42).** Guest Ubuntu 24.04 pulito (quello della 0.21 non c'è più: chiedo a MAIN quale usare, altrimenti ne preparo uno nuovo da `noble-server-cloudimg-amd64.img` firmata, come `shift-0207-guest`). `cargo build --locked --release -p shiftanything-tauri-proof` da `R` con `SHIFT_LAUNCHER_UPDATE_ENDPOINT=https://github.com/pampa-stack/shiftanything/releases/latest/download/latest.json` e `SHIFT_LAUNCHER_UPDATE_PUBKEY` = campo «Chiave pubblica Tauri» di 1Password (stdin → file nel guest, mai in argv). Controlli: `--version` = `shiftanything 0.22.0`, `--check-update-channel` = `linux-x86_64-deb` e l'indirizzo GitHub. DEB con `local-deb.sh` profilo `release`.
4. **Windows 0.22.0 (VM AX42).** Quando il lavoro #14 la lascia: checkout pulito a `R`, stesse due variabili, `powershell -File packaging\windows\release-nsis.ps1 -SourceCommit R -Authenticode off -OutputDirectory <nuova>`. Controlli: `windows-receipt.json` con versione 0.22.0, commit `R`, SHA-256; `UNSIGNED: Authenticode is off`; nessuna variabile `SHIFT_WINDOWS_SIGN_*` né `TAURI_SIGNING_*` nel guest. Setup copiato fuori dal guest con SHA-256 uguale alla ricevuta.
5. **Mac 0.22.0.**
   - Air: prima `df -h /System/Volumes/Data` (dato a MAIN prima e dopo; soglia minima 12 GB liberi). Checkout a `R`, `cargo build --locked --release -p shiftanything-tauri-proof` con le stesse due variabili; `lipo -archs` = `arm64`; `--check-update-channel` = `darwin-aarch64` e l'indirizzo GitHub. Binario copiato fuori dal target con il suo SHA-256 prima della build di prova del passo 7, che usa lo stesso target e lo sovrascrive.
   - Pro: worktree all'albero `R`; binario copiato in `CARGO_TARGET_DIR=$HOME/shift-022-target/release/`, SHA-256 uguale all'Air; `MACOS_SIGN_IDENTITY` (SHA-1 del Developer ID), `APPLE_TEAM_ID`, `MACOS_NOTARY_PROFILE=shiftanything-notary`. `release-dmg.sh --check`, poi `release-dmg.sh <cartella nuova>`; con uscita 75 solo `--resume`. Controllo: `CFBundleShortVersionString` = 0.22.0.
6. **Updater e file della release (Pro).**
   - Tauri CLI da npm in una cartella temporanea messa in testa al `PATH`; prima una firma di prova con una chiave usa-e-getta senza password e `</dev/null`, come fa lo script.
   - Chiave privata: `umask 077`, `d=$(mktemp -d)`, `trap 'rm -rf "$d"' EXIT`, `op-regia read` del campo «Chiave privata Tauri» rediretto in un file dentro `d`, passato come `TAURI_SIGNING_PRIVATE_KEY_PATH`. `SHIFT_LAUNCHER_UPDATE_PUBKEY` impostata.
   - `package-tauri-updater.sh 0.22.0 DMG H_DMG DEB H_DEB SETUP H_SETUP pampa-stack/shiftanything <cartella>`.
   - Staging con 9 file: DMG, `…macos-arm64.app.tar.gz` e `.sig`, `…linux-amd64.deb` e `.sig`, `…linux-amd64.tar.gz`, `…windows-x64-setup.exe` e `.sig`, `latest.json`; più **un solo** `SHA256SUMS.txt` rigenerato sui 9 (quello dello script non contiene il DMG): 10 file caricati. Il README portatile è già dentro il `.tar.gz`.
   - `latest.json`: `version` 0.22.0, piattaforme `darwin-aarch64`, `linux-x86_64-deb`, `windows-x86_64`; ID chiave delle firme `2507AFA05790C9FB`.
7. **Prova di aggiornamento prima della pubblicazione.**
   - Server: cartella sull'AX42 con i file del passo 6 (hash confrontati con `SHA256SUMS.txt`) e un `latest.json` di prova con indirizzi `https://ax42.tail680f56.ts.net:8443/…`, firme identiche all'originale. `tailscale serve --bg --https=8443 <cartella>` con chiusura in `trap`. Per il guest Windows l'host si sceglie **prima** di compilare la 0.21.0 di prova, perché il launcher accetta solo host e porta del manifest e l'indirizzo è compilato: riga in `hosts` verso l'IP tailnet dell'AX42 e `curl.exe https://ax42.tail680f56.ts.net:8443/` dal guest; se non risponde, tunnel `cloudflared` con la sola cartella di prova, acceso dalla build di prova alla fine della prova (si scrive quale strada).
   - Mac: 0.21.0 di prova sull'Air da `v0.21.0` con l'indirizzo di prova e la chiave vera, firmata Developer ID sul Pro, in `~/Applications`. Pulsante Aggiorna premuto (AppleScript o `orca computer`), catture prima e dopo lette, `--version` 0.22.0, `spctl` = `Notarized Developer ID`.
   - Linux: 0.21.0 di prova nel guest (DEB, `sudo apt-get install ./…deb`, perché `dpkg -i` si ferma su `libfuse2t64`), `pkexec` con regola polkit per l'utente di prova, `xdotool` sul pulsante, catture prima e dopo, `dpkg-query` = 0.22.0.
   - Windows: 0.21.0 di prova = `R` con versione 0.21.0 su un ramo usa-e-getta solo nel guest e indirizzo di prova, `release-nsis.ps1` come al passo 4. Due utenti standard nuovi (non `ShiftQa50`, che ha già una 0.21.0): il primo installa la 0.21.0 di prova e si aggiorna con il pulsante (catture prima e dopo, `DisplayVersion` 0.22.0 in `HKCU\…\Uninstall\ShiftAnything`); il secondo scarica il setup 0.22.0 con Edge dal server di prova e lo installa (catture dell'avviso di Edge e di SmartScreen, se compare).
   - Esito: 3 macchine su 3, catture lette.
8. **Gatekeeper (Air).** DMG con quarantena di Safari, `spctl -a -t open --context context:primary-signature`, `xcrun stapler validate`, apertura senza avvisi, cattura letta.
9. **Linux su altra distribuzione.** `.tar.gz` in Fedora pulito sull'AX42 con Xvfb, cattura letta.
10. **Gate a MAIN (prima di pubblicare).** Tre file da `R`, un solo `SHA256SUMS.txt`, `latest.json` a 3 piattaforme firmato, catture dei passi 7-9, note IT/EN rilette, revisione Claude. Si aspetta l'ok.
11. **Merge e release (dopo l'ok).** Tag `rollback/pre-0.22.0` sulla punta del ramo predefinito; `gh pr merge <PR> --merge --match-head-commit R`; `git diff R M` vuoto. `gh release create v0.22.0 --draft --target M --notes-file release-notes.md` con 10 file e `SHA256SUMS.txt`; hash dei file caricati confrontati via API; pubblicazione come latest. Gate: in anonimo `curl -sSL https://github.com/pampa-stack/shiftanything/releases/latest/download/latest.json` = 0.22.0 con 3 piattaforme; DMG, DEB e setup scaricati in anonimo con SHA-256 uguali a `SHA256SUMS.txt`. Aggiornamento dal vivo dalla 0.21.0 pubblicata sull'Air e nel guest Linux. Windows: setup scaricato con Edge da GitHub da un utente standard nuovo, installato, stato dell'updater `idle` (non `check_failed`) verso il `latest.json` pubblicato.
12. **Landing (dopo la release).** PR in `pampa-stack/promptica-it` come #591, #592, #600: scheda Windows uguale a Mac e Linux verso il setup, nota IT/EN esatta del mandato, avvertenza Smart App Control da `packaging/RELEASE.md`, frase sugli utenti non amministratori. Catture desktop e telefono lette. La unisce MAIN.
13. **Pulizia.** `tailscale serve --https=8443 off`, `$HOME/shift-022-target` e Tauri CLI temporanea sul Pro, build di prova sull'Air e nel guest, guest Linux nuovo, rami usa-e-getta nella VM Windows.

## Metriche e soglie per l'online

- `release-notes.py`: uscita 0, almeno 20 nuove verifiche (atteso 42).
- Versione 0.22.0 in `Cargo.toml`, `tauri.conf.json`, `Info.plist`, `dpkg-deb -f … Version`, `windows-receipt.json`, `latest.json`.
- Checksum: 9 file su 9 uguali tra staging, release caricata e `SHA256SUMS.txt`.
- `latest.json`: 3 piattaforme, firme con ID chiave `2507AFA05790C9FB`.
- Aggiornamento: 3 macchine su 3 prima della pubblicazione; Mac e Linux anche dopo, dalla 0.21.0 pubblicata; Windows dopo con installazione da GitHub e updater `idle`.
- `releases/latest/download/latest.json` anonimo = 0.22.0 con 3 piattaforme.
- Ritorno indietro se il passo 11 fallisce dopo la pubblicazione: `gh release edit v0.21.0 --latest` e la 0.22.0 in bozza; il ramo predefinito torna al tag solo con l'ok di MAIN.

## Rischi noti

- Un Windows non amministratore non può installare le app MSI per tutto il computer (NAPS2, Zulip) senza credenziali di un amministratore; se risponde No, il launcher torna a «Install» senza messaggio (prova `cicli-50/utente-standard`). Si scrive nelle note e sulla landing; il messaggio mancante va in una issue, non in questa release.
- Smart App Control attivo blocca il setup senza «Esegui comunque»: non provato nella VM (era in valutazione); fonte la pagina Microsoft «What is Smart App Control?» (support.microsoft.com, topic 285ea03d-fa88-4d56-882e-6698afdb7003): non si può sbloccare una singola app. Scritto nelle note e sulla landing.
- Linux: il passaggio 0.21.0 → 0.22.0 usa ancora `pkexec apt-get` della 0.21.0; la copia controllata (#45) vale dagli aggiornamenti successivi. Scritto nelle note.
- Air con 8 GB di RAM e 17 GB liberi: due build `release` in sequenza, stessa cartella target.

## Spesa

Nessuna: macchine già pagate, notarizzazione inclusa nell'account Apple.
