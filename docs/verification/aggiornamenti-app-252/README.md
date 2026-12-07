# Aggiornamenti app #252 — lettura delle fonti

revisione da fare dal MAIN. Lavoro ripreso il 7 dicembre 2026 dopo il rinnovo della quota GitHub. Le release GitHub sono state lette dalle pagine pubbliche, senza usare le API delle release. Nessun testo di terzi, immagine o sorgente di altri prodotti è incluso in questo referto.

Le 117 release e le 48 pagine corrispondono a 140 app distinte. Per 16 app è stata riletta anche la release più recente, successiva a quella del ticket. Versione, data e dimensioni dei pacchetti sono passate dalle funzioni del generatore `aggiorna_release.py`. Il generatore ordinario legge `asset["size"]` dalla risposta API GitHub: non esegue HEAD. In questo lavoro il trasporto temporaneo, tenuto nella cartella ignorata, ha ricavato i nomi dalle pagine pubbliche e popolato quel campo con `Content-Length` delle richieste HEAD, senza scaricare i pacchetti. Il primo replay riusava la stessa classificazione incompleta e non verificava le piattaforme perse: la revisione qui sotto aggiunge il confronto indipendente e il test di regressione. Per Flathub si usa il connettore esistente. Le risposte e il trasporto temporaneo sono tenuti solo nella cartella ignorata durante la verifica e rimossi alla pulizia finale.

SHIFTER aggiunge le evidenze sulle simulazioni di FreeCAD e sul ripristino di chat e file in Orca. AltTab aggiorna la ricerca e i testi collegati in Kit e Trova app. Nessuna nuova funzione viene aggiunta ai profili dei prodotti. Le altre fonti non richiedono una diversa copertura delle funzioni che mostriamo.

Quando la fonte fornisce solo metadati (alcune release Flathub) non si deducono nuove funzioni. Il link esterno al changelog di Vibe 3.4.0 risponde 404; quello di Mattermost non espone testo leggibile: le rispettive pagine GitHub sono state lette, ma da queste due app si approvano solo i metadati.

## App → cambiamento da noi

| App | Release osservata | Cosa cambia |
| --- | --- | --- |
| [ackee](https://github.com/electerious/Ackee/releases/tag/v3.7.2) | v3.7.2 | solo versione/hash e metadati di download generati |
| [actual](https://github.com/actualbudget/actual/releases/tag/v26.12.0) | v26.12.0 | Scheda: chiavi API revocabili per budget; autenticazione aggiornata. pacchetti recuperati per Windows; descrizione, fatti conservati: dati in locale. |
| [adguard-home](https://github.com/AdguardTeam/AdGuardHome/releases/tag/v1.0.1) | v1.0.1 | solo versione/hash e metadati di download generati. nuovi dati di download per Linux, macOS, Windows. |
| [aiderdesk](https://github.com/magiksoft/aider-desk/releases/tag/v0.95.0) | v0.95.0 | Scheda: Workspace per programmare con agenti e modelli locali, con revisione delle modifiche e un editor separabile dalla chat. intervalli di download aggiornati per macOS. |
| [alttab](https://github.com/lwouis/alt-tab-macos/releases/tag/v11.11.0) | v11.11.0 | Scheda, SHIFTER, Kit e Trova app: filtri per titolo delle finestre. pacchetti recuperati per macOS. |
| [anicraft](https://github.com/storytold/anicraft/blob/main/docs/mcp.md) | — | Autenticazione MCP con token documentata. |
| [anki](https://github.com/ankitects/anki/releases/tag/26.09.5) | 26.09.5 | solo versione/hash e metadati di download generati. pacchetti recuperati per Linux. |
| [appflowy](https://github.com/AppFlowy-IO/AppFlowy/releases/tag/0.15.2) | 0.15.2 | solo versione/hash e metadati di download generati. pacchetti recuperati per Windows; intervalli di download aggiornati per Linux, macOS. |
| [ardour](https://flathub.org/apps/org.ardour.Ardour) | 9.11.0 | solo versione/hash e metadati di download generati |
| [atomic-chat](https://github.com/AtomicBot-ai/Atomic-Chat/releases/tag/v2.6.5) | v2.6.5 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per macOS, Windows. |
| [beekeeper-studio](https://github.com/beekeeper-studio/beekeeper-studio/releases/tag/v6.3.5) | v6.3.5 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per macOS. |
| [bottles](https://flathub.org/apps/com.usebottles.bottles) | 67.11 | Scheda: Organizza app Windows in ambienti Wine separati e avvia più programmi nello stesso ambiente UMU. |
| [bunkerweb](https://github.com/bunkerity/bunkerweb/releases/tag/v1.6.19) | v1.6.19 | solo versione/hash e metadati di download generati |
| [cadcraft](https://github.com/storytold/cadcraft/blob/main/docs/control-protocol.md) | — | solo hash; data della fonte riletta |
| [calibre](https://manual.calibre-ebook.com/generated/en/cli-index.html) | — | solo hash; data della fonte riletta |
| [capso](https://github.com/lzhgus/Capso/releases/tag/v1.2.12) | v1.2.12 | solo versione/hash e metadati di download generati |
| [casdoor](https://github.com/casdoor/casdoor/releases/tag/v4.34.0) | v4.34.0 | solo versione/hash e metadati di download generati. nuovi dati di download per Linux, macOS, Windows. |
| [checkmate](https://github.com/bluewave-labs/Checkmate/releases/tag/v4.2.1) | v4.2.1 | solo versione/hash e metadati di download generati |
| [cherrytree](https://github.com/giuspen/cherrytree/releases/tag/v1.7.4) | v1.7.4 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per Windows. |
| [clypra](https://github.com/AIEraDev/Clypra/releases/tag/v1.9.1) | v1.9.1 | solo versione/hash e metadati di download generati |
| [codenomad](https://github.com/NeuralNomadsAI/CodeNomad/releases/tag/v1.3.0) | v1.3.0 | Scheda: Workspace per OpenCode con sessioni e worktree Git. La nuova variante Rune e il server Rust affiancano le app esistenti; Rune resta in anteprima. pacchetti recuperati per macOS; intervalli di download aggiornati per Linux, Windows. |
| [comfyui](https://github.com/Comfy-Org/ComfyUI/releases/tag/v0.47.0) | v0.47.0 | solo versione/hash e metadati di download generati |
| [craft-anything](https://github.com/storytold/craft-anything#readme) | — | solo hash; data della fonte riletta |
| [dashbeam](https://github.com/tonyantony300/dashbeam/releases/tag/v0.7.3) | v0.7.3 | Scheda: Invia file, cartelle e messaggi di testo tra dispositivi, in rete locale o a distanza, senza un account. |
| [deckcraft](https://github.com/storytold/deckcraft/blob/main/README.md) | — | solo hash; data della fonte riletta |
| [deepchat](https://github.com/ThinkInAIXYZ/deepchat/releases/tag/v1.1.5) | v1.1.5 | Scheda: Chat per modelli locali e cloud, agenti e MCP. La migrazione di 1.1.5 salva chat e chiavi API dei servizi senza cifratura locale. pacchetti recuperati per Windows; intervalli di download aggiornati per macOS. |
| [deeptutor](https://github.com/HKUDS/DeepTutor/releases/tag/v1.7.5) | v1.7.5 | Scheda: Tutor AI per materiali di studio ed esercizi, con pacchetti desktop Linux x64 e passaggio automatico a un modello di riserva. |
| [designcraft](https://github.com/storytold/designcraft/blob/main/docs/mcp.md) | — | Autenticazione MCP con token documentata. |
| [digikam](https://flathub.org/apps/org.kde.digikam) | 9.2.0 | solo versione/hash e metadati di download generati |
| [docmost](https://github.com/docmost/docmost/releases/tag/v0.98.1) | v0.98.1 | solo versione/hash e metadati di download generati |
| [doop](https://github.com/doop-design/doop/blob/main/README.md#mcp-tools) | — | solo hash; data della fonte riletta |
| [dosbox-x](https://flathub.org/apps/com.dosbox_x.DOSBox-X) | 2026.12.01 | solo versione/hash e metadati di download generati |
| [dozzle](https://github.com/amir20/dozzle/releases/tag/v11.6.1) | v11.6.1 | solo versione/hash e metadati di download generati |
| [drawio](https://github.com/jgraph/drawio-desktop/releases/tag/v32.8.0) | v32.8.0 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per Windows. |
| [easydict](https://github.com/tisfeng/Easydict/releases/tag/2.27.0) | 2.27.0 | solo versione/hash e metadati di download generati |
| [ebook2audiobook](https://github.com/DrewThomasson/ebook2audiobook/releases/tag/v26.12.6) | v26.12.6 | solo versione/hash e metadati di download generati |
| [effectcraft](https://github.com/storytold/effectcraft/blob/main/docs/control-protocol.md) | — | Autenticazione del canale agenti aggiornata. |
| [evolution](https://flathub.org/apps/org.gnome.Evolution) | 3.62.2 | solo versione/hash e metadati di download generati |
| [figcraft](https://github.com/storytold/figcraft/releases/tag/v0.20.0) | v0.20.0 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per Linux, macOS. |
| [filmcraft](https://github.com/storytold/filmcraft/releases/tag/v0.21.1) | v0.21.1 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per macOS. |
| [firefly-iii](https://github.com/firefly-iii/firefly-iii/releases/tag/v6.7.15) | v6.7.15 | solo versione/hash e metadati di download generati |
| [firefox](https://flathub.org/apps/org.mozilla.firefox) | 161.0.1 | Versione/hash e download generati; pin EE e citazioni docs riallineati a 161.0.1 con importatore esistente, testi conservati. |
| [fleetdm](https://fleetdm.com/docs/api/rest-api) | — | API: autenticazione tramite token documentata. |
| [floorp](https://github.com/Floorp-Projects/Floorp/releases/tag/v12.21.4) | v12.21.4 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per Linux. |
| [frappe-crm](https://github.com/frappe/crm/releases/tag/v16.7.0) | v16.7.0 | solo versione/hash e metadati di download generati |
| [frappe-helpdesk](https://github.com/frappe/helpdesk/releases/tag/v16.3.0) | v16.3.0 | solo versione/hash e metadati di download generati |
| [free](https://github.com/FreeCAD/FreeCAD/releases/tag/26.3) | 26.3 | Scheda e SHIFTER: simulazioni di assiemi con esportazione video. |
| [ghost](https://github.com/TryGhost/Ghost/releases/tag/v6.81.2) | v6.81.2 | solo versione/hash e metadati di download generati |
| [ghost-downloader-3](https://github.com/XiaoYouChR/Ghost-Downloader-3/releases/tag/v4.6.5) | v4.6.5 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per Linux, Windows. |
| [github-desktop](https://github.com/desktop/desktop/releases/tag/release-3.7.2) | release-3.7.2 | solo versione/hash e metadati di download generati. pacchetti recuperati per macOS; intervalli di download aggiornati per Windows. |
| [glances](https://github.com/nicolargo/glances/releases/tag/v5.0.0) | v5.0.0 | Scheda: Legge risorse e metriche del computer in terminale, via web o MCP. La versione 5 usa REST /api/5 e sostituisce XML-RPC. |
| [glpi](https://github.com/glpi-project/glpi/releases/tag/12.0.3) | 12.0.3 | solo versione/hash e metadati di download generati |
| [gridcraft](https://github.com/storytold/gridcraft/blob/main/docs/mcp.md) | — | Autenticazione MCP con token documentata. |
| [handy](https://github.com/cjpais/Handy/blob/main/README.md#cli-parameters) | — | solo hash; data della fonte riletta |
| [hermes-agent](https://github.com/NousResearch/hermes-agent/releases/tag/v0.23.6) | v0.23.6 | solo versione/hash e metadati di download generati |
| [home-assistant](https://github.com/home-assistant/core/releases/tag/2026.12.0) | 2026.12.0 | solo versione/hash e metadati di download generati |
| [hyperframes](https://github.com/heygen-com/hyperframes/releases/tag/v0.10.20) | v0.10.20 | solo versione/hash e metadati di download generati |
| [infisical](https://github.com/Infisical/infisical/releases/tag/v0.167.23) | v0.167.23 | solo versione/hash e metadati di download generati |
| [inks](https://inkscape.org/doc/inkscape-man.html) | — | solo hash; data della fonte riletta |
| [invoiceshelf](https://github.com/InvoiceShelf/InvoiceShelf/releases/tag/2.4.9) | 2.4.9 | solo versione/hash e metadati di download generati |
| [karakeep](https://github.com/karakeep-app/karakeep/releases/tag/v0.36.0) | v0.36.0 | solo versione/hash e metadati di download generati |
| [koboldcpp](https://github.com/LostRuins/koboldcpp/releases/tag/v1.126.2) | v1.126.2 | solo versione/hash e metadati di download generati. pacchetti recuperati per Linux, macOS, Windows. |
| [koharu](https://github.com/koharu-rs/koharu/releases/tag/0.117.0) | 0.117.0 | solo versione/hash e metadati di download generati |
| [kstars](https://flathub.org/apps/org.kde.kstars) | 3.8.6 | solo versione/hash e metadati di download generati |
| [langflow](https://github.com/langflow-ai/langflow/releases/tag/v1.13.5) | v1.13.5 | solo versione/hash e metadati di download generati |
| [librenms](https://docs.librenms.org/API/) | — | API: autenticazione tramite token documentata. |
| [liferea](https://flathub.org/apps/net.sourceforge.liferea) | 1.16.16 | solo versione/hash e metadati di download generati |
| [lightcraft](https://github.com/storytold/lightcraft/blob/main/docs/mcp.md) | — | Autenticazione MCP con token documentata. |
| [localai](https://github.com/mudler/LocalAI/releases/tag/v5.2.0) | v5.2.0 | Scheda: Esegui modelli locali per chat, immagini e voce; collega agenti in flussi avviati da file, eventi o pianificazioni. intervalli di download aggiornati per Linux, macOS, Windows; descrizione, fatti conservati: interfaccia grafica. |
| [locally-uncensored](https://github.com/PurpleDoubleD/locally-uncensored/releases/tag/v3.1.5) | v3.1.5 | Scheda: funzioni locali, cloud opzionale e token API. descrizione, fatti conservati: macOS Apple Silicon. |
| [magpie](https://github.com/yetone/magpie/releases/tag/v0.1.5908) | v0.1.5908 | solo versione/hash e metadati di download generati. pacchetti recuperati per Linux, Windows; intervalli di download aggiornati per macOS. |
| [mailcraft](https://github.com/UCSLabs/mailcraft/blob/main/docs/mcp.md) | — | solo hash; data della fonte riletta |
| [malcolm](https://github.com/cisagov/Malcolm/releases/tag/v26.12.0) | v26.12.0 | solo versione/hash e metadati di download generati |
| [mandelbulber](https://github.com/buddhi1980/mandelbulber2/releases/tag/2.35) | 2.35 | Scheda: Crea frattali 3D e animazioni con formule, luci e materiali. Un albero organizza frattali, primitive e gruppi senza il vecchio limite di nove. intervalli di download aggiornati per Windows. |
| [markeron](https://github.com/ifer47/markeron/releases/tag/v2.42.0) | v2.42.0 | Scheda: Annota lo schermo durante le spiegazioni, riempi forme e ingrandisci una vista congelata con scorciatoie configurabili. descrizione, fatti conservati: modalità che lascia passare i clic. |
| [mattermost](https://github.com/mattermost/desktop/releases/tag/v6.4.1) | v6.4.1 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per macOS, Windows. |
| [mimi](https://github.com/yuxino/Mimi/releases/tag/v1.7.16) | v1.7.16 | solo versione/hash e metadati di download generati |
| [musescore](https://github.com/musescore/MuseScore/releases/tag/v4.7.8) | v4.7.8 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per Windows. |
| [musicbrainz-picard](https://github.com/metabrainz/picard/releases/tag/release-3.0.6) | release-3.0.6 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per Windows. |
| [neovide](https://github.com/neovide/neovide/releases/tag/0.17.7) | 0.17.7 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per Linux, Windows. |
| [netbird](https://github.com/netbirdio/netbird/releases/tag/v0.84.1) | v0.84.1 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per Linux, macOS, Windows. |
| [nvda](https://github.com/nvaccess/nvda/releases/tag/release-2026.3.2) | release-2026.3.2 | solo versione/hash e metadati di download generati. pacchetti recuperati per Windows. |
| [ollama](https://github.com/ollama/ollama/releases/tag/v0.40.21) | v0.40.21 | solo versione/hash e metadati di download generati. pacchetti recuperati per Windows; nuovi dati di download per Linux; intervalli di download aggiornati per macOS. |
| [openchamber](https://github.com/openchamber/openchamber/releases/tag/v2.9.0) | v2.9.0 | Scheda: Workspace per agenti OpenCode, terminali e flussi programmabili. Il server può continuare a lavorare quando chiudi la finestra. pacchetti recuperati per Windows; intervalli di download aggiornati per macOS. |
| [openclaw](https://github.com/openclaw/openclaw/releases/tag/v2026.12.4) | v2026.12.4 | solo versione/hash e metadati di download generati |
| [opencode](https://github.com/anomalyco/opencode/releases/tag/v2.4.5) | v2.4.5 | solo versione/hash e metadati di download generati. pacchetti recuperati per Windows. |
| [opencti](https://github.com/OpenCTI-Platform/opencti/releases/tag/7.261207.0) | 7.261207.0 | solo versione/hash e metadati di download generati |
| [openhands-canvas](https://github.com/OpenHands/OpenHands/releases/tag/v1.50.0) | v1.50.0 | solo versione/hash e metadati di download generati |
| [openmaic](https://github.com/THU-MAIC/OpenMAIC/releases/tag/v1.6.1) | v1.6.1 | solo versione/hash e metadati di download generati |
| [openmausbot](https://github.com/milind-soni/OpenMausBot/releases/tag/v0.1.198) | v0.1.198 | Scheda: Lavora con una squadra di assistenti AI e salva attività ripetibili come programmi nelle skill, con richieste di approvazione. |
| [openpencil](https://github.com/open-pencil/open-pencil/releases/tag/v0.18.0) | v0.18.0 | Scheda: Disegna interfacce e prototipi, modifica presentazioni e animazioni importate e collega agenti via MCP. descrizione, fatti conservati: gratuito e apertura documenti Figma. |
| [openproject](https://github.com/opf/openproject/releases/tag/v18.0.1) | v18.0.1 | solo versione/hash e metadati di download generati |
| [openscreen](https://github.com/getopenscreen/openscreen#readme) | — | solo hash; data della fonte riletta |
| [openwork-desktop](https://github.com/different-ai/openwork/releases/tag/v0.18.76) | v0.18.76 | solo versione/hash e metadati di download generati. pacchetti recuperati per Windows; intervalli di download aggiornati per Linux, macOS. |
| [orca](https://github.com/stablyai/orca/releases/tag/v1.4.295) | v1.4.295 | Scheda e SHIFTER: ripristino di chat e file del workspace. intervalli di download aggiornati per Linux, macOS. |
| [osaurus](https://github.com/osaurus-ai/osaurus/releases/tag/1.0.18) | 1.0.18 | solo versione/hash e metadati di download generati |
| [paseo](https://github.com/getpaseo/paseo/releases/tag/v0.20.0) | v0.20.0 | solo versione/hash e metadati di download generati |
| [pdfcraft](https://github.com/storytold/pdfcraft/releases/tag/v0.23.2) | v0.23.2 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per Linux, macOS. |
| [peazip](https://github.com/peazip/PeaZip/releases/tag/11.5.0) | 11.5.0 | solo versione/hash e metadati di download generati. pacchetti recuperati per Windows; intervalli di download aggiornati per macOS. |
| [penpot](https://penpot.app/ai/mcp-server) | — | solo hash; data della fonte riletta |
| [photocraft](https://github.com/storytold/photocraft/releases/tag/v0.24.2) | v0.24.2 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per macOS. |
| [postiz](https://github.com/gitroomhq/postiz-app/releases/tag/v2.26.2) | v2.26.2 | solo versione/hash e metadati di download generati |
| [qownnotes](https://github.com/pbek/QOwnNotes/releases/tag/v26.12.5) | v26.12.5 | Scheda: Scrivi note Markdown locali, organizza proprietà in viste tabellari e riusa ricerche salvate. Sincronizzazione opzionale. descrizione, fatti conservati: gestione attività. |
| [rocketchat](https://github.com/RocketChat/Rocket.Chat.Electron/releases/tag/4.19.5) | 4.19.5 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per macOS, Windows. |
| [rustdesk](https://github.com/rustdesk/rustdesk/releases/tag/1.5.4) | 1.5.4 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per Windows. |
| [saleor](https://github.com/saleor/saleor/releases/tag/3.23.53) | 3.23.53 | solo versione/hash e metadati di download generati |
| [scummvm](https://docs.scummvm.org/en/latest/advanced_topics/command_line.html) | — | solo hash; data della fonte riletta |
| [seamly](https://github.com/FashionFreedom/Seamly2D/releases/tag/v2026.12.7.131) | v2026.12.7.131 | solo versione/hash e metadati di download generati. pacchetti recuperati per macOS, Windows. |
| [signal-desktop](https://github.com/signalapp/Signal-Desktop/releases/tag/v8.37.0) | v8.37.0 | solo versione/hash e metadati di download generati |
| [simplelogin](https://github.com/simple-login/app/releases/tag/v4.83.9) | v4.83.9 | solo versione/hash e metadati di download generati |
| [solidcraft](https://github.com/tangency-labs/solidcraft/releases/tag/v0.57.0) | v0.57.0 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per Linux, macOS, Windows. |
| [solomd](https://github.com/zhitongblog/solomd/releases/tag/v5.5.2) | v5.5.2 | Scheda: Editor Markdown locale con sincronizzazione opzionale e confronto affiancato per risolvere i conflitti tra note. intervalli di download aggiornati per Linux, Windows; descrizione, fatti conservati: link tra note. |
| [soundcraft](https://github.com/storytold/soundcraft/blob/main/docs/mcp.md) | — | Autenticazione MCP con token documentata. |
| [stats](https://github.com/exelban/stats/releases/tag/v3.1.3) | v3.1.3 | solo versione/hash e metadati di download generati |
| [subtitle-edit](https://github.com/SubtitleEdit/subtitleedit/blob/main/docs/reference/command-line.md) | — | solo hash; data della fonte riletta |
| [super-productivity](https://github.com/super-productivity/super-productivity/releases/tag/v20.3.2) | v20.3.2 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per Windows. |
| [t3code](https://github.com/pingdotgg/t3code/releases/tag/v0.1.14) | v0.1.14 | solo versione/hash e metadati di download generati. pacchetti recuperati per Windows; intervalli di download aggiornati per Linux, macOS. |
| [tailscale-linux](https://github.com/tailscale/tailscale/releases/tag/v1.106.4) | v1.106.4 | solo versione/hash e metadati di download generati |
| [taskexplorer](https://github.com/DavidXanatos/TaskExplorer/releases/tag/v2.1.1) | v2.1.1 | Scheda: Analizza processi, file e rete. Su Linux riconosce anche prefissi, runner e programmi Windows eseguiti tramite Wine. pacchetti recuperati per Linux, Windows. |
| [termix](https://github.com/Termix-SSH/Termix/releases/tag/v26.12.0) | v26.12.0 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per macOS, Windows. |
| [text-grab](https://github.com/TheJoeFin/Text-Grab/releases/tag/v4.17.1) | v4.17.1 | Scheda: Estrai testo dallo schermo con OCR, cercalo nella cattura e modificalo con viste native per codice e Markdown. pacchetti recuperati per Windows; descrizione, fatti conservati: Windows, PDF/immagini e OCR locale. |
| [texturecraft](https://github.com/storytold/texturecraft/releases/tag/v0.7.1) | v0.7.1 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per macOS. |
| [ueli](https://github.com/oliverschwendener/ueli/releases/tag/v9.29.2) | v9.29.2 | Scheda: Lanciatore da tastiera per app, file e azioni. La 9.29.2 è l’ultima release: l’autore ha terminato sviluppo e manutenzione. intervalli di download aggiornati per macOS, Windows. |
| [umami](https://github.com/umami-software/umami/releases/tag/v3.5.1) | v3.5.1 | solo versione/hash e metadati di download generati |
| [uptime](https://github.com/louislam/uptime-kuma/releases/tag/2.5.13) | 2.5.13 | solo versione/hash e metadati di download generati |
| [v2raya](https://github.com/v2rayA/v2rayA/releases/tag/v2.5.17) | v2.5.17 | solo versione/hash e metadati di download generati. pacchetti recuperati per macOS, Windows; intervalli di download aggiornati per Linux. |
| [vectorcraft](https://github.com/storytold/vectorcraft/releases/tag/v0.25.3) | v0.25.3 | solo versione/hash e metadati di download generati. intervalli di download aggiornati per macOS. |
| [vibe-kanban](https://github.com/BloopAI/vibe-kanban/releases/tag/v0.1.48.1796459290) | v0.1.48.1796459290 | solo versione/hash e metadati di download generati. nuovi dati di download per Linux, macOS, Windows. |
| [vibe-transcribe](https://github.com/thewh1teagle/vibe/releases/tag/v3.4.0) | v3.4.0 | solo versione/hash e metadati di download generati |
| [videox-fun](https://github.com/aigc-apps/VideoX-Fun#2-inference-generation) | — | solo hash; data della fonte riletta |
| [vorssaint](https://github.com/vorssaint/vorssaint-utils/releases/tag/v3.4.6) | v3.4.6 | solo versione/hash e metadati di download generati |
| [webodm](https://github.com/WebODM/WebODM/releases/tag/v4.1.1) | v4.1.1 | solo versione/hash e metadati di download generati |
| [wekan](https://github.com/wekan/wekan/releases/tag/v13.47) | v13.47 | solo versione/hash e metadati di download generati. nuovi dati di download per macOS, Windows; intervalli di download aggiornati per Linux. |
| [wiki-js](https://github.com/requarks/wiki/releases/tag/3.8.1) | 3.8.1 | solo versione/hash e metadati di download generati |
| [wireshark](https://flathub.org/apps/org.wireshark.Wireshark) | 5.0.0 | solo versione/hash e metadati di download generati |
| [wordcraft](https://github.com/storytold/wordcraft/releases/tag/v0.20.2) | v0.20.2 | Autenticazione MCP con token documentata. intervalli di download aggiornati per macOS. |
| [wxmaxima](https://flathub.org/apps/io.github.wxmaxima_developers.wxMaxima) | 26.12.0 | Scheda: Calcolo simbolico in fogli di lavoro, con esportazione PDF accessibile e Typst e incolla di formule LaTeX o MathML come comandi Maxima. |
| [yourls](https://yourls.org/docs/guide/advanced/api) | — | API: firma/token documentato. |
| [zammad](https://docs.zammad.org/en/latest/api/mcp.html) | — | solo hash; data della fonte riletta |
| [zed](https://github.com/zed-industries/zed/releases/tag/v1.31.0) | v1.31.0 | solo versione/hash e metadati di download generati. pacchetti recuperati per Linux, Windows. |

## Coda AI e righe omesse nel ticket

La scoperta esistente ha risolto 5.881 repository dai sette elenchi e trovato 411 candidati nel filtro. Sono state rilette anche le 460 voci già selezionate: nessuna esce dal filtro e nessuna cambia licenza. Hindsight ha cambiato proprietario, da `vectorize-io/hindsight` a `hindsightai/hindsight`: testi e identità generata seguono ora il repository canonico.

Fra le segnalazioni nuove, due descrivono esplicitamente l’aggiramento di protezioni anti-bot: sono state aggiunte alle esclusioni editoriali già previste dal catalogo (`browser-act/skills` e `eatmoreduck/boss-zhipin-scraper`). Hindsight è un rinomino, non una nuova app.

Le altre 146 righe sono **scoperte di repository senza una scheda selezionata**, non release o documentazione di app già mostrate. Sono elencate qui per conservare la coda corrente, compresi candidati non visibili nel ticket troncato. Lo snapshot storico non è conservato dalla sentinella: questa nuova scoperta non pretende di riprodurlo alla lettera. Non vengono inserite automaticamente fra le app: questo lavoro mantiene la selezione e le quote del catalogo AI e aggiorna metadati e baseline di scoperta attraverso i generatori esistenti. La nuova selezione editoriale di queste proposte resta al MAIN; nessuna è presentata come funzione verificata o installazione provata. Questa scelta prudente mantiene reversibile la selezione e rispetta il mandato di aggiornare le schede esistenti senza ampliare il catalogo.

Il secondo controllo `cambi_sentinella`, sulle stesse risposte fattuali e con la nuova baseline, restituisce zero differenze. Il rinomino modifica anche l’ID generato della voce Hindsight: le preferenze locali associate al vecchio ID potrebbero richiedere di riselezionare la voce. La scoperta periodica successiva continua a seguire l’intervallo di sette giorni previsto dal codice.

| Repository candidato | Stelle lette | Esito da noi |
| --- | --- | --- |
| [ai-abdiraimov-otabek--dashboard-design-skill](https://github.com/abdiraimov-otabek/dashboard-design-skill) | 1370 | Solo baseline scoperta; selezione conservata |
| [ai-accomplish-ai--coworker](https://github.com/accomplish-ai/coworker) | 10763 | Solo baseline scoperta; selezione conservata |
| [ai-activeloopai--hivemind](https://github.com/activeloopai/hivemind) | 1668 | Solo baseline scoperta; selezione conservata |
| [ai-agenta-ai--agenta](https://github.com/Agenta-AI/agenta) | 4971 | Solo baseline scoperta; selezione conservata |
| [ai-agricidaniel--claude-seo](https://github.com/AgriciDaniel/claude-seo) | 35031 | Solo baseline scoperta; selezione conservata |
| [ai-ai-hypercomputer--maxtext](https://github.com/AI-Hypercomputer/maxtext) | 2494 | Solo baseline scoperta; selezione conservata |
| [ai-aklofas--kicad-happy](https://github.com/aklofas/kicad-happy) | 1912 | Solo baseline scoperta; selezione conservata |
| [ai-alexgaoth--awesome-reverse-engineered](https://github.com/alexgaoth/awesome-reverse-engineered) | 1784 | Solo baseline scoperta; selezione conservata |
| [ai-alibaba--mnn](https://github.com/alibaba/MNN) | 16736 | Solo baseline scoperta; selezione conservata |
| [ai-alibaba--roll](https://github.com/alibaba/ROLL) | 3465 | Solo baseline scoperta; selezione conservata |
| [ai-amberljc--llmsys-paperlist](https://github.com/AmberLJC/LLMSys-PaperList) | 2339 | Solo baseline scoperta; selezione conservata |
| [ai-antvis--ava](https://github.com/antvis/AVA) | 1708 | Solo baseline scoperta; selezione conservata |
| [ai-anypost--emailmd](https://github.com/anypost/emailmd) | 1400 | Solo baseline scoperta; selezione conservata |
| [ai-anysearch-ai--anysearch-skill](https://github.com/anysearch-ai/anysearch-skill) | 6955 | Solo baseline scoperta; selezione conservata |
| [ai-apecloud--aperag](https://github.com/apecloud/ApeRAG) | 1327 | Solo baseline scoperta; selezione conservata |
| [ai-arcadedata--arcadedb](https://github.com/ArcadeData/arcadedb) | 1280 | Solo baseline scoperta; selezione conservata |
| [ai-axolotl-ai-cloud--axolotl](https://github.com/axolotl-ai-cloud/axolotl) | 12779 | Solo baseline scoperta; selezione conservata |
| [ai-behisecc--vibesec-skill](https://github.com/BehiSecc/VibeSec-Skill) | 1451 | Solo baseline scoperta; selezione conservata |
| [ai-benman1--generative-ai-with-langchain](https://github.com/benman1/generative_ai_with_langchain) | 1463 | Solo baseline scoperta; selezione conservata |
| [ai-bitbonsai--mcpvault](https://github.com/bitbonsai/mcpvault) | 1740 | Solo baseline scoperta; selezione conservata |
| [ai-bitjaru--styleseed](https://github.com/bitjaru/styleseed) | 1088 | Solo baseline scoperta; selezione conservata |
| [ai-caol64--wenyan-mcp](https://github.com/caol64/wenyan-mcp) | 1370 | Solo baseline scoperta; selezione conservata |
| [ai-cbrock84--headcount](https://github.com/cbrock84/headcount) | 2595 | Solo baseline scoperta; selezione conservata |
| [ai-changyeyu--llm-rl-visualized](https://github.com/changyeyu/LLM-RL-Visualized) | 5068 | Solo baseline scoperta; selezione conservata |
| [ai-cloudai-x--threejs-skills](https://github.com/CloudAI-X/threejs-skills) | 4951 | Solo baseline scoperta; selezione conservata |
| [ai-conorluddy--ios-simulator-skill](https://github.com/conorluddy/ios-simulator-skill) | 1354 | Solo baseline scoperta; selezione conservata |
| [ai-continuum-ai-corp--orcareplay](https://github.com/Continuum-AI-Corp/OrcaReplay) | 1287 | Solo baseline scoperta; selezione conservata |
| [ai-coreyhaines31--marketingskills](https://github.com/coreyhaines31/marketingskills) | 64942 | Solo baseline scoperta; selezione conservata |
| [ai-czlonkowski--n8n-skills](https://github.com/czlonkowski/n8n-skills) | 6770 | Solo baseline scoperta; selezione conservata |
| [ai-datalayer--jupyter-mcp-server](https://github.com/datalayer/jupyter-mcp-server) | 1337 | Solo baseline scoperta; selezione conservata |
| [ai-deadinternetstudios--100x-engineer-skill](https://github.com/DeadInternetStudios/100x-engineer-skill) | 5128 | Solo baseline scoperta; selezione conservata |
| [ai-deanpeters--product-manager-skills](https://github.com/deanpeters/Product-Manager-Skills) | 8299 | Solo baseline scoperta; selezione conservata |
| [ai-designcomputer--mysql-mcp-server](https://github.com/designcomputer/mysql_mcp_server) | 1425 | Solo baseline scoperta; selezione conservata |
| [ai-deusyu--translate-book](https://github.com/deusyu/translate-book) | 2537 | Solo baseline scoperta; selezione conservata |
| [ai-dmoshehun-prog--learn-from-materials](https://github.com/dmoshehun-prog/learn-from-materials) | 1580 | Solo baseline scoperta; selezione conservata |
| [ai-dyoshikawa--rulesync](https://github.com/dyoshikawa/rulesync) | 1694 | Solo baseline scoperta; selezione conservata |
| [ai-e2b-dev--awesome-ai-sdks](https://github.com/e2b-dev/awesome-ai-sdks) | 1247 | Solo baseline scoperta; selezione conservata |
| [ai-e2b-dev--e2b-cookbook](https://github.com/e2b-dev/e2b-cookbook) | 1434 | Solo baseline scoperta; selezione conservata |
| [ai-edinburghnlp--awesome-hallucination-detection](https://github.com/EdinburghNLP/awesome-hallucination-detection) | 1141 | Solo baseline scoperta; selezione conservata |
| [ai-eleutherai--gpt-neox](https://github.com/EleutherAI/gpt-neox) | 7475 | Solo baseline scoperta; selezione conservata |
| [ai-eleutherai--lm-evaluation-harness](https://github.com/EleutherAI/lm-evaluation-harness) | 14612 | Solo baseline scoperta; selezione conservata |
| [ai-ericjujianzou--rederive](https://github.com/EricJujianZou/rederive) | 2318 | Solo baseline scoperta; selezione conservata |
| [ai-ericlbuehler--mistral-rs](https://github.com/EricLBuehler/mistral.rs) | 7906 | Solo baseline scoperta; selezione conservata |
| [ai-everyinfra--everyinfra-agent-plugins](https://github.com/everyinfra/everyinfra-agent-plugins) | 1383 | Solo baseline scoperta; selezione conservata |
| [ai-everyinfra--seo-skills](https://github.com/everyinfra/seo-skills) | 1157 | Solo baseline scoperta; selezione conservata |
| [ai-fastcrw--crw](https://github.com/fastcrw/crw) | 1361 | Solo baseline scoperta; selezione conservata |
| [ai-first-fluke--oh-my-agent](https://github.com/first-fluke/oh-my-agent) | 1502 | Solo baseline scoperta; selezione conservata |
| [ai-flux159--mcp-server-kubernetes](https://github.com/Flux159/mcp-server-kubernetes) | 1615 | Solo baseline scoperta; selezione conservata |
| [ai-foryourhealth111-pixel--vibe-skills](https://github.com/foryourhealth111-pixel/Vibe-Skills) | 3860 | Solo baseline scoperta; selezione conservata |
| [ai-ganyuanran--aegis](https://github.com/GanyuanRan/Aegis) | 1468 | Solo baseline scoperta; selezione conservata |
| [ai-garethmanning--education-agent-skills](https://github.com/GarethManning/education-agent-skills) | 1107 | Solo baseline scoperta; selezione conservata |
| [ai-gooseworks-ai--goose-skills](https://github.com/gooseworks-ai/goose-skills) | 1387 | Solo baseline scoperta; selezione conservata |
| [ai-gpustack--gpustack](https://github.com/gpustack/gpustack) | 6180 | Solo baseline scoperta; selezione conservata |
| [ai-hashicorp--terraform-mcp-server](https://github.com/hashicorp/terraform-mcp-server) | 1564 | Solo baseline scoperta; selezione conservata |
| [ai-heymrun--heym](https://github.com/heymrun/heym) | 2012 | Solo baseline scoperta; selezione conservata |
| [ai-hoangsonww--claude-code-agent-monitor](https://github.com/hoangsonww/Claude-Code-Agent-Monitor) | 1234 | Solo baseline scoperta; selezione conservata |
| [ai-huangchihhungleo--claude-real-video](https://github.com/HUANGCHIHHUNGLeo/claude-real-video) | 2378 | Solo baseline scoperta; selezione conservata |
| [ai-huangowen--awesome-llm-compression](https://github.com/HuangOwen/Awesome-LLM-Compression) | 1904 | Solo baseline scoperta; selezione conservata |
| [ai-huggingface--datatrove](https://github.com/huggingface/datatrove) | 3448 | Solo baseline scoperta; selezione conservata |
| [ai-huggingface--lighteval](https://github.com/huggingface/lighteval) | 2598 | Solo baseline scoperta; selezione conservata |
| [ai-huggingface--nanotron](https://github.com/huggingface/nanotron) | 2880 | Solo baseline scoperta; selezione conservata |
| [ai-huggingface--open-r1](https://github.com/huggingface/open-r1) | 26492 | Solo baseline scoperta; selezione conservata |
| [ai-huggingface--text-embeddings-inference](https://github.com/huggingface/text-embeddings-inference) | 5158 | Solo baseline scoperta; selezione conservata |
| [ai-humansignal--adala](https://github.com/HumanSignal/Adala) | 1652 | Solo baseline scoperta; selezione conservata |
| [ai-ihor-sokoliuk--mcp-searxng](https://github.com/ihor-sokoliuk/mcp-searxng) | 1408 | Solo baseline scoperta; selezione conservata |
| [ai-illyism--seo-skills](https://github.com/Illyism/seo-skills) | 2338 | Solo baseline scoperta; selezione conservata |
| [ai-innei--artideck](https://github.com/Innei/artideck) | 1171 | Solo baseline scoperta; selezione conservata |
| [ai-internlm--lmdeploy](https://github.com/InternLM/lmdeploy) | 8169 | Solo baseline scoperta; selezione conservata |
| [ai-jae-jae--fetcher-mcp](https://github.com/jae-jae/fetcher-mcp) | 1088 | Solo baseline scoperta; selezione conservata |
| [ai-jaypokale--chisle](https://github.com/JayPokale/Chisle) | 1327 | Solo baseline scoperta; selezione conservata |
| [ai-jeinlee1991--chinese-llm-benchmark](https://github.com/jeinlee1991/chinese-llm-benchmark) | 6540 | Solo baseline scoperta; selezione conservata |
| [ai-julien040--anyquery](https://github.com/julien040/anyquery) | 1796 | Solo baseline scoperta; selezione conservata |
| [ai-karanb192--awesome-claude-code-mods](https://github.com/karanb192/awesome-claude-code-mods) | 1134 | Solo baseline scoperta; selezione conservata |
| [ai-khazp--vibe-coding-prompt-template](https://github.com/KhazP/vibe-coding-prompt-template) | 3291 | Solo baseline scoperta; selezione conservata |
| [ai-langwatch--langwatch](https://github.com/langwatch/langwatch) | 5072 | Solo baseline scoperta; selezione conservata |
| [ai-lazyagi--lazyllm](https://github.com/LazyAGI/LazyLLM) | 3896 | Solo baseline scoperta; selezione conservata |
| [ai-linkedin--liger-kernel](https://github.com/linkedin/Liger-Kernel) | 6727 | Solo baseline scoperta; selezione conservata |
| [ai-llm-jp--awesome-japanese-llm](https://github.com/llm-jp/awesome-japanese-llm) | 1451 | Solo baseline scoperta; selezione conservata |
| [ai-llm-workflow-engine--llm-workflow-engine](https://github.com/llm-workflow-engine/llm-workflow-engine) | 3715 | Solo baseline scoperta; selezione conservata |
| [ai-marker-inc-korea--autorag](https://github.com/Marker-Inc-Korea/AutoRAG) | 6751 | Solo baseline scoperta; selezione conservata |
| [ai-mcollina--skills](https://github.com/mcollina/skills) | 1984 | Solo baseline scoperta; selezione conservata |
| [ai-mcpjungle--mcpjungle](https://github.com/mcpjungle/MCPJungle) | 1649 | Solo baseline scoperta; selezione conservata |
| [ai-memfreeme--memfree](https://github.com/memfreeme/memfree) | 1514 | Solo baseline scoperta; selezione conservata |
| [ai-meta-pytorch--torchtune](https://github.com/meta-pytorch/torchtune) | 5829 | Solo baseline scoperta; selezione conservata |
| [ai-michaelfeil--infinity](https://github.com/michaelfeil/infinity) | 2998 | Solo baseline scoperta; selezione conservata |
| [ai-microsoft--minference](https://github.com/microsoft/MInference) | 1230 | Solo baseline scoperta; selezione conservata |
| [ai-microsoft--semantic-kernel](https://github.com/microsoft/semantic-kernel) | 28849 | Solo baseline scoperta; selezione conservata |
| [ai-mims-harvard--tooluniverse](https://github.com/mims-harvard/ToolUniverse) | 1822 | Solo baseline scoperta; selezione conservata |
| [ai-mnemox-ai--tradememory-protocol](https://github.com/mnemox-ai/tradememory-protocol) | 1461 | Solo baseline scoperta; selezione conservata |
| [ai-mukul975--anthropic-cybersecurity-skills](https://github.com/mukul975/Anthropic-Cybersecurity-Skills) | 37255 | Solo baseline scoperta; selezione conservata |
| [ai-muratcankoylan--agent-skills-for-context-engineering](https://github.com/muratcankoylan/Agent-Skills-for-Context-Engineering) | 18497 | Solo baseline scoperta; selezione conservata |
| [ai-nanako0129--sepia](https://github.com/Nanako0129/sepia) | 4054 | Solo baseline scoperta; selezione conservata |
| [ai-nexscope-ai--ecommerce-skills](https://github.com/nexscope-ai/eCommerce-Skills) | 1652 | Solo baseline scoperta; selezione conservata |
| [ai-ngxson--wllama](https://github.com/ngxson/wllama) | 1437 | Solo baseline scoperta; selezione conservata |
| [ai-nickclyde--duckduckgo-mcp-server](https://github.com/nickclyde/duckduckgo-mcp-server) | 1601 | Solo baseline scoperta; selezione conservata |
| [ai-nowork-studio--notfair-plugin](https://github.com/nowork-studio/notfair-plugin) | 4379 | Solo baseline scoperta; selezione conservata |
| [ai-nvidia--skills](https://github.com/NVIDIA/skills) | 4379 | Solo baseline scoperta; selezione conservata |
| [ai-nvidia--tensorrt-llm](https://github.com/NVIDIA/TensorRT-LLM) | 15217 | Solo baseline scoperta; selezione conservata |
| [ai-nvidia--transformerengine](https://github.com/NVIDIA/TransformerEngine) | 3632 | Solo baseline scoperta; selezione conservata |
| [ai-nvidia-nemo--speech](https://github.com/NVIDIA-NeMo/Speech) | 18820 | Solo baseline scoperta; selezione conservata |
| [ai-oil-oil--oil-ui](https://github.com/oil-oil/oil-ui) | 4380 | Solo baseline scoperta; selezione conservata |
| [ai-openrlhf--openrlhf](https://github.com/OpenRLHF/OpenRLHF) | 10208 | Solo baseline scoperta; selezione conservata |
| [ai-orchestra-research--ai-research-skills](https://github.com/Orchestra-Research/AI-Research-SKILLs) | 15076 | Solo baseline scoperta; selezione conservata |
| [ai-pashov--skills](https://github.com/pashov/skills) | 1342 | Solo baseline scoperta; selezione conservata |
| [ai-patrickchugh--terravision](https://github.com/patrickchugh/terravision) | 1705 | Solo baseline scoperta; selezione conservata |
| [ai-pedrohcgs--claude-code-my-workflow](https://github.com/pedrohcgs/claude-code-my-workflow) | 1766 | Solo baseline scoperta; selezione conservata |
| [ai-phuryn--pm-skills](https://github.com/phuryn/pm-skills) | 28594 | Solo baseline scoperta; selezione conservata |
| [ai-pipeboard-co--meta-ads-mcp](https://github.com/pipeboard-co/meta-ads-mcp) | 1406 | Solo baseline scoperta; selezione conservata |
| [ai-pytorch--torchtitan](https://github.com/pytorch/torchtitan) | 6067 | Solo baseline scoperta; selezione conservata |
| [ai-qdrant--mcp-server-qdrant](https://github.com/qdrant/mcp-server-qdrant) | 1584 | Solo baseline scoperta; selezione conservata |
| [ai-qingyuna--answer-me-with-html](https://github.com/QingYunA/answer-me-with-html) | 6872 | Solo baseline scoperta; selezione conservata |
| [ai-rampstackco--claude-skills](https://github.com/rampstackco/claude-skills) | 1162 | Solo baseline scoperta; selezione conservata |
| [ai-rebelytics--one-skill-to-rule-them-all](https://github.com/rebelytics/one-skill-to-rule-them-all) | 4125 | Solo baseline scoperta; selezione conservata |
| [ai-renezander030--capcut-cli](https://github.com/renezander030/capcut-cli) | 1322 | Solo baseline scoperta; selezione conservata |
| [ai-resciencelab--opc-skills](https://github.com/ReScienceLab/opc-skills) | 1957 | Solo baseline scoperta; selezione conservata |
| [ai-richardgill--llm-ui](https://github.com/richardgill/llm-ui) | 1749 | Solo baseline scoperta; selezione conservata |
| [ai-rlaope--oh-my-hermes](https://github.com/rlaope/oh-my-hermes) | 6448 | Solo baseline scoperta; selezione conservata |
| [ai-rootsunc--cnequity](https://github.com/rootSunc/CNEquity) | 1155 | Solo baseline scoperta; selezione conservata |
| [ai-rorkai--app-store-connect-cli-skills](https://github.com/rorkai/app-store-connect-cli-skills) | 1175 | Solo baseline scoperta; selezione conservata |
| [ai-scrapecreators--social-media-research-skills](https://github.com/ScrapeCreators/social-media-research-skills) | 8988 | Solo baseline scoperta; selezione conservata |
| [ai-simonw--llm](https://github.com/simonw/llm) | 12980 | Solo baseline scoperta; selezione conservata |
| [ai-sipyourdrink-ltd--bernstein](https://github.com/sipyourdrink-ltd/bernstein) | 1223 | Solo baseline scoperta; selezione conservata |
| [ai-skills-directory--skill-codex](https://github.com/skills-directory/skill-codex) | 1489 | Solo baseline scoperta; selezione conservata |
| [ai-skypilot-org--skypilot](https://github.com/skypilot-org/skypilot) | 10937 | Solo baseline scoperta; selezione conservata |
| [ai-snyk--agent-scan](https://github.com/snyk/agent-scan) | 3324 | Solo baseline scoperta; selezione conservata |
| [ai-softeria--ms-365-mcp-server](https://github.com/Softeria/ms-365-mcp-server) | 1198 | Solo baseline scoperta; selezione conservata |
| [ai-superdesigndev--superdesign-skill](https://github.com/superdesigndev/superdesign-skill) | 1121 | Solo baseline scoperta; selezione conservata |
| [ai-sylphai-inc--adalflow](https://github.com/SylphAI-Inc/AdalFlow) | 4238 | Solo baseline scoperta; selezione conservata |
| [ai-tddworks--claudebar](https://github.com/tddworks/ClaudeBar) | 1610 | Solo baseline scoperta; selezione conservata |
| [ai-tencentcloudbase--cloudbase-ai-toolkit](https://github.com/TencentCloudBase/CloudBase-AI-Toolkit) | 1176 | Solo baseline scoperta; selezione conservata |
| [ai-tjboudreaux--cc-thinking-skills](https://github.com/tjboudreaux/cc-thinking-skills) | 1793 | Solo baseline scoperta; selezione conservata |
| [ai-truongduy2611--app-store-preflight-skills](https://github.com/truongduy2611/app-store-preflight-skills) | 1444 | Solo baseline scoperta; selezione conservata |
| [ai-verl-project--verl](https://github.com/verl-project/verl) | 24484 | Solo baseline scoperta; selezione conservata |
| [ai-vibrantlabsai--ragas](https://github.com/vibrantlabsai/ragas) | 16563 | Solo baseline scoperta; selezione conservata |
| [ai-vitalops--openvibe](https://github.com/vitalops/openvibe) | 1453 | Solo baseline scoperta; selezione conservata |
| [ai-voltagent--awesome-agent-skills](https://github.com/VoltAgent/awesome-agent-skills) | 37887 | Solo baseline scoperta; selezione conservata |
| [ai-voltagent--voltagent](https://github.com/VoltAgent/voltagent) | 11081 | Solo baseline scoperta; selezione conservata |
| [ai-vshulcz--deja-vu](https://github.com/vshulcz/deja-vu) | 1762 | Solo baseline scoperta; selezione conservata |
| [ai-wanshuiyin--auto-claude-code-research-in-sleep](https://github.com/wanshuiyin/Auto-claude-code-research-in-sleep) | 20540 | Solo baseline scoperta; selezione conservata |
| [ai-yang0--handraw-style](https://github.com/yang0/handraw-style) | 8611 | Solo baseline scoperta; selezione conservata |
| [ai-ykdojo--claude-code-tips](https://github.com/ykdojo/claude-code-tips) | 10426 | Solo baseline scoperta; selezione conservata |
| [ai-yvgude--lean-ctx](https://github.com/yvgude/lean-ctx) | 3973 | Solo baseline scoperta; selezione conservata |
| [ai-zeropointrepo--youtube-skills](https://github.com/ZeroPointRepo/youtube-skills) | 1261 | Solo baseline scoperta; selezione conservata |
| [ai-zhuyansen--new-term-radar](https://github.com/zhuyansen/new-term-radar) | 2268 | Solo baseline scoperta; selezione conservata |
| [ai-zjunlp--easyedit](https://github.com/zjunlp/EasyEdit) | 2950 | Solo baseline scoperta; selezione conservata |
| [ai-zjunlp--knowledgeeditingpapers](https://github.com/zjunlp/KnowledgeEditingPapers) | 1258 | Solo baseline scoperta; selezione conservata |

## Verifica prima della revisione

Controlli dopo l’unione di `origin/main` (`dffcff8aac54eb16bda907fc25526b3eb3a04bb2`); un nuovo fetch conferma che non ci sono altri commit da unire.

- Secondo passaggio dei metadati raccolti: 117 release, zero differenze, nessuna saltata. Seconda lettura live delle 48 pagine: zero differenze, nessuna saltata. Secondo confronto AI sulla scoperta raccolta: zero differenze dalla nuova baseline.
- `python3 tools/catalogo_remoto.py check`, `python3 tools/funzioni_catalogo.py verifica`, `python3 tools/ai_catalogo.py check`: superati. Pagine rigenerate con `python3 tools/export_tauri_proof.py /mnt/dati/lavori/doop-design-09dbec27 --catalog-only`.
- `cargo fmt --all --check`, clippy core finale e clippy Tauri (`--all-targets -- -D warnings`): superati, uscita 0.
- `cargo test -p artcraft-launcher-core --no-fail-fast`: 413 unit test e 2 test d’integrazione superati; un test già ignorato richiede il campione prodotto da storyteller-web. `cargo test -p shiftanything-tauri-proof --no-fail-fast`: 76 unit test e 1 test d’integrazione superati, nessuno saltato; uscita 0.
- `cargo xtask wasm`: superato per core e applicazione web, comprendendo ui-egui.
- Node con Chromium Linux e `REQUIRE_CHROME=1`, esecuzione seriale: 63 test superati, nessuno saltato. Un precedente giro parallelo aveva fallito il controllo del focus EN; ripetizione isolata e suite seriale completa superate senza cambiare test o CSS.
- Python completo con dipendenze ferme: 713 test eseguiti, 706 superati, 2 saltati dall’ambiente e 5 errori. Quattro errori erano avvii del server MCP: il client stdio filtra `PYTHONPATH`; ripetuti con un venv locale che trova le stesse wheel verificate, tutti e quattro sono superati. Il quinto era un timeout Chromium: la ripetizione dell’intera classe `test_schede_dai_dati.PageTests` con Chromium Linux 1148 headless ha superato tutti gli 8 test, nessuno saltato. Il precedente eseguibile headless 1228 nel frattempo non era più presente nella cache condivisa. I due salti già previsti riguardano il controllo del contenitore PR (`CONTROLLI_STEP`) e i link vivi opzionali (`CREATOR_LINK_LIVE=1`). I 23 test mirati etichette/generatori e i 2 test MCP precedenti sono superati. Le wheel, compresa `jsonschema` 4.26.0, sono state scaricate da PyPI, verificate contro lo SHA256 della relativa versione ed estratte nella cartella ignorata usata via `PYTHONPATH`. I precedenti giri Python non valgono come verifica finale: il primo aveva letto dati durante la rigenerazione e avuto un timeout Chromium, il secondo è stato invalidato da una mia modifica delle dipendenze durante l’esecuzione.

`jsonschema-4.26.0-py3-none-any.whl`: SHA256 `d489f15263b8d200f8387e64b4c3a75f06629559fb73deb8fdfb525f2dab50ce`, verificato prima dell’estrazione.

GitHub non riportava controlli sulla PR in bozza al momento della verifica; i risultati qui sopra sono locali.

Nessun test indebolito o ignorato dalla modifica. Nessuna cattura o nuova immagine. I controlli browser esistenti coprono tastiera, etichette, contrasto e layout; non si dichiara una prova con screen reader nativo.

## Pulizia prima della revisione

Nessun guest e nessuna immagine creati. `cargo clean` completato sul target interno al worktree: rimossi 14.902 file, 5,2 GiB. Rimossi anche target residuo, cache Python locale, schemi Tauri generati in `apps/shiftanything-tauri-proof/gen` e cartella ignorata `plan`, usando soltanto l’elenco di percorsi assoluti scritto prima della pulizia. Resta il worktree con il branch per la revisione del MAIN. Il file `/tmp/issue252.json` della prima fase resta fuori dal worktree e non viene rimosso, in rispetto del vincolo di non cancellare fuori dalla propria cartella.

## Correzioni della revisione PR #259

Il test nuovo attraversa `refresh()` con una release successiva: confronta le piattaforme prima/dopo per dieci forme di asset ancora pubblicati e verifica la nuova dimensione. Toglie poi l’asset dalla release successiva e verifica che non venga riciclata la vecchia dimensione. Prima della correzione: dieci sottocasi falliti. Dopo: tutti i 19 test del generatore superati. I dati sintetici del test sono scritti da noi, senza copiare sorgenti o fixture di altri prodotti.

Rilette le pagine pubbliche degli asset delle 21 app segnalate e misurate con HEAD 231 risorse riconosciute. Il confronto con le piattaforme delle schede di `origin/main` non perde alcuna piattaforma. Rigenerazione tramite `refresh()` e secondo passaggio sulla nuova raccolta: zero differenze. Il riconoscimento comprende eseguibili Windows, archivi con indicazione del sistema, binari con indicazione del sistema e architettura e i nomi Mac specifici di AltTab e GitHub Desktop. Il nuovo riconoscimento di archivi e binari esclude sorgenti, simboli e sidecar; i formati nativi già riconosciuti conservano il comportamento precedente. Restano i selettori specifici di Godot, OpenRefine e OpenCode. Non si conservano indiscriminatamente dimensioni di versioni precedenti.

OpenCode v2.4.5 include di nuovo Windows: 263.776.760–277.201.944 byte. AltTab v11.11.0 include macOS: 4.959.517 byte. Ripristinati nelle otto descrizioni IT/EN i fatti ancora validi segnalati dalla revisione, conservando gli aggiornamenti. Corretta la versione v3.1.5 di locally-uncensored nella tabella. La data SHIFTER è aggiornata al 7 dicembre nel file sorgente `funzioni.json` e passa ai file generati.

Esteso il controllo alle 107 release GitHub già nel ticket: altre 659 misure HEAD (890 totali), senza usare l’API delle release. Il nuovo riconoscimento aggiorna i metadati di altre 33 schede dello stesso ticket, oltre alle 21 segnalate: photocraft, drawio, orca, solidcraft, vectorcraft, filmcraft, pdfcraft, figcraft, wordcraft, texturecraft, floorp, musicbrainz-picard, musescore, super-productivity, cherrytree, vibe-kanban, neovide, wekan, ghost-downloader-3, aiderdesk, atomic-chat, localai, mandelbulber, rustdesk, netbird, adguard-home, casdoor, termix, mattermost, rocketchat, solomd, beekeeper-studio e ueli. Si tratta di piattaforme o intervalli di download pubblicati che il vecchio classificatore non raccoglieva. Su tutte le 107 schede, nessuna piattaforma precedente scompare e il secondo passaggio della raccolta restituisce zero differenze. Le 10 release Flathub non dipendono dal classificatore GitHub e mantengono i dati già verificati.

Verifiche della revisione sui dati definitivi di `a08d94af` e sull’unione di `origin/main` a `a2252f49`:

- `catalogo_remoto.py check`, `funzioni_catalogo.py verifica`, `ai_catalogo.py check`: superati; export IT/EN eseguito con il design approvato, 618 app e 460 voci AI.
- `cargo fmt --all --check` e `cargo clippy -p artcraft-launcher-core -p shiftanything-tauri-proof --all-targets -- -D warnings`: superati, uscita 0. Rust su host, `CARGO_TARGET_DIR` nel worktree e `CARGO_BUILD_JOBS=3`.
- Python: suite completa, 711 test eseguiti, 2 salti previsti dall’ambiente e un errore nell’avvio della classe browser. Il mio `TMPDIR` nel percorso lungo del worktree faceva arrestare Chromium con SIGTRAP; con la cartella temporanea standard il modulo `test_schede_dai_dati.py` ha superato tutti gli 11 test, nessuno saltato. Gli altri test della suite, compresi quelli MCP, sono superati. Le 29 wheel PyPI sono state verificate SHA256 prima dell’estrazione nella cartella ignorata; `jsonschema` 4.26.0 usato via `PYTHONPATH`.
- Node: suite seriale con Chromium Linux e `REQUIRE_CHROME=1`: 69 test, 68 superati, uno fallito, nessuno saltato. Nel primo caso IT della finestra AI la seconda rimozione aveva registrato una chiamata anziché due (`test_ai_install.mjs:242`); lo stesso caso è passato nella ripetizione separata, senza modificare test o pagine. La ripetizione del file ha dato 3/6: passano entrambi i casi d’installazione/rimozione, falliscono i due casi globale/skill/repo e il caso degli stati EN. Lo snapshot locale di `main` a `a2252f49`, sullo stesso file e browser, ha dato 6/6. Non si attribuiscono quindi i fallimenti a `main`; gli ID delle tre voci scelte dal test, le specifiche d’installazione e `ai-install.js` coincidevano, mentre fra quei tre record cambiavano soltanto stelle e data dell’ultimo commit.
- Primo `cargo test -p artcraft-launcher-core -p shiftanything-tauri-proof --no-fail-fast`: core 415 superati, uno fallito e uno già ignorato; 2 integrazioni superate. Tauri 76 unit e 1 integrazione superati. L’unico errore segnalava `classifica.json` obsoleto: rigenerato con l’esempio Rust `classifica`, cambia soltanto `shifter_checked_on` al 7 dicembre. Il primo avvio si è fermato prima di WASM, che resta da eseguire nel giro finale.

I giri Python e Node iniziali sono stati interrotti prima della seconda rigenerazione; un ulteriore giro Node con il `TMPDIR` errato è stato interrotto dopo aver riprodotto il problema d’avvio del browser. Nessuno di questi tentativi è dichiarato verde. Nessun test è stato indebolito o saltato per ottenere un risultato positivo. Pulizia della revisione ancora da eseguire a controlli conclusi.

Ultima unione prima dei controlli definitivi: `origin/main` a `8d087c7e74d72ffe628ff87ce9912349de909251`. Include aggiornamenti dei test browser con attese basate sulle condizioni della pagina. I conflitti delle tre pagine generate sono risolti esclusivamente dall’export dal design approvato. Classifica rigenerata dal suo esempio Rust; nessuna modifica manuale al file generato. I risultati conclusivi dopo questa unione sono riportati qui sotto.

Il test di regressione è esteso a 14 forme di nome: quattro casi aggiunti proteggono DMG, AppImage, MSI e installer Windows già riconosciuti, anche se il nome contiene “Portable”. I quattro casi fallivano con il filtro generico applicato troppo presto; dopo aver conservato la precedenza dei formati nativi, tutti i 19 test del modulo passano. La nuova verifica in memoria delle 107 schede non cambia nemmeno un byte del catalogo e non trova asset riconosciuti senza misura HEAD. Il giro Python è riavviato per verificare questa ultima versione del generatore; dati e pagine restano invariati per Rust e Node.

## Esito conclusivo della revisione — 7 dicembre, prima delle 21:30 CET

- Rust su host, target nel worktree e 3 job: fmt, clippy core/Tauri con `--all-targets -- -D warnings`, test core/Tauri con `--no-fail-fast` e `cargo xtask wasm`: tutti uscita 0. Core: 416 unit test e 2 integrazioni superati, un test già ignorato che richiede un campione esterno. Tauri: 76 unit test e un’integrazione superati.
- Node completo seriale con Chromium Linux e `REQUIRE_CHROME=1`: 74 superati, nessuno fallito o saltato. Questi risultati sostituiscono i precedenti tentativi browser descritti sopra.
- Python completo: 725 test, 722 superati, due salti ambientali previsti e un fallimento. Il solo errore era il pin EE Firefox 161.0 importato da main mentre la scheda del ticket è 161.0.1. Aggiornati pin e pagina dei requisiti; verificato il tag pubblico `FIREFOX_161_0_1_RELEASE` al commit `33d569888c777e03a147c8318550602589eca55d`. L’importatore docs esistente ha ricontrollato ogni citazione sulle pagine pubbliche e rigenerato la voce, conservando testi e marcature `hand_edited`. Nessun clone, lettura di sorgenti o invocazione di modelli. Ripetizione dell’intero modulo `test_ee_spiegazioni.py`: 145 test superati, nessun salto. Il giro completo non è ripetuto, secondo l’ordine MAIN delle 21:00 CET di chiudere i controlli senza nuovi giri di verifica.
- `catalogo_remoto.py check`, `funzioni_catalogo.py verifica`, `ai_catalogo.py check`: superati nel giro conclusivo. Ultimo export dopo l’allineamento Firefox: 618 app e 460 voci AI, dal design approvato `/mnt/dati/lavori/doop-design-09dbec27`. Cambiano solo i metadati EE Firefox nelle pagine; Rust e Node completi precedono questo solo riallineamento delle citazioni. `git diff --check`: superato.

Nessun test indebolito o ignorato per la correzione. Nessun nuovo giro completo dopo l’ordine delle 21:00 CET. Tutti i sei punti della revisione affrontati; revisione da fare dal MAIN.

Pulizia conclusiva eseguita: `cargo clean` ha rimosso 16.203 file (6,1 GiB). Rimossi i generati temporanei Tauri, le cache Python e `plan/` con trasporti, pagine preparate, ambienti, wheel e log, esclusivamente dall’elenco assoluto scritto prima della rimozione. Nessun guest creato. Restano il worktree/branch e `rapporti/` richiesto dal MAIN per la revisione; il manifesto è in `rapporti/cleanup-paths.txt`. Resta fuori dalla cartella autorizzata `/tmp/issue252.json`, da cancellare a cura del MAIN se non serve. Nessun tag, release o merge della PR eseguito.

## Unione richiesta dal MAIN alle 21:15 CET

Unito `origin/main` a `c1a0e98b71f95fc1b5fefd24a420c41934ec8f0c`, con Creator #268 e Windows #261. Risolti i tre HTML ripartendo dalle pagine generate di main e applicando esclusivamente `export_tauri_proof.py /mnt/dati/lavori/doop-design-09dbec27 --catalog-only`: 618 app e 460 AI. Nessun HTML scritto a mano; JavaScript/CSS delle sezioni coincidono con main. `catalogo_remoto.py build` ha riallineato soltanto sequenza/hash dell’edizione v2; nessuna firma o pubblicazione.

Controlli dopo la rigenerazione: `sezioni_tauri.py --check` verde (`stale: []`); `catalogo_remoto.py check --release` verde; Python `test_sezioni*.py` 38/38 superati; Node `test_sezioni_*.mjs` seriale con Chromium Linux e `REQUIRE_CHROME=1` 34/34 superati, nessun salto. Il primo export sui marcatori di conflitto era stato rifiutato; il tentativo Python su quelle pagine aveva quattro fallimenti e Node era stato interrotto: entrambi sostituiti dagli esiti dopo l’export concluso. Nessun test modificato o indebolito. Nessuna nuova compilazione Rust per questa unione, secondo i controlli mirati richiesti dal MAIN.
