# Sezione AI, schermate (#115): prova dal vivo

Fatta il 29 nov 2026 sull'AX42 (Linux x86_64): app Tauri di debug (`cargo build --locked -p shiftanything-tauri-proof`, WebKitGTK 2.52.6) in un profilo isolato (`<cartella> it|en`), dentro uno Xvfb 1440×900 (preso dai pacchetti Ubuntu e usato da una cartella di lavoro, niente
installato nel sistema). Catture con `xwd` della sola finestra (la finestra riempie lo schermo), convertite in PNG; click con `xdotool`.
Le catture dell'app sono **rifatte con un binario costruito sulla testa `67ec50e2`**, dopo l'ultima unione del base (603 app, 294 app per Linux: la barra in basso dice «RUST 603» e «294 APP PER LINUX»; una prima serie, fatta con un binario costruito prima di quell'unione, diceva 591 e 283 perché `verified-platforms.json` è incorporato a compilazione, e non è nel repo). Dopo, solo documenti e provenienza; i test nel browser sono stati rilanciati dopo le correzioni della revisione (11 su 11). Tutte le catture vengono da Linux: nessuna immagine di un Mac. Ogni cattura è stata guardata prima del commit; qui sotto cosa si vede.
macOS e Windows non provati.

| Cattura | Cosa si vede |
|---|---|
| `it-1-app.png` | Sezione App: barra App · AI · Explain · Creator \| Prompticraft, App attiva (grassetto e linea); Explain, Creator e Prompticraft spente con «IN ARRIVO»; schede Catalogo, Preferiti, Le mie app, SH*FTER, Trova app, Kit di lavoro; 603 app come prima. |
| `it-2-ai-schede-principiante.png` | Sezione AI: 150 voci a schede; segmento Tutto · Repo · MCP · Skill; Autore, Categorie, Stelle, Livello, Programma supportato, Ordina per (Più stelle); colonna «Funzione o abilità»; riquadro di spiegazione al posto dell'anteprima; etichette Strumento AI, tipo e livello; «Funziona con»; Installa spento «IN ARRIVO»; Installati, Starter kit e Classifica spente. |
| `it-3-ai-schede-esperto.png` | Con «Esperto» tutti i riquadri cambiano testo insieme; le schede visibili sono le stesse. |
| `it-4-ai-tabella.png` | Vista a tabella: Voce, Autore, Tipo, Licenza, Popolarità, con cuore, Installa spento e Vedi scheda. |
| `it-5-ai-filtri.png` | Programma «Cursor» e «Oltre 10.000 stelle» insieme: 35 voci (il numero è quello del calcolo diretto del test); i due filtri impostati hanno bordo e fondo d'accento; i conteggi della colonna di sinistra seguono i filtri. |
| `it-6-ai-dettaglio.png` | Scheda di dettaglio: testo da principiante («Cosa puoi fare») e da esperto («Per chi ha esperienza»), tipo, «Funziona con» con la nota «non provato con questa voce», licenza, Codice sorgente; «Anteprima non disponibile» (nessuna immagine di terzi). |
| `en-1-app.png` … `en-6-ai-dettaglio.png` | Le stesse sei schermate in inglese (Beginner/Expert, «Coming soon», «Over 10,000 stars», «View details» al posto di «View app» sulle voci AI). |

## Finestra stretta (900, 830, 819 px)

L'app Tauri apre una finestra da 1440×900 e sotto Xvfb senza gestore di finestre il ridimensionamento ridisegna solo in parte la pagina: le catture dell'app a
900 px non sono affidabili e non sono nel repo. Le misure e le catture a 900, 830 e 819 px sono quelle delle stesse pagine in un Chromium su Linux
(`chromium-it-ai-*.png`, `misure-*.json`, lette dalla pagina con `getBoundingClientRect`, non a occhio):

| Larghezza | Icona delle impostazioni | Barra | Scorrimento laterale | Tasto MCP |
|---|---|---|---|---|
| 900 px | 27 × 27 px | 46 px, tutte e cinque le voci dentro | nessuno | «COLLEGA AGENTE · MCP» |
| 830 px | 27 × 27 px | 46 px, tutte dentro | nessuno | «COLLEGA AGENTE · MCP» |
| 819 px | 27 × 27 px | 46 px, tutte dentro | nessuno | «MCP» |

Gli stessi controlli sono nel test `tools/tests/test_sezioni_ai.mjs` (voci dentro la finestra, nessuno scorrimento, barra da 46 px, icona di almeno 27 px).

## Albero di accessibilità (regola 21)

`albero-accessibilita-it.txt` e `-en.txt`: ruoli, nomi e stati letti dal Chromium con `Accessibility.getFullAXTree` sulla sezione AI. Si legge: `navigation "Sezioni"`;
le voci App e AI; «Explain IN ARRIVO», «Creator IN ARRIVO» e «Prompticraft IN ARRIVO» con `disabled` e la descrizione «Questa sezione non è ancora disponibile.»;
Installati, Starter kit e Classifica con `disabled` e «Arriva in una prossima versione.»; `group "Tipo"` e `group "SPIEGAZIONI"` con i tasti `pressed`; sei `combobox` con il nome
che comincia dall'etichetta visibile (Autore / provider, Categorie, Stelle, Livello, Programma supportato, Ordina per); zona viva (`live=polite`) per i risultati e per il
cambio di sezione. Il nome dei tasti spenti comincia dall'etichetta visibile. Limite: è l'albero di Chromium, non quello di AT-SPI di WebKitGTK.
