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
- [Test del filtro](static-tests.txt): 3 test sintetici sull’Air, nessuna fixture
  di terzi: preferenze importate dal main FAT64, sandbox del helper e Info.plist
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
