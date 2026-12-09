# Installare su tutti i sistemi: cosa sbloccano Homebrew, Flathub e winget

Studio a numeri del 2026-12-09, nessun codice di prodotto. Cosa si misura e come si decide: docstring di `tools/studio_installa_su_tutte.py`. Si rilancia con:

```bash
python3 tools/studio_installa_su_tutte.py --cache CARTELLA_DI_LAVORO
```

Le app di partenza sono quelle che lo standard ferma con «nessun pacchetto dell'autore per questo sistema» (`docs/verification/standard-installabile/esiti.json`). «Certo» = l'indirizzo è dentro il repository della scheda; «per nome» = stesso nome, da confermare a mano, non si conta.

## Totali per sistema

| Sistema | App senza pacchetto | Fonte | Copertura certa | Per nome (da confermare) | Passano lo standard (hash di file) |
|---|---:|---|---:|---:|---:|
| Mac arm64 | 201 | Homebrew cask | 21 | 5 | 13 |
| Linux x64 | 198 | Flathub | 6 | 3 | 0 (nessun hash di file su Flathub) |
| Windows x64 | 221 | winget | 19 | 18 | 14 |

Di quelle di winget che passano, il launcher installa già oggi (exe NSIS/Inno, zip): 14; gli altri tipi (msi, msix) no.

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

- «Certo» è una regola automatica (indirizzo nel repository o stesso dominio e stesso nome), non una verifica a mano: prima di costruire un'installazione su una fonte, le righe che interessano vanno guardate una per una.
- Homebrew: il cask mette l'architettura nell'indirizzo, non in un campo; «solo Intel» è letto dal nome del file. Un cask ha un solo hash per file e aggiorna il suo indirizzo a ogni versione: un esito vale come quello dello standard (30 giorni).
- Flathub: la copertura c'è, l'hash di un file no (OSTree). Per usarlo serve un modo di installare che lo firmi per conto suo (`flatpak`), cioè una scelta nuova, non un'altra riga del dato.
- winget: la versione più alta è letta dai numeri, e dei tipi di installer solo exe (NSIS, Inno) e zip sono già installabili; msi e msix no. Gli indirizzi sono dei produttori: lo studio non scarica nessun pacchetto.
- Le app «senza pacchetto» sono quelle che lo standard ha già fermato per quel solo motivo: stelle e release fresca sono già a posto.
- Non provato dal vivo: nessuna installazione, nessun download dei pacchetti.

## Mac arm64: app per app

| App | Cask | Versione | Copertura | Formato | Passa | Note |
|---|---|---|---|---|---|---|
| ackee | — | | nessuna | | no | |
| addyio | — | | nessuna | | no | |
| aliasvault | — | | nessuna | | no | |
| alpaca | — | | nessuna | | no | |
| amnezia-vpn | `amneziavpn` | 5.1.1.10 | certo | `.pkg` | no | solo Intel |
| angryip | `angry-ip-scanner` | 3.9.3 | certo | `.zip` | no | disabilitato |
| apache-superset | `paradev` | 2.0.16 | per nome | `.dmg` | no |  |
| arkime | — | | nessuna | | no | |
| audacious | — | | nessuna | | no | |
| audiobookshelf | — | | nessuna | | no | |
| authelia | — | | nessuna | | no | |
| authentik-community | — | | nessuna | | no | |
| back-in-time | — | | nessuna | | no | |
| bagisto | — | | nessuna | | no | |
| bleachbit | — | | nessuna | | no | |
| bottles | — | | nessuna | | no | |
| bunkerweb | — | | nessuna | | no | |
| calibre-web | — | | nessuna | | no | |
| celluloid | — | | nessuna | | no | |
| chartdb | — | | nessuna | | no | |
| checkmate | — | | nessuna | | no | |
| cherrytree | — | | nessuna | | no | |
| cloudcli | — | | nessuna | | no | |
| cloudcompare | `cloudcompare` | 2.13.2 | per nome | `.dmg` | no |  |
| comfyui | — | | nessuna | | no | |
| coolify | — | | nessuna | | no | |
| corteza | — | | nessuna | | no | |
| cryptpad | — | | nessuna | | no | |
| defectdojo-community | — | | nessuna | | no | |
| dependency-track | — | | nessuna | | no | |
| dfir-iris | — | | nessuna | | no | |
| dittofeed | — | | nessuna | | no | |
| docmost | — | | nessuna | | no | |
| docs | — | | nessuna | | no | |
| docsgpt | — | | nessuna | | no | |
| documenso | — | | nessuna | | no | |
| docuseal | — | | nessuna | | no | |
| dolibarr | — | | nessuna | | no | |
| dozzle | — | | nessuna | | no | |
| drawdb | — | | nessuna | | no | |
| easyappointments | — | | nessuna | | no | |
| ebook2audiobook | — | | nessuna | | no | |
| enchanted-llm | — | | nessuna | | no | |
| erpnext | — | | nessuna | | no | |
| espocrm | — | | nessuna | | no | |
| etherpad | — | | nessuna | | no | |
| euro-office | — | | nessuna | | no | |
| excalidraw | — | | nessuna | | no | |
| firefly-iii | — | | nessuna | | no | |
| flow-launcher | — | | nessuna | | no | |
| flowblade | — | | nessuna | | no | |
| foliate | — | | nessuna | | no | |
| formbricks | — | | nessuna | | no | |
| frappe-crm | — | | nessuna | | no | |
| frappe-helpdesk | — | | nessuna | | no | |
| freefield | — | | nessuna | | no | |
| freshrss | — | | nessuna | | no | |
| ganttproject | `ganttproject` | 3.3.3323 | certo | `.dmg` | sì |  |
| gatus | — | | nessuna | | no | |
| ghidra | — | | nessuna | | no | |
| ghost | — | | nessuna | | no | |
| gifski | — | | nessuna | | no | |
| glances | — | | nessuna | | no | |
| glpi | — | | nessuna | | no | |
| grafana | — | | nessuna | | no | |
| grass-gis | — | | nessuna | | no | |
| gromit | — | | nessuna | | no | |
| harbor | — | | nessuna | | no | |
| headplane | — | | nessuna | | no | |
| headscale-ui | — | | nessuna | | no | |
| healthchecks | — | | nessuna | | no | |
| hermes-agent | — | | nessuna | | no | |
| heyform | — | | nessuna | | no | |
| home-assistant | `home-assistant` | 2026.12.0,2026.3418 | certo | `.zip` | sì |  |
| hydrus | `hydrus-network` | 636 | certo | `.zip` | no | deprecato |
| hyperframes | `hyperframes` | 1597,01f2f10fc | certo | `.zip` | sì |  |
| immich | — | | nessuna | | no | |
| infisical | — | | nessuna | | no | |
| input-remapper | — | | nessuna | | no | |
| invidious | — | | nessuna | | no | |
| invoiceplane | — | | nessuna | | no | |
| invoiceshelf | — | | nessuna | | no | |
| jellyfin | `jellyfin` | 12.4 | certo | `.dmg` | sì |  |
| kanboard | — | | nessuna | | no | |
| kaneo | — | | nessuna | | no | |
| karakeep | — | | nessuna | | no | |
| keila | — | | nessuna | | no | |
| keycloak | — | | nessuna | | no | |
| kimai | — | | nessuna | | no | |
| koboldcpp | — | | nessuna | | no | |
| kooha | — | | nessuna | | no | |
| krayin | — | | nessuna | | no | |
| langflow | `langflow` | 1.13.1,v1.13.1 | certo | `.dmg` | sì |  |
| leantime | — | | nessuna | | no | |
| librenms | — | | nessuna | | no | |
| libretranslate | — | | nessuna | | no | |
| live-captions | — | | nessuna | | no | |
| live-helper-chat | — | | nessuna | | no | |
| mailcow-dockerized | — | | nessuna | | no | |
| malcolm | — | | nessuna | | no | |
| matomo | — | | nessuna | | no | |
| mautic | — | | nessuna | | no | |
| meshcentral | — | | nessuna | | no | |
| meshroom | — | | nessuna | | no | |
| misp | — | | nessuna | | no | |
| mister-download-manager | — | | nessuna | | no | |
| mixpost-lite | — | | nessuna | | no | |
| mixxx-dj-software | `mixxx` | 2.5.6 | certo | `.dmg` | sì |  |
| mouzi | — | | nessuna | | no | |
| mumble | `mumble` | 1.5.901 | certo | `.dmg` | no | disabilitato |
| netalertx | — | | nessuna | | no | |
| netbox | — | | nessuna | | no | |
| nextcloud-desktop | — | | nessuna | | no | |
| nextcloud-files | — | | nessuna | | no | |
| nginx-proxy-manager | — | | nessuna | | no | |
| node-red | — | | nessuna | | no | |
| novnc | — | | nessuna | | no | |
| ntopng | — | | nessuna | | no | |
| nvda | — | | nessuna | | no | |
| open-notebook | — | | nessuna | | no | |
| opencti | — | | nessuna | | no | |
| openinterminal | `openineditor-lite` | 1.2.8 | certo | `.zip` | sì |  |
| openmaic | — | | nessuna | | no | |
| openobserve | — | | nessuna | | no | |
| openproject | — | | nessuna | | no | |
| opensearch-dashboards | — | | nessuna | | no | |
| openshot-video-editor | `openshot-video-editor` | 4.3.0 | certo | `.dmg` | no | solo Intel |
| opensnitch | — | | nessuna | | no | |
| opnform | — | | nessuna | | no | |
| pangolin | `pangolin` | 0.16.0 | certo | `(altro)` | sì |  |
| paperless-ngx | — | | nessuna | | no | |
| passbolt-community | — | | nessuna | | no | |
| pdf4qt | — | | nessuna | | no | |
| pdfarranger | — | | nessuna | | no | |
| penpot | — | | nessuna | | no | |
| pensieve | — | | nessuna | | no | |
| photodemon | — | | nessuna | | no | |
| pi-hole | — | | nessuna | | no | |
| plane | `plane` | 3.0.4,261118mx4cwkker | certo | `.dmg` | sì |  |
| pocket-id | — | | nessuna | | no | |
| portainer-ce | — | | nessuna | | no | |
| portmaster | — | | nessuna | | no | |
| postiz | — | | nessuna | | no | |
| powertoys | — | | nessuna | | no | |
| prestashop | — | | nessuna | | no | |
| qalculate | — | | nessuna | | no | |
| qbittorrent | `qbittorrent` | 5.2.3 | certo | `.dmg` | no | disabilitato |
| qgis | `qgis` | 4.4.0 | certo | `.dmg` | sì |  |
| ragflow | — | | nessuna | | no | |
| rescuezilla | — | | nessuna | | no | |
| rnote | `rnote` | 0.14.2+239 | certo | `.dmg` | sì |  |
| saber | — | | nessuna | | no | |
| saleor | — | | nessuna | | no | |
| screentogif | — | | nessuna | | no | |
| sendportal | — | | nessuna | | no | |
| sftpgo | — | | nessuna | | no | |
| sharex | — | | nessuna | | no | |
| shlink | — | | nessuna | | no | |
| shutter-encoder | `shutter-encoder` | 20.5 | certo | `.pkg` | no | senza sha256 (no_check) |
| sillytavern | — | | nessuna | | no | |
| simplelogin | — | | nessuna | | no | |
| simplewall | — | | nessuna | | no | |
| sketchybar | — | | nessuna | | no | |
| speech-note | — | | nessuna | | no | |
| strawberry-music-player | `strawberry` | 1.1.4 | per nome | `.dmg` | no |  |
| suitecrm | — | | nessuna | | no | |
| sumatrapdf | — | | nessuna | | no | |
| system-informer | — | | nessuna | | no | |
| tailscale-linux | `tailscale-app` | 1.106.4 | certo | `.pkg` | sì |  |
| taskexplorer | `taskexplorer` | 3.1.1 | per nome | `.zip` | no |  |
| technitium-dns-server | — | | nessuna | | no | |
| text-grab | — | | nessuna | | no | |
| timeshift | — | | nessuna | | no | |
| timesketch | — | | nessuna | | no | |
| trayscale | — | | nessuna | | no | |
| twenty | — | | nessuna | | no | |
| umami | — | | nessuna | | no | |
| umi-ocr | — | | nessuna | | no | |
| ungoogled-chromium | `ungoogled-chromium` | 158.0.8127.88-1.1 | per nome | `.dmg` | no |  |
| uptime | — | | nessuna | | no | |
| v2raya | — | | nessuna | | no | |
| vaultwarden | — | | nessuna | | no | |
| velociraptor | — | | nessuna | | no | |
| video-downloader | — | | nessuna | | no | |
| videolingo | — | | nessuna | | no | |
| virt-manager | — | | nessuna | | no | |
| vokoscreenng | — | | nessuna | | no | |
| wazuh | — | | nessuna | | no | |
| webodm | — | | nessuna | | no | |
| weknora | — | | nessuna | | no | |
| wg-easy | — | | nessuna | | no | |
| wg-portal | — | | nessuna | | no | |
| wgdashboard | — | | nessuna | | no | |
| whisper-webui | — | | nessuna | | no | |
| wiki-js | — | | nessuna | | no | |
| woocommerce | — | | nessuna | | no | |
| yourls | — | | nessuna | | no | |
| yubico-authenticator | `yubico-authenticator` | 7.5.0 | certo | `.dmg` | sì |  |
| zammad | — | | nessuna | | no | |
| zeal | `zeal` | 0.9.2 | certo | `(altro)` | no | solo Intel |
| zoraxy | — | | nessuna | | no | |

## Linux x64: app per app

| App | Id Flathub | Copertura | Verificata da Flathub |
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
| ghidra | `org.ghidra_sre.Ghidra` | certo | no |
| ghost | — | nessuna | |
| gifski | — | nessuna | |
| github-desktop | `io.github.shiftey.Desktop` | certo | no |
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
| signal-desktop | `org.signal.Signal` | certo | no |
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
| tigervnc | `org.tigervnc.vncviewer` | certo | no |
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
| grafana | `GrafanaLabs.Grafana.OSS` | 13.4.0 | certo | `wix` | no | no |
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
| langflow | `Langflow.Langflow` | 1.13.1 | certo | `wix` | no | no |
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
| mixxx-dj-software | `Mixxx.Mixxx` | 2.5.6 | certo | `wix` | no | no |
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
| qgis | `OSGeo.QGIS` | 4.2.3 | certo | `wix` | no | no |
| quickrecorder | — | | nessuna | | no | |
| rectangle | — | | nessuna | | no | |
| rescuezilla | — | | nessuna | | no | |
| saleor | — | | nessuna | | no | |
| scummvm | `ScummVM.ScummVM` | 2026.4.0 | certo | `?` | no | no |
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
| tailscale-linux | `Tailscale.Tailscale` | 1.106.4 | certo | `burn` | sì | sì |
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
