# Cicli Mac 0.26 — parte 1

Prove sul MacBook Air Apple Silicon dedicato dal MAIN, da SSH, dal 7 dicembre
2026 alle 22:23 CET. Base `deb9691a` (0.25.0): 176 Mac, 311 Linux, 91 Windows,
618 schede. Nessuna nuova qualifica dichiarata in questo primo referto.

Metodo: strumenti della PR #282 (`../mac-ssh-keychain-280`), HOME, Keychain,
Applications e Cestino privati per ogni app. Una app alla volta; nessuna immagine,
nessuna risposta a finestre di sistema, nessun sorgente delle app terze letto.
Build e prove sull'Air, target dentro il clone assegnato; Pro solo coordinamento.

Il [preflight statico](preflight.sh) scarica pacchetti ufficiali e registra digest
misurato e byte, poi controlla arm64, firma, notarizzazione e chiavi permesso
prima di qualsiasi apertura. Rifiuta immagini con licenza da accettare e mantiene
pacchetti e mount dentro lo scratch con elenco esplicito di pulizia. Un preflight
riuscito non è un ciclo completo.

Nimbalyst v0.85.2: [ricevuta](nimbalyst-preflight.txt), 597257291 byte,
Developer ID `3GYP4YJ3DH`, notarizzata, arm64. Esclusa senza apertura:
AppleEvents, audio, Bluetooth, fotocamera, rete locale, microfono e riconoscimento
vocale nelle chiavi dichiarate. Non incrementa il conteggio.

Le liste di partenza `../cicli-mac-7-dic/preflight-aggiuntivi.tsv` e
`../controllo-totale-025/mac/preflight-candidati.tsv` sono state lette: firma
assente, architettura Intel e chiavi permesso restano motivi di esclusione.
Cutter è candidata pulita, bloccata dal suffisso versione (#141); il ticket è
stato ripreso e il ciclo non è ancora dichiarato. DashBeam #276 sarà riprovata
con il portachiavi privato, conservando il testo AX della eventuale finestra.

Dopo i cicli restano #266 e #265, partendo dalle PR #294 e #291. Nessuna
correzione UI sarà attribuita senza prova nell'app vera.
