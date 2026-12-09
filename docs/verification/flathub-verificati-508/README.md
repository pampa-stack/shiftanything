# Flathub verificati: misura indipendente e verdetti a mano (9 dic 2026)

Mandato Pampa: Installa via flatpak dal remote ufficiale, solo id verificato o
dell'autore. Regola stretta della regia: lo studio #508 e troppo largo
(homepage invece dell'indirizzo del file, Flathub senza verifica, winget con un
installer qualunque); misurare da soli e riportare i propri numeri.

## Misura (fatta da questo lavoro, 9 dic 2026, via API Flathub)

- App bloccate dallo standard su linux/x64 con «nessun pacchetto per questo
  sistema e chip» (da `docs/verification/standard-installabile/esiti.json`):
  **198** (lo studio diceva 198: il conteggio coincide, la classificazione no).
- Id Flathub totali in `api/v2/appstream`: **3431**.
- Candidati stesso-nome/indizio tra le 198 bloccate: 86 app, 311 id da leggere.
- Letto `flathub::verification::verified` + URL del progetto per ogni candidato.

## Esito: 2 app (verificate Flathub E stesso progetto della scheda)

| App | Id Flathub | Verificata | Stesso progetto (prova) |
|---|---|---|---|
| jellyfin | `org.jellyfin.JellyfinServer` | si (sito jellyfin.org) | si (vcs `github.com/jellyfin/jellyfin` = repo scheda) |
| speech-note | `net.mkiol.SpeechNote` | si (sito mkiol.net) | si (homepage `github.com/mkiol/dsnote` = repo scheda) |

## Respinte a mano (una per una)

- 3 «per nome» dello studio, tutte altri programmi: `net.danigm.loop` (loop
  machine audio GNOME, non il window manager di MrKai77), `at.ssh_mitm.server`
  (SSH-MITM, non Nextcloud), `ar.com.pilas_engine.App` (motore videogiochi,
  non SimpleLogin).
- 4 «certe» ma NON verificate Flathub (stesso progetto, verifica assente):
  ghidra, github-desktop, signal-desktop, tigervnc.
- 1 verificata ma altro programma: `com.nextcloud.desktopclient.nextcloud`
  (client desktop, verificato via nextcloud.com; la scheda e il server
  self-hosted con repo nextcloud/server).

## Cosa sblocca

Solo `tools/flathub_verificati.json` (`verificati`: i 2 id sopra). Lo standard
accetta la firma Flathub al posto dello hash solo per queste (`evaluate_flathub`,
`entry_of`, `validate`, `counts`): linux/x64 dopo = prima + 2.
