# Cosa manca ai tre gruppi esclusi

Fonte: 128 ricevute del filtro statico Air, BUILT-FROM c5e725e8c80a98b6d370dd92260ff559e2e82b8b. Nessuna di queste app è stata aperta. I numeri 12/18/8 contano **pacchetti**, cioè due versioni per **6/9/4 schede**. Un miglioramento del filtro permetterebbe di continuare l’esame; non garantisce firma, notarizzazione, assenza di permessi né ciclo riuscito. App sicuramente sbloccate oggi: **0**.

## DMG non leggibile oppure SLA: 12 pacchetti, 6 schede

Deskflow, Hula, Kensaku, PDFsam Basic, RawTherapee, Ultimaker Cura. Le ricevute aggregano fallimento di imageinfo e presenza di SLA: non dimostrano che siano 12 DMG con licenza.

Prima serve allo **strumento di filtro** un esito distinto: exit code/diagnostica di imageinfo, presenza effettiva di SLA, versione dell’estrattore. Per immagini senza SLA ma non leggibili va provato un estrattore compatibile in sola lettura, limitato a percorsi propri. Per SLA reale serve prima una decisione sulla licenza e sul flusso consentito: nessuna accettazione automatica né risposta a dialoghi di sistema. Un eventuale supporto del launcher deve esporre onestamente questo requisito, senza chiamare riuscita una copia mai estratta.

Massimo **6 schede** da riesaminare; **0 qualifiche garantite**. Anche dopo estrazione restano tutti i filtri. Deskflow, per il suo scopo, richiede particolare controllo preventivo dei permessi di sistema: nessuna apertura autorizzata qui.

## Nessun bundle .app unico: 18 pacchetti, 9 schede

AdGuard Home, Certimate, Czkawka, Linux Command Library, SilverBullet, Syncthing, Textgen, Vibe Kanban, Vikunja. Le ricevute elencano solo nomi di archivio, nessun sorgente letto.

La distinzione va fatta per **artefatto**, non basta aggiungere .app al nome: AdGuardHome/AdGuardHome, certimate, lcl, sb, syncthing e vibe-kanban-mcp sono gli eseguibili osservati nei rispettivi archivi; Textgen contiene una cartella webui; Czkawka contiene krokiet e diversi launcher .sh; la scheda Vikunja ha selezionato un asset chiamato veans, quindi la corrispondenza tra componente e app deve essere chiarita prima di parlare di ricetta Vikunja ([issue #447](https://github.com/pampa-stack/shiftanything/issues/447), fuori da questo ciclo).

Al **filtro** servono riconoscimento del layout ufficiale e distinzione bundle GUI / eseguibile / servizio / componente accessorio, senza leggere sorgenti o eseguire installer. Al **launcher**, per i veri eseguibili portabili ammessi, servirebbe una ricetta esplicita: identità dell’eseguibile e firma, argomenti, dati confinati, avvio/chiusura, eventuali porte locali, aggiornamento e rimozione verificabili. Un servizio o componente MCP non soddisfa da solo la prova di due finestre AX di un’app GUI. Per Czkawka va identificato il launcher GUI effettivo e il suo runtime, senza eseguire gli script per scoprirlo.

Massimo **9 schede** da classificare; **0 nuove app GUI garantite**. Per Vikunja serve inoltre selezionare le due versioni del componente giusto prima di riutilizzare qualsiasi ricevuta.

## lipo rifiuta l’eseguibile principale: 8 pacchetti, 4 schede

Angry IP Scanner, Parabolic, Scilab, Sniffnet. La sola osservazione certa è che lipo non riconosce CFBundleExecutable; non è prova di architettura Intel né di runtime arm64 funzionante.

Al **filtro** serve riconoscere il tipo del file e inventariare i Mach-O già distribuiti nel bundle, con firma di ogni componente e architettura del runtime effettivo. Se il main è un launcher interpretato, serve dimostrare la catena launcher→runtime distribuito→programma e la sua identità; non basta trovare un Mach-O arm64 qualsiasi tra le risorse. Nessun download o installazione di runtime, nessuna lettura di sorgenti GPL/LGPL/AGPL e nessuna deroga al filtro dei permessi.

Il **launcher** richiederebbe una ricetta specifica soltanto se il layout ufficiale non funziona già con il normale avvio del bundle. Prima va conclusa l’analisi statica; poi eventualmente ciclo reale completo. Massimo **4 schede** da riesaminare, **0 qualifiche garantite**.

## Decisione del lotto successivo

Questo referto propone lavoro futuro; non lo avvia. Dopo il solo ciclo Frpc-Desktop il lavoro si ferma come richiesto dal MAIN. Nessuna modifica al launcher per questi gruppi è inclusa nella PR dello script.
