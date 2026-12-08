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
