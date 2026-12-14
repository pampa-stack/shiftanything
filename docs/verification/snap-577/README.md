# Installa dal catalogo Snap su Linux x64 (#577)

Il launcher chiama `snap install --channel=<traccia>/stable` con i permessi del processo. Se snapd manca, la scheda chiede di installarlo. Se il servizio non risponde, indica di avviarlo. Quando snapd richiede privilegi, l'operazione restituisce un errore che lo spiega. Per confermare installazione e rimozione il launcher rilegge l'inventario. La verifica riconosce publisher, canale stabile e revisione del pacchetto attivo. Snapd verifica le asserzioni firmate dello Store e gestisce gli aggiornamenti. L'installazione è di sistema, soggetta alla politica di autorizzazione del sistema.

## Catalogo del 13 dicembre 2026

Le 20 categorie dello [Snap Store](https://dashboard.snapcraft.io/docs/reference/v2/en/snaps.html) hanno fornito un indice pubblico parziale di 1.576 nomi, compresi i nomi controllati direttamente. L'API dell'[indice ecosyste.ms](https://packages.ecosyste.ms/registries/snapcraft.io/packages) ha risposto HTTP 429 su VPS1. La copertura è quella del lotto verificato, con 7 schede esistenti e 16 nuove. La #630 è stata confrontata al commit `7fbc99b2b29be9b04c94666dd6a7342aeb681c6e` per conservare una scheda per repository. Sono stati esclusi i canali Linux già offerti, i contenuti per adulti, i pacchetti senza release amd64 strict e stabile e le identità o licenze senza evidenza sufficiente. LPub3D è rimasto fuori perché il file di licenza a monte non è stato confermato.

[La selezione editoriale](selezione.json) passa da `tools/catalogo_snap.py`, che usa `schede_importate.card` con testo originale IT/EN e confronto con la descrizione e il README pubblici. `--store` punta alle risposte JSON salvate da `/v2/snaps/info/<nome>`, con i campi `name,snap-id,title,license,confinement,website,links,publisher,download,version,summary,description,type,prices,revision,snap-yaml` e le intestazioni `Snap-Device-Series: 16` e `Snap-Device-Architecture: amd64`. `--github` punta ai JSON per nome con URL canonico in `repo`, flag `private`, descrizione, topic e README, e con `license`, `license_url` e `license_text` dal file licenza del repository. `--other-catalog` consente il confronto con il catalogo del ramo Flathub in parallelo. `--apply` scrive le schede e le [evidenze di canale](../../../tools/snap_verificati.json). Le nuove schede lasciano lo stato di controllo agente da verificare.

`packaging/release-notes.py::install_key_counts`, misurato alla stessa data prima e dopo il lotto.

| Sistema | Prima | Dopo |
| --- | ---: | ---: |
| Linux x64 | 768 | 791 |
| Mac | 240 | 240 |
| Windows | 564 | 564 |

## Campione di 20

Sono le prime 20 ricette ordinate per SHA-256 dell'identificativo della scheda. Tutte hanno un canale stable amd64 strict. La colonna «Licenza» riporta l'identificativo dichiarato dallo Store. Il [manifest delle ricette](../../../tools/snap_verificati.json) contiene anche publisher, fonte della licenza e SHA3-384 del pacchetto censito.

| App | Versione | Revisione | Licenza |
| --- | --- | ---: | --- |
| [grainhouse](https://snapcraft.io/grainhouse) | 1.0.0 | 2 | AGPL-3.0-only |
| [indicator-sound-switcher](https://snapcraft.io/indicator-sound-switcher) | 2.4.0.0 | 188 | GPL-3.0 |
| [groestlcoin-core](https://snapcraft.io/groestlcoin-core) | 29.0 | 100 | MIT |
| [interactive-data-editor](https://snapcraft.io/interactive-data-editor) | 2.13.1 | 61 | MIT |
| [gephi](https://snapcraft.io/gephi) | 0.11.4 | 298 | GPL-3.0+ |
| [logiksim](https://snapcraft.io/logiksim) | 2.3.0 | 6 | Apache-2.0 |
| [cn-vault](https://snapcraft.io/cn-vault) | 0.1.0 | 1 | MIT |
| [gifcurry](https://snapcraft.io/gifcurry) | 6.0.1.0 | 9 | BSD-3-Clause |
| [harpwise](https://snapcraft.io/harpwise) | 6.44.2 | 53 | MIT |
| [markdownblaze](https://snapcraft.io/markdownblaze) | 1.0.31 | 3 | MIT |
| [typhoon](https://snapcraft.io/typhoon) | 1.9.3 | 258 | GPL-3.0-or-later |
| [chord-notepad](https://snapcraft.io/chord-notepad) | 0.6.2 | 71 | AGPL-3.0-or-later |
| [glassdesk](https://snapcraft.io/glassdesk) | 1.9.2 | 4 | MIT |
| [jabref](https://snapcraft.io/jabref) | 5.15.60000 | 3232 | MIT |
| [fluffychat](https://snapcraft.io/fluffychat) | 2.11.6 | 2434 | AGPL-3.0 |
| [chessmd](https://snapcraft.io/chessmd) | 1.1.0 | 11 | AGPL-3.0-or-later |
| [cantara](https://snapcraft.io/cantara) | 2.7.1 | 223 | GPL-3.0 |
| [penguin-subtitle-player](https://snapcraft.io/penguin-subtitle-player) | 1.6.0 | 49 | GPL-3.0 |
| [glow](https://snapcraft.io/glow) | 2.1.1 | 90 | MIT |
| [powertabeditor](https://snapcraft.io/powertabeditor) | 2.0.22 | 12 | GPL-3.0 |

## Prova su VPS1

Ubuntu 24.04 amd64 in una VM KVM usa e getta. Snapd 2.78, Glow 2.1.1 revisione 90.

1. Con la configurazione predefinita, `snap install --channel=latest/stable -- glow` da UID 1000 ha risposto `access denied (try with sudo)`. Un amministratore della VM ha poi installato Glow, l'utente normale l'ha aperto e l'amministratore lo ha rimosso.
2. Con un'autorizzazione PolicyKit temporanea per l'utente della VM, lo stesso comando ha installato Glow da UID 1000. `snap list glow` ha confermato publisher `charmbracelet`, revisione 90 e tracciamento `latest/stable`.
3. `snap run -- glow -` ha letto Markdown da standard input e ha prodotto il titolo formattato. `snap remove -- glow` da UID 1000 è riuscito. Il successivo `snap list glow` ha risposto `no matching snaps installed`. La regola temporanea è stata rimossa e la VM è stata spenta.

Una seconda VM ha eseguito il backend nativo compilato del commit `ebcf4a6b` da UID 1000. Con un `PATH` senza `snap` ha riportato di installare snapd. Con il ripristino del `PATH` e la politica predefinita ha riportato la necessità di permessi di amministratore. Dopo aver consentito l'azione tramite PolicyKit nella VM, il driver ha inviato al backend `Detect`, `InstallExpected`, `Launch` con `--version` e `Uninstall`. Gli esiti hanno confermato Glow 2.1.1 installato, avvio accettato e pacchetto rimosso. L'inventario del backend e `snap list glow` hanno confermato l'assenza finale. Anche in questa VM la regola temporanea è stata rimossa prima dello spegnimento.

`cargo test -p artcraft-launcher-native` è passato su VPS1 con 1.023 test unitari riusciti e 5 già ignorati, oltre ai test degli esempi. Le tre prove della ricetta coprono la mancanza di snapd, il permesso negato e la conferma dell'esito dall'inventario.
