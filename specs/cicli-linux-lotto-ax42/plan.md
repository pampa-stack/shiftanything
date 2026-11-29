# Piano

## Pezzo → repo che lo fa già
| Pezzo | Dove è già | Note |
|---|---|---|
| Ciclo con `NativeBackend` che legge le release da JSON salvati e cerca file veri | `docs/verification/nuovo-ciclo-89/linux/shift89-appimage.rs`, `origin/f/cicli-linux-lotto-29nov:…/strumento/lotto-appimage.rs` | si copia; per i DEB il backend è `NativeBackend::new` (non il profilo isolato, che non guarda dpkg) in un guest usa e getta, con regola polkit che dà `pkexec` all'utente QA |
| Guest Ubuntu 24.04 con KVM, Xvfb, xfwm4 | `/var/tmp/shift-batch230-guest.*/` (qemu-root, immagine cloud con firma Canonical), `docs/verification/umi-ocr-linux-11/README.md#riproduzione` | copia di `qemu-root` e dell'immagine in `/var/tmp/shift-ax-lin-*`, overlay qcow2, 2 vCPU (tetto cgroup), chiave SSH nuova |
| Cancello per pacchetto con ricevuta (nome, URL, dimensione, SHA-256, tag) | `release::qualified_linux_appimage_asset` + `reviewed_assets` (AppImage), `pending::umi_ocr_asset` (tar.xz) | modulo nuovo `crates/core/src/linux_deb.rs`, per non toccare le righe del ramo VPS1 in `release.rs` |
| Installazione e rimozione di un DEB con apt | `install::linux::install_command(Deb)`, `as_root`/`pkexec` | già c'è; mai provata con `NativeBackend` su un'app di terzi |
| Rilevamento di un DEB installato | `detect::linux` (`dpkg-query -W`), `packages::candidate_names` | il nome del pacchetto Debian non coincide con l'id (`clash-verge`, `vibe`, `chainner`): tabella dei nomi in `linux_deb.rs`, letta da `candidate_names` |
| Voce di menu dopo l'installazione | la scrive il DEB stesso (`/usr/share/applications`) | l'app Tauri non la tocca |
| Elenco firmato | `tools/catalogo_remoto.py build/check` | solo build |

## Cosa cambia nel codice (una cosa per app, un commit per app)
1. `linux_deb.rs`: `LINUX_DEB_APPS` (id → nome del pacchetto Debian), ricevute `(repo, tag, nome, byte, sha256)` per
   le due release, `linux_deb_asset(release, asset)` (tag `v<versione>`, nome esatto, URL canonico, dimensione e hash
   uguali alla ricevuta, release stabile), `linux_deb_lot(stems)`.
2. `platform.rs`: `pick_asset` sceglie il DEB solo per Linux x64 e se `kinds` contiene `Deb`; `recipe_platform_verified`
   risponde `true` per Linux x64 e **lascia la logica di prima** per gli altri sistemi (la critica del lotto VPS1 ha
   mostrato che aggiungere un'app a una lista di ricette fa tornare `false` su Mac e Windows). Prima e dopo: matrice
   `recipe_platform_verified` × `pick_asset` su 591 schede e 6 piattaforme, confrontata riga per riga: cambiano solo le
   celle Linux x64 delle app del lotto.
3. `release.rs` (una riga): `release_from_value` prende l'hash dalla ricevuta del modulo nuovo.
4. App senza ricetta (chaiNNer, Input Remapper, Rescuezilla): costante `CraftApp` in `curated.rs` e riga in
   `COMMUNITY_RECIPES`, come ha fatto il lotto VPS1 per Nimbalyst; i conteggi dei test si aggiornano.
5. `verified-platforms.json`: l'app entra nel commit della sua prova.

## Ambiente e ciclo
Guest QEMU/KVM Ubuntu 24.04 (`/var/tmp/shift-ax-lin-*`), utente `qa` con `pkexec` consentito da una regola polkit
solo nel guest. Il motore (`cargo build`, target dentro il worktree) gira sull'host; il binario di prova e il suo
profilo vanno nel guest. Fasi: `install` (versione vecchia) → `open-old` (Xvfb + xfwm4, cattura della sola finestra
con `xwd -id`, letta) → dati sintetici dell'utente con hash → `update` → `open-new` → `remove`; rete aperta solo durante
`apt-get`. Per ogni fase: versione rilevata dal launcher = attesa; SHA-256 del DEB scaricato dal launcher = `sha256sum`
fatto a parte = digest GitHub = ricevuta.

## Ordine
1. Pilota: Clash Verge Rev (DEB piccolo di dipendenze note). Cosa rompe l'ambiente, poi le altre una alla volta.
2. Vibe, PDFsam Basic, chaiNNer, Input Remapper, Rescuezilla. Dopo 2 tentativi falliti sulla stessa strada l'app resta
   non verificata con il log.
3. Fine: `catalogo_remoto build`, controlli, merge del ramo base, PR.

## Tetti
Disco: sotto 10 GB per app, pulizia dopo ognuna. RAM: un'app alla volta (guest 6 GiB). Tempo: 600 s per passo.
Rapporto a MAIN ogni 5 app chiuse; ne servono solo 6, quindi un rapporto alla fine e uno se qualcosa blocca.
