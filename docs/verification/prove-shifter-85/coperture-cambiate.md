# Coperture mostrate che cambiano (#85)

Confronto con la base `0701ff25`: il «prima» usa la formula e la selezione di default che la base mostrava (le «non trovata» nel denominatore; una funzione nuova si spunta con la prova di una sola app), il «dopo» la formula (d) di questa PR («non trovata» fuori dal denominatore, «Da verificare: n» accanto alla percentuale). Solo le app che il comando di SH*FTER mostra (copertura maggiore di 0). Generato con `python3 tools/prove_coppie.py conta --base 0701ff25 --md`.

| Profilo | App | Prima | Dopo | Motivo |
| --- | --- | --- | --- | --- |
| Adobe Photoshop | photodemon | 25 | 33 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Premiere Pro | filmcraft | 75 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Premiere Pro | flowblade | 50 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Premiere Pro | openshot-video-editor | 50 | 67 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Premiere Pro | subtitle-edit | 25 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Audition | ardour | 20 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Audition | qtractor | 40 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Audition | soundcraft | 40 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Audition | tenacity | 40 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Loom | kooha | 33 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Loom | obs | 50 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Loom | openscreen | 83 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Loom | recordly | 67 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Granola | vibe-transcribe | 50 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Linear | kanboard | 50 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Linear | leantime | 75 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Linear | openproject | 75 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Linear | vibe-kanban | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Linear | wekan | 50 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Illustrator | libreoffice | 50 | 67 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Lightroom Classic | darktable | 88 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Lightroom Classic | digikam | 63 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Lightroom Classic | rapidraw | 50 | 83 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Lightroom Classic | rawtherapee | 75 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Acrobat Pro | naps2 | 40 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Acrobat Pro | okular | 20 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Acrobat Pro | pdf4qt | 60 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Acrobat Pro | pdfarranger | 40 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Acrobat Pro | pdfcraft | 40 | 50 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Acrobat Pro | pdfsam-basic | 40 | 50 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe Acrobat Pro | xournal | 20 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Arq Backup | backrest | 88 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Arq Backup | d-j-dup-backups | 50 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Arq Backup | pika-backup | 50 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Arq Backup | plakar-community | - | 83 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Arq Backup | restic-browser | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Arq Backup | vorta | 63 | 83 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Figma | drawio | 13 | 50 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Wispr Flow | epicenter-whispering | 25 | 33 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| 1Password | aliasvault | 50 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| 1Password | secrets | 25 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Bartender | dozer | 25 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Bartender | hidden-bar | 50 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Bartender | ice | 75 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| CleanShot X | capso | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| CleanShot X | flameshot | 40 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| CleanShot X | ksnip | 40 | 67 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| CleanShot X | normcap | 20 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Moom | amethyst | 33 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Moom | loop-macos | 33 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Parallels Desktop | gnome-boxes | 20 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Parallels Desktop | utm | 60 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Parallels Desktop | virtualbuddy | 20 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Paste | clipy | 25 | 50 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Paste | copyq | 50 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Paste | maccy | 50 | 67 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Power BI | apache-superset | 80 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Power BI | grafana | 40 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Power BI | libreoffice | 20 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Site24x7 | beszel | 25 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Site24x7 | gatus | 25 | 50 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Site24x7 | healthchecks | 25 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Site24x7 | uptime | 25 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Microsoft Word | onlyoffice | 75 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Microsoft Word | wordcraft | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Microsoft Excel | gridcraft | 67 | 80 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Microsoft Excel | libreoffice | 67 | 80 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Microsoft Excel | onlyoffice | 67 | 80 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Microsoft Excel | openrefine | 17 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Zoom | element | 75 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Zoom | jami | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Notion | appflowy | 80 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Notion | docmost | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Notion | joplin | 20 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Notion | logseq | 20 | 50 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Notion | siyuan | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Notion | trilium | 20 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| TeamViewer | remmina | 50 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Adobe After Effects | blender | 50 | 100 | la selezione di default include ora expressions, motion-tracking (prima prova di una funzione nuova) |
| Adobe After Effects | effectcraft | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Adobe After Effects | friction | 50 | 100 | la selezione di default include ora expressions, motion-tracking (prima prova di una funzione nuova) |
| Adobe After Effects | glaxnimate | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Adobe After Effects | natron | 50 | 100 | la selezione di default include ora expressions, motion-tracking (prima prova di una funzione nuova) |
| Adobe Analytics | matomo | 100 | 67 | la selezione di default include ora segments, attribution (prima prova di una funzione nuova) |
| Adobe Media Encoder | shutter-encoder | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Altium Designer | librepcb | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| AnyDesk | meshcentral | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| AnyDesk | rustdesk | 100 | 50 | la selezione di default include ora unattended-access, file-transfer, session-recording (prima prova di una funzione nuova) |
| AnyDesk | ultravnc | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Apple Compressor | shutter-encoder | - | 67 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| ArcGIS Pro | grass-gis | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Archicad | free | 100 | 50 | la selezione di default include ora ifc (prima prova di una funzione nuova) |
| Asana | kaneo | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Asana | leantime | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Asana | plane | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Asana | wekan | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| AutoCAD | cadcraft | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| AutoCAD | free | 100 | 50 | la selezione di default include ora layers, dimensions, layouts (prima prova di una funzione nuova) |
| Autodesk Fusion | free | 33 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Autodesk Fusion | mesh-lab | 33 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Autodesk Fusion | openscad | 33 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Autodesk Fusion | solvespace | 33 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Autodesk Maya | dust3d | - | 67 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| BetterTouchTool | vorssaint | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Buffer | mixpost-lite | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Buffer | postiz | 100 | 75 | la selezione di default include ora calendar-view, insights, approvals (prima prova di una funzione nuova) |
| Chief Architect | free | 100 | 50 | la selezione di default include ora dwg-export (prima prova di una funzione nuova) |
| DaisyDisk | filelight | 100 | 67 | la selezione di default include ora disk-map, collector (prima prova di una funzione nuova) |
| Datadog | openobserve | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| DataGrip | db-browser-for-sqlite | 100 | 50 | la selezione di default include ora export-data, schema-comparison (prima prova di una funzione nuova) |
| Evernote | cherrytree | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Evernote | joplin | 100 | 67 | la selezione di default include ora web-clipper, notebooks, annotate (prima prova di una funzione nuova) |
| Evernote | trilium | 100 | 67 | la selezione di default include ora web-clipper, notebooks, annotate (prima prova di una funzione nuova) |
| FL Studio | lmms | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| FreshBooks | invoiceshelf | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Hootsuite | postiz | 100 | 50 | la selezione di default include ora bulk-scheduling (prima prova di una funzione nuova) |
| iStat Menus | stats | 50 | 75 | la selezione di default include ora fans, smart (prima prova di una funzione nuova) |
| JetBrains IDEs | codeedit | 100 | 67 | la selezione di default include ora refactoring, debugger, git (prima prova di una funzione nuova) |
| JetBrains IDEs | zed | 100 | 75 | la selezione di default include ora refactoring, debugger, git (prima prova di una funzione nuova) |
| Jira | openproject | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Jira | plane | 100 | 75 | la selezione di default include ora sprints, boards, jql (prima prova di una funzione nuova) |
| Lucidchart | drawio | 100 | 50 | la selezione di default include ora collaboration (prima prova di una funzione nuova) |
| Magnet | amethyst | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Mailchimp | keila | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Mailchimp | sendportal | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Microsoft PowerPoint | deckcraft | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Microsoft Project | openproject | 100 | 50 | la selezione di default include ora baseline (prima prova di una funzione nuova) |
| Miro | drawio | 100 | 50 | la selezione di default include ora mermaid (prima prova di una funzione nuova) |
| Otter.ai | vibe-transcribe | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Portainer Business Edition | portainer-ce | 50 | 100 | la selezione di default include ora access-control, app-templates (prima prova di una funzione nuova) |
| Pro Tools | soundcraft | - | 67 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Serum | surge-xt | 100 | 67 | la selezione di default include ora oscillators, modulation (prima prova di una funzione nuova) |
| Tableau | apache-superset | 100 | 67 | la selezione di default include ora joins, calculated-fields (prima prova di una funzione nuova) |
| Trello | kaneo | - | 67 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Trello | wekan | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Typeform | heyform | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Typeform | opnform | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Unreal Engine | godot-engine | 100 | 50 | la selezione di default include ora lumen (prima prova di una funzione nuova) |
| Warp | iterm2 | 100 | 50 | la selezione di default include ora completions (prima prova di una funzione nuova) |
| Witch | dockdoor | 100 | 67 | la selezione di default include ora search, window-keys, appearance (prima prova di una funzione nuova) |
| Conductor | codenomad | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Conductor | nimbalyst | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Conductor | openchamber | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Conductor | orca | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Conductor | paseo | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Conductor | t3code | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Conductor | vibe-kanban | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| ChatGPT | anythingllm | 33 | 50 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| ChatGPT | osaurus | 67 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Sublime Text | kate | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| NotebookLM | anythingllm | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| NotebookLM | docsgpt | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| NotebookLM | open-notebook | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| NotebookLM | ragflow | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Okta | authelia | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Okta | casdoor | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Okta | pocket-id | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Okta | zitadel | - | 67 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Adobe Acrobat Reader | sumatrapdf | - | 33 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Snagit | sharex | - | 75 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| TextSniper | normcap | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| TextSniper | text-grab | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Cursor | aiderdesk | 75 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Cursor | aionui | 50 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Cursor | nimbalyst | 25 | 50 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Cursor | openchamber | 25 | 50 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Cursor | opencode | 75 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Cursor | openhands-canvas | 75 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| Cursor | orca | 25 | 50 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| LM Studio | alpaca | 25 | 50 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| LM Studio | atomic-chat | 75 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| LM Studio | gpt4all | 75 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| LM Studio | ollama | 50 | 100 | prove nuove su funzioni già nella selezione; le «non trovata» non entrano più nel conteggio (Da verificare) |
| QuickTime Player | celluloid | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| QuickTime Player | iina | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| QuickTime Player | losslesscut | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| QuickTime Player | quickrecorder | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| QuickTime Player | showtime | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| QuickTime Player | vlc | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| HubSpot CRM | espocrm | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| HubSpot CRM | frappe-crm | - | 75 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| HubSpot CRM | krayin | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Obsidian | logseq-db | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Obsidian | qownnotes | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Obsidian | siyuan | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| OpenVPN Connect | softether-vpn-client | - | 50 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| OpenVPN Connect | wireguard-windows | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Tailscale | easytier | - | 100 | l'app compare nel confronto: ha ora almeno una funzione con prova |
| Tailscale | netbird | - | 67 | l'app compare nel confronto: ha ora almeno una funzione con prova |
