# Schede provate e non verificate (lotto Windows C)

Nove candidate MSI o ZIP del [censimento](../candidate.md) sono state provate nella VM A e non entrano nel conteggio (le prime due hanno un ciclo tecnicamente passato). Per ognuna: l'esito e il motivo. Nessuna è stata lasciata installata nella VM.

| Scheda | Pacchetto | Esito | Motivo |
|---|---|---|---|
| Upscayl | ZIP 2.11.5 → 2.15.0 | Ciclo passato, non contata | Nessun digest upstream: né digest sulla pagina né `SHA256SUMS` (solo `latest.yml` del setup `.exe`). Le misure host e VM coincidono ma non hanno una fonte indipendente. [Log](../upscayl/cycle.log). |
| Restic Browser | ZIP 0.3.2 → 0.3.3 | Ciclo passato, non contata | La 0.3.3 ha il digest sulla pagina ed è uguale; la 0.3.2 no, e senza fonte upstream per entrambe le versioni la coppia non si conta. [Log](../restic-browser/cycle.log). |
| Nuclear | MSI `player@1.57.0` → `player@1.58.0` | Non si installa | Il launcher ammette nei tag di release solo `[A-Za-z0-9._+-]` (`valid_tag`); i tag di Nuclear contengono `@`. Il passo di installazione si ferma con «no release found» prima di scaricare. Allargare quel controllo cambia un validatore condiviso e non è parte di questo lavoro. |
| GanttProject | MSI 3.3.3330 → 3.4.3400 | Non aggiornabile | Le due versioni sono prodotti diversi: UpgradeCode `{6B0B9CEF-…}` e `{A628A08B-…}`, cartella `C:\Program Files\GanttProject-3.3` e eseguibile `GanttProject-3.3.exe` con la versione nel nome. L'MSI 3.3.3330 si installa (rilevata la versione) e si rimuove pulito, ma un aggiornamento 3.3 → 3.4 non esiste per Windows Installer, e la ricetta non può nominare un eseguibile che cambia a ogni versione. I due MSI non sono firmati. |
| HandBrake | ZIP 1.11.1 → 1.11.2 | Non si apre | Il pacchetto passa la verifica (installazione riuscita, digest uguale alla pagina) ma il processo resta vivo con una finestra senza contenuto titolata `HandBrake.exe`: l'interfaccia richiede il runtime .NET Desktop e nella VM `dotnet` non c'è. Non installo runtime nella VM condivisa. |
| FamiStudio | ZIP 4.5.3 → 4.5.4 | Non si apre | Stesso sintomo di HandBrake: finestra 542×211 titolata `FamiStudio.exe`, nessuna interfaccia, nessun `dotnet`. [Log](famistudio/cycle.log). |
| Sioyek | ZIP 1.5.0 → 2.0.0 | Finestra bianca | Il ciclo tecnico passa: installazione, `local.db`, `shared.db` e `test.db` (creati dall'app) identici dopo l'aggiornamento, rimozione pulita. Ma in entrambe le versioni l'area del documento resta bianca (cattura 501×524 identica prima di 15 e dopo 45 secondi, SHA-256 `67cc3510…`): il disegno OpenGL non compare nella VM. Come per Ruffle, una finestra vuota non prova che l'app si apra. [Log](sioyek/cycle.log). |
| eSearch | ZIP 15.7.1 → 15.8.0 | Nessuna finestra | Si installa e parte (5 processi), ma resta nell'area di notifica senza una finestra principale; con le sole scorciatoie globali non c'è nulla da catturare. [Log](esearch/cycle.log). |
| DBeaver Community | ZIP 26.2.5.2 → 26.3.0 | Non si installa | Il launcher scarta l'installazione («The portable executable does not match the selected version»): la versione dichiarata dall'eseguibile non coincide con quella che il launcher ricava dal tag. Un tentativo precedente (cartella `dbeaver-ce` con `hs_err_pid2088.log`, log di crash Java) era rimasto nella VM e l'ho tolto. [Log](dbeaver-ce/cycle.log). |

Le altre ZIP del censimento non sono state provate perché il controllo del launcher le scarterebbe prima di aprirle (eseguibile senza versione nei metadati: goxel, RawTherapee, MeshLab, Carla, wxMaxima, czkawka; versione scritta diversamente: Money Manager EX «1, 9, 4», OpenOrienteering Mapper «0.9.6 Release», GUI.for.SingBox «1.0.0», Text-Grab «11,0,26…»; eseguibile non alla radice: Synfig, Money Manager EX, wxMaxima; pacchetti che non sono l'app: Zed, OpenCode, mpv, Nicotine, Seamly2D).

## LibreSprite, verifica dei metadati Windows x64 (#362)

La [segnalazione #362](https://github.com/pampa-stack/shiftanything/issues/362) riporta le proprietà dei due eseguibili in Windows 11 x64. La verifica indipendente su Linux ha scaricato gli ZIP dalle release pubbliche, estratto il solo `libresprite.exe` dalla radice con `zipfile` e letto la risorsa PE x64 `RT_VERSION` con `objdump` e Python. Gli eseguibili non sono stati avviati e il sorgente dell'app non è stato consultato.

| Release e ZIP | Byte ZIP | SHA-256 ZIP misurato | SHA-256 di `libresprite.exe` |
|---|---:|---|---|
| [v1.2](https://github.com/LibreSprite/LibreSprite/releases/tag/v1.2), `libresprite-development-windows-x86_64.zip` | 66842157 | `d3d04642df395fa90dbe38590880c9f3301a0075bd1e7c243fa37b364bbdf7a4` | `5cc6862eb5d524739dd0d022bbb1abc2d48ba5a4e4b072158cc744f1210e56e0` |
| [v1.3](https://github.com/LibreSprite/LibreSprite/releases/tag/v1.3), `libresprite-v1.3-windows-x86_64.zip` | 43595037 | `8408d2f962121948e9fbee053756b5e1e7e88d6d645120574d13fca66d475874` | `f84a916ba1e5c43b63961b40a21c2e38fd5b31ee39b0e240b89e0f4d3fa27cde` |

I due eseguibili hanno byte diversi. Entrambi riportano le stringhe `ProductVersion = 1,1,0,0` e `FileVersion = 1,0,0,0`, come già osservato nella VM. Anche i campi numerici di `VS_FIXEDFILEINFO` coincidono tra le due release: versione prodotto e versione file sono entrambe `1.0.0.0`. La release v1.3 pubblica il digest dello ZIP, che coincide con la misura. Per lo ZIP v1.2 la release non pubblica un digest dell'asset né un manifesto dei digest. L'hash misurato identifica i byte scaricati e non fornisce un riscontro indipendente per v1.2.

Il [rilevamento Windows](../../../../crates/native/src/detect.rs) legge la stringa `ProductVersion`. Il [controllo del portabile](../../../../crates/native/src/install.rs) richiede che la versione rilevata corrisponda al tag selezionato. Anche leggendo i campi numerici o normalizzando le virgole, si otterrebbe lo stesso valore per entrambi i tag. LibreSprite resta fuori dalle [ricevute per ZIP Windows](../../../../crates/core/src/windows_zips.rs) e il totale del lotto resta invariato, con zero cicli nuovi. Quando saranno disponibili due pacchetti con versioni distinguibili dal launcher e digest pubblicati per entrambi, resta da provare su Windows x64 il ciclo di installazione, apertura, aggiornamento, riapertura e rimozione, verificando la conservazione dei dati dell'app.

## DOSBox Staging, avvio diretto dello ZIP Windows x64 (#360)

La [segnalazione #360](https://github.com/pampa-stack/shiftanything/issues/360) registra un avvio diretto terminato entro 20 secondi senza una finestra. Il log arrivava a OpenGL 1.1 con il driver Microsoft. Il [manuale della serie 0.83](https://www.dosbox-staging.org/0.83/manual/graphics/display-and-window/) indica che il rendering predefinito richiede OpenGL 3.3 Core Profile e documenta `texture` come alternativa.

Il 13 dicembre 2026 la VM Windows 11 x64 AX42 ha scaricato `dosbox-staging-windows-x64-v0.83.1.zip` dalla [release ufficiale v0.83.1](https://github.com/dosbox-staging/dosbox-staging/releases/tag/v0.83.1). Il file di 37.668.364 byte ha restituito SHA-256 `22026101687c74f6d7b5443a114a3236f419d3651b20d09aec973031e8a1aec0`, uguale al digest pubblicato e misurato anche su Linux. Dopo l'estrazione in una directory temporanea, la prova ha avviato direttamente `dosbox.exe` dalla sua cartella, con directory `APPDATA` e `LOCALAPPDATA` separate per ciascun avvio. Ha cercato finestre principali visibili appartenenti al processo ogni 200 ms e ha arrestato soltanto i processi di prova ancora attivi alla scadenza. La directory temporanea è stata rimossa.

| Avvio diretto | Osservazione | Esito |
|---|---:|---|
| `dosbox.exe` | 20,096 s | Zero finestre visibili del processo. Il processo era ancora attivo alla scadenza. Il log riportava l'inizializzazione video SDL. |
| `dosbox.exe --set output=texture` | 20,062 s | Zero finestre visibili del processo. Il processo era ancora attivo alla scadenza. Il log riportava video SDL e un errore di apertura del dispositivo MIDI, con uscita MIDI disattivata. |

La finestra è rimasta assente come nella segnalazione iniziale, mentre in questa prova entrambi i processi erano ancora attivi alla scadenza. Il relay ha preso in carico una seconda prova con 55 secondi di osservazione per avvio e il client ha esaurito i suoi 165 secondi di attesa senza ricevere un referto. La causa e l'efficacia di `output=texture` restano da stabilire. Per la prossima misura, inviare un avvio per job dalla sessione interattiva e registrare il primo istante in cui compare una finestra oppure il codice di uscita spontanea. Zero cicli nuovi per il launcher.
