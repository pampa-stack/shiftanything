# Cicli Mac 0.26 — parte 1

Prove sul MacBook Air Apple Silicon assegnato dal MAIN, da SSH, il 7 dicembre
2026 dalle 22:23 CET. Base `deb9691a` (0.25.0): **176 → 178 Mac**, Linux 311 e
Windows 91 invariati nel solo lotto, 618 schede. Due nuove app: Cutter e DashBeam. Nessuna immagine Mac.

## Cutter — ciclo completo e #141

Pacchetti ufficiali `rizinorg/cutter`: [2.4.1](cutter-v2.4.1-preflight.txt) e
[2.5.0](cutter-v2.5.0-preflight.txt), arm64, Developer ID `7C89959B9X`,
notarizzati, nessuna chiave permesso trovata. Byte e SHA-256 misurati sull'Air
sono registrati nelle ricevute e in [cutter.tsv](cutter.tsv).

Il bundle stabile dichiara `2.4.1-HEAD-a5f88d1` o `2.5.0-HEAD-a6f6ad7`:
prima il suffisso veniva interpretato come prerelease, bloccando #141.
La correzione riconosce il suffisso soltanto per id/repo Cutter, su versione
stabile senza build metadata e hash di sette caratteri esadecimali minuscoli.
[Test rosso senza fix](cutter-red.txt), [verde con fix](cutter-green.txt).
Gli altri prodotti e i suffissi diversi mantengono il comportamento precedente.

[Ciclo nativo integrale](cutter-air-cycle.txt), 22:36–22:38 CET:
installa 2.4.1 → normale CheckForUpdates propone 2.5.0 → aggiorna → apre la
finestra Welcome to Cutter, letta in AX → arresta i processi → rimuove tramite
motore. Cestino privato, manifesto vuoto e sentinella sintetica intatta.
Nessuna finestra di sistema; quattro controlli TCC preflight silenziosi,
nessun prompt registrato. Preferenze personali del portachiavi invariate;
profilo eliminato alla fine. L'AX prova la finestra, non il rendering dei pixel.

## DashBeam — riprova #276 riuscita

[Ciclo nativo](dashbeam-air-cycle.txt), dopo Cutter: installa0.7.2 → controllo
normale → aggiorna0.7.3 → apre la finestra DashBeam letta in AX → arresta →
rimuove. Firma Developer ID `9H7RVQAP36`, notarizzazione, arm64 e filtro permessi
controllati dal motore e dallo script prima di Apri. Nessuna finestra degli
agenti di sistema, nessuna risposta; sei controlli TCC preflight silenziosi,
nessun prompt registrato. Preferenze personali del portachiavi invariate,
profilo rimosso, sentinella intatta e nessun nuovo nome esterno rilevato.

Il controllo indipendente ripetuto **dopo** il ciclo misura gli stessi byte e
SHA-256: [0.7.2](dashbeam-v0.7.2-preflight.txt),
[0.7.3](dashbeam-v0.7.3-preflight.txt), [TSV](dashbeam.tsv).
Queste due ricevute statiche non sono i log del download del ciclo; il motore
verifica il pacchetto ma non stampa il digest ricalcolato nel suo log.
La prova precedente #276 non aveva conservato il testo della finestra: questa
riuscita con broker privato non permette di attribuire la causa di quella
finestra al portachiavi, né prova che tutte le funzioni dell'app non chiedano
permessi in futuro. Non sono state usate le funzioni di trasferimento.

La prima [preparazione](dashbeam-setup-attempt.txt) si era fermata prima di
installare: mancava l'abilitazione Mac nella ricetta temporanea. Nessuna app
aperta e profilo tolto anche allora. La successiva ricetta usata per il ciclo
riuscito viene ora qualificata, con MSI Windows0.7.2 conservato nello stesso
elenco di asset e test delle piattaforme aggiornato.

## Candidati esclusi prima dell'apertura

- [Nimbalyst v0.85.2](nimbalyst-preflight.txt): firmata/notarizzata, arm64;
  AppleEvents, audio, Bluetooth, fotocamera, rete locale, microfono e voce.
- [CodeNomad v1.3.0, pacchetto Tauri](codenomad-preflight.txt): firma invalida,
  TeamIdentifier assente. Anche il [pacchetto Electron](codenomad-electron-preflight.txt)
  viene rifiutato da Gatekeeper, senza Developer ID; mai aperto.
- [WeKan v13.47](wekan-preflight.txt): arm64, firma ad hoc senza Developer ID;
  Gatekeeper rifiuta, mai aperta.
- [OpenUtau 0.1.576](openutau-preflight.txt): DMG con licenza da accettare;
  non montato, firma e permessi non attribuiti.
- [OpenBrush 2.32.0](open-brush-preflight.txt): firmata/notarizzata, universal;
  fotocamera e microfono.

Le liste `../cicli-mac-7-dic/preflight-aggiuntivi.tsv`, `repos.tsv` e la riserva
`../mac-testo-lotto-pro/candidate-171.tsv` sono state confrontate col catalogo:
le esclusioni già misurate non sono diventate qualifiche. Le pagine ufficiali
release/expanded_assets sono state lette senza polling GitHub. LibrePCB e
GanttProject non espongono lì pacchetti Mac; FreeTube latest non porta a una
release stabile; Logseq latest ora riguarda la scheda DB già verificata.
Questi controlli di metadati non escludono ogni possibile distribuzione esterna.

## Metodo e limiti

[Preflight statico](preflight.sh): scarica soltanto pacchetti ufficiali, registra
byte/digest, controlla architettura, firma, notarizzazione e chiavi permesso.
Rifiuta DMG con licenza prima di montarli. Nessun sorgente delle app terze letto.
[run-air.sh](run-air.sh) e [run-air-inner.sh](run-air-inner.sh) derivano dal
metodo #282, con i helper AX/Keychain in `../mac-ssh-keychain-280` e il motore
`../mac-testo-lotto-pro/lotto-cycle.rs`. Lo scratch richiede i marker
`.shift-owned` e `.air-authorized`, i helper compilati, `lotto-cycle`, una
utility `timeout` compatibile e i TSV del lotto.

HOME, CFFIXED_USER_HOME, Keychain, Applications e Cestino privati per app;
una app alla volta. Il portachiavi personale viene letto prima e confrontato
su ogni uscita. Il profilo non è una sandbox del sistema operativo: il controllo
esterno confronta solo nuovi nomi al primo livello, non modifiche in cartelle
esistenti. Filtro permessi prima di Apri; nessun consenso di sistema concesso.
Letture AX soltanto, nessuna cattura. Build e test sull'Air con quattro job e
target nel clone assegnato; Pro solo coordinamento e git.

## UI e verifiche finali

[Referto #266/#265](ui-265-266.md): precisati perimetro e limiti delle PR294/291,
nessuna correzione senza prova nell'app vera. Il pacchetto UI locale0.25.0
sull'Air ha firma crittograficamente valida ma nessun Developer ID e Gatekeeper
lo rifiuta: [preflight](ui025-preflight.txt). Per prudenza il filtro del lotto
è stato applicato anche a questa build nostra: non aperta, nessuna nuova
riproduzione UI attribuita. I due ticket restano aperti.

[Comandi di verifica](verifiche.txt): fmt, clippy e test core/native sull'Air,
Python48+9 e Node11, generatori. Nessuna pagina toccata. I due cicli nuovi non
esauriscono l'obiettivo generale di20 nuove app per la0.26: questo lotto ne
consegna2. Nessuna app esclusa conta come ciclo riuscito.


Riallineamento richiesto dal MAIN: `origin/main0c6b1c3f` (PR283 Linux) unito,
conservando le due qualifiche Mac; unica collisione nel file generato delle
edizioni, rigenerato a18. Conteggio del commit `03a00efd`: **Mac178, Linux315,
Windows91, 618 schede**. Fmt, clippy, core/native, Python48 e Node11 ripetuti
sull'Air dopo il merge e riusciti. Nessun check CI riportato dal ramo su GitHub.
I profili dei cicli sono già rimossi; target e strumenti Air restano nello
scratch per i candidati successivi richiesti dal MAIN, da pulire a fine lavoro.
