# Piano #161

## Pezzo → repo che lo fa già

| Pezzo | Dove è già | Cosa si fa qui |
|---|---|---|
| «Copia gestita altrove»: nessun Aggiorna, motivo detto | `Installed.externally_managed`, `status::status`, `install::managed_elsewhere_with` (Flatpak di repository, Arch non della release, NAPS2) | si riusa il canale; il ramo `Deb`/`Rpm` con `left_alone` si aggiunge a `managed_elsewhere_with` |
| Registro di ciò che il launcher ha installato | `Manifest` (`apps`, `releases` per le MSI di Windows: registro + stesso pacchetto + stessi numeri) | mappa gemella `system_packages`, stesso punto di scrittura (coda di `run_install` in `backend.rs`) |
| Lettura di dpkg e proprietà del file | `packages::parse_dpkg`, `owned_by_dpkg` | invariati; si aggiunge la vista di apt |
| Nome e versione di un pacchetto appena messo | `Host::registered` (`backend.rs`) | si riusa per scrivere il registro |
| Pacchetti Arch non della release | `is_release_arch_package`, `pacman_update_hint` | si riusa: solo test |
| RPM di repository | nessuno | limite dichiarato (spec) |
| Righe tradotte e nome accessibile | `tl!`, `fmt`, `*.tsv` (`complete_menus`), `widget_info` | righe nuove in ogni catalogo completo |
| Inventario per agenti | `InventoryEntry`, `automation_snapshot` (`ui-egui`), `validate_state` | campo `left_alone`, `can_remove` |
| Guest Ubuntu 24.04 senza root | memoria `ax42-guest-qemu-ricetta`, cicli `docs/verification/cicli-linux-lotto-ax42` | un guest nuovo `/var/tmp/shift-ax-161-*`, stessa ricetta |
| Cattura della sola finestra da Xvfb | `docs/verification/cicli-linux-lotto-ax42` (`xwd2png.py`, `media-provenance.json`) | stessi strumenti |

## Passi
1. Spec, piano, critica (sessione nuova, sola lettura) con i due casi di MAIN: registro prima di madison; indice assente.
2. `core`: `LeftAlone`, campo in `Installed`, `InventoryEntry.left_alone`.
3. `native`: `packages::decide_origin` (pura) + parser di `madison` e `policy`; `Snapshot` con la vista di apt; `Manifest.system_packages`; scrittura/cancellazione del registro; `managed_elsewhere_with`; test rossi prima.
4. `ui-egui`: riga col motivo (scheda e pagina), righe nei `*.tsv`, inventario per agenti.
5. Guest Ubuntu 24.04: `input-remapper` 2.0.1-1 di sistema + DEB di terzi 2.2.1 finto/vero; il motore nativo dentro il guest dice «non lo aggiorno» e perché; cattura della sola finestra, letta; `media-provenance.json`.
6. Unire la base, rilanciare generatori e controlli, PR, rapporto.
