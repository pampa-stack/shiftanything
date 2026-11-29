# Release 0.22.0: prove dal vivo

29 novembre 2026. Sh*ftAnything 0.22.0, prima release con Mac, Linux e Windows. Pacchetti costruiti da `02a2651a` (PR #79), pubblicati con il tag `v0.22.0` sul merge `a50057fe`, stesso albero. Piano e critica: [specs/release-022](../../../specs/release-022/). Note pubblicate: [release-notes.md](release-notes.md). Versioni, firme e origine dei file non sempre si vedono nelle catture: sono nell'uscita dei comandi letta nello stesso momento, in [comandi.md](comandi.md).

Prima della pubblicazione le copie 0.21.0 «di prova» puntavano a un server di prova nella nostra rete privata con gli stessi file firmati e un `latest.json` con indirizzi di prova e firme identiche. Dopo la pubblicazione la partenza è la 0.21.0 pubblicata e il server è GitHub.

## Prima della pubblicazione

| Cattura | Cosa prova |
|---|---|
| `linux-0210-prova-prima.png` | Ubuntu 24.04 pulito: la 0.21.0 di prova annuncia l'aggiornamento 0.22.0 |
| `linux-022-dopo.png` | Dopo il clic su Installa: `dpkg` 0.22.0, launcher riaperto senza banner |
| `mac-0210-prova-prima.png` | MacBook Pro, copia di prova firmata Developer ID con dati separati: annuncio 0.22.0 |
| `mac-022-dopo-aggiornamento.png` | Bundle sostituito, 0.22.0, `spctl` = Notarized Developer ID |
| `win-01-edge-avviso.png` | Edge: «isn't commonly downloaded» sul setup 0.22.0 |
| `win-02-edge-smartscreen.png` | SmartScreen in Edge: «Publisher: Unknown», poi Keep anyway |
| `win-03-setup-aperto.png` | Il setup si apre senza la schermata «Windows ha protetto il PC» |
| `win-04-installazione-completata.png` | Installazione per utente completata |
| `win-05-launcher-022-aperto.png` | Launcher 0.22.0 aperto |
| `win-06-0210-prova-aggiornamento-disponibile.png` | La 0.21.0 di prova annuncia l'aggiornamento 0.22.0 |
| `win-07-aggiornamento-setup-passivo.png` | Dopo Install: setup NSIS in modalità passiva |
| `win-08-022-dopo-aggiornamento.png` | Launcher riaperto: `DisplayVersion` 0.22.0, processo 0.22.0 |
| `fedora43-portatile-022.png` | `.tar.gz` portatile avviato in un contenitore Fedora 43 pulito |
| `landing-desktop-anteprima.png`, `landing-telefono-anteprima-1.png`, `-2.png` | Anteprima della landing (promptica-it #605) prima della release: tasto Windows disattivato |

## Dopo la pubblicazione

| Cattura | Cosa prova |
|---|---|
| `linux-live-0210-pubblicata-prima.png`, `linux-live-022-dopo.png` | DEB 0.21.0 pubblicato → aggiornamento da GitHub → 0.22.0 |
| `mac-live-0210-pubblicata-prima.png`, `mac-live-022-dopo.png` | DMG 0.21.0 pubblicato → aggiornamento da GitHub → 0.22.0 notarizzata |
| `win-live-01-edge-github-avviso.png`, `win-live-02-edge-github-smartscreen.png`, `win-live-03-022-installata-da-github.png` | Setup scaricato con Edge da `releases/latest/download`, stessi avvisi, installato |
| `landing-022-desktop.png`, `landing-022-telefono-1.png`, `-2.png` | Landing con tre schede attive alla 0.22.0, «Scarica per Windows» verso il setup v0.22.0 |

Gate anonimo: `releases/latest/download/latest.json` = 0.22.0 con `darwin-aarch64`, `linux-x86_64-deb`, `windows-x86_64`; DMG, DEB e setup scaricati senza login con SHA-256 uguali a `SHA256SUMS.txt`.

## Limiti

- Windows: prove con l'account Administrator della VM (installazione per utente, niente UAC); la prova da utente standard è quella della PR #17.
- Windows dopo la pubblicazione: lo stato dell'updater non si legge dall'interfaccia, che nasconde `check_failed` ([#91](https://github.com/pampa-stack/shiftanything/issues/91)). Prova indiretta: dal guest `latest.json` di GitHub risponde 0.22.0 con 3 piattaforme.
- Mac: le prove sono sul MacBook Pro, non sull'Air (schermo bloccato, catture via ssh impossibili), con `HOME` separata per non toccare l'app già installata su quel Mac.
