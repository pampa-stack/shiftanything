# Flathub verificati: misura indipendente e verdetti a mano (9 dic 2026)

Mandato Pampa: Installa via flatpak dal remote ufficiale, solo id verificato o
dell'autore. Regola stretta della regia: lo studio #508 è troppo largo
(homepage invece dell'indirizzo del file, Flathub senza verifica, winget con un
installer qualunque); misurare da soli e riportare i propri numeri. Decisione su
[#519](https://github.com/pampa-stack/shiftanything/pull/519): le app web o
server restano senza Installa.

## Misura (fatta da questo lavoro, 9 dic 2026, via API Flathub)

- App bloccate dallo standard su linux/x64 con «nessun pacchetto per questo
  sistema e chip» (da `docs/verification/standard-installabile/esiti.json`):
  **198** (lo studio diceva 198: il conteggio coincide, la classificazione no).
- Id Flathub totali in `api/v2/appstream`: **3431**.
- Candidati stesso-nome/indizio tra le 198 bloccate: 86 app, 311 id da leggere.
- Letto `flathub::verification::verified` + URL del progetto per ogni candidato.

## Esito: 1 app (verificata Flathub E stesso progetto della scheda, non server)

| App | Id Flathub | Verificata | Stesso progetto (prova) |
|---|---|---|---|
| speech-note | `net.mkiol.SpeechNote` | si (sito mkiol.net) | si (homepage `github.com/mkiol/dsnote` = repo scheda) |

## Escluse

- `org.jellyfin.JellyfinServer` (jellyfin): verificato e stesso progetto, ma è
  un server: decisione di Pampa, le app web o server restano senza Installa.
  Motivo scritto in `tools/flathub_verificati.json` (`escluse`) e pinato dal
  test `test_server_restano_senza_installa`.
- 3 «per nome» dello studio, tutti altri programmi: `net.danigm.loop` (loop
  machine audio GNOME, non il window manager di MrKai77), `at.ssh_mitm.server`
  (SSH-MITM, non Nextcloud), `ar.com.pilas_engine.App` (motore videogiochi,
  non SimpleLogin).
- 4 certe ma non verificate Flathub (stesso progetto, verifica assente):
  ghidra, github-desktop, signal-desktop, tigervnc.
- 1 verificata ma altro programma: `com.nextcloud.desktopclient.nextcloud`
  (client desktop, verificato via nextcloud.com; la scheda è il server
  self-hosted con repo nextcloud/server).

## Cosa sblocca

Solo `tools/flathub_verificati.json` (`verificati`: il solo id di speech-note).
Lo standard accetta la firma Flathub al posto dello hash solo per questa
(`evaluate_flathub`, `entry_of`, `validate`, `counts`): linux/x64 dopo
364 -> 365. Ciclo live in [ciclo-speech-note](ciclo-speech-note/README.md).
