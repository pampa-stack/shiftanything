# Giri automatici del catalogo

| Giro | Quando | Dati |
|---|---|---|
| App nuove, `tools/app_nuove_trending.py` | ogni giorno alle 06:41 | Proposte in `docs/proposte/app-nuove/` |
| Controllo, `tools/controllo_notturno.py` | ogni giorno alle 00:17 UTC | Esiti, impronte, conteggi e note del catalogo |

## Controllo notturno

Il bot Linux legge i metadati delle release con una cache nuova per ogni giro. Il confronto con
`docs/verification/standard-installabile/impronte.json` rileva schede, tag, file e digest cambiati,
il passaggio oltre la soglia d'età, gli aggiornamenti Flathub e i cambiamenti nelle verifiche.
Solo quelle schede passano per la scelta del pacchetto, i controlli degli URL e le letture statiche.
Il primo giro costruisce le impronte con una lettura completa. Il giro della domenica UTC rilegge
tutto il catalogo e rinnova le date degli esiti. Se la domenica salta, lo fa il primo giro utile.
Una notte senza cambiamenti e con gli stessi conteggi termina prima della creazione della PR.

VPS1 esegue il giro e invia all’Air Apple Silicon solo la lista dei pacchetti Mac da leggere.
L’Air accetta letture statiche su richiesta via SSH dalle 00:00 alle 07:00 in `Europe/Rome`.
Legge un pacchetto alla volta, senza aprire app o finestre, e smonta le immagini ed elimina
i file temporanei. La finestra limita anche i comandi di lettura già in corso, lasciando
terminare lo smontaggio e la pulizia. Il timer di VPS1 parte alle 01:17 italiane in inverno
e alle 02:17 in estate, senza recupero fuori orario dopo uno spegnimento.
Un errore nella raccolta dei metadati o una lettura Mac mancante ferma il giro prima del commit.
Il giro modifica solo gli esiti e i riepiloghi del catalogo. Le PR di dati non aggiornano
l'edizione firmata o le note storiche di una release.

`counts.json` e `note-catalogo.md` nella cartella dello standard usano entrambi
`controllo_automatico.counts`. Le note di una futura release usano la stessa funzione,
ricalcolata dal commit di build tramite `packaging/release-notes.py`.

### Installazione sui bot

Il MAIN predispone l’Air dal Pro dopo l’unione. Nell’account delle letture, installa una copia
di `main` in `/Users/Shared/shiftanything-automatico`, con permessi di scrittura riservati
all’account. Alla chiave pubblica dedicata in `~/.ssh/authorized_keys` antepone
`restrict,command="/Users/Shared/shiftanything-automatico/deploy/lettura-mac-ssh.sh",from="IP_VPS1",no-pty,no-port-forwarding,no-agent-forwarding`,
usando l’indirizzo con cui VPS1 raggiunge l’Air.

Su VPS1 l’alias `shiftanything-pr596-air` usa la chiave host già verificata e la chiave
dedicata `~/.ssh/shiftanything-pr596-air`. Prima di attivare il timer, nella finestra
italiana, provare soltanto la versione del comando:

```bash
ssh -T -oBatchMode=yes -oStrictHostKeyChecking=yes shiftanything-pr596-air 'shiftanything-mac-read --version'
```

La risposta attesa è `shiftanything-mac-read 1`. Per revocare l’accesso, togliere
la riga del comando forzato per la chiave dedicata da `~/.ssh/authorized_keys` dell’Air.
La Regia del Mac ritira la voce «Sh*ftAnything PR 596 — chiave letture Mac Air da VPS1»
dalla cassaforte «Infrastruttura - agenti»; rimuovere la copia locale da VPS1.

Su VPS1 con cargo, Python 3.10+, git, gh e Orca, usare una copia dedicata
`$HOME/shiftanything-automatico` e creare `$HOME/.config/shiftanything/controllo-notturno.env`
con `SHIFT_NOTTURNO_MAC=shiftanything-pr596-air` e `SHIFT_NOTTURNO_REGIA=VPS-BOT`. Il servizio
usa `nice`, `ionice` e acquisisce `~/prove/riprova.lock` senza attendere. Se la suite
del MAIN detiene il lucchetto, il giro della notte salta. VPS1 ha `linger` attivo.
Dal checkout di lavoro, installare le unità disabilitate. Dopo l’unione e la prova della versione, il MAIN aggiorna
la copia dedicata e attiva il timer.

```bash
mkdir -p ~/.config/systemd/user
install -m 644 deploy/shiftanything-controllo-notturno.{service,timer} ~/.config/systemd/user/
systemctl --user daemon-reload
```

```bash
git -C "$HOME/shiftanything-automatico" fetch origin main
git -C "$HOME/shiftanything-automatico" switch --detach origin/main
systemctl --user enable --now shiftanything-controllo-notturno.timer
systemctl --user list-timers shiftanything-controllo-notturno.timer
journalctl --user -u shiftanything-controllo-notturno.service
```

Nel passaggio al nuovo giro disabilitare l’eventuale timer mensile Linux
(`systemctl --user disable --now shiftanything-controllo-mensile.timer`).

Il wrapper di produzione parte da `origin/main`. Il primo giro salva referto e risultati nella
cache. Registrare nella PR dei dati data UTC, SHA, schede rilette, numeri per i tre sistemi e
stato del timer.

### PR dei dati e ritorno indietro

Il bot Linux crea una PR in bozza solo per un giro con dati diversi e avvisa la Regia quando
`SHIFT_NOTTURNO_REGIA` è impostato. Il MAIN riceve i risultati e la base esatta per il rollback,
fa rivedere il candidato da un'altra famiglia, esegue la suite, allega la prova sui bot e verifica
il tag di rollback prima dell'unione. Finché una bozza è aperta i giri successivi la segnalano e
aspettano l'esito, così non accumulano PR parallele. In caso di errore di apertura o di consegna,
il tentativo dello stesso giorno riparte dal ramo pubblicato e dal referto conservato in cache.

Per fermare i nuovi giri disabilitare `shiftanything-controllo-notturno.timer`. Se il problema è
nei dati già uniti, il MAIN ripristina con un revert il commit dei dati e verifica il catalogo
contro la base citata nella PR.

## App nuove

Usare una sola macchina con `gh` configurato, per esempio il bot Linux. Installare la coppia
`shiftanything-app-nuove.{service,timer}` nel manager systemd dell'utente.
Per preparare le proposte senza PR dalla copia dedicata:
`"$HOME/shiftanything-automatico/deploy/giro-con-pr.sh" app-nuove --senza-pr`.

### Fonti delle proposte

- GitHub Trending (pagina web, giornaliero e settimanale): nessuna chiamata all'API.
- Tre liste curate di app open source, README grezzo: jaywcjlove/awesome-mac (120.564 stelle, ultimo commit 9 dic 2026), tauri-apps/awesome-tauri
  (8.218 stelle, 26 nov 2026), Axorax/awesome-free-apps (8.172 stelle, 11 nov 2026). Scartate: Awesome-Linux-Software (archiviata),
  awesome-electron (ultimo commit 3 maggio 2026, oltre 6 mesi).
- Per ogni repository nuovo (non in `curated.json`, non già valutato; gli scartati si rileggono dopo 14 giorni): pagina del repository (stelle, licenza,
  archiviato) e pagina della release (`/releases/latest` e `expanded_assets/<tag>`, con i digest SHA-256 che GitHub mostra). Poi `standard_installabile.evaluate`,
  lo stesso standard del catalogo: oltre 1.000 stelle, release stabile entro 1.095 giorni, pacchetto del programma per sistema e chip, hash pubblicato.
- Al massimo 80 repository nuovi per giro (una pagina al secondo): la lista da 1.500 si consuma in qualche settimana. Le dimensioni dei file vengono dalla pagina
  (approssimate); il digest è esatto.
- La scheda proposta ha solo i campi che le pagine danno; `da_completare` elenca il resto (descrizione italiana, livello, categoria, funzioni, prova su un sistema vero).
