# Letture dei 5 .pkg sull'Air (regia028)

Il 10 dic 2026 il MAIN ha eseguito sull'Air il lettore della PR (identico sulle
due punte, punta `7f3860f9`) sui 5 pacchetti Mac `.pkg` del mandato, con
`pkgutil --expand-full` in sandbox e gli stessi controlli del launcher
(script di installazione, destinazione in `/Applications`, una sola app,
collegamenti interni). Esiti (`at` in UTC):

| app | asset | sha256 (prime 12) | esito |
| --- | --- | --- | --- |
| everywhere | Everywhere-macOS-arm64-v0.9.0.pkg | 97b7231b545… | ammessa: 1 app notarizzata arm64, team 83M3UPNLH6 |
| background-music | BackgroundMusic-0.5.0.pkg | c7742b48ac2e… | rifiutata: script postinstall, preinstall |
| cardinal | Cardinal-macOS-universal-26.02.pkg | 5f62f020aab3… | rifiutata: installa fuori da /Applications (Cardinal.clap) |
| netbird | netbird_0.85.0_darwin_arm64.pkg | 698eba15ba87… | rifiutata: script postinstall, preinstall |
| opentoonz | OpenToonz.pkg | 6360efbde773… | rifiutata: solo programmi da terminale, nessuna .app |

## Integrazione nel ramo (senza rete)

Solo i dati passati dai controlli ordinari, con le funzioni del repo
(`entry_of`, `offers`, `validate`, formula di `write_report`):

- `docs/verification/standard-installabile/lettura-mac.json`: le 5 voci
  sostituite dalle letture nuove (stessi asset e sha già misurati).
- `apps/shiftanything-tauri-proof/auto-checked-platforms.json`: ricalcolate
  le 5 voci `macos/arm64` (Everywhere voce pulita `MacPkg` con identità e
  team; le altre 4 con la loro regola e il motivo).
- `docs/verification/standard-installabile/esiti.json`: per le 5 righe
  `offered`/nota aggiornati e riepilogo mac ricalcolato
  (con tasto 11 → 12, senza tasto 93 → 92).

Controlli: `controllo_automatico.py check` → dato valido;
`counts` → `macos/arm64` dopo 232 → 233 (+1 Everywhere), altre piattaforme
invariate. Tasto effettivo: la voce Everywhere è senza regola, fresca e con
identità completa, quindi offerta; le altre 4 restano senza tasto col motivo.
`senza-app.json` invariato (l'unica regola nuova è `eseguibile_senza_app` su
OpenToonz che è `desktop`).
