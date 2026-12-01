# Windows x64: terzo lotto AX42, da 88 a 98 app verificate (in corso)

Prove nella VM Windows 11 x64 dell'AX42, la stessa dei lotti
precedenti (#145, AX42-2). Metodo invariato: ciclo vero
installa → apri → aggiorna → riapri → rimuovi con ricevuta
(nome, byte, SHA-256), due catture della sola finestra lette
prima del commit, voce in `verified-platforms.json` solo per i
cicli passati. Niente strumenti nuovi: `strumenti/` è la copia
del lotto 2 con `apps-ax42.json` di questo lotto.

Vincolo di precedenza (MAIN, 30 novembre 2026): finché la VM
serve alla build e alle prove della 0.23, nessun job al relay
e nessun tocco a `C:\sq`. La fase 1 è stata chiusa fuori dalla
VM; sonde (tranne Sniffnet), build e cicli partono a «VM libera».

## Stato: 6 app passate, +6 (94)

Nightingale (89), MarkFlowy (90), DBX (91), GeoLibre (92),
Wealthfolio (93) e ownCloud (94) verificate il 1° dicembre 2026.
Sniffnet, GitHub Desktop e ILSpy scartate in sonda/ciclo con log
e motivo (vedi sotto e `candidate-fase1.tsv`). Riserve rimaste:
nessuna pronta; serve nuova scansione se un'altra scelta cade.

## Le 10 scelte

Criterio dei lotti 1–2: app desktop vera, un solo MSI x64 in due
release stabili di fila, tag leggibile dal motore, licenza letta
nel file della repo (mai sorgente GPL/LGPL/AGPL), pacchetto
scaricato sull'host con SHA-256 uguale al digest che GitHub
pubblica. Scarti con motivo in [candidate-fase1.tsv](candidate-fase1.tsv).

| App | Release | MSI x64 (ricevuta) | Stato |
|---|---|---|---|
| Nightingale (nuova) | v1.4.0 → v1.4.1 | `Nightingale_<v>_x64_en-US.msi` | ✅ ciclo passato (89ª voce) |
| GitHub Desktop (in catalogo) | release-3.7.0 → release-3.7.1 | `GitHubDesktopSetup-x64.msi` | sonda a VM libera (rischio per-utente) |
| Wealthfolio (nuova) | v3.13.0 → v3.13.1 | `Wealthfolio_<v>_x64_en-US.msi` | ✅ ciclo passato (voce 93) |
| DBX (nuova) | v0.6.75 → v0.6.76 | `DBX_<v>_x64_en-US.msi` (il beta resta fuori) | ✅ ciclo passato (voce 91) |
| GeoLibre (nuova) | v3.10.1 → v3.11.0 | `GeoLibre.Desktop_<v>_x64_en-US.msi` | ✅ ciclo passato (voce 92) |
| MarkFlowy (nuova) | v1.4.0 → v1.4.1 | `MarkFlowy_v<v>_x64.msi` (l'offline_installer resta fuori) | ✅ ciclo passato (voce 90) |
| QuickLook (nuova) | 4.5.0 → 4.6.0 | `QuickLook-<v>.msi` | sonda a VM libera |
| Freelens (nuova) | v2.0.0 → v2.1.0 | `Freelens-<v>-windows-amd64.msi` | sonda a VM libera |
| ILSpy (nuova) | v11.1 → v11.2 | `ILSpy_Installer_<v>.0.<build>-x64.msi` | sonda a VM libera |
| ownCloud client (nuova) | v7.1.1 → v7.2.0 | `ownCloud-<v>.<build>.x64.msi` (il GPO resta fuori) | ✅ ciclo passato (voce 94) |

Riserve con pacchetti e hash già pronti: Tabularis e Prism (più
le lontane NetPad, ImHex, FileConverter, Nheko, Pympress, con i
rischi scritti in tabella).

## File di questo lotto

- `strumenti/apps-ax42.json`: le 10 (Sniffnet completa, le altre
  con campi `PENDING-PROBE` finché la sonda non li riempie).
- `hashes-computed.tsv`, `github-digests.tsv`: 24 pacchetti
  misurati sull'host, tutti uguali al digest (API o pagina web
  della release).
- `sonde/`: sonde Sniffnet redatte (nomi di persona omessi, come
  nei lotti 1–2: restano solo nella ricetta).
- `ricette-bozza.md`, `schede-bozza.md`: bozze fuori codice;
  entrano in `release.rs`/`curated` solo nel commit del ciclo
  passato di ogni app.
- `pulizia-elenco.md`: percorsi da togliere a fine lavoro,
  scritto prima di ogni rimozione.

## Limiti dichiarati

- Runner come Administrator (niente UAC), VM senza scheda video
  né Steam; funzioni oltre l'apertura non provate.
- ILSpy era scartato nel lotto 1 nel motivo cumulativo di nicchia:
  riesaminato, è un decompilatore .NET desktop senza OpenGL, con
  motivo scritto in tabella.
- La base `f/pro-371-next-verification` è avanzata della 0.23
  (#217): l'unione si fa prima di «pronta».
