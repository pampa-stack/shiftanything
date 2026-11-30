# Verifica app Linux x64 — 30 novembre (metà A–L)

Divisione (Regia, 30 nov 19:1x UTC): questa macchina fa solo le app con nome da A a L (numeri/simboli inclusi); da M a Z le fa l'AX42 (worktree verifiche-linux-ax42). Nessuna app A–L già fatta dall'AX42 trovata (nessun ramo/rapporto verifiche-linux-ax42 su origin). Windows fuori scope.

## Numeri

- App A–L nel catalogo bundled (`crates/core/catalog.toml`, = origin/main 218f2493): 10
- Controllo automatico (#208: link vivo, SHA256 = SHA256SUMS.txt, formato con ricetta provata, ELF x86-64): **ok 10/10, fallite 0**
- Prove complete a campione (installa/apri/rimuovi in ambiente usa-e-getta, mai sul sistema): **3/3 ok** — 1 per formato provato (AppImage, tar.gz, deb)
- «Verificata» solo per le 3 provate; le altre 7 sono «Installabile» (controllo automatico), mai segnate verificate senza prova (regola Pampa 30 nov).
- Correzioni al catalogo: nessuna (nessun link morto, hash cambiato o versione da aggiornare).
- Disco: download in /mnt/dati/tmp cancellati dopo ogni app; /mnt/dati al 71% a fine lavoro (soglia 85% mai avvicinata).

## Tabella

| App | Versione | Formato primario | Esito | Causa / prova |
|---|---|---|---|---|
| AniCraft | v0.3.0 | AppImage | provata | provata (AppImage: installa in dir usa-e-getta, apre sotto Xvfb, rimossa) |
| CADCraft | v0.21.0 | AppImage | provata | provata (tar.gz: estratto, apre sotto Xvfb, rimosso) |
| Craft Anything | v0.6.1 | AppImage | ok (installabile) | hash SHA256 uguale a SHA256SUMS.txt, ELF x86-64, link vivo; altri formati linux-x86_64 presenti: AppImage, deb, flatpak, pkg.tar.zst, rpm, tar.gz |
| DeckCraft | v0.20.0 | AppImage | provata | provata (deb amd64: dpkg-deb -x, apre sotto Xvfb, rimosso) |
| DesignCraft | v0.22.0 | AppImage | ok (installabile) | hash SHA256 uguale a SHA256SUMS.txt, ELF x86-64, link vivo; altri formati linux-x86_64 presenti: AppImage, deb, flatpak, pkg.tar.zst, rpm, tar.gz |
| EffectCraft | v0.26.0 | AppImage | ok (installabile) | hash SHA256 uguale a SHA256SUMS.txt, ELF x86-64, link vivo; altri formati linux-x86_64 presenti: AppImage, deb, flatpak, pkg.tar.zst, rpm, tar.gz |
| FigCraft | v0.19.0 | AppImage | ok (installabile) | hash SHA256 uguale a SHA256SUMS.txt, ELF x86-64, link vivo; altri formati linux-x86_64 presenti: AppImage, deb, flatpak, pkg.tar.zst, rpm, tar.gz |
| FilmCraft | v0.21.0 | AppImage | ok (installabile) | hash SHA256 uguale a SHA256SUMS.txt, ELF x86-64, link vivo; altri formati linux-x86_64 presenti: AppImage, deb, flatpak, pkg.tar.zst, rpm, tar.gz |
| GridCraft | v0.20.0 | AppImage | ok (installabile) | hash SHA256 uguale a SHA256SUMS.txt, ELF x86-64, link vivo; altri formati linux-x86_64 presenti: AppImage, deb, flatpak, pkg.tar.zst, rpm, tar.gz |
| LightCraft | v0.22.0 | AppImage | ok (installabile) | hash SHA256 uguale a SHA256SUMS.txt, ELF x86-64, link vivo; altri formati linux-x86_64 presenti: AppImage, deb, flatpak, pkg.tar.zst, rpm, tar.gz |

## Come

- Script: `tools/verifica_linux.py` (equivalente al controllo #208; il ramo `lorenzotalamucci0-stack/installa-controllo-208` non è su questo remote, quindi controllo rifatto qui senza toccare codice di #208). Per ogni app: ultima release GitHub, asset `linux-x86_64` primario come lo sceglie `crates/core/src/platform.rs` (AppImage, poi tar.gz), download con hash in streaming, confronto con `SHA256SUMS.txt`, header ELF x86-64.
- Prove complete: AppImage AniCraft 0.3.0, tar.gz CADCraft 0.21.0, deb DeckCraft 0.20.0 (Architecture: amd64) — installati solo in `/mnt/dati/tmp/prova-campione`, aperti sotto Xvfb (vivi dopo 6 s), poi rimossi; cartella cancellata.
- Test: `cargo test -p artcraft-launcher-core` → 101 passed, 0 failed (1 ignored).

## Resta

- Metà M–Z: AX42. Flatpak/rpm/pkg.tar.zst presenti in ogni release ma senza ricetta provata del launcher: non contati come installabili.
