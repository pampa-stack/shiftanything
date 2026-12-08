# App «n–z» escluse dal lotto, con il motivo

Elenco di partenza: le 55 schede desktop con id da «n» a «z» non verificate su Linux x64 in `origin/main` (`d015143d`, 334 app verificate), tolte quelle senza pacchetto Linux x64 o senza finestra (censimento [lotto D](../../../cicli-linux-026-d/candidate.md)). Le 74 schede self-hosted dello stesso intervallo sono server senza finestra del launcher e non sono state provate. I pacchetti si sono letti dalle pagine web delle release e dall'API pubblica di Flathub (non dall'API GitHub).

| App | Motivo |
|---|---|
| Speech Note | Flathub `net.mkiol.SpeechNote` usa il runtime `org.kde.Platform/5.15-24.08`, che Flathub segna a fine vita (`runtimeIsEol=True`, [misura](runtimeIsEol.txt)); sul remoto resta visibile solo la 5.15-25.08 ([misura](speech-note-runtime.txt)). Esclusa. |
| Yakuake | Non si apre senza desktop KDE: [referto](../yakuake/README.md). |
| Signal Desktop | Il Flatpak `org.signal.Signal` «è mantenuto dalla comunità Flathub e non è necessariamente approvato né mantenuto dagli sviluppatori»: dice così la sua stessa scheda. Non è un pacchetto ufficiale. Esclusa. |
| OpenOrienteering Mapper | La release 0.9.6 ha solo Android, macOS e Windows; Flathub non ha l'app (`org.openorienteering.Mapper`: risposta 404). |
| TigerVNC, Shutter Encoder | Le pagine delle release 1.16.2 e 20.5 non elencano alcun file scaricabile per Linux. |
| Timeshift, Sioyek, Restic Browser, Open Brush, OpenUtau, Nimbalyst, v2rayA, Sunshine, Open DroneLog, Outline, Zoraxy, Magpie | Già documentate dai lotti B e C (ZIP o DEB annidato che il launcher non installa, nessuna revisione precedente, hardware di cattura, build che chiede una glibc più nuova, eseguibile singolo): non riprovate. |
| OpenRGB, Wireshark, Yubico Authenticator | Verificate: referti nella cartella del lotto. |

Obiettivo del mandato: almeno 10 app nuove. Il perimetro n–z ne offre 3 con un pacchetto che il launcher installa e un'app che si apre; non c'è altro da provare senza cambiare il perimetro (altre iniziali o formati nuovi).

## Parte 3: server senza finestra «n–z» (9 dicembre 2026)

Pacchetti letti dalle pagine web delle release (`releases/expanded_assets/<tag>`), non dall'API GitHub. Il launcher installa un programma senza finestra solo da un `.tar.gz` con ricevuta. Dove il motivo non ha un link o una misura, viene dai nomi dei file della release e non è stato provato.

| App | Motivo |
|---|---|
| Syncthing | Provata: [referto](../syncthing/README.md). Apre `*:22000` e la scoperta locale, non può stare solo sul loopback. |
| SFTPGo | La [v2.7.6](https://github.com/drakkan/sftpgo/releases/tag/v2.7.6) ha `.tar.xz`, non `.tar.gz`. |
| Pocket ID, WG Portal | Un solo eseguibile senza archivio (`pocket-id_linux_amd64`, `wg-portal_linux_amd64`). |
| Velociraptor | Un solo eseguibile compresso `.gz`. |
| Zitadel | `zitadel-linux-amd64.tar.gz` c'è. Non provata: è un servizio di identità che si appoggia a un database esterno, e senza di quello non c'è un «apri» che il launcher possa dare. |
| NetBird | Non provata (letti solo i nomi dei file): i pacchetti Linux sono il client VPN (deb, rpm, tar.gz) che configura la rete del computer; non è un programma da aprire senza finestra come utente normale. |
| Silverbullet, Vikunja | Solo ZIP per Linux. |
| Wekan | Solo ZIP e AppImage non x86_64 (aarch64, armhf, i686); nessun AppImage x64. |
| OpenObserve, Technitium DNS Server | La release su GitHub ha solo i sorgenti (nessun file da installare). |
| Plakar | `plakar_1.1.8_linux_amd64.tar.gz` c'è, ma è un programma a riga di comando per i backup: non è un servizio che resta in ascolto da solo. Non provata. |
| Shlink, Uptime Kuma, Pangolin | Shlink: ZIP PHP; Uptime Kuma: `dist.tar.gz` di pagine web da far girare con Node.js; Pangolin: solo un installatore (`installer_linux_amd64`). Nessun programma pronto. |
| SillyTavern, Node-RED, Umami, Vaultwarden e gli altri server delle schede n–z | Non controllati uno per uno: i file delle release non sono stati letti. |
| Ollama | Già verificata in precedenza (e distribuita come `.tar.zst`). |
