# Regola esatta, misura del 10 dic 2026 (dati freschi)

Tutti i 27 «certo/passa» dello studio #508 rivalutati con la regola finale
(host uguale al dominio dell'autore, niente sottodomini; host condivisi solo
con il percorso del progetto; URL normalizzato; ogni redirect riverificato;
versione da PackageVersion/cask contro la release; Architecture/InstallerType
con burn/wix/msi/msix e scope da macchina fuori) e con manifest/cask/release
di oggi. Strumento: `tools/canali_terzi.py` + `resolve_chain` (solo HEAD).

La regola del dato richiede che il file del canale corrisponda alla versione
della release. Winget esclude l'ambito macchina e conserva il verdetto dal vivo
di CloudCompare anche se il manifest omette l'ambito. Gli MSI dell'autore
ammessi dal controllo automatico seguono la propria verifica e il consenso UAC.

I manifest Winget vengono letti con PyYAML (`python3-yaml` su Ubuntu oppure
`tools/tests/requirements.txt` nel venv).

## Windows x64: passa 1 su 14

| App | Esito | Motivo |
|---|---|---|
| cloudcompare | PASSA (voce non aggiunta, vedi sotto) | inno, dentro l'autore, redirect OK, 342 569 080 byte |
| librepcb | rifiutata | manifest con scope da macchina |
| openttd | rifiutata | manifest con scope da macchina |
| portmaster | rifiutata | manifest con scope da macchina |
| audacious | rifiutata | manifest con scope da macchina |
| shutter-encoder | rifiutata | manifest con scope da macchina |
| aionui | rifiutata | sottodominio (`static.aionui.com`) |
| element | rifiutata | sottodominio (`packages.element.io`) |
| sumatrapdf | rifiutata | tag `3.6.1rel` illeggibile |
| tailscale-linux | rifiutata | tipo burn/wix fuori elenco |
| famistudio | rifiutata | manifest senza architettura |
| dust3d | rifiutata | manifest senza versioni, release ora alla 1.1.6 |
| openobserve | rifiutata | tag `v1.3.0-rc1` + manifest fermo alla 0.14.5 |
| photodemon | rifiutata | release `v2025.12`, manifest fermo alla 2025.4 |

Decisione CloudCompare: **niente voce nel dato**. Passa lo standard ma la
prova viva l'ha rifiutata due volte (chiede diritti di amministratore,
secondo tentativo in timeout): un tasto che finisce sempre in un rifiuto
detto non serve a chi usa il launcher. Se il manifest o l'installer
cambiano, si rivaluta.

## Mac arm64: passa 0 su 13

| App | Motivo |
|---|---|
| langflow | cask 1.13.1 contro release v1.14.0 dell'8 dic |
| yubico-authenticator | cask 7.5.0 contro release 7.5.1 del 23 nov |
| jellyfin | mirror su sottodominio |
| home-assistant | fuori dal repository/dominio esatto dell'autore |
| pangolin | proxy con query |
| plane | pacchetto di un bundler terzo (todesktop) |
| qgis, rnote, tailscale-linux | fuori autore / formato `.pkg` |
| hyperframes | nessun file del cask per questo sistema |
| ganttproject | `…-silicon.dmg` senza marchio arm64 del repo (`MAC_ARM`), release comunque andata oltre (3.4.3400) |
| mixxx-dj-software | `…-macosarm.dmg` senza marchio arm64 del repo, solo Intel il resto |
| openinterminal | release `v2.3.9`, cask fermo |

Nota Mac del 9 dic superata: i 3 hash verificati allora restano un fatto
storico, ma oggi i cask di langflow e yubico sono indietro di una release.
Resta che senza lettura statica su macOS (`hdiutil`/`codesign`) e senza
prova con finestra non c'è voce né tasto.
