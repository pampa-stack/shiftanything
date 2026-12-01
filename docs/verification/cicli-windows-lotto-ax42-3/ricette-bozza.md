# Bozze di ricetta — lotto Windows AX42 n. 3

Bozze fuori dal codice. Entrano in `crates/core/src/release.rs`
(`windows_msi_recipe` + ricevute in `reviewed_assets`) **solo nel
commit del ciclo passato**, una per app, insieme alla voce in
`verified-platforms.json` (biiezione ricetta ⇔ voce verificata,
test `installation_evidence_is_scoped_to_catalog_app_and_target`).
Nessun nome di persona fisica in questo file: dove l'editore
registrato è una persona, la stringa esatta sta solo nella sonda
redatta e nella ricetta in `release.rs`.

## sniffnet — scartata al ciclo (scheda resta in catalogo)

Sonda passata ma ciclo fallito: installa/aggiorna/rimuovi con
ricevute uguali passano, l'app esce subito senza finestra
(richiede Npcap, esterno al pacchetto). Log in `sniffnet/`.
Nessuna ricetta, nessuna ricevuta in `release.rs`. Al suo posto
è subentrata Nightingale (vedi sotto).

## github-desktop (scheda già in catalogo)

- repo `desktop/desktop`; tag `release-3.7.0` → `release-3.7.1`
  (regola già presente in `release_tag_version` per
  `GITHUB_DESKTOP`: prefisso `release-`); un solo MSI
  (`GitHubDesktopSetup-x64.msi`, 269901824 / 288919552 byte,
  hash in `hashes-computed.tsv`, uguali al digest GitHub).
- **sonda non ancora fatta** (VM occupata dalla 0.23): il rischio
  noto è l'installazione per utente sotto AppData, che il motore
  non accetta. `proc`, `exes`, `names`, editore e cartella si
  scrivono solo dopo la sonda; se installa per utente, l'app esce
  dal lotto con motivo scritto, senza ricetta.

## Altre scelte (stessa forma, campi da sonda)

Per Wealthfolio, DBX, GeoLibre, MarkFlowy, QuickLook, ILSpy,
ownCloud client e Freelens: ricetta `publisher` con repo e
editore registrato dalla sonda, `exes` e cartella dalla sonda,
`four_part_version` se la versione registrata ha quattro numeri
(atteso per ILSpy `11.2.0.10050` e ownCloud `7.2.0.20063`, da
confermare). Ricevute (file, byte, SHA-256 misurati sull'host e
uguali al digest GitHub) già in `hashes-computed.tsv`:

- Wealthfolio `v3.13.0`/`v3.13.1`, DBX `v0.6.75`/`v0.6.76`
  (solo il MSI standard `DBX_<v>_x64_en-US.msi`; il beta resta
  fuori), GeoLibre `v3.10.1`/`v3.11.0`, MarkFlowy
  `v1.4.0`/`v1.4.1` (solo `MarkFlowy_v<v>_x64.msi`;
  l'`offline_installer` resta fuori), QuickLook
  `4.5.0`/`4.6.0`, ILSpy `v11.1`/`v11.2`, ownCloud
  `v7.1.1`/`v7.2.0` (solo `ownCloud-<v>.<build>.x64.msi`; il
  `.GPO.msi` resta fuori), Freelens `v2.0.0`/`v2.1.0`
  (`windows-amd64`).

## Riserve

## nightingale (nuova, solo Windows x64) — entrata nel commit del ciclo passato

- repo `rzru/nightingale`; tag `v1.4.0` → `v1.4.1` (letti da
  `version::parse`); un solo MSI x64 per release
  (`Nightingale_<v>_x64_en-US.msi`).
- sonda superata in VM (vedi `sonde/nightingale-v1.4.1.log`):
  tutto il computer, `C:\Program Files\Nightingale`,
  `Nightingale.exe`, rimozione pulita.
- ricetta proposta:
  `"nightingale" => WindowsMsiRecipe { ..publisher(c::NIGHTINGALE.repo, &["<editore registrato>"]) },`
  (editore della sonda, non nome di persona: `rzru`).
- ricevute (misurate sull'host e in VM, uguali al digest GitHub):
  - `("rzru/nightingale", "v1.4.0")`: 38289408 byte,
    `b20a6d5efb4133bf50d5e58b1c53dd3daffdcd784ff68c8ac91d40277a67962f`
  - `("rzru/nightingale", "v1.4.1")`: 38293504 byte,
    `d986f6fa06799c605a14f2cb005e464ac79cf950ab31885467fa549b6a677885`

## Riserve

Nessuna riserva pronta rimasta: Tabularis e Prism sono scelte,
le lontane (NetPad, ImHex, FileConverter, Nheko, Pympress)
restano con i rischi scritti in tabella. Se un'altra scelta
cade al ciclo, serve una nuova scansione.
