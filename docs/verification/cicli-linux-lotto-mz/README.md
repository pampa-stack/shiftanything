# Lotto Linux x64 M–Z (AX42, 30 novembre 2026)

Cicli veri di `NativeBackend` (installa la versione precedente, apri, aggiorna, apri, rimuovi)
su Ubuntu 24.04 x64 in un guest usa e getta QEMU/KVM sull'AX42, per app del catalogo con id
da `m` a `z` e un pacchetto Linux ufficiale (DEB o AppImage) con ricevuta in
[linux_lot.rs](../../../crates/core/src/linux_lot.rs).
Metodo e strumento riusati dal lotto del 29 novembre
([strumento](../cicli-linux-lotto-ax42/strumento)):
hash a tre fonti (launcher = `sha256sum` su download separato = digest GitHub, dove pubblicato),
dati sintetici con hash prima/dopo, catture della **sola finestra** (`xwd -id` sotto Xvfb)
lette prima del commit. Nessuna immagine fatta sui Mac.

Il guest è **uno solo per tutto il lotto**: le app sono state provate in sequenza nello stesso
guest, quindi i file elencati in `left-after-remove.txt` di un'app possono essere resti di app
provate prima nello stesso guest (dati utente che la rimozione lascia di proposito), non residui
del suo pacchetto — che per i DEB è elencato a parte in `package-files-left.txt`.

Per **Rocket.Chat** e **Sonic Visualiser** le catture prima/dopo sono identiche (stessa schermata
iniziale nelle due versioni), e per **Zeal** e **Rocket.Chat** il log segna `NOT_STABLE` (la
cattura tenuta è l'ultima, non una serie di catture identiche): in questi casi la versione nuova
è provata dal controllo del pacchetto nel ciclo — `dpkg` e il rilevamento del launcher per i DEB,
il file AppImage con nome, byte e SHA-256 per Zeal (righe `DPKG`/`FILE` nei log) — non dalla
differenza tra le due immagini. Per **SoloMD** l'hash dei dati sintetici di partenza è in
[solomd/user-data-before.txt](solomd/user-data-before.txt) e il ciclo lo confronta dopo ogni passo.

## Verificate (Linux x64 306 → 311, +5)

- **SoloMD** (DEB `solo-md` 5.4.6 → 5.4.7): [Prima](solomd/previous.png) · [Dopo](solomd/current.png) · [Log](solomd/lifecycle.log) · [Hash](solomd/hashes.tsv)
- **Sonic Visualiser** (DEB `sonic-visualiser` 5.2 → 5.2.1; GitHub non pubblica digest, hash da `sha256sum`): [Prima](sonic-visualiser/previous.png) · [Dopo](sonic-visualiser/current.png) · [Log](sonic-visualiser/lifecycle.log) · [Hash](sonic-visualiser/hashes.tsv)
- **OpenDeck** (DEB `opendeck` 2.14.2 → 2.14.3): [Prima](opendeck/previous.png) · [Dopo](opendeck/current.png) · [Log](opendeck/lifecycle.log) · [Hash](opendeck/hashes.tsv)
- **Zeal** (AppImage 0.9.1 → 0.9.2): [Prima](zeal/previous.png) · [Dopo](zeal/current.png) · [Log](zeal/lifecycle.log) · [Hash](zeal/hashes.tsv)
- **Rocket.Chat** (DEB `rocketchat` 4.19.3 → 4.19.4): [Prima](rocketchat/previous.png) · [Dopo](rocketchat/current.png) · [Log](rocketchat/lifecycle.log) · [Hash](rocketchat/hashes.tsv)

## Non verificate

| App | Motivo |
|---|---|
| Mouzi (0.2.0 → 0.2.1) | La 0.2.0 apre «Mouzi Settings»; la 0.2.1 parte solo nella barra di sistema (icona tray 16×16, nessuna finestra mappata): niente cattura della versione nuova. [Diagnosi](mouzi-non-verificata/diagnosi.txt) |
| ReadAny (1.3.5 → 1.3.6) | Il ciclo installa/aggiorna/rimuove passa, ma la finestra (1280×800, titolo «ReadAny») non renderizza contenuto sotto Xvfb, anche con rete aperta all'apertura (`non_blank=0` in entrambi i tentativi): nessuna cattura leggibile, quindi niente voce tra le verificate. [Diagnosi](readany-non-verificata/diagnosi.txt) |
| Wasabi Wallet (2.8.4 → 2.8.5) | Come ReadAny: ciclo passato, finestra «Wasabi Wallet» mappata ma cattura vuota sotto Xvfb (`non_blank=0`): non verificata. [Diagnosi](wasabi-wallet-non-verificata/diagnosi.txt) |
| Ueli (9.29.0 → 9.29.1) | All'avvio nessuna finestra: Ueli si apre solo con la sua scorciatoia da tastiera, che il ciclo del launcher non invia. Non verificata. [Diagnosi](ueli-non-verificata/diagnosi.txt) |
| Mattermost (6.3.2 → 6.4.0) | La 6.4.0 rinomina il binario in `/opt/Mattermost/com.Mattermost.Desktop` e lascia `/usr/bin/mattermost-desktop` → `/etc/alternatives` → nome vecchio: dopo l'aggiornamento il programma rilevato non esiste più, l'apertura della versione nuova non può partire. Non verificata. [Diagnosi](mattermost-non-verificata/diagnosi.txt) |

## Fuori dal lotto dopo il controllo release (poche chiamate API, mai polling)

Meetily (ancora un solo pacchetto Linux stabile, 0.5.0), Nimbalyst (una sola release stabile,
le altre sono pre-release), Subtitle Edit (solo beta), Portmaster e TigerVNC (nessun asset Linux
nelle release), Ollama (`.tar.zst`) e Magpie (binario nudo): formati che il launcher non installa.
Le app che passano solo il controllo automatico (#208) non contano come verificate.

## Riproduzione

1. Guest Ubuntu 24.04 x64 (immagine cloud Noble con firma Canonical) con
   `xvfb xauth xdotool x11-utils x11-apps xfwm4 python3-pil dbus-x11 polkitd pkexec iptables libfuse2t64 curl`,
   utente `qa`, hostname `shift-launcher-qa`, regola polkit solo nel guest che consente `pkexec` a `qa`.
2. Sull'host: download dei due pacchetti con `curl`, `sha256sum`, JSON delle due release e file
   `<id>-old/new.json` + `<id>-old/new.sha256` in `~/proof` del guest.
3. Copiare `strumento/linux-cycle.rs` in `crates/native/src/bin/linux-cycle.rs`,
   `cargo build --locked -p artcraft-launcher-native --bin linux-cycle`, portare l'eseguibile nel guest
   con `ciclo-guest.sh`, `mostra.sh`, `xwd2png.py`.
4. `bash ciclo-guest.sh <id> <pacchetto debian o -> <attesa> <regex del titolo>`; le prove si copiano
   qui e `aggiungi_verificata.py <id>=<versione provata>` mette l'app e la sua versione (verified-versions.json) in `verified-platforms.json` nello stesso commit.
