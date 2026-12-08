# Candidate Mac mai verificate rimaste

Fonte viva git/PR del 2026-12-08T20:20:07.252760+00:00: origin/main `903ea2d1e65eb057560f8497188e74c5ae08c091`, catalogo618, Mac183. Storico185 identificativi; airi e cherry-studio sono già state verificate ma non sono più nel catalogo. Nessuna delle7 PR aperte cambia il file qualifiche: nessuna nuova qualifica Mac in attesa. Lo storico precedente e tutte le revisioni successive di main sono stati letti; LabPlot resta esclusa perché la qualifica provvisoria è stata ritirata come non valida.

**435 schede residue mai validamente verificate nel catalogo:153 con distribuzione ufficiale arm64/universal dichiarata o misurata,61 altre piste Mac non risolte/idonee,221 senza asset Mac individuato.** Non sono435 candidate pronte. Dei153,21 sono CLI/server e3 soloPKG nel censimento originario; rimangono tali, nessun loro ciclo eseguito. [Elenco completo per scheda](candidate-residue.tsv) e [dati/fonti](candidate-residue.json).

**8 coppie di pacchetti ufficiali individuate,0 attualmente pronte per un nuovo ciclo nel perimetro autorizzato.** La coppia statica non dimostra due installazioni native riuscite, né due finestre, né un aggiornamento valido. Tutte le8 sono escluse o ferme con il motivo sotto. Altre3 app hanno una sola release Mac stabile individuata; le restanti142 schede arm64 sono bloccate dal primo filtro o dalla distribuzione e la seconda release non è stata cercata sistematicamente.

| App | Due pacchetti ufficiali | Perché non è pronta |
| --- | --- | --- |
| Wireshark | 4.6.10 → 5.0.0 | [Esclusa: preferenza fuori profilo; seconda versione non aperta, nessun ciclo completo.](wireshark-stop.txt) |
| Scribus | 1.6.6 → 1.6.7 | [Esclusa: aggiornamento nativo eseguito ma nessuna finestra corrente AX/CG. Nessun nuovo tentativo.](../parte-4/scribus-native-no-window.txt) |
| OpenRA | release-20250303 → release-20250330 | [Esclusa dal MAIN dopo tre tentativi; copia precedente installata ma nessuna evidenza di finestra app valida. Nessun nuovo tentativo.](../parte-4/openra-native-notice.txt) |
| JASP | 0.98.8 → 0.99.0 | [NON PROVATA: ultimo tentativo STOP cartella protetta loginwindow con TCC incompleto; nessuna finestra applicativa provata, nessun retry.](jasp-stop.txt) |
| GRASS GIS | 8.4.2 → 8.5.0 | [Esclusa: documentazione richiede /Applications e controllo Terminale; ultimo predownload fermato lento, nessuna nuova app aperta.](grass-gis-not-tested.md) |
| LabPlot | 2.12.0 → 2.12.1 | [Qualifica provvisoria ritirata dal MAIN: scrive org.kde.UserFeedback fuori profilo con guardia estesa. Resta mai validamente verificata.](../parte-4/labplot-recursive-userfeedback-stop.txt) |
| Jellyfin | 12.3 → 12.4 | [La vecchia installa ma apre solo errore: non è nella cartella Applications richiesta. Server distinto da Jellyfin Desktop; non qualificata.](../parte-4/jellyfin-native-copy394.txt) |
| Clipy | 1.4.1 → 1.4.2 | [STOP Accessibilità nella vecchia release; esclusa per permesso di sistema. Nessun nuovo tentativo.](../parte-4/clipy-native-stop-accessibility.txt) |

Una sola release Mac individuata:

- **MeshLab**: 2025.07. Seconda release stabile ufficiale arm64 non identificata; non basta una variante della stessa versione. [Ricerca precedente](../parte-4/preflight.md).
- **SumatraPDF**: 26.12.07.1. Seconda release Mac ufficiale non identificata nelle pagine download/previous/prerelease; Windows non vale come Mac precedente. [Ricerca precedente](../parte-4/preflight.md).
- **Glaxnimate**: 0.6.0. Directory KDE stable con sola0.6.0;0.5.4 GitHub prerelease non ammessa dal MAIN come precedente stabile. [Ricerca precedente](../parte-4/preflight.md).

I142 altri casi arm64 hanno nel TSV il primo motivo preciso: firma/notarizzazione non valide o non dimostrate, TCC/AppleEvents/App Sandbox, archivio non ispezionabile senza risposta SLA, PKG/CLI/server o assenza di bundle GUI, download non disponibile e altri errori espliciti. Un import CFPreferences da solo non è più motivo di esclusione. Non si trasformano timeout, consenso richiesto o ricerca incompleta in firma non valida.

Questo aggiornamento riusa le pagine e le ricevute statiche pubbliche raccolte l’8 dicembre nella parte4, integrando gli esiti definitivi della parte5. Non è una nuova verifica di disponibilità corrente di ogni URL né dimostra che non esistano altre versioni ufficiali. Prima di un nuovo lotto servono scelta del MAIN, due artefatti precisi e nuovo filtro Air. Nessuna app è stata aperta per questo censimento.
