# Installare su tutti i sistemi: cosa sbloccano Homebrew, Flathub e winget

Studio a numeri del 2026-12-09, nessun codice di prodotto. Cosa si misura e come si decide: docstring di `tools/studio_installa_su_tutte.py`. Si rilancia con:

```bash
python3 tools/studio_installa_su_tutte.py --cache CARTELLA_DI_LAVORO
```

Le app di partenza sono quelle che lo standard ferma con «nessun pacchetto dell'autore per questo sistema» (`docs/verification/standard-installabile/esiti.json`). «Certo» = l'indirizzo del FILE (non la homepage) è dentro `github.com/<autore>/<repo>` della scheda, oppure sul sito dell'autore (host esatto o sottodominio) con lo stesso nome; Flathub: id verificato E indirizzo letto nella sua scheda. «Per nome» = stesso nome, niente prova: non si conta.

## Totali per sistema

| Sistema | App senza pacchetto | Fonte | Copertura certa | Per nome / non verificata (non contate) | Passano lo standard (hash di file) | Installabili oggi | Non misurate |
|---|---:|---|---:|---:|---:|---:|---:|
| Mac arm64 | 201 | Homebrew cask | 16 | 10 | 9 | 7 | 0 |
| Linux x64 | 198 | Flathub | 2 | 7 | 0 (nessun hash di file su Flathub) | — | 0 |
| Windows x64 | 221 | winget | 18 | 19 | 18 | 13 | 0 |

Richieste di rete per Flathub e winget: 4 (tetto 1500), fallite o oltre il tetto: 0. «Installabili oggi» = passano E il formato è uno che il launcher installa (Mac dmg/zip, Windows exe NSIS/Inno e zip).

## App che passano lo standard con un formato che il launcher non installa ancora

Da `esiti.json`, senza rete: l'app ha già un pacchetto dell'autore con hash, ma in un formato senza «Installa».

| Sistema | Formato | App |
|---|---|---:|
| Linux x64 | `.tar.zst` | 1 |
| Mac arm64 | `.tar.gz` | 9 |
| Mac arm64 | `.pkg` | 5 |
| Windows x64 | `.msi` | 10 |
| Windows x64 | `.7z` | 2 |

I formati che interessano, con tutti i pacchetti che passano lo standard (anche quelli già installabili):

| Sistema | Formato | Passano lo standard |
|---|---|---:|
| Mac arm64 | `.pkg` | 5 |
| Mac arm64 | `.tar.gz` | 9 |
| Mac arm64 | `.tgz` | 0 |
| Mac arm64 | `.tar.xz` | 0 |
| Mac arm64 | `.tar.bz2` | 0 |
| Linux x64 | `.deb` | 13 |
| Linux x64 | `.rpm` | 0 |
| Windows x64 | `.msix` | 0 |
| Windows x64 | `.msixbundle` | 0 |
| Windows x64 | `.msi` | 10 |

Le app Linux con un `.deb` che passano ma non hanno il tasto sono ferme per un'altra ragione (root, servizio, porta aperta: `LINUX_ARCHIVE_WINDOWED` in `controllo_automatico.py`), non per il formato.


## Limiti di questo studio

- «Certo» è una regola automatica sull'indirizzo del file (repository della scheda, o sito dell'autore con lo stesso nome), non una verifica a mano: prima di costruire un'installazione su una fonte, le righe che interessano vanno guardate una per una.
- Homebrew: il cask mette l'architettura nell'indirizzo, non in un campo; «solo Intel» è letto dall'indirizzo come parole intere. Tra più cask dello stesso programma si tiene il migliore, non il primo. Un cask ha un solo hash per file e aggiorna il suo indirizzo a ogni versione: un esito vale come quello dello standard (30 giorni).
- Flathub: la copertura c'è, l'hash di un file no (OSTree). Per usarlo serve un modo di installare che lo firmi per conto suo (`flatpak`), cioè una scelta nuova, non un'altra riga del dato.
- winget: la versione più alta è letta dai numeri (una finale batte la sua pre-release, `v1.0.0` non batte `2.0.0`); si guarda solo l'installer x64 o neutro e, tra più installer, quello dell'autore e installabile prima. Dei tipi di installer solo exe (NSIS, Inno) e zip sono già installabili; msi e msix passano lo standard ma non hanno il tasto. Gli indirizzi sono dei produttori: lo studio non scarica nessun pacchetto.
- Le app «senza pacchetto» sono quelle che lo standard ha già fermato per quel solo motivo: stelle e release fresca sono già a posto.
- Non provato dal vivo: nessuna installazione, nessun download dei pacchetti.

## Mac arm64: app per app

| App | Cask | Versione | Copertura | Formato | Passa | Installabile oggi | Note |
|---|---|---|---|---|---|---|---|
| ackee | — | | nessuna | | no | no | |
| addyio | — | | nessuna | | no | no | |
| aliasvault | — | | nessuna | | no | no | |
| alpaca | — | | nessuna | | no | no | |
| amnezia-vpn | `amneziavpn` | 5.1.1.10 | certo | `.pkg` | no | no | solo Intel |
| angryip | `angry-ip-scanner` | 3.9.3 | certo | `.zip` | no | no | disabilitato |
| apache-superset | `paradev` | 2.0.16 | per nome | `.dmg` | no | no |  |
| arkime | — | | nessuna | | no | no | |
| audacious | — | | nessuna | | no | no | |
| audiobookshelf | — | | nessuna | | no | no | |
| authelia | — | | nessuna | | no | no | |
| authentik-community | — | | nessuna | | no | no | |
| back-in-time | — | | nessuna | | no | no | |
| bagisto | — | | nessuna | | no | no | |
| bleachbit | — | | nessuna | | no | no | |
| bottles | — | | nessuna | | no | no | |
| bunkerweb | — | | nessuna | | no | no | |
| calibre-web | — | | nessuna | | no | no | |
| celluloid | — | | nessuna | | no | no | |
| chartdb | — | | nessuna | | no | no | |
| checkmate | — | | nessuna | | no | no | |
| cherrytree | — | | nessuna | | no | no | |
| cloudcli | — | | nessuna | | no | no | |
| cloudcompare | `cloudcompare` | 2.13.2 | per nome | `.dmg` | no | no |  |
| comfyui | — | | nessuna | | no | no | |
| coolify | — | | nessuna | | no | no | |
| corteza | — | | nessuna | | no | no | |
| cryptpad | — | | nessuna | | no | no | |
| defectdojo-community | — | | nessuna | | no | no | |
| dependency-track | — | | nessuna | | no | no | |
| dfir-iris | — | | nessuna | | no | no | |
| dittofeed | — | | nessuna | | no | no | |
| docmost | — | | nessuna | | no | no | |
| docs | — | | nessuna | | no | no | |
| docsgpt | — | | nessuna | | no | no | |
| documenso | — | | nessuna | | no | no | |
| docuseal | — | | nessuna | | no | no | |
| dolibarr | — | | nessuna | | no | no | |
| dozzle | — | | nessuna | | no | no | |
| drawdb | — | | nessuna | | no | no | |
| easyappointments | — | | nessuna | | no | no | |
| ebook2audiobook | — | | nessuna | | no | no | |
| enchanted-llm | — | | nessuna | | no | no | |
| erpnext | — | | nessuna | | no | no | |
| espocrm | — | | nessuna | | no | no | |
| etherpad | — | | nessuna | | no | no | |
| euro-office | — | | nessuna | | no | no | |
| excalidraw | — | | nessuna | | no | no | |
| firefly-iii | — | | nessuna | | no | no | |
| flow-launcher | — | | nessuna | | no | no | |
| flowblade | — | | nessuna | | no | no | |
| foliate | — | | nessuna | | no | no | |
| formbricks | — | | nessuna | | no | no | |
| frappe-crm | — | | nessuna | | no | no | |
| frappe-helpdesk | — | | nessuna | | no | no | |
| freefield | — | | nessuna | | no | no | |
| freshrss | — | | nessuna | | no | no | |
| ganttproject | `ganttproject` | 3.3.3323 | certo | `.dmg` | sì | sì |  |
| gatus | — | | nessuna | | no | no | |
| ghidra | — | | nessuna | | no | no | |
| ghost | — | | nessuna | | no | no | |
| gifski | — | | nessuna | | no | no | |
| glances | — | | nessuna | | no | no | |
| glpi | — | | nessuna | | no | no | |
| grafana | — | | nessuna | | no | no | |
| grass-gis | — | | nessuna | | no | no | |
| gromit | — | | nessuna | | no | no | |
| harbor | — | | nessuna | | no | no | |
| headplane | — | | nessuna | | no | no | |
| headscale-ui | — | | nessuna | | no | no | |
| healthchecks | — | | nessuna | | no | no | |
| hermes-agent | — | | nessuna | | no | no | |
| heyform | — | | nessuna | | no | no | |
| home-assistant | `home-assistant` | 2026.12.0,2026.3418 | per nome | `.zip` | no | no |  |
| hydrus | `hydrus-network` | 636 | certo | `.zip` | no | no | deprecato |
| hyperframes | `hyperframes` | 1597,01f2f10fc | per nome | `.zip` | no | no |  |
| immich | — | | nessuna | | no | no | |
| infisical | — | | nessuna | | no | no | |
| input-remapper | — | | nessuna | | no | no | |
| invidious | — | | nessuna | | no | no | |
| invoiceplane | — | | nessuna | | no | no | |
| invoiceshelf | — | | nessuna | | no | no | |
| jellyfin | `jellyfin` | 12.4 | certo | `.dmg` | sì | sì |  |
| kanboard | — | | nessuna | | no | no | |
| kaneo | — | | nessuna | | no | no | |
| karakeep | — | | nessuna | | no | no | |
| keila | — | | nessuna | | no | no | |
| keycloak | — | | nessuna | | no | no | |
| kimai | — | | nessuna | | no | no | |
| koboldcpp | — | | nessuna | | no | no | |
| kooha | — | | nessuna | | no | no | |
| krayin | — | | nessuna | | no | no | |
| langflow | `langflow` | 1.13.1,v1.13.1 | certo | `.dmg` | sì | sì |  |
| leantime | — | | nessuna | | no | no | |
| librenms | — | | nessuna | | no | no | |
| libretranslate | — | | nessuna | | no | no | |
| live-captions | — | | nessuna | | no | no | |
| live-helper-chat | — | | nessuna | | no | no | |
| mailcow-dockerized | — | | nessuna | | no | no | |
| malcolm | — | | nessuna | | no | no | |
| matomo | — | | nessuna | | no | no | |
| mautic | — | | nessuna | | no | no | |
| meshcentral | — | | nessuna | | no | no | |
| meshroom | — | | nessuna | | no | no | |
| misp | — | | nessuna | | no | no | |
| mister-download-manager | — | | nessuna | | no | no | |
| mixpost-lite | — | | nessuna | | no | no | |
| mixxx-dj-software | `mixxx` | 2.5.6 | certo | `.dmg` | sì | sì |  |
| mouzi | — | | nessuna | | no | no | |
| mumble | `mumble` | 1.5.901 | certo | `.dmg` | no | no | disabilitato |
| netalertx | — | | nessuna | | no | no | |
| netbox | — | | nessuna | | no | no | |
| nextcloud-desktop | — | | nessuna | | no | no | |
| nextcloud-files | — | | nessuna | | no | no | |
| nginx-proxy-manager | — | | nessuna | | no | no | |
| node-red | — | | nessuna | | no | no | |
| novnc | — | | nessuna | | no | no | |
| ntopng | — | | nessuna | | no | no | |
| nvda | — | | nessuna | | no | no | |
| open-notebook | — | | nessuna | | no | no | |
| opencti | — | | nessuna | | no | no | |
| openinterminal | `openinterminal` | 2.3.9 | certo | `.zip` | sì | sì |  |
| openmaic | — | | nessuna | | no | no | |
| openobserve | — | | nessuna | | no | no | |
| openproject | — | | nessuna | | no | no | |
| opensearch-dashboards | — | | nessuna | | no | no | |
| openshot-video-editor | `openshot-video-editor` | 4.3.0 | certo | `.dmg` | no | no | solo Intel |
| opensnitch | — | | nessuna | | no | no | |
| opnform | — | | nessuna | | no | no | |
| pangolin | `pangolin` | 0.16.0 | certo | `(altro)` | sì | no |  |
| paperless-ngx | — | | nessuna | | no | no | |
| passbolt-community | — | | nessuna | | no | no | |
| pdf4qt | — | | nessuna | | no | no | |
| pdfarranger | — | | nessuna | | no | no | |
| penpot | — | | nessuna | | no | no | |
| pensieve | — | | nessuna | | no | no | |
| photodemon | — | | nessuna | | no | no | |
| pi-hole | — | | nessuna | | no | no | |
| plane | `plane` | 3.0.4,261118mx4cwkker | per nome | `.dmg` | no | no |  |
| pocket-id | — | | nessuna | | no | no | |
| portainer-ce | — | | nessuna | | no | no | |
| portmaster | — | | nessuna | | no | no | |
| postiz | — | | nessuna | | no | no | |
| powertoys | — | | nessuna | | no | no | |
| prestashop | — | | nessuna | | no | no | |
| qalculate | — | | nessuna | | no | no | |
| qbittorrent | `qbittorrent` | 5.2.3 | per nome | `.dmg` | no | no | disabilitato |
| qgis | `qgis` | 4.4.0 | certo | `.dmg` | sì | sì |  |
| ragflow | — | | nessuna | | no | no | |
| rescuezilla | — | | nessuna | | no | no | |
| rnote | `rnote` | 0.14.2+239 | per nome | `.dmg` | no | no |  |
| saber | — | | nessuna | | no | no | |
| saleor | — | | nessuna | | no | no | |
| screentogif | — | | nessuna | | no | no | |
| sendportal | — | | nessuna | | no | no | |
| sftpgo | — | | nessuna | | no | no | |
| sharex | — | | nessuna | | no | no | |
| shlink | — | | nessuna | | no | no | |
| shutter-encoder | `shutter-encoder` | 20.5 | certo | `.pkg` | no | no | senza sha256 (no_check) |
| sillytavern | — | | nessuna | | no | no | |
| simplelogin | — | | nessuna | | no | no | |
| simplewall | — | | nessuna | | no | no | |
| sketchybar | — | | nessuna | | no | no | |
| speech-note | — | | nessuna | | no | no | |
| strawberry-music-player | `strawberry` | 1.1.4 | per nome | `.dmg` | no | no |  |
| suitecrm | — | | nessuna | | no | no | |
| sumatrapdf | — | | nessuna | | no | no | |
| system-informer | — | | nessuna | | no | no | |
| tailscale-linux | `tailscale-app` | 1.106.4 | certo | `.pkg` | sì | no |  |
| taskexplorer | `taskexplorer` | 3.1.1 | per nome | `.zip` | no | no |  |
| technitium-dns-server | — | | nessuna | | no | no | |
| text-grab | — | | nessuna | | no | no | |
| timeshift | — | | nessuna | | no | no | |
| timesketch | — | | nessuna | | no | no | |
| trayscale | — | | nessuna | | no | no | |
| twenty | — | | nessuna | | no | no | |
| umami | — | | nessuna | | no | no | |
| umi-ocr | — | | nessuna | | no | no | |
| ungoogled-chromium | `ungoogled-chromium` | 158.0.8127.88-1.1 | per nome | `.dmg` | no | no |  |
| uptime | — | | nessuna | | no | no | |
| v2raya | — | | nessuna | | no | no | |
| vaultwarden | — | | nessuna | | no | no | |
| velociraptor | — | | nessuna | | no | no | |
| video-downloader | — | | nessuna | | no | no | |
| videolingo | — | | nessuna | | no | no | |
| virt-manager | — | | nessuna | | no | no | |
| vokoscreenng | — | | nessuna | | no | no | |
| wazuh | — | | nessuna | | no | no | |
| webodm | — | | nessuna | | no | no | |
| weknora | — | | nessuna | | no | no | |
| wg-easy | — | | nessuna | | no | no | |
| wg-portal | — | | nessuna | | no | no | |
| wgdashboard | — | | nessuna | | no | no | |
| whisper-webui | — | | nessuna | | no | no | |
| wiki-js | — | | nessuna | | no | no | |
| woocommerce | — | | nessuna | | no | no | |
| yourls | — | | nessuna | | no | no | |
| yubico-authenticator | `yubico-authenticator` | 7.5.0 | certo | `.dmg` | sì | sì |  |
| zammad | — | | nessuna | | no | no | |
| zeal | `zeal` | 0.9.2 | certo | `(altro)` | no | no | solo Intel |
| zoraxy | — | | nessuna | | no | no | |

## Linux x64: app per app

| App | Id Flathub | Copertura | Id verificato da Flathub |
|---|---|---|---|
| ackee | — | nessuna | |
| addyio | — | nessuna | |
| aionui | — | nessuna | |
| aliasvault | — | nessuna | |
| alttab | — | nessuna | |
| amethyst | — | nessuna | |
| amnezia-vpn | — | nessuna | |
| apache-superset | — | nessuna | |
| audiobookshelf | — | nessuna | |
| authentik-community | — | nessuna | |
| back-in-time | — | nessuna | |
| background-music | — | nessuna | |
| bagisto | — | nessuna | |
| boring-notch | — | nessuna | |
| bunkerweb | — | nessuna | |
| caesium | — | nessuna | |
| calibre-web | — | nessuna | |
| capso | — | nessuna | |
| chartdb | — | nessuna | |
| checkmate | — | nessuna | |
| clipy | — | nessuna | |
| cloudcli | — | nessuna | |
| codeedit | — | nessuna | |
| comfyui | — | nessuna | |
| coolify | — | nessuna | |
| corteza | — | nessuna | |
| coteditor | — | nessuna | |
| cryptpad | — | nessuna | |
| defectdojo-community | — | nessuna | |
| dependency-track | — | nessuna | |
| dfir-iris | — | nessuna | |
| dittofeed | — | nessuna | |
| dockdoor | — | nessuna | |
| docmost | — | nessuna | |
| docs | — | nessuna | |
| docsgpt | — | nessuna | |
| documenso | — | nessuna | |
| docuseal | — | nessuna | |
| dolibarr | — | nessuna | |
| dozzle | — | nessuna | |
| drawdb | — | nessuna | |
| easyappointments | — | nessuna | |
| easydict | — | nessuna | |
| ebook2audiobook | — | nessuna | |
| enchanted-llm | — | nessuna | |
| erpnext | — | nessuna | |
| espocrm | — | nessuna | |
| excalidraw | — | nessuna | |
| finicky | — | nessuna | |
| firefly-iii | — | nessuna | |
| flow-launcher | — | nessuna | |
| formbricks | — | nessuna | |
| frappe-crm | — | nessuna | |
| frappe-helpdesk | — | nessuna | |
| freefield | — | nessuna | |
| freshrss | — | nessuna | |
| gatus | — | nessuna | |
| ghidra | `org.ghidra_sre.Ghidra` | indirizzo giusto, id non verificato | no |
| ghost | — | nessuna | |
| gifski | — | nessuna | |
| github-desktop | `app.organicmaps.desktop` | per nome | sì |
| glances | — | nessuna | |
| glpi | — | nessuna | |
| gmpublisher | — | nessuna | |
| grass-gis | — | nessuna | |
| hammerspoon | — | nessuna | |
| harbor | — | nessuna | |
| headplane | — | nessuna | |
| headscale-ui | — | nessuna | |
| healthchecks | — | nessuna | |
| hermes-agent | — | nessuna | |
| heyform | — | nessuna | |
| hidden-bar | — | nessuna | |
| home-assistant | — | nessuna | |
| hyperframes | — | nessuna | |
| ice | — | nessuna | |
| iina | — | nessuna | |
| immich | — | nessuna | |
| infisical | — | nessuna | |
| invidious | — | nessuna | |
| invoiceplane | — | nessuna | |
| invoiceshelf | — | nessuna | |
| jellyfin | `org.jellyfin.JellyfinServer` | certo | sì |
| kanboard | — | nessuna | |
| kaneo | — | nessuna | |
| karabiner-elements | — | nessuna | |
| karakeep | — | nessuna | |
| keila | — | nessuna | |
| keycastr | — | nessuna | |
| keycloak | — | nessuna | |
| kimai | — | nessuna | |
| krayin | — | nessuna | |
| langflow | — | nessuna | |
| leantime | — | nessuna | |
| librenms | — | nessuna | |
| libretranslate | — | nessuna | |
| linearmouse | — | nessuna | |
| live-helper-chat | — | nessuna | |
| loop-macos | `net.danigm.loop` | per nome | sì |
| lulu | — | nessuna | |
| maccy | — | nessuna | |
| macshot | — | nessuna | |
| macvim | — | nessuna | |
| magpie | — | nessuna | |
| mailcow-dockerized | — | nessuna | |
| malcolm | — | nessuna | |
| markedit | — | nessuna | |
| markeron | — | nessuna | |
| matomo | — | nessuna | |
| mautic | — | nessuna | |
| meetingbar | — | nessuna | |
| meshcentral | — | nessuna | |
| meshroom | — | nessuna | |
| misp | — | nessuna | |
| mist | — | nessuna | |
| mixpost-lite | — | nessuna | |
| monitorcontrol | — | nessuna | |
| netalertx | — | nessuna | |
| netbox | — | nessuna | |
| netnewswire | — | nessuna | |
| nextcloud-files | `at.ssh_mitm.server` | per nome | sì |
| nginx-proxy-manager | — | nessuna | |
| node-red | — | nessuna | |
| novnc | — | nessuna | |
| ntopng | — | nessuna | |
| nvda | — | nessuna | |
| open-notebook | — | nessuna | |
| opencti | — | nessuna | |
| openinterminal | — | nessuna | |
| openmaic | — | nessuna | |
| openmtp | — | nessuna | |
| openobserve | — | nessuna | |
| openproject | — | nessuna | |
| opensearch-dashboards | — | nessuna | |
| opnform | — | nessuna | |
| osaurus | — | nessuna | |
| pangolin | — | nessuna | |
| paperless-ngx | — | nessuna | |
| passbolt-community | — | nessuna | |
| penpot | — | nessuna | |
| pensieve | — | nessuna | |
| photodemon | — | nessuna | |
| pi-hole | — | nessuna | |
| pika-color | — | nessuna | |
| plane | — | nessuna | |
| playcover | — | nessuna | |
| portmaster | — | nessuna | |
| postiz | — | nessuna | |
| powertoys | — | nessuna | |
| prestashop | — | nessuna | |
| quickrecorder | — | nessuna | |
| ragflow | — | nessuna | |
| rectangle | — | nessuna | |
| saleor | — | nessuna | |
| screentogif | — | nessuna | |
| sendportal | — | nessuna | |
| sharex | — | nessuna | |
| shlink | — | nessuna | |
| shutter-encoder | — | nessuna | |
| signal-desktop | `org.signal.Signal` | indirizzo giusto, id non verificato | no |
| sillytavern | — | nessuna | |
| simplelogin | `ar.com.pilas_engine.App` | per nome | no |
| simplewall | — | nessuna | |
| sketchybar | — | nessuna | |
| sloth | — | nessuna | |
| speech-note | `net.mkiol.SpeechNote` | certo | sì |
| stats | — | nessuna | |
| suitecrm | — | nessuna | |
| sumatrapdf | — | nessuna | |
| swiftbar | — | nessuna | |
| syncthing-macos | — | nessuna | |
| system-informer | — | nessuna | |
| tailscale-linux | — | nessuna | |
| technitium-dns-server | — | nessuna | |
| text-grab | — | nessuna | |
| tigervnc | `org.tigervnc.vncviewer` | indirizzo giusto, id non verificato | no |
| timeshift | — | nessuna | |
| timesketch | — | nessuna | |
| tunnelblick | — | nessuna | |
| twenty | — | nessuna | |
| umami | — | nessuna | |
| uptime | — | nessuna | |
| vaultwarden | — | nessuna | |
| videolingo | — | nessuna | |
| virtualbuddy | — | nessuna | |
| vorssaint | — | nessuna | |
| wazuh | — | nessuna | |
| webodm | — | nessuna | |
| weknora | — | nessuna | |
| wg-easy | — | nessuna | |
| wgdashboard | — | nessuna | |
| whisper-webui | — | nessuna | |
| wiki-js | — | nessuna | |
| woocommerce | — | nessuna | |
| wwdc | — | nessuna | |
| yourls | — | nessuna | |
| zammad | — | nessuna | |
| zoraxy | — | nessuna | |

## Windows x64: app per app

| App | Id winget | Versione | Copertura | Tipo | Passa | Installabile oggi |
|---|---|---|---|---|---|---|
| ackee | — | | nessuna | | no | |
| addyio | — | | nessuna | | no | |
| aionui | `iOfficeAI.AionUi` | 2.2.2 | certo | `nullsoft` | sì | sì |
| aliasvault | — | | nessuna | | no | |
| alpaca | — | | nessuna | | no | |
| alttab | — | | nessuna | | no | |
| amethyst | `Geoxor.Amethyst` | 2.1.8 | per nome | `?` | no | no |
| apache-superset | — | | nessuna | | no | |
| arkime | — | | nessuna | | no | |
| audacious | `Audacious.MediaPlayer` | 4.6.2 | certo | `nullsoft` | sì | sì |
| audiobookshelf | — | | nessuna | | no | |
| authelia | — | | nessuna | | no | |
| authentik-community | — | | nessuna | | no | |
| back-in-time | — | | nessuna | | no | |
| background-music | — | | nessuna | | no | |
| bagisto | — | | nessuna | | no | |
| boring-notch | — | | nessuna | | no | |
| bottles | — | | nessuna | | no | |
| bunkerweb | — | | nessuna | | no | |
| calibre-web | — | | nessuna | | no | |
| capso | — | | nessuna | | no | |
| celluloid | — | | nessuna | | no | |
| chartdb | — | | nessuna | | no | |
| checkmate | `Sjord.Checkmate` | 0.21 | per nome | `?` | no | no |
| clipy | — | | nessuna | | no | |
| cloudcli | — | | nessuna | | no | |
| cloudcompare | `CloudCompare.CloudCompare` | 2.13.2 (07-06-2024) | certo | `inno` | sì | sì |
| codeedit | — | | nessuna | | no | |
| coolify | — | | nessuna | | no | |
| corteza | — | | nessuna | | no | |
| coteditor | — | | nessuna | | no | |
| cryptpad | — | | nessuna | | no | |
| defectdojo-community | — | | nessuna | | no | |
| dependency-track | — | | nessuna | | no | |
| dfir-iris | — | | nessuna | | no | |
| dittofeed | — | | nessuna | | no | |
| dockdoor | — | | nessuna | | no | |
| docmost | — | | nessuna | | no | |
| docs | — | | nessuna | | no | |
| docsgpt | — | | nessuna | | no | |
| documenso | — | | nessuna | | no | |
| docuseal | — | | nessuna | | no | |
| dolibarr | — | | nessuna | | no | |
| dozzle | — | | nessuna | | no | |
| drawdb | — | | nessuna | | no | |
| dust3d | `JeremyHu.Dust3D` | 1.0.0-rc.9 | certo | `zip` | sì | sì |
| easyappointments | — | | nessuna | | no | |
| easydict | — | | nessuna | | no | |
| ebook2audiobook | — | | nessuna | | no | |
| element | `Element.Element` | 1.12.36 | certo | `exe` | sì | sì |
| enchanted-llm | — | | nessuna | | no | |
| erpnext | — | | nessuna | | no | |
| espocrm | — | | nessuna | | no | |
| etherpad | — | | nessuna | | no | |
| euro-office | — | | nessuna | | no | |
| excalidraw | — | | nessuna | | no | |
| famistudio | `BleuBleu.FamiStudio` | 4.5.4 | certo | `zip` | sì | sì |
| finicky | — | | nessuna | | no | |
| firefly-iii | — | | nessuna | | no | |
| flowblade | — | | nessuna | | no | |
| foliate | — | | nessuna | | no | |
| formbricks | — | | nessuna | | no | |
| frappe-crm | `NFON.Cloudya.CRM` | 2.4.0 | per nome | `zip` | no | no |
| frappe-helpdesk | — | | nessuna | | no | |
| freefield | — | | nessuna | | no | |
| freshrss | — | | nessuna | | no | |
| gatus | — | | nessuna | | no | |
| ghidra | — | | nessuna | | no | |
| ghost | — | | nessuna | | no | |
| gifski | `ImageOptim.gifski` | 1.14.4 | per nome | `wix` | no | no |
| glances | — | | nessuna | | no | |
| glpi | — | | nessuna | | no | |
| grafana | `GrafanaLabs.Grafana.OSS` | 13.4.0 | certo | `wix` | sì | no |
| grass-gis | — | | nessuna | | no | |
| gromit | — | | nessuna | | no | |
| hammerspoon | — | | nessuna | | no | |
| harbor | `GoHarbor.Harbor` | 0.0.28 | per nome | `zip` | no | no |
| headplane | — | | nessuna | | no | |
| headscale-ui | — | | nessuna | | no | |
| healthchecks | — | | nessuna | | no | |
| hermes-agent | `fathah.HermesDesktop` | 0.7.9 | per nome | `nullsoft` | no | no |
| heyform | — | | nessuna | | no | |
| hidden-bar | — | | nessuna | | no | |
| home-assistant | `BellSoft.LibericaNIK.22.JDK11.Core` | 22.3.5 | per nome | `wix` | no | no |
| hyperframes | — | | nessuna | | no | |
| ice | — | | nessuna | | no | |
| iina | — | | nessuna | | no | |
| immich | — | | nessuna | | no | |
| infisical | `infisical.infisical` | 0.45.19 | per nome | `zip` | no | no |
| input-remapper | — | | nessuna | | no | |
| invidious | — | | nessuna | | no | |
| invoiceplane | — | | nessuna | | no | |
| invoiceshelf | — | | nessuna | | no | |
| invoke-community | `InvokeAI,Inc.InvokeCommunityEdition` | 1.9.0-post.1 | per nome | `nullsoft` | no | no |
| jellyfin | — | | nessuna | | no | |
| kanboard | — | | nessuna | | no | |
| kaneo | — | | nessuna | | no | |
| karabiner-elements | — | | nessuna | | no | |
| karakeep | — | | nessuna | | no | |
| keila | — | | nessuna | | no | |
| keycastr | — | | nessuna | | no | |
| keycloak | — | | nessuna | | no | |
| kimai | — | | nessuna | | no | |
| kooha | — | | nessuna | | no | |
| krayin | — | | nessuna | | no | |
| langflow | `Langflow.Langflow` | 1.13.1 | certo | `wix` | sì | no |
| leantime | — | | nessuna | | no | |
| librenms | — | | nessuna | | no | |
| librepcb | `LibrePCB.LibrePCB` | 2.1.1 | certo | `inno` | sì | sì |
| libretranslate | — | | nessuna | | no | |
| linearmouse | — | | nessuna | | no | |
| live-captions | `haberwooki.LiveCaptions` | 0.4.3 | per nome | `inno` | no | no |
| live-helper-chat | — | | nessuna | | no | |
| loop-macos | — | | nessuna | | no | |
| lulu | — | | nessuna | | no | |
| maccy | — | | nessuna | | no | |
| macshot | — | | nessuna | | no | |
| macvim | — | | nessuna | | no | |
| mailcow-dockerized | — | | nessuna | | no | |
| malcolm | — | | nessuna | | no | |
| markedit | — | | nessuna | | no | |
| matomo | — | | nessuna | | no | |
| mautic | — | | nessuna | | no | |
| meetingbar | — | | nessuna | | no | |
| meshcentral | — | | nessuna | | no | |
| meshroom | — | | nessuna | | no | |
| misp | — | | nessuna | | no | |
| mist | — | | nessuna | | no | |
| mixpost-lite | — | | nessuna | | no | |
| mixxx-dj-software | `Mixxx.Mixxx` | 2.5.6 | certo | `wix` | sì | no |
| monitorcontrol | — | | nessuna | | no | |
| netalertx | — | | nessuna | | no | |
| netbox | — | | nessuna | | no | |
| netnewswire | — | | nessuna | | no | |
| nextcloud-files | `Bitvise.SSH.Server` | 9.69 | per nome | `exe` | no | no |
| nginx-proxy-manager | — | | nessuna | | no | |
| node-red | — | | nessuna | | no | |
| novnc | — | | nessuna | | no | |
| ntopng | — | | nessuna | | no | |
| open-brush | — | | nessuna | | no | |
| open-notebook | — | | nessuna | | no | |
| openclaw | — | | nessuna | | no | |
| opencti | — | | nessuna | | no | |
| openinterminal | — | | nessuna | | no | |
| openmaic | — | | nessuna | | no | |
| openmtp | — | | nessuna | | no | |
| openobserve | `openobserve.openobserve` | 0.14.5 | certo | `zip` | sì | sì |
| openproject | — | | nessuna | | no | |
| opensearch-dashboards | — | | nessuna | | no | |
| opensnitch | — | | nessuna | | no | |
| openttd | `OpenTTD.OpenTTD` | 15.3 | certo | `nullsoft` | sì | sì |
| opnform | — | | nessuna | | no | |
| osaurus | — | | nessuna | | no | |
| pangolin | `Fossorial.Pangolin` | 0.19.0 | per nome | `wix` | no | no |
| paperless-ngx | — | | nessuna | | no | |
| passbolt-community | — | | nessuna | | no | |
| penpot | — | | nessuna | | no | |
| pensieve | — | | nessuna | | no | |
| photodemon | `tannerhelland.PhotoDemon` | 2025.4 | certo | `zip` | sì | sì |
| pi-hole | — | | nessuna | | no | |
| pika-color | — | | nessuna | | no | |
| plakar-community | — | | nessuna | | no | |
| plane | — | | nessuna | | no | |
| playcover | — | | nessuna | | no | |
| portainer-ce | — | | nessuna | | no | |
| portmaster | `Safing.Portmaster` | 2.2.9 | certo | `nullsoft` | sì | sì |
| postiz | — | | nessuna | | no | |
| prestashop | — | | nessuna | | no | |
| qgis | `OSGeo.QGIS` | 4.2.3 | certo | `wix` | sì | no |
| quickrecorder | — | | nessuna | | no | |
| rectangle | — | | nessuna | | no | |
| rescuezilla | — | | nessuna | | no | |
| saleor | — | | nessuna | | no | |
| scummvm | `ScummVM.ScummVM` | 2026.4.0 | per nome | `?` | no | no |
| sendportal | — | | nessuna | | no | |
| shlink | — | | nessuna | | no | |
| shutter-encoder | `PaulPacifico.ShutterEncoder` | 20.5 | certo | `inno` | sì | sì |
| signal-desktop | — | | nessuna | | no | |
| sillytavern | — | | nessuna | | no | |
| simplelogin | `Brows.App` | 0.104.0.61 | per nome | `wix` | no | no |
| sketchybar | — | | nessuna | | no | |
| sloth | — | | nessuna | | no | |
| speech-note | — | | nessuna | | no | |
| stats | — | | nessuna | | no | |
| strawberry-music-player | — | | nessuna | | no | |
| suitecrm | — | | nessuna | | no | |
| sumatrapdf | `SumatraPDF.SumatraPDF` | 3.6.1 | certo | `exe` | sì | sì |
| swiftbar | — | | nessuna | | no | |
| syncthing-macos | — | | nessuna | | no | |
| tailscale-linux | `Tailscale.Tailscale` | 1.106.4 | certo | `burn` | sì | no |
| technitium-dns-server | `haneWIN.DNSServer` | 2.0.17.0 | per nome | `?` | no | no |
| tigervnc | `TigerVNC.TigerVNC` | 1.16.2 | per nome | `inno` | no | no |
| timeshift | — | | nessuna | | no | |
| timesketch | — | | nessuna | | no | |
| trayscale | — | | nessuna | | no | |
| tunnelblick | — | | nessuna | | no | |
| twenty | — | | nessuna | | no | |
| umami | — | | nessuna | | no | |
| ungoogled-chromium | `eloston.ungoogled-chromium` | 157.0.8103.78 | per nome | `exe` | no | no |
| uptime | — | | nessuna | | no | |
| utm | — | | nessuna | | no | |
| vaultwarden | — | | nessuna | | no | |
| video-downloader | `APPIT.VideoDownloader` | 0.7.3 | per nome | `wix` | no | no |
| videolingo | — | | nessuna | | no | |
| virt-manager | — | | nessuna | | no | |
| virtualbuddy | — | | nessuna | | no | |
| vokoscreenng | — | | nessuna | | no | |
| vorssaint | — | | nessuna | | no | |
| vorta | — | | nessuna | | no | |
| wazuh | — | | nessuna | | no | |
| weknora | — | | nessuna | | no | |
| wg-easy | — | | nessuna | | no | |
| wg-portal | — | | nessuna | | no | |
| wgdashboard | — | | nessuna | | no | |
| whisper-webui | — | | nessuna | | no | |
| wiki-js | `RCharan.wiki` | 1.0 | per nome | `inno` | no | no |
| woocommerce | — | | nessuna | | no | |
| wwdc | — | | nessuna | | no | |
| yourls | — | | nessuna | | no | |
| zammad | — | | nessuna | | no | |
| zitadel | — | | nessuna | | no | |
