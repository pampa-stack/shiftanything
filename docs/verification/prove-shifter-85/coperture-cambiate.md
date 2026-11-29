# Coperture mostrate che cambiano (#85)

Confronto con la base `0701ff25` (che apriva un confronto con la prova di una sola app per ogni funzione nuova), selezione di default come nell app dopo la regola «almeno metà delle app mostrate» (`Profile::default_selection`), solo le app che il comando di SH*FTER mostra (copertura maggiore di 0). Generato con `python3 tools/prove_coppie.py conta --base 0701ff25 --md`.

| Profilo | App | Prima | Dopo | Motivo |
| --- | --- | --- | --- | --- |
| Adobe Premiere Pro | filmcraft | 75 | 100 | prove nuove su funzioni già nella selezione |
| Adobe Audition | tenacity | 40 | 60 | prove nuove su funzioni già nella selezione |
| Linear | vibe-kanban | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Linear | wekan | 50 | 75 | prove nuove su funzioni già nella selezione |
| Adobe Lightroom Classic | rapidraw | 50 | 63 | prove nuove su funzioni già nella selezione |
| Adobe Acrobat Pro | pdf4qt | 60 | 80 | prove nuove su funzioni già nella selezione |
| Arq Backup | pika-backup | 50 | 63 | prove nuove su funzioni già nella selezione |
| Arq Backup | plakar-community | - | 63 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Arq Backup | restic-browser | - | 13 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| 1Password | aliasvault | 50 | 75 | prove nuove su funzioni già nella selezione |
| CleanShot X | capso | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Parallels Desktop | utm | 60 | 80 | prove nuove su funzioni già nella selezione |
| Parallels Desktop | virtualbuddy | 20 | 40 | prove nuove su funzioni già nella selezione |
| Power BI | grafana | 40 | 60 | prove nuove su funzioni già nella selezione |
| Site24x7 | beszel | 25 | 50 | prove nuove su funzioni già nella selezione |
| Microsoft Word | wordcraft | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Zoom | jami | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Notion | docmost | - | 20 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Notion | siyuan | - | 60 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Notion | trilium | 20 | 80 | prove nuove su funzioni già nella selezione |
| Ableton Live | lmms | 100 | 67 | la selezione di default include ora recording-clips, mixer (funzione nuova con la prova di almeno metà delle app mostrate) |
| Adobe After Effects | blender | 50 | 33 | la selezione di default include ora expressions (funzione nuova con la prova di almeno metà delle app mostrate) |
| Adobe After Effects | effectcraft | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Adobe After Effects | friction | 50 | 67 | la selezione di default include ora expressions (funzione nuova con la prova di almeno metà delle app mostrate) |
| Adobe After Effects | glaxnimate | - | 33 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Adobe After Effects | natron | 50 | 100 | la selezione di default include ora expressions (funzione nuova con la prova di almeno metà delle app mostrate) |
| Adobe Analytics | matomo | 100 | 67 | la selezione di default include ora segments, attribution (funzione nuova con la prova di almeno metà delle app mostrate) |
| Adobe Analytics | plausible-ce | 100 | 67 | la selezione di default include ora segments, attribution (funzione nuova con la prova di almeno metà delle app mostrate) |
| Adobe InDesign | scribus | 100 | 50 | la selezione di default include ora parent-pages, text-styles, pdf-export (funzione nuova con la prova di almeno metà delle app mostrate) |
| Adobe Media Encoder | handbrake | 100 | 67 | la selezione di default include ora watch-folders, custom-presets (funzione nuova con la prova di almeno metà delle app mostrate) |
| Adobe Media Encoder | shutter-encoder | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Altium Designer | librepcb | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| AnyDesk | meshcentral | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| AnyDesk | remmina | 100 | 50 | la selezione di default include ora file-transfer (funzione nuova con la prova di almeno metà delle app mostrate) |
| AnyDesk | rustdesk | 100 | 50 | la selezione di default include ora file-transfer (funzione nuova con la prova di almeno metà delle app mostrate) |
| AnyDesk | ultravnc | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Apple Compressor | handbrake | 100 | 33 | la selezione di default include ora watch-folders, hdr-color-space (funzione nuova con la prova di almeno metà delle app mostrate) |
| Apple Compressor | shutter-encoder | - | 67 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| ArcGIS Pro | grass-gis | - | 25 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Archicad | free | 100 | 50 | la selezione di default include ora ifc (funzione nuova con la prova di almeno metà delle app mostrate) |
| Asana | kanboard | 100 | 50 | la selezione di default include ora custom-fields (funzione nuova con la prova di almeno metà delle app mostrate) |
| Asana | kaneo | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Asana | leantime | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Asana | plane | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Asana | vikunja | 100 | 50 | la selezione di default include ora custom-fields (funzione nuova con la prova di almeno metà delle app mostrate) |
| Asana | wekan | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Aseprite | libresprite | 100 | 50 | la selezione di default include ora onion-skinning, sprite-sheet, indexed-palette (funzione nuova con la prova di almeno metà delle app mostrate) |
| AutoCAD | cadcraft | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| AutoCAD | free | 100 | 50 | la selezione di default include ora dimensions (funzione nuova con la prova di almeno metà delle app mostrate) |
| AutoCAD | librecad | 100 | 50 | la selezione di default include ora dimensions (funzione nuova con la prova di almeno metà delle app mostrate) |
| Autodesk Fusion | solvespace | 33 | 100 | prove nuove su funzioni già nella selezione |
| Autodesk Maya | blender | 100 | 67 | la selezione di default include ora skinning, ncloth (funzione nuova con la prova di almeno metà delle app mostrate) |
| Autodesk Maya | dust3d | - | 67 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Buffer | mixpost-lite | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Buffer | postiz | 100 | 75 | la selezione di default include ora calendar-view, insights, approvals (funzione nuova con la prova di almeno metà delle app mostrate) |
| Camtasia | subtitle-edit | 100 | 50 | la selezione di default include ora screen-recording (funzione nuova con la prova di almeno metà delle app mostrate) |
| Chief Architect | free | 100 | 50 | la selezione di default include ora dwg-export (funzione nuova con la prova di almeno metà delle app mostrate) |
| DaisyDisk | filelight | 100 | 67 | la selezione di default include ora disk-map, collector (funzione nuova con la prova di almeno metà delle app mostrate) |
| Datadog | beszel | 100 | 50 | la selezione di default include ora dashboards (funzione nuova con la prova di almeno metà delle app mostrate) |
| Datadog | openobserve | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| DataGrip | db-browser-for-sqlite | 100 | 33 | la selezione di default include ora export-data, schema-comparison (funzione nuova con la prova di almeno metà delle app mostrate) |
| Evernote | cherrytree | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Evernote | joplin | 100 | 50 | la selezione di default include ora web-clipper (funzione nuova con la prova di almeno metà delle app mostrate) |
| Final Cut Pro | kdenlive | 100 | 75 | la selezione di default include ora multicam, color-correction, proxy-media (funzione nuova con la prova di almeno metà delle app mostrate) |
| Final Cut Pro | shotcut | 100 | 75 | la selezione di default include ora multicam, color-correction, proxy-media (funzione nuova con la prova di almeno metà delle app mostrate) |
| FL Studio | hydrogen | 100 | 25 | la selezione di default include ora piano-roll, mixer, playlist (funzione nuova con la prova di almeno metà delle app mostrate) |
| FL Studio | lmms | - | 75 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| FreshBooks | invoiceplane | 100 | 50 | la selezione di default include ora expenses (funzione nuova con la prova di almeno metà delle app mostrate) |
| FreshBooks | invoiceshelf | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Hootsuite | postiz | 100 | 50 | la selezione di default include ora bulk-scheduling (funzione nuova con la prova di almeno metà delle app mostrate) |
| iStat Menus | sloth | 50 | 25 | la selezione di default include ora fans, smart (funzione nuova con la prova di almeno metà delle app mostrate) |
| iStat Menus | stats | 50 | 75 | la selezione di default include ora fans, smart (funzione nuova con la prova di almeno metà delle app mostrate) |
| JetBrains IDEs | codeedit | 100 | 50 | la selezione di default include ora refactoring, debugger, git (funzione nuova con la prova di almeno metà delle app mostrate) |
| JetBrains IDEs | zed | 100 | 75 | la selezione di default include ora refactoring, debugger, git (funzione nuova con la prova di almeno metà delle app mostrate) |
| Jira | openproject | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Jira | plane | 100 | 75 | la selezione di default include ora sprints, boards, jql (funzione nuova con la prova di almeno metà delle app mostrate) |
| Lucidchart | drawio | 100 | 50 | la selezione di default include ora collaboration (funzione nuova con la prova di almeno metà delle app mostrate) |
| Magnet | amethyst | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Mailchimp | keila | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Mailchimp | sendportal | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Microsoft PowerPoint | deckcraft | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Microsoft PowerPoint | libreoffice | 100 | 50 | la selezione di default include ora transitions (funzione nuova con la prova di almeno metà delle app mostrate) |
| Microsoft Project | openproject | 100 | 50 | la selezione di default include ora baseline (funzione nuova con la prova di almeno metà delle app mostrate) |
| Miro | drawio | 100 | 50 | la selezione di default include ora mermaid (funzione nuova con la prova di almeno metà delle app mostrate) |
| Otter.ai | vibe-transcribe | - | 33 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Plex Pass | vlc | 100 | 50 | la selezione di default include ora dvr (funzione nuova con la prova di almeno metà delle app mostrate) |
| Portainer Business Edition | headlamp | 50 | 25 | la selezione di default include ora access-control, app-templates (funzione nuova con la prova di almeno metà delle app mostrate) |
| Pro Tools | soundcraft | - | 67 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Serum | surge-xt | 100 | 67 | la selezione di default include ora oscillators, modulation (funzione nuova con la prova di almeno metà delle app mostrate) |
| Simplify3D | prusaslicer | 100 | 50 | la selezione di default include ora supports (funzione nuova con la prova di almeno metà delle app mostrate) |
| Tableau | apache-superset | 100 | 67 | la selezione di default include ora joins, calculated-fields (funzione nuova con la prova di almeno metà delle app mostrate) |
| Tableau | grafana | 100 | 33 | la selezione di default include ora joins, calculated-fields (funzione nuova con la prova di almeno metà delle app mostrate) |
| Trello | kaneo | - | 67 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Trello | vikunja | 100 | 33 | la selezione di default include ora automation, calendar-view (funzione nuova con la prova di almeno metà delle app mostrate) |
| Trello | wekan | - | 67 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Typeform | formbricks | 100 | 33 | la selezione di default include ora branching, export (funzione nuova con la prova di almeno metà delle app mostrate) |
| Typeform | heyform | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Typeform | opnform | - | 67 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Unreal Engine | godot-engine | 100 | 50 | la selezione di default include ora lumen (funzione nuova con la prova di almeno metà delle app mostrate) |
| Warp | iterm2 | 100 | 50 | la selezione di default include ora completions (funzione nuova con la prova di almeno metà delle app mostrate) |
| Witch | alttab | 100 | 50 | la selezione di default include ora search, window-keys, appearance (funzione nuova con la prova di almeno metà delle app mostrate) |
| Witch | dockdoor | 100 | 50 | la selezione di default include ora search, window-keys, appearance (funzione nuova con la prova di almeno metà delle app mostrate) |
| Conductor | codenomad | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Conductor | nimbalyst | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Conductor | openchamber | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Conductor | orca | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Conductor | paseo | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Conductor | t3code | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Conductor | vibe-kanban | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Sublime Text | kate | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| NotebookLM | anythingllm | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| NotebookLM | docsgpt | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| NotebookLM | open-notebook | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| NotebookLM | ragflow | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Okta | authelia | - | 67 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Okta | casdoor | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Okta | pocket-id | - | 33 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Okta | zitadel | - | 67 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Adobe Acrobat Reader | sumatrapdf | - | 25 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Snagit | sharex | - | 75 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| TextSniper | normcap | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| TextSniper | text-grab | - | 33 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Cursor | aiderdesk | 75 | 100 | prove nuove su funzioni già nella selezione |
| Cursor | aionui | 50 | 67 | prove nuove su funzioni già nella selezione |
| Cursor | nimbalyst | 25 | 33 | prove nuove su funzioni già nella selezione |
| Cursor | openchamber | 25 | 33 | prove nuove su funzioni già nella selezione |
| Cursor | opencode | 75 | 100 | prove nuove su funzioni già nella selezione |
| Cursor | openhands-canvas | 75 | 100 | prove nuove su funzioni già nella selezione |
| Cursor | orca | 25 | 33 | prove nuove su funzioni già nella selezione |
| QuickTime Player | celluloid | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| QuickTime Player | iina | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| QuickTime Player | showtime | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| QuickTime Player | vlc | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| HubSpot CRM | espocrm | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| HubSpot CRM | frappe-crm | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| HubSpot CRM | krayin | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Obsidian | qownnotes | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Obsidian | siyuan | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| OpenVPN Connect | softether-vpn-client | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| OpenVPN Connect | wireguard-windows | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Tailscale | easytier | - | 33 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Tailscale | netbird | - | 67 | l'app compare nel confronto: ha ora almeno una funzione con prova |
