# Prova del ponte 0.26.0 — issue #497 — 9 dicembre 2026

Dalle 14:53 UTC l'asset `latest.json` della v0.27.1 è quello della v0.26.0 (firme della chiave vecchia `2507AFA05790C9FB`, versione 0.26.0). Il file servito è registrato più sotto. Gli asset della release non sono stati toccati.

## Esito

Prova fatta il 9 dic con gli script finali di [script/](script/): Mac dalle 16:14 alle 16:20 UTC, Linux dalle 16:40 alle 16:42 UTC. Due giri precedenti (14:56-15:06 e 15:33-15:43 UTC, con versioni più semplici degli script) avevano dato gli stessi esiti; questo è il giro che gli script nel repository hanno davvero eseguito. «Tempo» è l'attesa fino al cambio di versione registrata (Mac: `Info.plist`; Linux: dpkg).

| Copia | Sistema | Prima (banner letto) | Dopo | Tempo | Altro banner dopo |
|---|---|---|---|---|---|
| 0.21.0 (copia della app di Pampa) | Mac Air | «Aggiornamento 0.26.0 · in uso 0.21.0» | `Info.plist` 0.26.0, riavviata (PID 80847 → 84866) | 10 s | no |
| 0.24.0 (DMG ufficiale) | Mac Air | idem, in uso 0.24.0; updater `available` / 0.26.0 | 0.26.0 (PID 85152 → 85285) | 10 s | no |
| 0.25.0 (DMG ufficiale) | Mac Air | idem, in uso 0.25.0; updater `available` / 0.26.0 | 0.26.0 (PID 85559 → 85689) | 10 s | no |
| 0.24.0 (.deb ufficiale) | Ubuntu 24.04 in contenitore, AX42 | banner letto in finestra; updater `available` / 0.26.0 | dpkg 0.26.0 dopo 48 s, app riavviata (PID 6593 → 7540) con stato `up_to_date` entro 2 min (host carico, load 30) | 48 s | no |

Esito dell'updater, dallo snapshot dell'app: prima `status: available`, `available_version: 0.26.0`, `outcome: available`; dopo `current: 0.26.0`, `status: idle`, `outcome: up_to_date`, per tutte e quattro. La 0.21.0 non scrive lo stato dell'updater prima del primo controllo: per lei la «prima» è il banner. Il launcher non stampa altro log dell'installazione: «nessun errore di firma» significa che l'installazione è arrivata a 0.26.0 con il binario uguale a quello del DMG pubblicato e lo stato `up_to_date`; la firma del file di aggiornamento è verificata dal launcher stesso, non da questo referto. Windows lo fa un altro lavoro.

## Il file servito (il ponte)

**Quando è nato e che non è cambiato.** L'asset `latest.json` della v0.27.1 ha `updatedAt` 14:53:35Z e SHA-256 `c5be9949…`; l'originale `latest-0.27.1-originale.json` 14:53:32Z, `09af5e73…`. Letto da `gh release view v0.27.1 --json assets` due volte: alle 16:13:23Z ([ponte-asset.txt](ponte-asset.txt)) e alle 17:28:18Z ([ponte-asset-ultima.txt](ponte-asset-ultima.txt)), **dopo** tutte le prove (Mac 16:14-16:20, clic Linux 16:40:17, stato finale Linux 16:42:22). In entrambe `updatedAt` è ancora 14:53:35Z: il file non è stato modificato in nessun momento tra le 14:53:35Z e le 17:28:18Z, quindi era `c5be9949…` anche alle 15:18 (prima prova Linux) e alle 16:40.

**Letture del file e firme.** [ponte-latest.txt](ponte-latest.txt) (16:12, prima delle prove), [ponte-latest-fine.txt](ponte-latest-fine.txt) (16:20, dopo le prove Mac e prima del clic Linux) e [ponte-latest-ultima.txt](ponte-latest-ultima.txt) (17:13-17:28, dopo la prova Linux): in tutte `latest.json` pubblico e `latest.json` della v0.27.1 hanno versione `0.26.0` e SHA-256 `c5be9949…`. [script/ponte-latest.sh](script/ponte-latest.sh) scarica i tre file che il manifest nomina e **verifica ogni firma con OpenSSL** (`packaging/verify-updater-signature.py`: firma, firma globale, ID chiave e versione legata) con la chiave registrata: per il ponte la vecchia `2507AFA05790C9FB` (`packaging/updater-retired-public-key.txt`), tre su tre OK; per l'originale 0.27.1 la nuova `9BEADA6A1F5971CC`, tre su tre OK (nove verifiche OK nell'ultima lettura).

**Stesso file della v0.26.0, byte per byte.** Nell'ultima lettura lo script scarica anche `releases/download/v0.26.0/latest.json` e lo confronta con `releases/latest/download/latest.json` con `cmp`: SHA-256 uguali (`c5be9949…`) e «IDENTICI byte per byte (1957 byte)» (ultime righe di [ponte-latest-ultima.txt](ponte-latest-ultima.txt)).

## Mac (solo ricevute a testo, nessuna cattura)

Le tre copie stanno in cartelle a parte (`~/lavori/prova-ponte-497/p<versione>/`, ognuna con il suo profilo `HOME=…/home<versione>`, avvio con `open -n --env HOME=`). La 0.21.0 è una copia (`ditto`) di `~/lavori/agg-0271/ShiftAnything-0.21.0.app`, l'originale non è stato spostato: il suo binario (`f2cb5959…`) è uguale a quello del DMG v0.21.0 ufficiale. I DMG 0.21.0, 0.24.0, 0.25.0 e 0.26.0 sono scaricati in forma anonima e [confrontati con `SHA256SUMS.txt`](mac/prep.txt) di ogni release (`a4609d35…`, `717ad2fb…`, `988eab22…`, `1e046084…`: tutti uguali; `mac-prep.sh` si ferma se uno è diverso). Prima dell'avvio ognuna delle tre copie ha `codesign` valido, Gatekeeper `Notarized Developer ID` e nessuna chiave di permesso in `Info.plist` (stesso file).

L'app di Pampa in `/Applications` (0.27.1, PID 91045, avviata prima della prova) non è stata toccata: [mac-pampa.sh](script/mac-pampa.sh) ne legge versione e processo prima (prep e avvii) e dopo (ogni `dopo-*.txt`), sempre uguali. L'ora di avvio che stampa (`lstart`) è l'ora locale dell'Air. Gli strumenti che premono o leggono («ax-update», «ax-dump») rifiutano un processo il cui binario non sta sotto la cartella di prova, e `mac-installa.sh` anche ([prova dei rifiuti](mac/rifiuti.txt) sul PID 91045: tre rifiuti; per i due strumenti Swift il codice di uscita non è registrato, vale il messaggio «RIFIUTO»). Il percorso `~/lavori/prova-ponte-497/` è scritto nel codice dei due strumenti Swift, non passato come argomento.

Una sola azione di Accessibilità (`AXPress`) sul pulsante **Installa** del banner, per copia ([ax-update.swift](mac/ax-update.swift), uscita in `mac/azione-<versione>.txt`). L'elenco delle finestre ([finestre.swift](mac/finestre.swift), sola lettura) non ha mai mostrato dialoghi di sistema: nessun dialogo di permesso è comparso, nessuno è stato cliccato.

Dopo l'aggiornamento ([0.21.0](mac/dopo-0.21.0.txt), [0.24.0](mac/dopo-0.24.0.txt), [0.25.0](mac/dopo-0.25.0.txt)), per ognuna: `Info.plist` 0.26.0; binario installato `a239fe8b…`, uguale a quello del DMG 0.26.0 pubblicato; `codesign` valido e Gatekeeper accettato; snapshot come sopra; l'albero di Accessibilità non contiene più «Versione in uso».

## Linux

Contenitore Docker usa e getta `shift-ponte-497` sull'AX42 (Ubuntu 24.04, non privilegiato, nessuna porta, 4 GB), con il DEB 0.24.0 ufficiale (`79827d57…`, uguale a `SHA256SUMS.txt`; [log della preparazione](linux/prep.txt): `linux-prep.sh` si ferma se l'hash è diverso), polkitd, D-Bus di sistema e Xvfb. Una regola polkit temporanea ([testo](linux/updater-polkit.rules)) autorizzava solo l'installazione del DEB con versione 0.26.0; la prova non verifica il dialogo di autenticazione interattivo. [Prima](linux/prima.png): letto il banner «Aggiornamento Sh*ftAnything 0.26.0 · Versione in uso: 0.24.0»; snapshot `available`/`0.26.0`. Un click con xdotool su **Installa** alle 16:40:17 UTC ([azione](linux/azione.txt)); dpkg era 0.26.0 dopo 48 s. Il server era carico: alle 16:41:46 l'app era ancora quella vecchia (stato `downloading`), `linux-dopo.sh` ha atteso il riavvio e alle 16:42:22 ha letto lo stato finale. [Dopo](linux/dopo.txt): CLI e dpkg 0.26.0, binario `b2e27757…` (uguale alla build 0.26.0: `docs/verification/release-026/builds.json` riga 24 e `docs/verification/release-026/linux/after.txt` riga 3; il confronto, con i tre valori stampati dai file del repository, è in [linux/confronto-b2e27757.txt](linux/confronto-b2e27757.txt)), snapshot `current 0.26.0`, `idle`, `up_to_date`; letta la [finestra dopo](linux/dopo.png): banner sparito, barra «Aggiornamenti controllati · nessuna novità». Contenitore rimosso a fine prova. Gli script [linux-avvio.sh](script/linux-avvio.sh), [linux-installa.sh](script/linux-installa.sh) e [linux-dopo.sh](script/linux-dopo.sh) rifiutano di girare fuori dal contenitore (root, hostname `shift-ponte-497`, `/.dockerenv`, PID 1 = `sleep`, DEB installato): [provato](linux/avvio.txt) sull'host AX42, rifiuto con codice 3.

## Limiti

- «Non propone altro» vale finché `latest.json` resta quello della 0.26.0: è la finestra ponte voluta. Dopo il 23 dic, con il `latest.json` della 0.27.1, la 0.26.0 vedrà la 0.27.x: quel passaggio (0.26.0 → 0.27.1, chiave nuova) è già provato nel [referto 0.27.1](../release-0271/README.md) e va rifatto sulle copie 0.21/0.24/0.25 dopo il 23 dic, come chiede la #497.
- Il controllo «nessun altro banner» è letto sulla stessa sessione appena riavviata (circa 40 s dopo su Mac, 40 s più l'attesa del riavvio su Linux), non dopo ore.
- La prova Mac è sull'Air (Apple Silicon); non ci sono Mac Intel. Non provato: 0.20.4, 0.22, 0.23.
- Le catture sono solo finestre Linux ([provenienza](media-provenance.json)); nessuna immagine dei Mac. Gli script usati stanno in [script/](script/).
- Pulizia: copie, profili, DMG, strumenti e script sull'Air, contenitore e file sull'AX42 rimossi.
