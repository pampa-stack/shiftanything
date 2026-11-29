# Sezione AI, passo 1, PR 2: le schermate (#115, madre #114) · versione 2 dopo la critica (vedi `critica.md`)

Seconda PR del passo 1 (la prima, i dati, è `f/sezione-ai-catalogo-115`). Legge `specs/sezione-ai-115/spec.md` (punti 1 e 8, criteri
5-8 e 10) e `specs/sezioni-nuove/DESIGN.md` (schermate 01 e 03). Pipeline a 9 fasi. Riferimenti: «Refs #115».

## Vincolo di Pampa (29 nov)

La sezione AI ha lo **stesso design e la stessa logica** della sezione App: stesse schede, vista a tabella e a card, ricerca,
ordinamento, Preferiti, Classifica e tasti. Non si disegna niente di nuovo se un componente c'è già. DESIGN.md elenca 3 componenti
nuovi (voce di sezione, scelta a pallino, passo del kit): qui serve solo il primo.

## Pezzo → repo che lo fa già

| Pezzo | Chi lo fa già | Stelle · ultimo commit · licenza | Scelta |
|---|---|---|---|
| Schede, tabella, card, filtri, Preferiti, ricerca, ordinamento | il generatore Doop di Regia e `catalog.js` di questa repo | file di Regia (hash in `media-provenance.json`) | Si riusano. Le voci AI sono app per il generatore (`ai_scheda.come_app`, PR dei dati). |
| Barra delle sezioni da tastiera (frecce, `aria-current`) | pattern «Tabs» / «Navigation» di [w3c/aria-practices](https://github.com/w3c/aria-practices) | 1.369 · 27 nov 2026 · NOASSERTION (licenza W3C) | Si segue il pattern, non si copia codice: 25 righe di JS. |
| Prova nel browser | Chrome DevTools Protocol, già usato da `tools/tests/test_sezioni_ai.mjs`; [microsoft/playwright](https://github.com/microsoft/playwright) e [puppeteer/puppeteer](https://github.com/puppeteer/puppeteer) la avvolgono | 101.319 e 95.917 · 27-29 nov 2026 · Apache-2.0 | Nessuna dipendenza nuova: resta il protocollo diretto, già nella repo. Playwright serve solo per il suo Chromium scaricato. |
| Prova dal vivo senza schermo | Xvfb (X.Org) con `xwd` | pacchetti Ubuntu | Come per le altre prove dal vivo della repo (`docs/verification/pro-371-tauri-linux-gui.md`). |

Nessuna dipendenza nuova (JS senza librerie, Python standard, Rust invariato salvo piccoli aggiustamenti).

## Cosa fa

1. **Barra delle sezioni** (DESIGN 01) in alto, tra il marchio e le azioni: `<nav aria-label="Sezioni">` con **App · AI · Explain · Creator**,
   una riga verticale, **Prompticraft**. App e AI funzionano. **Explain, Creator e Prompticraft** non hanno ancora una pagina:
   sono voci spente (`aria-disabled="true"`, motivo in `aria-describedby`), con la scritta «In arrivo» / «Coming soon» (regola 15:
   nessuna finta riuscita); Creator è «In arrivo» come in DESIGN. La voce attiva ha tre segnali (testo pieno, grassetto, linea
   da 2 px) e `aria-current="page"`. Frecce, Home e Fine muovono il fuoco fra tutte le voci, anche quelle spente (che si possono focalizzare e dicono perché sono spente); Tab ci passa dentro. A 900 px
   entrano tutte le voci; sotto 820 px «Collega agente · MCP» diventa «MCP».
2. **Schede della sezione AI** (DESIGN 03): Catalogo · Preferiti attive; **Installati, Starter kit e Classifica** presenti ma spente con
   «in arrivo» (passi 3 e 4 della #114; la Classifica AI aspetta la misura di Pampa, vedi `specs/sezione-ai-115/spec.md`). La sezione
   App tiene le sue schede com'è oggi.
3. **Filtri della sezione AI**: segmento **Tutto · Repo · MCP · Skill**; selezioni **Categoria** (anche la colonna a sinistra), **Autore**,
   **Stelle** (oltre 1.000, 5.000, 10.000, 50.000), **Livello** (Principiante, Esperto) e **Programma supportato**; poi **Ordina per**
   (Più stelle, Più recenti, Nome) e **Azzera filtri**. Un filtro impostato ha bordo e fondo d'accento, oltre al valore scritto. I
   filtri sono `<label><select>` come quelli di App; i bordi dei campi della sezione AI sono `#5f6672`, da 3:1 (DESIGN, «Da sistemare»; il valore è scritto nella regola, i token di DESIGN sono un'altra PR).
4. **Spiegazioni: Principiante | Esperto**: un selettore in alto a destra del contenuto della sezione AI (fuori dalla barra delle schede, perché gli
   script delle schede di App cambiano lo stato di ogni voce della barra) cambia il testo del riquadro di tutte le schede insieme (testi `principiante`
   ed `esperto` di `ai.json`, nella lingua della pagina). Non cambia la riga sotto il nome (tipo · funzione), la tabella né la ricerca. Parte da
   Principiante e non si ricorda. Il livello della voce è un'altra cosa: etichetta sulla scheda e filtro.
5. **Scheda AI**: stessa scheda delle App. Al posto dell'anteprima c'è il riquadro di spiegazione (un blocco di testo, non un
   bottone); «Alternativa a» diventa «Funziona con»; l'etichetta del livello; il tasto **Installa · in arrivo** è presente e spento, senza
   `data-native-app`. Il dettaglio (Vedi scheda) mostra entrambi i testi.
6. **Pagine generate** da `tools/export_tauri_proof.py` con i file di Regia (`/home/ubuntu/doop-design-09dbec27`, `PYTHONHASHSEED=3`);
   le parti che Doop non disegna sono aggiunte da `tools/sezioni_tauri.py` (con `--check`), nessun HTML a mano.
7. **Stringhe**: IT ed EN nelle pagine e nei messaggi di `native.js`; il launcher egui non cambia, quindi nessuna riga nei `*.tsv`.
8. **Accessibilità** (regola 21, `standards/accessibility.md`): ruoli, nomi che iniziano dall'etichetta visibile, stato, annuncio del
   cambio di sezione in una zona viva, anello di fuoco da 2 px su ogni controllo nuovo, contrasto 4,5:1 sul testo e 3:1 sui controlli,
   nessun segnale solo col colore.
9. **Errore del file AI**: se `ai.json` è rotto o non coincide con la pagina, la voce AI della barra si spegne e il motivo resta scritto
   nella barra di stato (oggi il motivo sparisce al primo aggiornamento di 1 secondo: è un difetto della bozza, si corregge).

## Cosa non fa

- Non installa, aggiorna o elimina (passo 2); non rileva gli installati (passo 3); nessuno Starter kit (passo 4); nessuna Classifica AI.
- Non porta il livello «Intermedio» di DESIGN: i dati hanno `base` e `avanz`. Si chiede alla regia se aggiungerlo al file dei dati.
- Le 11 categorie di DESIGN non coincidono con le 12 dei dati (`ai-categorie.json`): si usano quelle dei dati.
- «Si installa» (nel progetto o globale) non c'è: la scheda mostra la licenza al suo posto finché non c'è l'installazione.
- Nessuna pagina per Explain e Prompticraft (#120 e un ticket da aprire); Creator resta un segnaposto.
- Non cambia i 23 token di colore di DESIGN, né i bordi dei campi e l'anello di fuoco della sezione App (la sezione App resta com'è, 02):
  proposta di PR a parte.
- Non cambia `curated.json`, né il catalogo firmato, né il tool MCP `search_apps`. Nessuna immagine dei Mac.

## Criteri di finito

1. **Una scheda per voce** (Python): per ogni voce di `ai.json`, in `it.html` e `en.html`: una card, una riga di tabella, un modello di
   dettaglio, il tasto Installa spento con «in arrivo», niente `data-native-app`; l'insieme degli id è app ∪ voci AI.
2. **Pagine non a mano**: `export_tauri_proof.py --catalog-only` con i file di Regia e `PYTHONHASHSEED=3`, poi `sezioni_tauri.py`, dà le pagine e `catalog.js`
   committati; `sezioni_tauri.py --check` (che controlla anche la versione della patch di `catalog.js`) e `etichette_tauri.py --check` passano; due passate di
   `sezioni_tauri.py` danno lo stesso risultato.
3. **I filtri danno il calcolo diretto** (nodo, nel browser, IT ed EN): per ogni programma, ogni soglia di stelle, ogni tipo, ogni livello, un autore, una
   categoria, la ricerca e i tre ordinamenti, le card visibili sono quelle che un calcolo sui dati dà; combinazioni di due filtri; Azzera filtri; un
   filtro senza risultati mostra il testo vuoto; il numero dei risultati sta in una zona viva; la sezione App ha le stesse card, autori e categorie di prima.
4. **Spiegazioni**: con «Principiante» ogni riquadro ha il testo `principiante` della voce, con «Esperto» quello `esperto`, in IT ed EN; il cambio non
   cambia le card visibili né la riga sotto il nome; l'altezza del riquadro è la stessa nei due modi.
5. **Barra**: ordine App, AI, Explain, Creator, Prompticraft; `nav` con nome; `aria-current` solo sulla voce attiva; Explain, Creator e Prompticraft `aria-disabled`
   con la scritta «In arrivo» e il motivo; le frecce spostano il fuoco; il cambio di sezione è annunciato; nessuna voce spenta cambia sezione.
6. **Installa** (nodo): dopo 3 secondi (il ciclo di `native.js` gira) ogni tasto Installa AI è ancora spento e dice «in arrivo».
7. **Preferiti** (nodo): un id AI si salva e compare solo nei Preferiti AI; il vuoto dei Preferiti AI dice il testo della sezione anche con un preferito fra le app. Che
   resti dopo il riavvio lo prova il test Rust di `favorites.rs`.
8. **File AI rotto** (nodo): la voce AI si spegne (`aria-disabled`), il motivo resta scritto nella barra di stato dopo 2 secondi e non cambia sezione.
9. **Prova dal vivo**: app Tauri su Xvfb (Linux, AX42) in IT ed EN: barra, sezione AI a card e a tabella, scheda di dettaglio, filtri, Spiegazioni
   Principiante/Esperto, finestra stretta 900 px; ogni cattura letta (immagine e albero di accessibilità, regola 21) prima del commit. Nessuna cattura dei Mac.
10. **Tutto verde, senza test saltati** (i test nodo girano con `CHROME_BIN`): `cargo fmt --all --check`, `cargo clippy -D warnings` e `cargo test --no-fail-fast` dei crate toccati (app Tauri, `core` se cambia),
    test Python e nodo, `catalogo_remoto check`, `funzioni_catalogo verifica`, `export_tauri_proof`. I fallimenti già presenti sulla base sono elencati a parte.
11. **Dati intatti**: per ogni file cambiato dalla PR dei dati, `git diff origin/f/sezione-ai-catalogo-115 HEAD -- <file>` mostra solo modifiche volute; l'esito va nella PR.

## Decisioni da confermare con la regia

- **Explain, Creator, Prompticraft spente e visibili** invece di nascoste (DESIGN le mostra; la spec dei dati diceva «Creator assente»). Se si preferisce
  nasconderle, basta un cambio in `SEZIONI` e nel test.
- **Livello a due valori** (Principiante, Esperto) finché i dati non hanno «Intermedio».
- **Soglie di stelle di DESIGN** (1.000, 5.000, 10.000, 50.000): la prima non esclude niente (tutte le voci hanno oltre 1.000 stelle) ma c'è in DESIGN.
