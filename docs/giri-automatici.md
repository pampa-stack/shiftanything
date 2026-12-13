# Giri automatici del catalogo

| Giro | Quando | Dati |
|---|---|---|
| App nuove, `tools/app_nuove_trending.py` | ogni giorno alle 06:41 | Proposte in `docs/proposte/app-nuove/` |
| Controllo, `tools/controllo_notturno.py` | ogni giorno alle 04:17 UTC | Esiti, impronte, conteggi e note del catalogo |

## Controllo notturno

Il bot Linux legge i metadati delle release con una cache nuova per ogni giro. Il confronto con
`docs/verification/standard-installabile/impronte.json` rileva schede, tag, file e digest cambiati,
il passaggio oltre la soglia d'età, gli aggiornamenti Flathub e i cambiamenti nelle verifiche.
Solo quelle schede passano per la scelta del pacchetto, i controlli degli URL e le letture statiche.
Il primo giro costruisce le impronte con una lettura completa. Il giro della domenica UTC rilegge
tutto il catalogo e rinnova le date degli esiti. Se la domenica salta, lo fa il primo giro utile.
Una notte senza cambiamenti e con gli stessi conteggi termina prima della creazione della PR.

Il Mac Apple Silicon del bot riceve dal bot Linux solo la lista dei pacchetti Mac da leggere e
restituisce il JSON delle letture. Non esegue le app. Il timer sta sul bot Linux: sul Mac il comando
parte su richiesta via SSH, così la lista coincide con i picks e con gli hash dello stesso giro.
Un errore nella raccolta dei metadati o una lettura Mac mancante ferma il giro prima del commit.
Il giro modifica solo gli esiti e i riepiloghi del catalogo. Le PR di dati non aggiornano
l'edizione firmata o le note storiche di una release.

`counts.json` e `note-catalogo.md` nella cartella dello standard usano entrambi
`controllo_automatico.counts`. Le note di una futura release usano la stessa funzione,
ricalcolata dal commit di build tramite `packaging/release-notes.py`.

### Installazione sui bot

Sul Mac del bot, da un account dedicato, predisporre una copia del candidato e usare
`deploy/lettura-mac-ssh.sh` come comando forzato per la chiave pubblica del bot Linux.
La voce di `authorized_keys` usa `restrict,command="PERCORSO_ASSOLUTO/shiftanything-automatico/deploy/lettura-mac-ssh.sh"`.
L'account non ha privilegi amministrativi. Sul bot Linux configurare l'alias SSH con la chiave host
già verificata. Prima di attivare il timer, controllare il collegamento con
`printf '[]' | ssh -T -oBatchMode=yes -oStrictHostKeyChecking=yes ALIAS shiftanything-mac-read`
(risultato atteso `{}`). Il Mac di Pampa serve solo per le letture Mac se la Regia lo indica come lettore.

Sul bot Linux con cargo, Python 3.10+, git, gh e Orca, usare una copia dedicata
`$HOME/shiftanything-automatico` e creare `$HOME/.config/shiftanything/controllo-notturno.env`
con `SHIFT_NOTTURNO_MAC=ALIAS` e `SHIFT_NOTTURNO_REGIA=SERVER_ORCA`. Sono nomi di configurazione,
senza credenziali. Installare i file dopo la prova del candidato e l'integrazione su main.

```bash
mkdir -p ~/.config/systemd/user
cp "$HOME/shiftanything-automatico/deploy/shiftanything-controllo-notturno."{service,timer} ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now shiftanything-controllo-notturno.timer
systemctl --user list-timers shiftanything-controllo-notturno.timer
journalctl --user -u shiftanything-controllo-notturno.service
```

Nel passaggio al nuovo giro disabilitare l'eventuale timer mensile Linux
(`systemctl --user disable --now shiftanything-controllo-mensile.timer`) o l'agent
`it.promptica.shiftanything-controllo-mensile` sul Mac
(`launchctl bootout gui/$(id -u)/it.promptica.shiftanything-controllo-mensile`).
Con systemd usare un account con linger già attivo quando il timer deve partire senza login.

Prima dell'integrazione, sul bot Linux avviare lo stesso script dalla copia pulita del commit
candidato con `python3 -B tools/controllo_notturno.py --cache CARTELLA_ESTERNA --mac-host ALIAS`.
Il wrapper di produzione parte da `origin/main`. Il collaudo salva referto e risultati nella cache.
Registrare nella PR data UTC, SHA, schede rilette, numeri per i tre sistemi e stato del timer.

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
