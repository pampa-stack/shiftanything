# Ricevuta per versione per le altre app (#123)

Ticket: pampa-stack/shiftanything#123. Regola: `docs/install-sources.md`, voce «A new version counts as verified on a system only after its cycle there» (scritta per #104). Modelli già fatti: le MSI di Windows (`reviewed_windows_msi_asset`) e GridCraft su macOS (`mac_receipt_repo`, `reviewed_mac_receipt_asset`; PR #124 per #104 e #105).

## Cosa si chiede

Le app che su Linux e su macOS vanno ancora solo con `SHA256SUMS.txt` accettano una versione nuova **senza averla mai provata** su quel sistema. Ogni app di questo tipo, sistema per sistema, deve avere la ricevuta (nome, dimensione, SHA-256) della versione provata, aggiunta nella stessa modifica che porta il log del ciclo (installa la versione precedente, apri, aggiorna, apri, rimuovi) su quel sistema, **oppure** deve essere scritto perché resta fuori.

## Pezzo → repo che lo fa già

| Pezzo | Dove è già | Cosa si fa qui |
|---|---|---|
| La regola scritta | `docs/install-sources.md` (#104) | si aggiorna: Linux entra, l'elenco di chi resta fuori |
| Ricevuta e scelta del pacchetto su Windows | `reviewed_windows_msi_asset`, `receipted_package` in `crates/core/src/platform.rs` | non si riusa: su Linux la ricevuta vale solo per l'AppImage e non sostituisce gli altri formati, quindi sta nel filtro del ramo generico |
| Ricevuta e scelta del pacchetto su macOS | `mac_receipt_repo`, `reviewed_mac_receipt_asset` (solo GridCraft) | **non si tocca**: vedi «macOS» |
| Elenco delle ricevute | `reviewed_assets` in `crates/core/src/release.rs` | le ricevute Linux stanno in un file nuovo (`crates/core/src/linux_receipts.rs`) e `reviewed_assets` le aggiunge, così `release.rs` (4100 righe) non cresce di altre 36 voci |
| Ripiego sull'ultima release con pacchetto (#105) | `has_package_for`, `reviewed_recipe_on`, `with_package_here` | vale da solo: `reviewed_recipe_on` per Linux riconosce le app con ricevuta |
| Ciclo Linux di un AppImage con il motore nativo | `docs/verification/nuovo-ciclo-89/linux/` (`shift89-appimage.rs`, `run-appimage.sh`, `xwd2png.py`) | si copia e si allarga a tutte le app del perimetro |
| Guest Linux usa e getta (Ubuntu 24.04, Xvfb, xfwm4) | cicli #55, #89 sull'AX42 | se ne fa uno nuovo in `/var/tmp/shift-ax-123-*` |
| Ciclo macOS | `docs/verification/nuovo-ciclo-89/macos/`, `mac-testo-105-104/` | **non lo fa questo lavoro**: va fatto sull'Air a solo testo |
| Apps con ricevute proprie e non solo `SHA256SUMS.txt` (OpenBoard, Zulip, Floorp, `qualified_*`, `reviewed_mac_archive`…) | `reviewed_assets`, `qualified_linux_appimage_recipe`, `qualified_mac_dmg_recipe` | fuori dal lavoro: la regola la seguono già |

## Il perimetro, misurato e non supposto

«Va ancora solo con `SHA256SUMS.txt`» non si legge dal codice a occhio: `pick_asset` ha una trentina di rami specifici e un ramo generico (`parse_asset_name`). Il perimetro si misura con una sonda: per ogni app del catalogo verificata sul sistema, una release inventata (`v9.8.7`, mai vista) con pacchetti dal nome convenzionale e un SHA-256 qualunque. Se `pick_asset` la accetta, l'app accetta una versione senza ricevuta. La sonda vera, con le release di GitHub e una versione inventata col numero di patch aumentato, ha trovato (dopo una correzione sulle versioni a due numeri) 38 app su Linux, per l'AppImage, e 51 su macOS che accettano una versione mai provata: [perimetro.md](../../docs/verification/ricevute-altre-app-123/perimetro.md). Di queste, 18 su Linux (le app con il nome `<app>-<versione>-linux-x86_64.AppImage`, regola generica) entrano in questo lavoro; le altre 20 hanno ciascuna un cancello suo e restano fuori con il motivo scritto. Un test permanente rifà la sonda con nomi inventati, così un'app nuova sulla regola generica fa fallire la suite finché non ha la ricevuta o il motivo scritto (vedi «Test»); non vede i cancelli per app.

## Linux (x64): cosa cambia nel codice

1. `linux_receipt_repo(id) -> Option<&'static str>`: il repository delle app che su Linux x64 installano solo una release con ricevuta per il suo AppImage.
2. `reviewed_linux_receipt_asset(repo, release, asset)`: stesse condizioni di `reviewed_mac_receipt_asset` (non prerelease, versione presente e uguale a quella del tag, nome che finisce per `.AppImage`, risorsa uguale a una ricevuta nome+dimensione+URL del repository+SHA-256).
3. Nel ramo generico di `pick_asset`, su Linux x64, un AppImage di un'app con ricevute è ammesso solo se `reviewed_linux_receipt_asset` lo riconosce. `.deb`, `.rpm`, Arch, Flatpak e tarball della stessa release non cambiano (il launcher su Debian con root sceglie prima il `.deb`: quel pacchetto non è coperto da questo ciclo). Linux arm64 non cambia.
4. `reviewed_recipe_on(…, Linux)` è vero anche per queste app, così #105 ripiega sulla release più recente che ha la ricevuta.
5. Le ricevute: le due ultime release stabili di ogni app del perimetro, `*-linux-x86_64.AppImage`. Il ciclo di ogni app va dalla penultima all'ultima; il log sta in `docs/verification/ricevute-altre-app-123/linux/<app>/cycle.log`. Una ricevuta senza il suo ciclo nello stesso commit non entra.
6. Le app non installano più un AppImage più nuovo della ricevuta più recente finché non ne arriva uno col suo ciclo. Una release nuova senza ricevuta **non blocca gli aggiornamenti**: il controllo offre la più recente che ce l'ha e la finestra dice quale versione più nuova non ha ancora il pacchetto (#105, già in produzione).

Non cambia: la verifica del file contro `SHA256SUMS.txt` o contro il digest del publisher (resta, la ricevuta si aggiunge), `recipe_platform_verified`, il percorso `Flatpak`, `.deb` e `.tar.gz` (le app del perimetro li pubblicano, la ricevuta è per l'AppImage, il pacchetto del ciclo: gli altri formati restano come sono e la PR lo dice).

## macOS: cosa si prepara e cosa no

- **Il codice non cambia.** Mettere le app in `mac_receipt_repo` senza ricevute bloccherebbe l'installazione su Mac di tutte finché l'Air non ha fatto i cicli. Un'app entra in `mac_receipt_repo` solo nel cambio che porta il suo log Mac e le sue ricevute.
- **Si prepara** `docs/verification/ricevute-altre-app-123/mac-da-fare-sull-air.tsv`: per ogni app del perimetro, penultima e ultima release, nome del DMG, dimensione, SHA-256 (digest di GitHub), stato (già coperta da ricevute Mac / da fare sull'Air / fuori e perché).
- **Nella PR** i cicli Mac sono scritti «da fare sull'Air», con il comando e il file di partenza (`nuovo-ciclo-89/macos/run.sh`, `mac-testo-105-104/shift105-cycle.rs`). Nessuna immagine fatta sui Mac entra nel repo.
- Craft Anything (`qualified_mac_dmg_recipe`) e GridCraft (#104) hanno già le ricevute Mac e si elencano come «già fatte». PhotoCraft ha due DMG in `reviewed_assets` ma il suo cancello Mac è quello generico: va nell'elenco dell'Air.

## Le app che restano fuori

Una app che la regola generica accetta e che non entra nel perimetro Linux ha il suo motivo in `linux_receipts::EXEMPT` (id → motivo), letto dal test; oggi contiene solo MaterialCraft (ciclo passato, ricevute trattenute perché è l'app d'esempio dei test del motore e dell'interfaccia). Le app con un cancello proprio (20 su Linux e Ghost Downloader, che la sonda non sa misurare) restano fuori: la guardia non le vede, quindi il motivo e il cancello di ciascuna stanno in `perimetro.md` e nella PR.

## Test

1. **Rifiutata senza ricevuta, accettata con.** Per ogni app con ricevuta: una release `v99.0.0` con un AppImage dal nome giusto, URL del repository e un digest valido non viene scelta (`pick_asset` → `None`); la release di una ricevuta con lo stesso AppImage sì, e l'asset scelto è quello della ricevuta.
2. **Esattezza.** Una ricevuta con nome, dimensione, URL o digest diversi di un carattere non passa; una prerelease con il tag giusto non passa; un `.deb` o un `.tar.gz` della stessa release non sostituisce l'AppImage.
3. **Guardia di catalogo.** Per ogni app del catalogo verificata su Linux x64: se accetta la release inventata `v9.8.7`, deve stare in `EXEMPT` con il motivo; se sta in `EXEMPT` ma la sonda non la trova più sul ramo generico, il test fallisce (l'elenco non si allunga di voci morte).
4. **Ripiego (#105).** Una app con ricevuta e una release più nuova senza ricevuta: `has_package_for` è falso per la nuova e vero per la precedente (già coperto per GridCraft su Mac; qui per Linux).
5. I test esistenti di Windows e macOS restano come sono.

## Fuori da questo lavoro

- Le ricevute Mac e i cicli Mac (Air).
- Windows (le MSI hanno già la regola).
- Intel Mac e Linux arm64: nessuna ricevuta, comportamento invariato (su arm64 il ramo generico accetta ancora `*-linux-aarch64.AppImage`: non c'è un cancello come quello delle MSI).
- Cambiare il modo in cui il launcher legge `SHA256SUMS.txt`.
- Le app Flathub (il ciclo lo fa Flatpak firmato, non un file nostro).

## Rischi

1. **Un'app nuova senza ricevuta sparisce dall'elenco installabile su Linux.** È voluto: dopo la ricevuta più recente non si installa altro senza ciclo; #105 evita che l'aggiornamento resti bloccato. Mitigazione: la nota della finestra e la guardia che fa fallire la suite quando un'app entra nel ramo generico.
2. **Il digest che GitHub mostra non è quello del file.** La ricevuta si compila dal digest dell'API e si **misura sul file scaricato** (`sha256sum`) prima di entrare; il ciclo del motore ricontrolla il file installato.
3. **Un AppImage non si apre nel guest** (GPU, account, rete): il ciclo conta solo se la finestra si apre; se non si apre, l'app resta fuori con il motivo scritto, non con una ricevuta.
4. **Il guest è lento** (tetto di 2 CPU per il gruppo): 19 cicli con download di 40–230 MB. Si fanno in serie, con un solo guest.
