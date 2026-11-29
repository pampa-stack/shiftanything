# Issue #105 e #104: aggiornamento su Mac senza pacchetto e ricevute di GridCraft

Prove del 29 novembre 2026 sul MacBook Air (macOS 26.6.2, Apple Silicon), solo a testo: nessuna cattura dello schermo dei Mac entra nel repo.

## Cosa cambia

- **#105.** Quando l'ultima release stabile non ha un pacchetto che il launcher prende su questo sistema, il controllo degli aggiornamenti offre la release più recente che ce l'ha (`with_package_here` in `crates/native/src/backend.rs`, `stand_in_with_package` in `crates/core/src/release.rs`). La release offerta porta il segno `newer_without_package` con la versione più nuova saltata. La scheda dell'app Tauri lo scrive sotto il pulsante («La 2026.11.12 non ha ancora un pacchetto verificato per macOS: qui la più recente è la 2026.11.11.»), l'interfaccia egui, per una copia installata, mette la versione saltata nella nota accanto alla versione con il suggerimento «{latest} has no verified package for this system yet.» (tradotto nei 14 cataloghi completi e in italiano), l'automazione la espone nel campo `newer_without_package` dell'inventario. Vale solo per il canale e la traccia stabili, non per Flathub, e solo per una copia già installata o per un'app con una ricetta rivista per quel sistema (`reviewed_recipe_on`: ricevuta per versione o pacchetto qualificato), perché gran parte del catalogo non ha mai avuto pacchetti per tutti i sistemi. La lista delle versioni è quella salvata se ha meno di un'ora (`VERSIONS_FRESH`), altrimenti si chiede a GitHub, e se GitHub non risponde vale la lista salvata anche se vecchia; una ricerca andata a vuoto non si ripete per un'ora, salvo controllo premuto.
- **#104.** Regola scritta in [docs/install-sources.md](../../install-sources.md): per le app controllate con `SHA256SUMS.txt`, una versione si installa su un sistema solo con una ricevuta del suo pacchetto (nome, dimensione, SHA-256), aggiunta nella stessa modifica che registra il suo ciclo su quel sistema. GridCraft su macOS la segue (`mac_receipt_repo`, `reviewed_mac_receipt_asset`): ricevute dei DMG 0.19.1 e 0.20.0 dai cicli di #89 ([github-digests.tsv](../nuovo-ciclo-89/github-digests.tsv)). Una GridCraft 0.21.0 senza ricevuta su Mac non si installa e, grazie a #105, l'aggiornamento resta alla 0.20.0 dicendo perché. Le altre app che su macOS e Linux vanno ancora solo con `SHA256SUMS.txt` passano alla regola una alla volta.

## Ciclo dal vivo sull'Air

Codice: commit `2ddc9b00` per OpenClaw (rifatto dopo la revisione, alle 16:51), `df57b5a0` per GridCraft (le ricevute non sono cambiate dopo). Strumento: [shift105-cycle.rs](shift105-cycle.rs) e [run.sh](run.sh), copiati da quelli di #89 ([nuovo-ciclo-89/macos](../nuovo-ciclo-89/macos)) con tre differenze: la cartella di prova è una sola (`~/shift-105-104/proof`), l'aggiornamento si fa sempre con un controllo normale (`CheckForUpdates`, nessuna versione scelta) e scrive la riga `OFFERED`, e al posto della cattura lo script scrive i processi avviati dal bundle e la versione del bundle aperto. Profilo usa e getta, stessa lista delle due versioni ufficiali messa nella cache del profilo come in #89; la release più recente arriva dal vivo (GitHub o feed).

| App | Passi | Esito |
|---|---|---|
| OpenClaw | 2026.11.10 → controllo normale → 2026.11.11 | GitHub dice che la più recente è la 2026.11.12, solo Linux. Il controllo offre `v2026.11.11 newer_without_package=Some("2026.11.12")` e l'aggiornamento la installa: DMG di 249.192.004 byte con SHA-256 `7760af34…`, firma Developer ID `FWJYW4S8P8`, notarizzata, aperta (versione 2026.11.11 durante l'apertura), rimossa. [Log](openclaw/cycle.log) |
| GridCraft | 0.19.1 → controllo normale → 0.20.0 | Con le ricevute Mac nuove: `v0.20.0 newer_without_package=None`, DMG di 104.461.070 byte con SHA-256 `219bb77c…`, firma `DJ6XS33FX8`, notarizzata, aperta, rimossa. [Log](gridcraft/cycle.log) |

Prima della correzione, lo stesso aggiornamento di OpenClaw si poteva fare solo scegliendo la versione (`SHIFT89_PIN_UPDATE=1` nella #89).

## Test

- `a_latest_release_without_a_package_here_gives_way_to_the_newest_one_with_one` (motore) e `gridcraft_on_macos_installs_only_a_version_with_a_receipt` (core) falliscono senza la correzione: [log sull'Air](test-without-fix.log), con la correzione tolta solo in una copia usa e getta.
- `a_stand_in_is_the_newest_older_stable_release_with_a_package` (core): mai una release più nuova né una beta senza le pre-release.
- `a_stand_in_is_sought_only_where_it_can_help_and_not_again_after_nothing_was_found` (motore): nessuna richiesta per un'app senza copia né ricetta rivista (PhotoCraft su Mac), una sola per OpenClaw quando la lista non ha niente, di nuovo solo con il controllo premuto.
- La frase della scheda Tauri, letta da `frontend/native.js` con Node in 5 casi (aggiornamento, già alla più recente, gestione spenta, non installata, release normale): [stand-in-note.log](stand-in-note.log), script [stand-in-note.mjs](stand-in-note.mjs).
- Controlli sull'Air sul commit `2ddc9b00`: [checks-air.log](checks-air.log). `cargo fmt --check` e clippy `-D warnings` di core, native, ui-egui e app Tauri: verdi. `cargo test --no-fail-fast`: core, native e app Tauri verdi; ui-egui ha 1 test rosso, `german_switches_persists_and_keeps_install_actions` («ka Grid VectorCraft: the menu left the window»), rosso allo stesso modo sul ramo base `f/pro-371-next-verification` (ebacb4ac) sull'Air.

## Revisione

Revisione di Claude a contesto pulito, in sola lettura, sul diff fino a `63df32a6`: 4 punti, corretti tutti. (1) Il ripiego chiedeva la lista delle versioni per ogni app senza pacchetto qui, perché `recipe_platform_verified` vale per tutte le app non elencate: ora solo per copie installate e ricette riviste, e una ricerca a vuoto aspetta un'ora. (2) La frase Tauri poteva nominare la versione installata invece di quella offerta quando la gestione è spenta. (3) egui riusava il suggerimento «can't install it over this copy». (4) Con GitHub irraggiungibile e lista salvata più vecchia di un'ora l'aggiornamento offerto spariva: ora vale la lista salvata.

## Cosa non è provato

- Il testo della finestra sull'Air: `orca computer` non è installato lì e osascript via ssh non ha l'accessibilità. La frase è provata con Node sul codice della scheda e il dato con il ciclo del motore.
- Una GridCraft più nuova senza ricevuta dal vivo: oggi la più recente è la 0.20.0, che ha la ricevuta. Il caso è coperto dal test.
- All'avvio, prima del primo controllo, la scheda usa ancora la release salvata dall'ultima volta (senza il segno) finché il controllo non risponde.
- Intel Mac, Windows e Linux dal vivo: su Windows le app con MSI seguono già la regola; il ripiego di #105 vale su ogni sistema ma è provato dal vivo solo su Mac.
