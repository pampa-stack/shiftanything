# Cicli Linux del 29 novembre: 15 app nuove (lavoro figlio di SHIFTANYTHING - MAIN)

## Obiettivo
Portare 15 app del catalogo da «non verificate» a «verificate» su Linux x64, ognuna con un ciclo
vero del motore nativo (`NativeBackend`): installa la versione precedente, apri, aggiorna, apri,
rimuovi. Un'app che fallisce resta non verificata e la PR dice perché.

## Misure di partenza (origin/f/pro-371-next-verification, ebacb4ac)
- `verified-platforms.json`: Linux x64 283 app. Schede desktop non verificate su Linux: 139.
- Di queste, 17 hanno un AppImage x86_64 in almeno 2 release stabili consecutive (letto con `gh api
  repos/<repo>/releases` il 29 novembre). Le altre 122 hanno solo Flatpak/DEB/archivi: il launcher non
  installa DEB senza root né `.tar.gz` fuori dal formato `bin/<app>`, quindi non entrano.
- Escluse: Sunshine (servizio senza finestra, come da lotto beta 0.21), Outline VPN (ultime release
  del 2023, tag misti `windows-v1.8.1`).

## Criteri di finito (per ogni app)
1. Il ciclo gira sul codice della PR: install → open → update → open → remove, con la versione prima e
   dopo letta dal rilevamento del launcher e dal titolo della finestra o dal contenuto mostrato.
2. SHA-256 calcolato con `sha256sum` sul file scaricato e uguale a quello che il launcher usa
   (ricevuta in `release.rs` o digest di GitHub).
3. Una cattura per versione, SOLO della finestra dell'app su Xvfb, letta (il PNG aperto) prima del commit.
4. Dati sintetici dell'utente intatti dopo aggiornamento e rimozione (hash prima/dopo).
5. L'app entra in `verified-platforms.json` nello stesso commit della sua prova. Se il ciclo
   fallisce, non entra e la PR scrive l'errore.
6. Nessuna immagine fatta su Mac. Tag mai pushati. `5985503d…` non è antenato di HEAD prima di ogni push.
7. Alla fine: nuova edizione dell'elenco (`tools/catalogo_remoto.py build`, `catalog-edition.json`
   committato), `catalogo_remoto check` e `funzioni_catalogo verifica` verdi, fmt, clippy
   `-D warnings`, `cargo test --no-fail-fast` di core e native, test di `tools`.

## Fuori scope
Provare le funzioni delle app (chat, OCR, VPN); firmare e pubblicare l'elenco; cambiare i cicli già fatti.
