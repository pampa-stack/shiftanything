# Candidate del lotto D (#329): le 286 schede non verificate su Linux x64

Stato di partenza: `main` `ccabf930` più la #347 (Koharu, ueli, Wasabi Wallet). Il catalogo ha 618 schede, 332 verificate su Linux x64 e **286 no**. Per ogni scheda con un repository GitHub ho letto la lista degli asset delle ultime 4 release (`gh api repos/<repo>/releases?per_page=4`, una chiamata per repository; per le app n–z con le stesse chiamate fatte per il lotto C) e ho cercato un pacchetto `.AppImage`, `.deb`, `.flatpak`, `.tar.*` o `.zip` per Linux x64 in una release stabile. La classificazione dei server e degli archivi è per nome file, non per apertura del pacchetto.

| Gruppo | Schede |
|---|---|
| Con pacchetto Linux x64 stabile (55) | 55 |
| Senza pacchetto Linux x64 stabile (210) | 210 |
| Senza release GitHub leggibile (21) | 21 |
| **Totale** | **286** |

Esiti (conteggio per tipo):

- non provata: 271
- non verificata: 8
- esclusa: 3
- verificata: 2
- non verificata (lotto D): 2

## Elenco

| id | Nome | Consegna | Esito | Riferimento |
|---|---|---|---|---|
| ackee | Ackee | self-hosted | non provata: nessun pacchetto linux x64 | — |
| addyio | addy.io | self-hosted | non provata: nessun pacchetto linux x64 | — |
| adguard-home | AdGuard Home | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| aerial | Aerial | desktop | non provata: nessun pacchetto linux x64 | — |
| aerospace | AeroSpace | desktop | non provata: solo pre-release | — |
| aionui | AionUi | desktop | non provata: nessun pacchetto linux x64 | — |
| aliasvault | AliasVault | self-hosted | non provata: nessun pacchetto linux x64 | — |
| alttab | AltTab | desktop | non provata: nessun pacchetto linux x64 | — |
| amethyst | Amethyst | desktop | non provata: nessun pacchetto linux x64 | — |
| amnezia-vpn | AmneziaVPN | desktop | non provata: nessun pacchetto linux x64 | — |
| anythingllm | AnythingLLM | desktop | verificata | [anythingllm](anythingllm/README.md) |
| apache-superset | Apache Superset | self-hosted | non provata: nessun pacchetto linux x64 | — |
| arkime | Arkime | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| audiobookshelf | Audiobookshelf | self-hosted | non provata: nessun pacchetto linux x64 | — |
| authelia | Authelia | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| authentik-community | authentik Community | self-hosted | non provata: nessun pacchetto linux x64 | — |
| azuracast | AzuraCast | self-hosted | non provata: solo pre-release | — |
| back-in-time | Back In Time | desktop | non provata: nessun pacchetto linux x64 | — |
| background-music | Background Music | desktop | non provata: nessun pacchetto linux x64 | — |
| backrest | Backrest | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| bagisto | Bagisto | self-hosted | non provata: nessun pacchetto linux x64 | — |
| beekeeper-studio | Beekeeper Studio | desktop | verificata | [beekeeper-studio](beekeeper-studio/README.md) |
| beszel | Beszel | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| boring-notch | Boring Notch | desktop | non provata: solo pre-release | — |
| bunkerweb | BunkerWeb Community | self-hosted | non provata: nessun pacchetto linux x64 | — |
| caesium | Caesium Image Compressor | desktop | non provata: nessun pacchetto linux x64 | — |
| calibre-web | Calibre-Web | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| capso | Capso | desktop | non provata: nessun pacchetto linux x64 | — |
| casdoor | Casdoor | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| celestia | Celestia | desktop | non provata: nessun pacchetto linux x64 | — |
| certimate | Certimate | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| chartdb | ChartDB | self-hosted | non provata: nessun pacchetto linux x64 | — |
| checkmate | Checkmate | self-hosted | non provata: nessun pacchetto linux x64 | — |
| checkmk-community | Checkmk Community | self-hosted | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| clipy | Clipy | desktop | non provata: nessun pacchetto linux x64 | — |
| cloudcli | CloudCLI UI | self-hosted | non provata: nessun pacchetto linux x64 | — |
| codeedit | CodeEdit | desktop | non provata: nessun pacchetto linux x64 | — |
| comfyui | ComfyUI | self-hosted | non provata: nessun pacchetto linux x64 | — |
| coolify | Coolify | self-hosted | non provata: nessun pacchetto linux x64 | — |
| corteza | Corteza | self-hosted | non provata: nessun pacchetto linux x64 | — |
| coteditor | CotEditor | desktop | non provata: nessun pacchetto linux x64 | — |
| cryptpad | CryptPad | self-hosted | non provata: nessun pacchetto linux x64 | — |
| deeptutor | DeepTutor | desktop | esclusa: un solo pacchetto Linux stabile (le release precedenti non ne hanno) | — |
| defectdojo-community | DefectDojo Community | self-hosted | non provata: nessun pacchetto linux x64 | — |
| dependency-track | OWASP Dependency-Track | self-hosted | non provata: nessun pacchetto linux x64 | — |
| dfir-iris | DFIR-IRIS | self-hosted | non provata: nessun pacchetto linux x64 | — |
| dittofeed | Dittofeed | self-hosted | non provata: solo pre-release | — |
| dockdoor | DockDoor Free | desktop | non provata: nessun pacchetto linux x64 | — |
| docmost | Docmost Community | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| docs | Teedy | self-hosted | non provata: nessun pacchetto linux x64 | — |
| docsgpt | DocsGPT | self-hosted | non provata: nessun pacchetto linux x64 | — |
| documenso | Documenso Community | self-hosted | non provata: nessun pacchetto linux x64 | — |
| docuseal | DocuSeal Community | self-hosted | non provata: nessun pacchetto linux x64 | — |
| dolibarr | Dolibarr | self-hosted | non provata: nessun pacchetto linux x64 | — |
| dozer | Dozer | desktop | non provata: nessun pacchetto linux x64 | — |
| dozzle | Dozzle | self-hosted | non provata: nessun pacchetto linux x64 | — |
| drawdb | drawDB | self-hosted | non provata: nessun pacchetto linux x64 | — |
| duplicati | Duplicati | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| easyappointments | Easy!Appointments | self-hosted | non provata: nessun pacchetto linux x64 | — |
| easydict | Easydict | desktop | non provata: nessun pacchetto linux x64 | — |
| easytier | EasyTier | desktop | non verificata (lotto D) | [easytier](non-verificate/easytier/README.md) |
| ebook2audiobook | ebook2audiobook | self-hosted | non provata: nessun pacchetto linux x64 | — |
| enchanted-llm | Enchanted | desktop | non provata: nessun pacchetto linux x64 | — |
| erpnext | ERPNext | self-hosted | non provata: nessun pacchetto linux x64 | — |
| espocrm | EspoCRM | self-hosted | non provata: nessun pacchetto linux x64 | — |
| etherpad | Etherpad | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| eul | eul | desktop | non provata: nessun pacchetto linux x64 | — |
| euro-office | Euro-Office | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| everywhere | Everywhere | desktop | non provata: solo pre-release | — |
| excalidraw | Excalidraw | self-hosted | non provata: nessun pacchetto linux x64 | — |
| ezbookkeeping | ezBookkeeping | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| finicky | Finicky | desktop | non provata: nessun pacchetto linux x64 | — |
| firefly-iii | Firefly III | self-hosted | non provata: nessun pacchetto linux x64 | — |
| firmware | Firmware | desktop | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| fleetdm | Fleet Free | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| flow-launcher | Flow Launcher | desktop | non provata: nessun pacchetto linux x64 | — |
| formbricks | Formbricks Community | self-hosted | non provata: nessun pacchetto linux x64 | — |
| frappe-crm | Frappe CRM | self-hosted | non provata: nessun pacchetto linux x64 | — |
| frappe-helpdesk | Frappe Helpdesk | self-hosted | non provata: nessun pacchetto linux x64 | — |
| freefield | Freefield | self-hosted | non provata: nessun pacchetto linux x64 | — |
| freshrss | FreshRSS | self-hosted | non provata: nessun pacchetto linux x64 | — |
| game-save-manager | Game Save Manager | desktop | non verificata (lotto D) | [game-save-manager](non-verificate/game-save-manager/README.md) |
| gatus | Gatus | self-hosted | non provata: nessun pacchetto linux x64 | — |
| ghidra | Ghidra | desktop | non provata: nessun pacchetto linux x64 | — |
| ghost | Ghost | self-hosted | non provata: nessun pacchetto linux x64 | — |
| gifski | Gifski | desktop | non provata: nessun pacchetto linux x64 | — |
| github-desktop | GitHub Desktop | desktop | non provata: archivio o ZIP che il launcher non installa | — |
| glances | Glances | self-hosted | non provata: nessun pacchetto linux x64 | — |
| glpi | GLPI Community | self-hosted | non provata: nessun pacchetto linux x64 | — |
| gmpublisher | gmpublisher | desktop | non provata: archivio o ZIP che il launcher non installa | — |
| grafana | Grafana OSS | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| graphite | Graphite | web | non provata: solo pre-release | — |
| grass-gis | GRASS GIS | desktop | non provata: nessun pacchetto linux x64 | — |
| guacamole | Apache Guacamole | self-hosted | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| gui-for-singbox | GUI.for.SingBox | desktop | non provata: archivio o ZIP che il launcher non installa | — |
| hammerspoon | Hammerspoon | desktop | non provata: nessun pacchetto linux x64 | — |
| harbor | Harbor | self-hosted | non provata: nessun pacchetto linux x64 | — |
| headplane | Headplane | self-hosted | non provata: nessun pacchetto linux x64 | — |
| headscale-ui | Headscale UI | self-hosted | non provata: nessun pacchetto linux x64 | — |
| healthchecks | Healthchecks | self-hosted | non provata: nessun pacchetto linux x64 | — |
| hermes-agent | Hermes Agent | desktop | non provata: nessun pacchetto linux x64 | — |
| heyform | HeyForm | self-hosted | non provata: nessun pacchetto linux x64 | — |
| hidden-bar | Hidden Bar | desktop | non provata: nessun pacchetto linux x64 | — |
| home-assistant | Home Assistant | self-hosted | non provata: nessun pacchetto linux x64 | — |
| hyperframes | HyperFrames Browser Editor | self-hosted | non provata: nessun pacchetto linux x64 | — |
| ice | Ice | desktop | non provata: nessun pacchetto linux x64 | — |
| iina | IINA | desktop | non provata: nessun pacchetto linux x64 | — |
| imageoptim | ImageOptim | desktop | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| immich | Immich | self-hosted | non provata: nessun pacchetto linux x64 | — |
| infisical | Infisical Community | self-hosted | non provata: nessun pacchetto linux x64 | — |
| input-remapper | Input Remapper | desktop | non verificata: ciclo passato ma esito negativo | [cicli-linux-lotto-ax42](../cicli-linux-lotto-ax42/README.md) |
| invidious | Invidious | self-hosted | non provata: nessun pacchetto linux x64 | — |
| invoiceplane | InvoicePlane | self-hosted | non provata: nessun pacchetto linux x64 | — |
| invoiceshelf | InvoiceShelf 2 | self-hosted | non provata: nessun pacchetto linux x64 | — |
| iterm2 | iTerm2 | desktop | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| itsycal | Itsycal | desktop | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| jellyfin | Jellyfin | self-hosted | non provata: nessun pacchetto linux x64 | — |
| kanboard | Kanboard | self-hosted | non provata: nessun pacchetto linux x64 | — |
| kaneo | Kaneo | self-hosted | non provata: nessun pacchetto linux x64 | — |
| kap | Kap | desktop | non provata: nessun pacchetto linux x64 | — |
| karabiner-elements | Karabiner-Elements | desktop | non provata: nessun pacchetto linux x64 | — |
| karakeep | Karakeep | self-hosted | non provata: nessun pacchetto linux x64 | — |
| keila | Keila | self-hosted | non provata: nessun pacchetto linux x64 | — |
| keycastr | KeyCastr | desktop | non provata: nessun pacchetto linux x64 | — |
| keycloak | Keycloak | self-hosted | non provata: nessun pacchetto linux x64 | — |
| kimai | Kimai | self-hosted | non provata: nessun pacchetto linux x64 | — |
| krayin | Krayin CRM | self-hosted | non provata: nessun pacchetto linux x64 | — |
| langflow | Langflow | self-hosted | non provata: nessun pacchetto linux x64 | — |
| leantime | Leantime | self-hosted | non provata: nessun pacchetto linux x64 | — |
| librechat | LibreChat | self-hosted | non provata: solo pre-release | — |
| librenms | LibreNMS | self-hosted | non provata: nessun pacchetto linux x64 | — |
| libretranslate | LibreTranslate | self-hosted | non provata: nessun pacchetto linux x64 | — |
| linearmouse | LinearMouse | desktop | non provata: nessun pacchetto linux x64 | — |
| listmonk | listmonk | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| live-helper-chat | Live Helper Chat | self-hosted | non provata: nessun pacchetto linux x64 | — |
| loop-macos | Loop | desktop | non provata: nessun pacchetto linux x64 | — |
| lulu | LuLu | desktop | non provata: nessun pacchetto linux x64 | — |
| maccy | Maccy | desktop | non provata: nessun pacchetto linux x64 | — |
| macshot | macshot | desktop | non provata: nessun pacchetto linux x64 | — |
| macvim | MacVim | desktop | non provata: nessun pacchetto linux x64 | — |
| magpie | Magpie | desktop | non provata: nessun pacchetto linux x64 | — |
| mailcow-dockerized | mailcow | self-hosted | non provata: nessun pacchetto linux x64 | — |
| malcolm | Malcolm | self-hosted | non provata: nessun pacchetto linux x64 | — |
| markedit | MarkEdit | desktop | non provata: nessun pacchetto linux x64 | — |
| markeron | MarkerOn | desktop | non provata: archivio o ZIP che il launcher non installa | — |
| matomo | Matomo On-Premise | self-hosted | non provata: solo pre-release | — |
| mautic | Mautic | self-hosted | non provata: nessun pacchetto linux x64 | — |
| meetily | Meetily Community | desktop | esclusa: un solo pacchetto Linux stabile | [cicli-linux-B-7dic](../cicli-linux-B-7dic/README.md) |
| meetingbar | MeetingBar | desktop | non provata: nessun pacchetto linux x64 | — |
| memos | Memos | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| meshcentral | MeshCentral | self-hosted | non provata: nessun pacchetto linux x64 | — |
| meshroom | Meshroom | desktop | non provata: nessun pacchetto linux x64 | — |
| misp | MISP | self-hosted | non provata: nessun pacchetto linux x64 | — |
| mist | Mist | desktop | non provata: nessun pacchetto linux x64 | — |
| mixpost-lite | Mixpost Lite | self-hosted | non provata: nessun pacchetto linux x64 | — |
| monitorcontrol | MonitorControl | desktop | non provata: nessun pacchetto linux x64 | — |
| mouzi | Mouzi | desktop | non verificata: la 0.2.1 parte solo nella barra di sistema | [cicli-linux-lotto-mz](../cicli-linux-lotto-mz/README.md) |
| navidrome | Navidrome | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| netalertx | NetAlertX | self-hosted | non provata: nessun pacchetto linux x64 | — |
| netbird | NetBird self-hosted | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| netbox | NetBox Community | self-hosted | non provata: nessun pacchetto linux x64 | — |
| netnewswire | NetNewsWire | desktop | non provata: solo pre-release | — |
| nextcloud-calendar | Nextcloud Calendar | self-hosted | non provata: nessun pacchetto linux x64 | — |
| nextcloud-files | Nextcloud Files | self-hosted | non provata: solo pre-release | — |
| nginx-proxy-manager | Nginx Proxy Manager | self-hosted | non provata: nessun pacchetto linux x64 | — |
| nimbalyst | Nimbalyst | desktop | esclusa: una sola release stabile con pacchetto Linux | [cicli-linux-B-7dic](../cicli-linux-B-7dic/README.md) |
| node-red | Node-RED | self-hosted | non provata: nessun pacchetto linux x64 | — |
| novnc | noVNC | self-hosted | non provata: nessun pacchetto linux x64 | — |
| ntopng | ntopng Community | self-hosted | non provata: nessun pacchetto linux x64 | — |
| nvda | NVDA | desktop | non provata: nessun pacchetto linux x64 | — |
| odysseus | Odysseus | self-hosted | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| ollama | Ollama | desktop | non provata: server o strumento senza finestra (criterio da decidere) | — |
| open-brush | Open Brush | desktop | non provata: solo pre-release | — |
| open-dronelog | Open DroneLog | desktop | non verificata | [open-dronelog](../cicli-linux-026-c/non-verificate/open-dronelog/README.md) |
| open-notebook | Open Notebook | self-hosted | non provata: nessun pacchetto linux x64 | — |
| opencti | OpenCTI Community | self-hosted | non provata: nessun pacchetto linux x64 | — |
| opengame | OpenGame | self-hosted | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| openinterminal | OpenInTerminal | desktop | non provata: nessun pacchetto linux x64 | — |
| openmaic | OpenMAIC | self-hosted | non provata: nessun pacchetto linux x64 | — |
| openmtp | OpenMTP | desktop | non provata: nessun pacchetto linux x64 | — |
| openobserve | OpenObserve OSS | self-hosted | non provata: nessun pacchetto linux x64 | — |
| openorienteering-mapper | OpenOrienteering Mapper | desktop | non provata: nessun pacchetto linux x64 | — |
| openproject | OpenProject Community | self-hosted | non provata: nessun pacchetto linux x64 | — |
| openrgb | OpenRGB | desktop | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| opensearch-dashboards | OpenSearch Dashboards | self-hosted | non provata: nessun pacchetto linux x64 | — |
| opensnitch | OpenSnitch | desktop | non provata: demone di sistema con interfaccia separata | — |
| openutau | OpenUtau | desktop | non provata: solo pre-release | — |
| openvpn-gui | OpenVPN GUI | desktop | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| opnform | OpnForm Community | self-hosted | non provata: nessun pacchetto linux x64 | — |
| opnsense | OPNsense Community | self-hosted | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| osaurus | Osaurus | desktop | non provata: nessun pacchetto linux x64 | — |
| outline-vpn | Outline VPN | desktop | non verificata | [outline-vpn](../cicli-linux-026-c/non-verificate/outline-vpn/README.md) |
| pangolin | Pangolin Community | self-hosted | non provata: nessun pacchetto linux x64 | — |
| paperless-ngx | Paperless-ngx | self-hosted | non provata: nessun pacchetto linux x64 | — |
| passbolt-community | Passbolt Community Edition | self-hosted | non provata: nessun pacchetto linux x64 | — |
| penpot | Penpot | self-hosted | non provata: nessun pacchetto linux x64 | — |
| pensieve | Pensieve | self-hosted | non provata: nessun pacchetto linux x64 | — |
| photodemon | PhotoDemon | desktop | non provata: nessun pacchetto linux x64 | — |
| pi-hole | Pi-hole | self-hosted | non provata: nessun pacchetto linux x64 | — |
| pika-color | Pika | desktop | non provata: nessun pacchetto linux x64 | — |
| plakar-community | Plakar Community | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| plane | Plane Community | self-hosted | non provata: nessun pacchetto linux x64 | — |
| plausible-ce | Plausible Community Edition | self-hosted | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| playcover | PlayCover | desktop | non provata: nessun pacchetto linux x64 | — |
| pock | Pock | desktop | non provata: solo pre-release | — |
| pocket-id | Pocket ID | self-hosted | non provata: nessun pacchetto linux x64 | — |
| portainer-ce | Portainer Community Edition | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| portmaster | Portmaster Free | desktop | non provata: nessun pacchetto linux x64 | — |
| postiz | Postiz | self-hosted | non provata: nessun pacchetto linux x64 | — |
| powertoys | Microsoft PowerToys | desktop | non provata: archivio o ZIP che il launcher non installa | — |
| prestashop | PrestaShop Core | self-hosted | non provata: nessun pacchetto linux x64 | — |
| quickrecorder | QuickRecorder | desktop | non provata: nessun pacchetto linux x64 | — |
| ragflow | RAGFlow | self-hosted | non provata: nessun pacchetto linux x64 | — |
| rectangle | Rectangle | desktop | non provata: nessun pacchetto linux x64 | — |
| restic-browser | Restic Browser | desktop | non verificata: ZIP con AppImage, il launcher non lo installa | [cicli-linux-B-7dic](../cicli-linux-B-7dic/README.md) |
| rizzo-flow | Rizzo Flow | self-hosted | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| saleor | Saleor + Dashboard | self-hosted | non provata: nessun pacchetto linux x64 | — |
| screentogif | ScreenToGif | desktop | non provata: archivio o ZIP che il launcher non installa | — |
| sdnext | SD.Next | self-hosted | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| searxng | SearXNG | self-hosted | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| sendportal | SendPortal | self-hosted | non provata: nessun pacchetto linux x64 | — |
| sftpgo | SFTPGo Community | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| sharex | ShareX | desktop | non provata: archivio o ZIP che il launcher non installa | — |
| shlink | Shlink + Web Client | self-hosted | non provata: nessun pacchetto linux x64 | — |
| shutter-encoder | Shutter Encoder | desktop | non provata: nessun pacchetto linux x64 | — |
| signal-desktop | Signal Desktop | desktop | non provata: nessun pacchetto linux x64 | — |
| sillytavern | SillyTavern | self-hosted | non provata: nessun pacchetto linux x64 | — |
| silverbullet | SilverBullet Server | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| simplelogin | SimpleLogin | self-hosted | non provata: nessun pacchetto linux x64 | — |
| simplewall | simplewall | desktop | non provata: solo pre-release | — |
| sioyek | Sioyek | desktop | non verificata: ZIP con AppImage, il launcher non lo installa | [cicli-linux-B-7dic](../cicli-linux-B-7dic/README.md) |
| sketchybar | SketchyBar | desktop | non provata: nessun pacchetto linux x64 | — |
| sloth | Sloth | desktop | non provata: nessun pacchetto linux x64 | — |
| softether-vpn-client | SoftEther VPN Client | desktop | non provata: archivio o ZIP che il launcher non installa | — |
| speech-note | Speech Note | desktop | non provata: nessun pacchetto linux x64 | — |
| stats | Stats | desktop | non provata: nessun pacchetto linux x64 | — |
| suitecrm | SuiteCRM 7 | self-hosted | non provata: nessun pacchetto linux x64 | — |
| sumatrapdf | SumatraPDF | desktop | non provata: nessun pacchetto linux x64 | — |
| sunshine | Sunshine | desktop | non verificata: richiede hardware di cattura | [cicli-linux-B-7dic](../cicli-linux-B-7dic/README.md) |
| swarmui | SwarmUI | self-hosted | non provata: nessun pacchetto linux x64 | — |
| swiftbar | SwiftBar | desktop | non provata: solo pre-release | — |
| syncthing | Syncthing | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| syncthing-macos | Syncthing for macOS | desktop | non provata: nessun pacchetto linux x64 | — |
| system-informer | System Informer | desktop | non provata: nessun pacchetto linux x64 | — |
| tailscale-linux | Tailscale per Linux | desktop | non provata: nessun pacchetto linux x64 | — |
| technitium-dns-server | Technitium DNS Server | self-hosted | non provata: nessun pacchetto linux x64 | — |
| text-grab | Text Grab | desktop | non provata: archivio o ZIP che il launcher non installa | — |
| tigervnc | TigerVNC Viewer | desktop | non provata: nessun pacchetto linux x64 | — |
| timeshift | Timeshift | desktop | non provata: nessun pacchetto linux x64 | — |
| timesketch | Timesketch | self-hosted | non provata: nessun pacchetto linux x64 | — |
| tunnelblick | Tunnelblick | desktop | non provata: nessun pacchetto linux x64 | — |
| twenty | Twenty Core | self-hosted | non provata: nessun pacchetto linux x64 | — |
| ultravnc | UltraVNC | desktop | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| umami | Umami | self-hosted | non provata: nessun pacchetto linux x64 | — |
| uptime | Uptime Kuma | self-hosted | non provata: nessun pacchetto linux x64 | — |
| utm | UTM | desktop | non provata: archivio o ZIP che il launcher non installa | — |
| v2raya | v2rayA | self-hosted | non verificata | [cicli-linux-B-7dic](../cicli-linux-B-7dic/README.md) |
| vaultwarden | Vaultwarden | self-hosted | non provata: nessun pacchetto linux x64 | — |
| velociraptor | Velociraptor | self-hosted | non provata: nessun pacchetto linux x64 | — |
| vibe-kanban | Vibe Kanban | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| videolingo | VideoLingo | self-hosted | non provata: nessun pacchetto linux x64 | — |
| videox-fun | VideoX-Fun | self-hosted | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| vikunja | Vikunja Open Source | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| virtualbuddy | VirtualBuddy | desktop | non provata: nessun pacchetto linux x64 | — |
| vorssaint | Vorssaint | desktop | non provata: nessun pacchetto linux x64 | — |
| wazuh | Wazuh | self-hosted | non provata: nessun pacchetto linux x64 | — |
| webodm | WebODM | self-hosted | non provata: nessun pacchetto linux x64 | — |
| wekan | WeKan | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| weknora | WeKnora | self-hosted | non provata: nessun pacchetto linux x64 | — |
| wg-easy | WireGuard Easy | self-hosted | non provata: nessun pacchetto linux x64 | — |
| wg-portal | WireGuard Portal | self-hosted | non provata: nessun pacchetto linux x64 | — |
| wgdashboard | WGDashboard | self-hosted | non provata: nessun pacchetto linux x64 | — |
| whisper-webui | Whisper-WebUI | self-hosted | non provata: nessun pacchetto linux x64 | — |
| wiki-js | Wiki.js | self-hosted | non provata: nessun pacchetto linux x64 | — |
| wireguard-windows | WireGuard for Windows | desktop | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| wireshark | Wireshark | desktop | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| woocommerce | WooCommerce | self-hosted | non provata: solo pre-release | — |
| wwdc | WWDC for macOS | desktop | non provata: nessun pacchetto linux x64 | — |
| xbar | xbar | desktop | non provata: nessun pacchetto linux x64 | — |
| yakuake | Yakuake | desktop | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| yourls | YOURLS | self-hosted | non provata: nessun pacchetto linux x64 | — |
| yubico-authenticator | Yubico Authenticator | desktop | non provata: nessun pacchetto linux x64 | — |
| zabbix | Zabbix | self-hosted | non provata: nessuna release GitHub leggibile (repository non GitHub o senza release) | — |
| zammad | Zammad | self-hosted | non provata: nessun pacchetto linux x64 | — |
| zitadel | ZITADEL | self-hosted | non provata: server o strumento senza finestra (criterio da decidere) | — |
| zoraxy | Zoraxy | self-hosted | non provata: nessun pacchetto linux x64 | — |
