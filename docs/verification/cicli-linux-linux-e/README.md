# Cicli Linux — linux-e (app a–m, 8 dicembre 2026)

**Esito: nessuna app nuova verificata.** Il mandato chiedeva almeno 10 app con id da «a» a «m» mai verificate su Linux x64, con un pacchetto ufficiale che il launcher installa. Su `origin/main` (`d015143d`) quel gruppo è ormai quasi esaurito: le 618 schede hanno 334 verifiche Linux x64 in `verified-platforms.json`; tra le schede «desktop» a–m ne restano 60 senza verifica, ma 43 non hanno nessuna voce Linux nella scheda (né in `platform_support`, né in `distribution`, né nei pacchetti della release): sono app solo per Mac o Windows. Le altre 17 sono elencate qui sotto con il motivo. Nessun ciclo è stato eseguito, quindi nessuna cifra del conteggio cambia.

Le release sono lette dalle pagine web `github.com/<repo>/releases` (nessuna chiamata all'API GitHub) il 8 dicembre 2026; Flathub dalla sua risposta AppStream. Sono letture di elenchi di file, non aperture dei pacchetti.

| App | Esito | Motivo |
|---|---|---|
| Everywhere | esclusa | Un solo pacchetto Linux x64 in una release stabile ([v0.9.0](https://github.com/Sylinko/Everywhere/releases/tag/v0.9.0): deb, rpm, tar.zst); le stabili v0.8.1 e v0.8.2 hanno solo Mac e Windows, le altre release sono canary. Manca una versione precedente da cui aggiornare. |
| Hermes Agent | esclusa | La [v0.23.6](https://github.com/NousResearch/hermes-agent/releases/tag/v0.23.6) non ha file nella release; la [guida](https://hermes-agent.nousresearch.com/docs/user-guide/desktop) dice che gli AppImage Linux vengono dal canale canary. La scheda elenca solo il DMG Mac. |
| AmneziaVPN | esclusa | Per Linux x64 pubblica un installatore `.run` ([5.1.1.10](https://github.com/amnezia-vpn/amnezia-client/releases/tag/5.1.1.10)), non un AppImage, deb o flatpak; il launcher non lo installa. Inoltre è un VPN che chiede rete e privilegi. |
| Ghidra | esclusa | La [12.2](https://github.com/NationalSecurityAgency/ghidra/releases/tag/Ghidra_12.2_build) è un solo ZIP; il launcher non installa ZIP Linux. |
| GUI.for.SingBox | esclusa | Solo ZIP per Linux ([v1.29.0](https://github.com/GUI-for-Cores/GUI.for.SingBox/releases/tag/v1.29.0)). |
| Celestia | esclusa | Per Linux la [1.6.4](https://github.com/CelestiaProject/Celestia/releases/tag/1.6.4) offre solo il tar.xz dei sorgenti. |
| Caesium | esclusa | La [v2.8.5](https://github.com/Lymphatus/caesium-image-compressor/releases/tag/v2.8.5) ha solo DMG e file Windows. |
| Back In Time | esclusa | La [v1.7.0](https://github.com/bit-team/backintime/releases/tag/v1.7.0) ha solo i sorgenti `tar.gz`; il pacchetto è della distribuzione ([#161](https://github.com/pampa-stack/shiftanything/issues/161)). |
| GRASS GIS | esclusa | La [8.5.0](https://github.com/OSGeo/grass/releases/tag/8.5.0) ha solo sorgenti. |
| Meetily | già esclusa | Un solo pacchetto Linux stabile: [referto B del 7 dicembre](../cicli-linux-B-7dic/README.md). |
| DeepTutor, Magpie | già escluse | Un solo pacchetto stabile; eseguibile singolo: [candidate](../cicli-linux-026-d/candidate.md), [referto B](../cicli-linux-B-7dic/README.md). |
| EasyTier, Game Save Manager, Input Remapper, Mouzi, MarkerOn, gmpublisher | già provate o escluse | [lotto D](../cicli-linux-026-d/README.md), [lotto AX42](../cicli-linux-lotto-ax42/README.md), [lotto M–Z](../cicli-linux-lotto-mz/README.md): esito negativo o archivio ZIP. |
| GitHub Desktop | esclusa | Archivio o ZIP che il launcher non installa ([candidate](../cicli-linux-026-d/candidate.md)). |
| AionUi | esclusa | La scheda dà pacchetti Linux per la v2.2.2, ma la [pagina della release](https://github.com/iOfficeAI/AionUi/releases/tag/v2.2.2) non ha file e dice «Installers are no longer published on GitHub»: gli installatori stanno solo su aionui.com, senza un digest pubblicato su GitHub che serva da ricevuta, e il launcher scarica da GitHub. |
| Meshroom | esclusa | La [v2025.1.0](https://github.com/alicevision/Meshroom/releases/tag/v2025.1.0) non ha file su GitHub; l'archivio Linux da 14,3 GB sta su Zenodo (fuori dalle fonti del launcher) e non c'è una versione stabile precedente. La licenza non c'entra: il ciclo non legge il sorgente. |
| Firmware (GNOME) | **non provata** | Flathub la pubblica ([org.gnome.Firmware](https://flathub.org/apps/org.gnome.Firmware), runtime GNOME 51, non a fine vita) con storia di revisioni leggibile (`flatpak remote-info --log`: 49.0 del 17 novembre e revisioni precedenti). È l'unica candidata plausibile, ma il ciclo Flatpak con revisione storica e aggiornamento dal motore richiede un banco che non è in questo repository (quello della [PR Flathub](../pro-371-linux-flathub/README.md) non c'è nei sorgenti, e la sonda dei lotti C e D copre solo deb e AppImage). Servirebbe un banco nuovo: lo stimo oltre il mandato di questo lavoro. |
| 13 app self-hosted a–m (Memos, Gatus, Backrest, Authelia, …) | non provate | Server senza finestra: il criterio per «apri» non è deciso (candidate del lotto D). |

Cosa è stato fatto davvero: ospite QEMU/KVM Ubuntu 24.04 x64 creato, avviato (SSH raggiunto) e spento; dentro, flatpak 1.14.6 ha letto la storia di Firmware. Nessun pacchetto è stato installato o provato, nessuna immagine è stata prodotta.
