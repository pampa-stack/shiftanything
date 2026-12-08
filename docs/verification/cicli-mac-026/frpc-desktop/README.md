# Frpc Desktop: ciclo Mac verificato

Air Apple Silicon, 8 dicembre 2026, 21:49–21:53 UTC. **2.1.0 → 2.1.1, ciclo nativo completo PASS**: installazione 41,702 s, prima apertura, aggiornamento normale senza versione imposta 11,433 s, seconda apertura e rimozione 0,141 s. Due finestre AX lette; l’albero espone titolo Frpc-Desktop, gruppi e pulsanti senza nome. La prova riguarda il ciclo del pacchetto, non configurazione di tunnel o tutte le funzioni dell’app.

[BUILT-FROM](BUILT-FROM.json): c121aa9017d74dc50729f1a0ac364464b388ed09, sorgenti della ricetta e 13 helper byte identici, sonda nativa d0235225d94f08f19fa740598ad98bae3c89bd1135ee6bcc2539e20d7d387d44. [Testo AX e ricevuta ciclo](cycle.txt), [bundle 2.1.0 copiato](native-static-v2.1.0.json), [bundle 2.1.1 copiato](native-static-v2.1.1.json). Fonte pacchetti e filtro completo separati nella [#441](https://github.com/pampa-stack/shiftanything/pull/441).

DMG universal ufficiali Developer ID, team 8ZBJUXQCR8, notarizzati; bundle priv.liujiawei.frpc.desktop. Selezione limitata a URL, nome, byte e SHA delle due ricevute. HOME/CFFIXED_USER_HOME, portachiavi e Cestino privati. Inventario ricorsivo preventivo di 224542 voci: nessun identificatore Frpc nei percorsi leggibili; 377 voci protette nei contenuti restano un limite dichiarato. Controllo TCC completo alle due aperture: nessun prompt, nessuna autorizzazione concessa. I controlli negati osservati non sono una prova generale di assenza di chiamate TCC.

Processi propri assenti, nessun identificatore app nei percorsi leggibili fuori profilo dopo 10 s; nessuna voce personale copiata, rimossa o ripristinata. Default/lista del portachiavi personale invariati prima/dopo; profilo privato eliminato. Nessun dialogo di sistema cliccato e nessuna immagine Mac. Dopo questa app nessun’altra apertura, come richiesto dal MAIN.

Una nuova qualifica Mac e riga versione provata 2.1.1. Mac 184 / Linux 351 / Windows 124 su questa base. Le verifiche Windows/Linux precedenti restano riferite alla 2.0.3; i byte Windows 2.1.1 aggiornano soltanto i metadati pubblici della scheda dalla cache della release ufficiale, senza dichiarare una nuova prova Windows.

[Controlli finali e pulizia](checks.txt): fmt/clippy/core/native/UI/wasm/Python/Node/guardie verdi; Tauri 80 PASS e la sola failure preesistente #440. release-notes HEAD e main exit2 per edizione congelata, non riportato verde. Nessun ulteriore ciclo o filtro dopo lo STOP della regia.
