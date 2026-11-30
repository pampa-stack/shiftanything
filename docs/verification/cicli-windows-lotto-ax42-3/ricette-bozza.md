# Bozze di ricetta — lotto Windows AX42 n. 3

Bozze fuori dal codice. Entrano in `crates/core/src/release.rs`
(`windows_msi_recipe` + ricevute in `reviewed_assets`) **solo nel
commit del ciclo passato**, una per app, insieme alla voce in
`verified-platforms.json` (biiezione ricetta ⇔ voce verificata,
test `installation_evidence_is_scoped_to_catalog_app_and_target`).
Nessun nome di persona fisica in questo file: dove l'editore
registrato è una persona, la stringa esatta sta solo nella sonda
redatta e nella ricetta in `release.rs`.

## sniffnet (scheda già in catalogo)

- repo `GyulyVGC/sniffnet`; tag `v1.5.1` → `v1.6.0` (letti da
  `version::parse`); un solo MSI x64 per release
  (`Sniffnet_Windows_x64.msi`; in release anche arm64 e x86, che
  la ricevuta non copre).
- sonda superata in VM per entrambe le versioni prima dello stop
  (vedi `sonde/`): tutto il computer, `C:\Program Files\Sniffnet`,
  `sniffnet.exe`, rimozione pulita.
- ricetta proposta:
  `"sniffnet" => WindowsMsiRecipe { exes: &["sniffnet.exe"], ..publisher(c::SNIFFNET.repo, &["<editore registrato, persona fisica: stringa della sonda>"]) },`
  (cartella e nome registrati di default dalla ricetta `publisher`;
  da confermare col ciclo: nome registrato `Sniffnet`.)
- ricevute proposte (misurate sull'host e in VM, uguali al digest
  GitHub — `hashes-computed.tsv`, `github-digests.tsv`):
  - `("GyulyVGC/sniffnet", "v1.5.1")`: `Sniffnet_Windows_x64.msi`,
    21233664 byte, `3f4dacf273b0e5270d4055a6561c5b0e1e0747ef6530f984cc42389ebc401700`
  - `("GyulyVGC/sniffnet", "v1.6.0")`: `Sniffnet_Windows_x64.msi`,
    18268160 byte, `37da7e813f75a9881a3a7133d60b7e634ac0c97edf7df66e9fc94022ad4f2f00`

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

Tabularis (`v0.33.1`/`v0.34.0`) e Prism (`v1.2.12`/`v1.2.13`):
pacchetti e hash pronti in `hashes-computed.tsv`. Entrano in
`apps-ax42.json` e nelle sonde solo se sostituiscono una scelta
che non passa (sonda o ciclo), con scheda nuova solo Windows
x64 e ricetta nello stesso commit del loro ciclo.
