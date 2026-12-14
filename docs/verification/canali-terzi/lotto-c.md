# Canali per le schede senza Installa

Misura del 13 dicembre 2026 su `origin/main` (`fc0c2d0a`), dopo la decisione di Pampa sulla #574. Il denominatore include tutte le schede prive di Installa sul sistema, indipendentemente dalle stelle. Le schede con una ricetta Flathub già attiva escono dal denominatore Linux.

| Sistema | Schede misurate | Nuove con Installa | In attesa di lettura Mac | Scope macchina | Senza canale idoneo |
|---|---:|---:|---:|---:|---:|
| Mac arm64 | 387 | 4 | 1 | 0 | 382 |
| Linux x64 | 254 | 4 | 0 | 0 | 250 |
| Windows x64 | 377 | 2 | 0 | 8 | 367 |

- **Mac arm64** — Bespoke Synth, Celestia, Goxel e Money Manager Ex.
- **Linux x64** — Firmware, Signal Desktop, Sioyek e TigerVNC.
- **Windows x64** — Natron e Sioyek.

Le otto schede Windows con un pacchetto a scope macchina restano fuori dal catalogo prodotto dal lotto C. Sono Bespoke Synth, Deskflow, LMMS, Navidrome, NetBird, Sunshine, Ultimaker Cura e Upscayl.

Jellyfin Server resta escluso da Installa in base alla decisione della #519. Il client desktop del progetto resta installabile.

Le [ricevute Air del giro precedente](../cicli-mac-026/parte-4/receipts) documentano lo stesso SHA-256, un singolo bundle arm64 alla radice e una firma Developer ID notarizzata per Bespoke Synth, Celestia e Goxel. Le ricevute escludono GPT4All e ksnip perché l'eseguibile principale è solo Intel. Il DMG di SonoBus contiene un installer PKG al posto di un bundle da copiare. NetBird resta in attesa della lettura statica sul file esatto `netbird_0.85.1_darwin.pkg`. La lettura esistente di un altro file della stessa versione ha uno SHA-256 diverso.

## Ripetere la misura

```bash
mkdir -p /tmp/shift-canali
python3 tools/canali_catalogo.py --cache /tmp/shift-canali --report /tmp/shift-canali/esiti.json
```

Il rapporto JSON elenca le schede, le fonti valutate e l'elenco `lettura_mac` per `tools/lettura_statica_mac.py`. `--mac` prende le letture statiche per hash. `--apply` scrive le sole voci che offrono Installa. `--bundles` può usare le identità prodotte da `cargo run -p artcraft-launcher-core --example auto_check -- bundles` nello stesso checkout. Il comando va rilanciato dopo un aggiornamento del controllo automatico per rinnovare i canali.

Il catalogo salva l'URL canonico dell'asset della release GitHub del repository della scheda se il cask o il manifest della comunità ha lo stesso SHA-256. Quando GitHub non pubblica il digest, lo scanner misura direttamente i byte dell'asset indicato. Winget cerca nome, moniker e nomi registrati nell'indice. Una voce senza alias riconoscibili può sfuggire alla ricerca. L'ambito utente dev'essere dichiarato per i setup Windows. Gli archivi portabili si estraggono nello spazio utente. Per Flathub lo scanner verifica il progetto nell'AppStream, confronta la versione stabile e lega l'ID al commit x86_64 del remote ufficiale. Il launcher verifica quel commit prima di installare o aggiornare.

I test nuovi usano manifest e AppStream sintetici originali, inclusi nel file di test con la licenza del progetto.
