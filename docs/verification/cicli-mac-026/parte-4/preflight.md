# Cicli Mac 0.26 — parte 4

Lavoro in corso: censimento completo delle 618 schede di `origin/main`
`aeebf6ca`, fotografato l’8 dicembre 2026. **179** schede già verificate su
Mac, **439** residue. Le 14 PR aperte non aggiungono qualifiche Mac rispetto
alla base: [punte e differenze](pr-snapshot.json).

Il numero delle candidate con asset ufficiale arm64/universal e il risultato
per ciascuna saranno compilati dopo il controllo delle fonti di distribuzione,
incluse quelle esterne a GitHub. Un campo Mac mancante nel catalogo non prova
l’assenza di un pacchetto ufficiale. Nessuna apertura prima dei filtri statici
sul solo Air; nessuna cattura Mac e nessuna lettura di sorgente copyleft.

Parte di [#323](https://github.com/pampa-stack/shiftanything/issues/323):
controllo durante la prova dei domini delle preferenze fuori dal profilo,
con arresto immediato e soli percorsi. Nessuna nuova qualifica ancora.

## Avanzamento riproducibile

- [Censimento](discovery.json): tutte le **439** schede residue, pagine delle
  release in catalogo e `/latest`, numero degli asset letti e link Mac individuati;
  pagine download ufficiali anche esterne a GitHub. I link non equivalgono a firma,
  notarizzazione o supporto arm64. Il totale arm64 finale è ancora in verifica.
- [Filtro statico](static-air.py): eseguito soltanto sull’Air, un pacchetto per volta;
  montaggio dei DMG in sola lettura solo dopo aver escluso gli SLA. Nessuna app
  eseguita, nessun installer avviato. Gli archivi con DMG annidati o più app vengono
  controllati anche internamente prima dell’esito finale.
- [Test del filtro](static-tests.txt): 4 test sintetici sull’Air, nessuna fixture
  di terzi: importazioni di preferenze dal main FAT64 e dal helper Swift conservate senza falso STOP; sandbox del helper e Info.plist
  che punta fuori dal bundle fermano l’apertura.
- Helper #323: [16 test verdi dopo main](guard-after-main.txt). Il controllo
  delle preferenze osserva i metadati dei file personali in Preferences e ByHost,
  senza leggerne il contenuto. Poll ogni 0,1 secondi: è un rilevatore prudente,
  non una sandbox del sistema operativo. Una modifica ferma il comando e le app
  nel solo profilo di prova, elencando i percorsi; il residuo non viene cancellato.
- Budget #321: [regressione rossa sul helper precedente](budget-red.txt), ora
  verificata con messaggio specifico e i due limiti inclusivi 1/1800 secondi.
- [Ricevute SIGNATURES Wireshark](wireshark-signatures.txt) richieste dalla
  revisione #325; non costituiscono verifica della firma PGP.

Esiti per app e conteggi definitivi ancora in compilazione. Nessuna qualifica
aggiunta: Mac **179**. Questo stato intermedio non dichiara zero candidate.


Il primo lotto ha concluso **70** controlli, **0** PASS statici. Un secondo
lotto sequenziale controlla le altre distribuzioni, gli archivi annidati e le
varianti alternative prima di chiudere il totale. Nessuna apertura.

La suite Python completa sull’Air ha rilevato una dipendenza assente già su
main: **731** test, **20 failure e 1 errore, 50 skip**, tutti nei tre moduli
che invocano `flock`. [Log completo](python-all-air.txt) e [controprova su
main pulito da3b44e5](python-main-flock.txt), tre casi rappresentativi con
due failure e un errore identici. [Issue #341](https://github.com/pampa-stack/shiftanything/issues/341).
La regia eseguirà la suite completa su AX42 all’unione; sull’Air richiede
soltanto i test mirati. Nessun test indebolito e nessuna dipendenza installata.
[Test core/fmt/clippy](core-after-main.txt), [Python mirati/helper/Node](python-node-after-main.txt)
verdi. I due moduli Rust modificati nelle parti precedenti non sono toccati
in questa PR; nessuna prova native/GUI/wasm di questa parte viene dichiarata.


Il controllo delle **16 PR attualmente aperte** conferma zero ulteriori
qualifiche Mac: [seconda fotografia](pr-snapshot-final.json). Il censimento
include anche le release pubblicate in repository distinte da quella del
sorgente (Nextcloud e Surge XT). Un seguito delle pagine ufficiali ha trovato
anche il pacchetto arm64 di Zim, distribuito sul GitLab indicato dal progetto.
Le [ricevute per pacchetto](receipts/) contengono URL pubblico, SHA256 misurato
quando il download termina, metadati e primo motivo di arresto. Gli esiti
preliminari del filtro V1 sono conservati insieme alle ripetizioni V2; un
errore di lipo su un launcher non Mach-O non viene chiamato Intel.


Aggiornamento dopo main `81134c8c`: [fmt/clippy, core 429+2, Python 48, helper 16, statici 4 e Node 11](check-after-final-main.txt) verdi sull’Air; un ignored Rust preesistente. Generatori catalogo edizione 22 e funzioni senza differenze. Censimento arm64 provvisorio: **155**, ancora in attesa degli ultimi lotti; **128** ricevute per app e **134** tentativi già conservati. Nessuna apertura. QGIS e Labplot avranno una sola seconda prova di download con budget esteso a 900 secondi; il timeout precedente non dà un esito sulla firma.


## Correzione del filtro — #346

La sola importazione CFPreferences/NSUserDefaults non prova una scrittura fuori profilo: non è più un motivo di esclusione. [Due regressioni rosse contro il vecchio filtro](static-cfprefs-red.txt), [quattro casi verdi dopo](static-cfprefs-green.txt). Restano i filtri Qt/QSettings nativo non isolato, sandbox/container personale, privilegi, firma/notarizzazione e permessi; la guardia #323 controlla le scritture vere. [Issue #346](https://github.com/pampa-stack/shiftanything/issues/346). Dalle ricevute già completate rientrano **Clipy 1.4.2, TigerVNC 1.16.0 e GRASS 8.5.0**. Il filtro complessivo e i cicli sono ancora in corso: nessuna apertura ancora, nessuna nuova qualifica.
