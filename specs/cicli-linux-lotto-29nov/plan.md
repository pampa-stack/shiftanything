# Piano

## Pezzo → repo che lo fa già
| Pezzo | Dove è già | Note |
|---|---|---|
| Ciclo AppImage con NativeBackend | `docs/verification/nuovo-ciclo-89/linux/{shift89-appimage.rs,run-appimage.sh,xwd2png.py}` (PR #102) | si copia, si generalizza l'elenco app e si cattura solo la finestra |
| Cancello AppImage con ricevute | `release::qualified_linux_appimage_recipe/asset` + `reviewed_assets` | una riga di ricetta e le ricevute per app |
| Guest Ubuntu 24.04 con Xvfb+xfwm4 | `pro-371-beta-021-lot/umi-ocr/Dockerfile.base` (contenitore Docker, nessuna rete di default) | su VPS1 senza modificare il sistema |
| Elenco firmato | `tools/catalogo_remoto.py build/check` | solo build, niente firma |

## Ambiente
Contenitore Docker Ubuntu 24.04 (`ubuntu:24.04` già sul disco) con Xvfb, xfwm4, x11-utils, xdotool,
python3-pil e le librerie Electron/GTK, utente senza privilegi. Il worktree è montato dentro: download,
profili e `target/` stanno lì. Fase di download con rete, aperture con `--network none`. Il motore
nativo (`cargo build`) gira sul sistema host con `target/` nel worktree.

## Ordine
1. Pilota su 1 app piccola (LocalAI, 137 MB) per scoprire cosa rompe l'ambiente.
2. Le altre, una alla volta: scarica le due release (hash dal file), ricevute, ricetta, ciclo, PNG letto,
   commit + push, pulizia di profilo e download.
3. Alla fine: edizione dell'elenco, controlli, merge del ramo base, PR.

## Tetti
Disco: sotto 10 GB in uso, pulizia dopo ogni app. RAM: un'app alla volta. Tempo per ciclo: 600 s per passo.
Dopo 2 tentativi falliti sulla stessa strada l'app resta non verificata, con il log.
