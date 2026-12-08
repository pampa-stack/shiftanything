# I pulsanti Installa su Mac — #266

7 dicembre2026, Air assegnato dal MAIN, macOS26.6.2 arm64.
Build Tauri main eaff9cd1 con una sola diagnostica temporanea in native.js;
nessuna modifica CSS. Il ticket nasce dalle due osservazioni Mac Pro in background
conservate nel testo di #266. Non abbiamo acquisito nuove immagini su Air o Pro.

| Funzione | Esito e limite |
| --- | --- |
| Avvio Tauri isolato, ciclo nativo abilitato | PASS: catalogo aperto, processo64797 |
| Etichette accessibili | AX legge INSTALLA per PhotoCraft, Meetily Community e altre schede |
| Stato pulsanti misurati | PhotoCraft e Meetily: disabled=false, testoInstalla, native-started=true |
| Stile calcolato testo | Entrambi rgb(8,9,10), incluso webkitTextFillColor |
| Stile calcolato sfondo/opacità | Entrambi rgb(255,255,255), opacity1 |
| Frame effettivamente disegnato sull’Air | NON VERIFICATO: niente immagini; AX e CSS non provano il rendering |
| Riproduzione visiva di #266 o correzione | NON DICHIARATA; ticket resta aperto |
| Chiudi e pulisci | Processo64797 e wrapper64796 assenti; cartella di prova Air rimossa dall’elenco scritto prima |

[computed-colors.txt](computed-colors.txt) conserva soltanto le stringhe dei colori
misurati, nessuna immagine. La diagnostica usava il canale record_visual_metrics
sostituendo navigation; la prima misura, eseguita prima dell’assestamento delle
schede, riportava soltanto started=true. Il click sulla voce Catalogo ha fatto
rileggere lo stato definitivo sopra. Rizzo-PII non è uno dei due stili campionati.
La modifica diagnostica è stata ripristinata prima del commit: questa PR contiene
solo referti. Non serve cambiare colori già corretti senza una prova del frame.

[Wry1848](https://github.com/tauri-apps/wry/issues/1848) descrive frame fermi o
parziali su macOS26 mentre DOM e AX continuano ad aggiornarsi. Usa altre versioni
e altri effetti grafici: è una pista per un confronto futuro, non una causa
stabilita per #266. Non abbiamo applicato i suoi tentativi di mitigazione.

Nessun test automatico o verifica visiva viene dichiarato passato da questi dati.
Nessun codice del prodotto cambiato; nessun generatore di pagine necessario.
L’Air è stato liberato per la build della release; nessuna app terza riaperta.
