# Digest del DMG Mac di Handy e draw.io (#164)

Ticket: pampa-stack/shiftanything#164, nato dal rapporto di #163 (#123). Base: `f/pro-371-next-verification` (6f6ec5c4).

## Problema

Su macOS `pick_asset` manda Handy e draw.io al ramo generico (`parse_asset_name`). Quel ramo legge `<stem>-<versione>-macos-<universal|arm64|aarch64>.dmg` e, per Handy, non chiede nessun digest; per draw.io chiede un SHA-256 «qualunque» di 64 cifre esadecimali sul file. Una release inventata con il nome giusto e un digest a caso viene scelta. La guardia di #163 (`mac_receipts::EXEMPT`) le ha trovate e le ha lasciate scritte come eccezione.

Misurato prima della correzione (test `handy_and_drawio_take_a_mac_disk_image_only_with_its_receipt`): `handy-9.8.7-macos-universal.dmg` con digest `cccc…` viene scelto.

## Cosa pubblicano davvero i due repository (letto con `gh release view`, 30 novembre 2026)

| Repository | Ultima release | DMG | `SHA256SUMS.txt` | Digest di GitHub |
|---|---|---|---|---|
| cjpais/Handy | v0.10.2 | `Handy_0.10.2_aarch64.dmg`, `Handy_0.10.2_x64.dmg` | no | assente (`null`) |
| jgraph/drawio-desktop | v32.7.4 | `draw.io-arm64-32.7.4.dmg`, `draw.io-x64-…`, `draw.io-universal-…` (più `Files-SHA256-Hashes.txt`, elenco proprio del publisher) | no | assente (`null`) |

I nomi generici che la regola leggeva (`handy-<v>-macos-universal.dmg`, `draw.io-<v>-macos-<arm64|universal>.dmg`, il nome che la guardia costruiva con lo stem `draw.io`) non esistono in nessuno dei due. L'unico digest che il launcher conosce oggi di questi DMG è quello delle ricevute di `reviewed_assets` (`Handy_0.10.2_aarch64.dmg`, `draw.io-arm64-32.6.10.dmg`, `draw.io-arm64-32.7.4.dmg`).

## Regola

Il DMG Mac di Handy e draw.io si sceglie solo se **nome, dimensione e SHA-256** coincidono con una ricevuta di `reviewed_assets` (la stessa funzione `reviewed_mac_receipt_asset` di GridCraft e delle app di #123). Il ramo «`SHA256SUMS.txt` della release» del ticket non si applica: nessuno dei due repository lo pubblica, e `pick_asset` non vede il contenuto di un manifesto (lo scarica l'installazione dopo la scelta), quindi non potrebbe confrontare il digest con una sua riga. Se uno dei due ne pubblicherà uno, il confronto richiede un cambio di forma di `Release`, che è un'altra PR; **limite noto**: da quel giorno il DMG di una release con manifesto ma senza ricevuta resta non scelto finché non entra la ricevuta. (`Files-SHA256-Hashes.txt` di draw.io non è `SHA256SUMS.txt`: `sums_asset` non lo legge.)

Conseguenze, volute:
- una release nuova senza ricevuta non si installa; il controllo offre la più recente che ce l'ha e dice quale versione più nuova non ha il pacchetto (#105: `reviewed_recipe_on` per Mac include `mac_receipt_repo`);
- le due app escono da `mac_receipts::EXEMPT`: la correzione lo permette, perché la guardia (`no_app_verified_on_macos_takes_a_never_cycled_disk_image_without_a_reason`) non le vede più prendere un DMG mai provato;
- Mac Intel: invariato. Le ricevute sono del solo DMG Apple Silicon e `receipted_package` non guardava l'architettura (la critica ha trovato che draw.io su Intel avrebbe preso il DMG arm64: Handy era già escluso da `recipe_platform_verified`); ora per queste due app un Mac non Apple Silicon non sceglie nulla, test incluso.

## Non cambia

Linux e Windows di Handy e draw.io (AppImage e MSI hanno già il loro cancello e le ricevute), gli altri 34 cancelli di terzi, i cicli Mac (l'Air non si usa qui).

## Test

1. Rosso oggi, verde dopo: release inventata `v9.8.7`, tre nomi per app (generico, generico con altra architettura, nome vero del publisher), digest a caso e digest assente → mai scelta.
2. Le release con ricevuta (Handy v0.10.2, draw.io v32.7.4) si scelgono ancora; con lo stesso nome e un digest diverso o una dimensione diversa di un byte non si scelgono.
3. La guardia `mac_receipts` resta verde senza le due voci in `EXEMPT` (se una tornasse a prendere un DMG mai provato, fallirebbe).
4. Fixture di `curated.rs` (`handy_recipe_pins_exact_official_asset…`): ora porta la dimensione, come ogni release vera di GitHub; prima la regola non la guardava.
