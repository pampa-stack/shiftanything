# Verifica Linux dei pulsanti Installa (#266)

Pagina generata su main `cf89542f43501955747279435629794bcf0f6c84`; ultimo commit nel foglio `proof.css`: `57abda146e20a5a39fe76c745e6259183370bc8e`. Le quattro immagini sono catture della sola pagina, prodotte su Linux con Playwright: Chromium 159.0.8154.6 e WebKit 27.2, con preferenza di sistema chiara e scura. Sono state lette prima del commit: entrambe le etichette sono visibili.

La pagina ha un solo tema scuro: cambiare la preferenza del sistema non produce un tema chiaro dell'app. Non è stato eseguito il backend Tauri: `prova.py` mostra soltanto le due schede e imposta i loro pulsanti nello stato pronto (`solid`, abilitato, «Installa»), come farebbe il frontend dopo una risposta installabile. Non prova gli stati in corso o aggiornabile.

Il controllo automatico in `prova.py` legge colore, text-fill, sfondo e opacità calcolati e verifica il contrasto WCAG: per entrambe le schede e tutte le combinazioni rileva testo rgb(8, 9, 10), sfondo rgb(255, 255, 255), opacità 1 e rapporto 19,93:1. Esecuzione dalla radice con `python3 docs/verification/installa-vuoto-266/prova.py`, con Playwright e i browser già installati. Le immagini sono generate da questo script dalla pagina del repository.

Questa prova non dimostra che il difetto della finestra Tauri Mac in background sia risolto: WebKit su Linux e uno stato simulato non riproducono quel contesto. Lo stile corrente usa ancora `#fff` e `var(--bg)` per questi pulsanti; non si è cambiato il prodotto in questa verifica.

## Indizio dalla PR #532

Riletta la cattura `docs/verification/barra-900px-296/barra-it-900.png` su main `d5428e84aca78e90c5592155f2b5c8a578e6a5e8`: le righe grigie nelle schede PhotoCraft e Handy sono segnaposto, diversi dai rettangoli bianchi riferiti nel ticket. Riproduzione su Linux con Chromium headless, pagina `it.html` a 900×1000 senza bridge Tauri: dopo cinque secondi entrambi i pulsanti contengono «Installa», sono disabilitati e hanno titolo «Prova di sola lettura»; `html` non ha `data-native-started`, il colore calcolato è trasparente e lo sfondo è il gradiente grigio della regola `html:not([data-native-started]) .btn[data-native-app]:disabled`. Gli script nativi segnalano che `window.__TAURI__` è assente. Impostando il solo attributo `data-native-started`, il gradiente scompare e il testo disabilitato torna visibile. La stessa regola è presente su quel main.

Il generatore crea inizialmente pulsanti disabilitati per la prova di sola lettura; `native.js` imposta l'attributo durante il rendering dello snapshot nativo. Senza bridge non raggiunge quel rendering, quindi il segnaposto rimane. Questa osservazione spiega la cattura dell'anteprima, ma non identifica la causa dei pulsanti bianchi sul Mac con ciclo nativo abilitato.

## Osservazione su Mac-001

I log esistenti dell'Air riportano, il 10 dicembre 2026 alle 15:10 UTC, i pulsanti di Meetily Community e Rizzo-PII come `AXButton` con nome «INSTALLA» e azioni `AXPress`, `AXShowMenu` e `AXScrollToVisible`. Per entrambi `AXScrollToVisible` ha restituito `0`. Il log riporta inoltre `profilo: true`, `photocraft: "no_package"` e l'impronta `0f9c0d0c516c63d07030c216a6058a9589c8f8f86549d5c6359eb0da077e6fa1`.

Questi dati descrivono l'albero di accessibilità e le operazioni registrate; non sono una cattura leggibile dei pulsanti e non dimostrano il contrasto o l'aspetto della finestra Mac in background. Le immagini disponibili in questa cartella restano quelle Linux descritte sopra.
