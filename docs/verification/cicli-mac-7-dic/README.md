# Cicli Mac — 7 dicembre 2026

MacBook Air Apple Silicon, macOS 26.6.2, via SSH su disposizione MAIN. Nessuna immagine; finestra e processi letti a testo con AX/System Events. Base main `86a3cdc9`, motore nativo e probe [lotto-cycle.rs](../mac-testo-lotto-pro/lotto-cycle.rs). Nessun sorgente di app terze letto.

Un ciclo nuovo completo: **Mac 173 → 174**, Linux 311 e Windows 88 invariati, 618 schede. Solo SoloMD riceve ricetta Mac, ricevute dei due DMG e piattaforma verificata. Koharu e DashBeam restano escluse dalle ricette Mac e dal conteggio.

| Funzione SoloMD | Esito / ricevuta |
|---|---|
| Elenco versioni | PASS — v5.5.1 e v5.5.2 ufficiali in cache, non interrogazione live |
| Installa precedente | PASS — 5.5.1, DMG 32759373 byte, SHA-256 confrontato dal motore sul file scaricato |
| Cerca aggiornamenti normale | PASS — CheckForUpdates propone v5.5.2 senza selezionare una versione |
| Aggiorna | PASS — 5.5.2, DMG 33247652 byte e SHA-256 confrontati dal motore |
| Architettura, firma, Gatekeeper | PASS prima di ogni apertura — arm64 nel bundle universale, Team 6NQM3XP5RF, notarizzata |
| Filtro permessi | PASS — Info.plist anche annidati ed entitlements: nessuna chiave bloccante |
| Apri | PASS — processo 43598 e AXWindow SoloMD letti; versione 5.5.2 |
| Permessi dopo apertura | PASS — TCC distingue sei controlli silenziosi da richieste; prompted=none; nessun clic su finestre di sistema |
| Chiudi | PASS — processi del profilo terminati prima della rimozione |
| Rimuovi | PASS — motore nativo completed, Cestino privato, dati sintetici invariati |
| Pulizia | PASS — profilo cancellato, nessun nome nuovo al primo livello fuori profilo |

[Ricevuta SoloMD integrale](solomd-air-cycle.txt), [due pacchetti](solomd.tsv), [repos](repos.tsv), [script Air](run-air.sh), [helper AX](ax.swift), [filtro](permission-keys.sh). Lo script deriva dal lotto Pro: il MAIN ha assegnato l’Air inutilizzato, quindi il controllo idle è sostituito da un marcatore esplicito di autorizzazione. HOME/CFFIXED_USER_HOME, Keychain, Applications e Cestino rimangono nel worktree. Il Keychain della persona resta invariato. Si controllano soltanto i nomi al primo livello delle cartelle personali: modifiche dentro cartelle già esistenti, LaunchServices e righe TCC non sono escluse da questo controllo.

La prima coppia PASS OFFICIAL del log verifica la cache sintetica; le verifiche di installazione/aggiornamento riguardano i byte scaricati. La lettura AX dimostra una finestra, non la resa visiva né ogni funzione dell’app terza. Nessun test attribuito a immagini Air. Lo script si è evoluto dopo SoloMD: stampa completa delle finestre di sistema e attesa AX limitata aggiunte per diagnosticare le esclusioni; nessun permesso viene accettato o rifiutato automaticamente.

| App esclusa | Prova e motivo |
|---|---|
| DashBeam 0.7.2 → 0.7.3 | Installazione/aggiornamento e controlli statici riusciti; dopo Apri, finestra UserNotificationCenter. Nessun testo della richiesta conservato, quindi tipo di permesso non attribuito. App chiusa, profilo tolto, finestra scomparsa. [Ricevuta](dashbeam-air-cycle.txt), [#276](https://github.com/pampa-stack/shiftanything/issues/276). Non riaperta. |
| Koharu 0.116.3 → 0.117.0 | Installazione/aggiornamento e controlli statici riusciti; prima apertura senza finestra AX; seconda espone SecurityAgent: richiesta password del portachiavi login. Nessuna risposta né password letta. App/helper chiusi, profilo tolto; finestra di sistema rimasta aperta, segnalata al MAIN. [Ricevuta seconda prova](koharu-air-cycle-retry.txt), [#277](https://github.com/pampa-stack/shiftanything/issues/277). Nessuna nuova apertura finché il MAIN non conferma la chiusura. |

Le esclusioni non sono successi parziali presentati come cicli. Gli altri preflight statici non incrementano il conteggio.
