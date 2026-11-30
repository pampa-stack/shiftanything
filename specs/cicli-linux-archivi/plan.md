# Piano

## Pezzo → repo che lo fa già
| Pezzo | Dove è già (URL, stelle, ultimo commit, licenza) | Uso |
|---|---|---|
| Disposizione d'archivio, installa/aggiorna/rimuovi con dati dell'utente | `crates/native/src/install/archive_tree.rs`, `pending::ArchiveLayout` (PR #88, questo repo) | si riusa; si aggiunge solo la lettura `.tar.gz` |
| Lettura gzip e tar | crate `flate2` e `tar` (già dipendenze di `native`: `flate2` 1.x, `tar` 0.4; MIT/Apache-2.0) | nessuna dipendenza nuova |
| Ricevute per versione, cancello, `release_tag_version` | `pending::reviewed`, `release.rs` (#104, #88) | stesso schema in un modulo nuovo `archivi_linux` |
| Ciclo con NativeBackend, cattura della sola finestra, Docker Ubuntu 24.04 + Xvfb | `docs/verification/cicli-linux-lotto-29nov/strumento/*` (ramo #139) e `umi-ocr-linux-11/{run.sh,verify.rs}` | copiati in `docs/verification/cicli-linux-archivi/strumento`, generalizzati a un archivio |
| Elenco firmato | `tools/catalogo_remoto.py build/check` | solo `build`, senza firma |
| Aperture di Xvfb/xfwm4/xwd/ImageMagick | pacchetti Ubuntu (GPL/MIT, solo strumenti di prova, nessun file nel repo) | uso, nessuna copia |

Nessun repo nuovo da integrare: il codice nostro è colla.

## Architettura (ganci minimi nei file condivisi)
- `crates/core/src/archivi_linux.rs` (nuovo): `ArchiveRecipe { id, repo, layout: ArchiveLayout, icon, categories, wm_class, programs }`,
  elenco `RECIPES`, ricevute `(id, tag, nome, byte, sha256)`, `recipe(stems)`, `recipe_of(id, repo)`, `asset_matches`,
  `add_digests`, `layout(id)`. `ArchiveLayout` di `pending.rs` non cambia.
- Ganci nel core: `pending::archive_layout` cerca anche in `archivi_linux`; `platform::pick_asset` e `recipe_platform_verified`
  (solo Linux x64, le altre piattaforme come prima); `release::release_from_value` mette il digest della ricevuta (GitHub non ne pubblica per questi file).
- `crates/native/src/install/archivi_gz.rs` (nuovo): decodifica `.tar.gz` con `flate2` verso `archive_tree::unpack_entries`
  (stessi limiti: 50.000 voci, 2 GiB, solo file, cartelle e link a nomi fratelli), controllo dei programmi richiesti, icona.
- Ganci nel native: cancello di `install_at_with_profile`, ramo `TarGz` con disposizione in install/remove/detect.
- Il record dell'app è `PackageKind::TarGz`; i `.tar.gz` col formato `bin/<app>` restano sul percorso di prima (decide `archivi_linux::recipe_of`).

## Ordine
1. Pilota: Filee (Avalonia, 146 MB, dati in `data/` per il marcatore `filee.portable`). Scopre cosa rompe ambiente e codice.
2. Poi TaskExplorer, OpenRefine, textgen, Cardinal, eSearch; una alla volta: download delle 2 release, hash con `sha256sum`,
   disposizione, ricevute, ciclo, PNG letto, commit + push, pulizia.
3. Poi le tre riprove: Sonic Visualiser (`--appimage-extract-and-run` se il launcher lo ha già), Nimbalyst (timeout lungo), AnythingLLM (log).
4. Alla fine: matrice prima/dopo, edizione dell'elenco, controlli, merge del ramo base, PR.

## Tetti
Disco sotto 15 GB, pulizia dopo ogni app. 1 app alla volta. 600 s per passo del ciclo (1800 s per download oltre 500 MB).
Dopo 2 tentativi falliti sulla stessa strada l'app resta non verificata, con il log. Rapporto alla regia ogni 3 app.
