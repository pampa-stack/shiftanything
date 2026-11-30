# Schede in bozza — lotto Windows AX42 n. 3

Testi nostri, da inserire in `crates/core/curated.json` e
`crates/core/src/curated.rs` solo nel commit del ciclo passato
della app (come i lotti 1–2: scheda nuova solo Windows x64,
categoria esistente, alternative fuori dai profili SH*FTER).
Campi da sonda (editore registrato, cartella, eseguibile) restano
segnati finché la VM non è libera.

## wealthfolio (nuova, solo Windows x64)

Fatti letti il 30 novembre 2026: repo `wealthfolio/wealthfolio`,
9835 stelle (ricerca GitHub), sito https://wealthfolio.app,
licenza AGPL-3.0 nel file `LICENSE` (solo il file di licenza è
stato letto, mai il sorgente). Categoria esistente: `contabilita`.

`curated.rs`:

```rust
pub const WEALTHFOLIO: crate::CraftApp = crate::CraftApp {
    id: "wealthfolio",
    name: "Wealthfolio",
    tagline: "Track investments, net worth and spending on your own device",
    repo: "wealthfolio/wealthfolio",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    former_bundles: &[],
    color: [120, 130, 245],
    ink_light: [60, 65, 122],
    ink_dark: [201, 205, 251],
    kind: crate::catalog::AppKind::Community,
    publisher: "Wealthfolio project",
    msi_publisher: None,
    bundle: None,
    site: Some("https://wealthfolio.app"),
    mac_bundle_name: None,
    mac_team: None,
};
```
più `WEALTHFOLIO,` in `COMMUNITY_RECIPES` (ordine alfabetico del
lotto di appartenenza, come per le altre schede nuove).

`curated.json` (descrizioni nostre):

```json
{
  "id": "wealthfolio",
  "name": "Wealthfolio",
  "repo": "https://github.com/wealthfolio/wealthfolio",
  "author": "Wealthfolio project",
  "level": "base",
  "category": "contabilita",
  "description": {
    "it": "Tiene traccia di investimenti, patrimonio e spese sul tuo computer: i dati restano sul dispositivo e li consulti senza account",
    "en": "Tracks investments, net worth and spending on your own computer: the data stays on the device and needs no account"
  },
  "alternatives": ["Sharesight"],
  "license": "AGPL-3.0",
  "license_url": "https://github.com/wealthfolio/wealthfolio/blob/main/LICENSE",
  "website": "https://wealthfolio.app",
  "releases": "https://github.com/wealthfolio/wealthfolio/releases",
  "delivery": "desktop",
  "agent": [{"kind": "none", "source": "https://github.com/wealthfolio/wealthfolio#readme", "verified_at": "2026-11-30"}],
  "functions": {"compare": [], "kit": [], "find": []},
  "logo": "https://raw.githubusercontent.com/wealthfolio/wealthfolio/main/assets/brand/icon.png",
  "screenshots": [],
  "media_source": "https://github.com/wealthfolio/wealthfolio/blob/main/README.md",
  "review": {"method": "fonti_ufficiali", "date": "2026-11-30", "source": "https://github.com/wealthfolio/wealthfolio/blob/main/README.md"},
  "stars": {"count": 9835, "source": "https://github.com/wealthfolio/wealthfolio/stargazers", "date": "2026-11-30"},
  "release": {"version": "v3.13.1", "date": "2026-11-19", "source": "https://github.com/wealthfolio/wealthfolio/releases/tag/v3.13.1", "packages": [{"platform": "windows", "size_min": 65777664, "size_max": 65777664}]}
}
```

Da confermare a VM libera: alternativa fuori dai profili SH*FTER
(test `every_app_is_in_every_shifter_profile_its_rule_puts_it_in`),
percorso del logo, editore/cartella/eseguibile dalla sonda.

## dbx (nuova, solo Windows x64)

Repo `t8y2/dbx`, 31.946 stelle (pagina repo), Apache-2.0,
categoria esistente `dati`. Client di database leggero per più
di 100 database. La pagina del progetto dichiara anche un
assistente AI incorporato e un server MCP: non sono lo scopo
della app (client di database, precedente Beekeeper Studio),
non sono stati provati; la scheda lo dichiara nel campo `agent`
con la fonte, come per Koharu e Open DroneLog nel lotto 2.
Tagline nostra: "Query and browse 100+ databases in a light
desktop client". Alternative fuori dai profili SH*FTER
(da confermare al test): DBeaver esclusa (già in catalogo come
scheda autonoma, non alternativa a sé), usare "TablePlus".

## geolibre (nuova, solo Windows x64)

Repo `opengeos/GeoLibre`, 9.153 stelle (pagina repo), MIT
(da rileggere nel file in scheda), categoria esistente `gis`.
Piattaforma GIS locale e privata con strumenti di geoprocessing.
Tagline nostra: "Explore and analyze maps and geospatial data
privately on your computer". Alternativa: "QGIS" (da confermare
fuori dai profili SH*FTER).

## markflowy (nuova, solo Windows x64)

Repo `drl990114/MarkFlowy`, 2.447 stelle (pagina repo),
AGPL-3.0 (solo file di licenza), categoria esistente `note`.
Redattore Markdown locale. Tagline nostra: "Write Markdown
locally with a calm, focused editor". Alternativa: "Typora"
(da confermare).

## quicklook (nuova, solo Windows x64)

Repo `QL-Win/QuickLook`, 25.972 stelle (repo API), GPL-3.0
(API; file da rileggere in scheda), categoria esistente
`sistema`. Anteprima istantanea dei file premendo la barra
spaziatrice in Esplora file. Tagline nostra: "Preview files
instantly by pressing the space bar". Alternativa: "PowerToys
Peek" (da confermare; se coincide con un profilo SH*FTER si
sostituisce).

## ilspy (nuova, solo Windows x64)

Repo `icsharpcode/ILSpy`, 27.211 stelle (lotto 1), MIT,
categoria esistente `re` (precedente Cutter). Navigatore e
decompilatore di assembly .NET (interfaccia Avalonia).
Tagline nostra: "Browse and decompile .NET assemblies".
Alternativa: "dnSpyEx" (da confermare). La versione registrata
è a quattro numeri (`11.2.0.10050`): ricetta con
`four_part_version` da confermare in sonda.

## owncloud-client (nuova, solo Windows x64)

Repo `owncloud/client`, 1.491 stelle (pagina repo), GPL-2.0
(file COPYING), categoria esistente `sistema` (come
Nextcloud). Client ufficiale di sincronizzazione file per
server ownCloud. Tagline nostra: "Sync your files with your
ownCloud server". Alternativa: "Nextcloud" (in catalogo come
scheda autonoma: se il test dei profili la esclude, usare
"Seafile").

## freelens (nuova, solo Windows x64)

Repo `freelensapp/freelens`, 5.881 stelle (pagina repo), MIT,
categoria esistente `infra` (precedente Headlamp, già
verificata). Ambiente grafico per cluster Kubernetes.
Tagline nostra: "Manage Kubernetes clusters in a desktop
workspace". Alternativa: "Lens" (da confermare).

## sniffnet e github-desktop

Già in catalogo: nessuna scheda nuova. Per `sniffnet` ricetta e
ricevute in `ricette-bozza.md`; per `github-desktop` tutto dipende
dalla sonda (rischio per-utente).
