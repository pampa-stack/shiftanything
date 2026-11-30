# Prova dal vivo dell'app Tauri (strada d)

Binario `shiftanything-tauri-proof` compilato dal commit della PR, avviato su Linux (Xvfb 1440×900 dentro una bolla `bwrap` con le librerie WebKitGTK del sysroot di prova, 29 nov 2026), profilo AutoCAD, tutte e 4 le funzioni spuntate, catture della sola finestra, lette una per una. Nessuna immagine fatta su Mac.

| Cattura | Cosa si legge |
| --- | --- |
| `autocad-it.png` | CADCraft 100% 4/4 · LibreCAD 100% 1/1 · Da verificare: 3 · FreeCAD 50% 1/2 · Da verificare: 2 |
| `autocad-it-dettaglio.png` | dettaglio di LibreCAD: ✓ Disegno 2D (Supportata), 3 funzioni con «?» e «Da verificare» |
| `autocad-en.png` | stessi numeri in inglese: «1/1 · To verify: 3», «1/2 · To verify: 2» |

Prima di questa PR, con le funzioni di AutoCAD spuntate, FreeCAD e LibreCAD avrebbero mostrato 25 % (1 su 4 con le «non trovata» nel conto).
