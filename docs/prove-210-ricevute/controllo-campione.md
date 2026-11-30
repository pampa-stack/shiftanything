# Controllo a campione sulle proposte (#210, dopo la revisione di MAIN su PR #216)

Protocollo: seme 210, fino a 4 proposte per app scelte a caso tra tutte le app con
proposte, prime 20 in ordine mescolato. «Funzione vera» = cosa che l'utente può fare
con l'app, detta dalla pagina ufficiale linkata. Serve almeno 16 su 20.

| # | App | Proposta | Vera? | Fonte |
|---|---|---|---|---|
| 1 | photocraft | Verified downloads | no (voce di download) | https://getartcraft.com/apps/photocraft |
| 2 | joplin | Markup autocompletion | sì | https://joplinapp.org/help/apps/rich_text_editor/ |
| 3 | libreoffice | Changing colors in objects or lines | sì | https://books.libreoffice.org/en/DG262/DG26211-AdvancedDrawTechniques.html |
| 4 | ollama | Run models hosted in Ollama's cloud | sì | https://docs.ollama.com/faq |
| 5 | portainer-ce | Security and compliance | no (titolo di sezione) | https://docs.portainer.io/user/docker/stacks |
| 6 | portainer-ce | Inspect or edit a stack | sì | https://docs.portainer.io/user/docker/stacks |
| 7 | portainer-ce | Create a template from a deployed stack | sì | https://docs.portainer.io/user/docker/stacks |
| 8 | joplin | List: Creates a numbered list | sì | https://joplinapp.org/help/apps/rich_text_editor/ |
| 9 | libreoffice | Cell comments | sì | https://books.libreoffice.org/en/GS248/GS24803-GettingStartedWithCalc.html |
| 10 | joplin | List: Creates a bulleted list | sì | https://joplinapp.org/help/apps/rich_text_editor/ |
| 11 | kdenlive | Simple tools for easy creation of color clips, text clips and image clips | sì | https://docs.kdenlive.org/en/getting_started/introduction.html |
| 12 | db-browser-for-sqlite | Create and compact database files | sì | https://sqlitebrowser.org/ |
| 13 | libreoffice | Adding pages | sì | https://books.libreoffice.org/en/DG262/DG26211-AdvancedDrawTechniques.html |
| 14 | libreoffice | Align Top, Center Vertically, Align Bottom | sì | https://books.libreoffice.org/en/GS74/GS7402-GettingStartedWithWriter.html |
| 15 | ollama | Sign-in via CLI | sì | https://docs.ollama.com/faq |
| 16 | joplin | Rich text editor on mobile | sì | https://joplinapp.org/help/apps/rich_text_editor/ |
| 17 | kdenlive | 3-point editing | sì | https://docs.kdenlive.org/en/getting_started/introduction.html |
| 18 | ollama | Save and exit | no (passo di procedura) | https://docs.ollama.com/faq |
| 19 | db-browser-for-sqlite | Import and export tables from/to CSV files | sì | https://sqlitebrowser.org/ |
| 20 | ollama | Push models to Ollama | sì | https://docs.ollama.com/faq |

Risultato: **17 su 20** funzioni vere (soglia 16). Le 3 scartate sono una voce di
download, un titolo di sezione e un passo di procedura: restano proposte `unverified`
da vagliare in PR, mai dati di scheda. Copertura scesa (93 proposte, Node-RED e
Bruno/Immich senza proposte in questo giro): qualità prima del numero, come chiesto.
