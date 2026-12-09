# Giri automatici: app nuove (ogni giorno) e rinnovo del controllo automatico (il 1 e il 15 di ogni mese)

Due script, non agenti: percorso fisso, nessuna valutazione a giudizio. Finiscono in una PR che resta aperta per una persona; nessun merge.

| Giro | Script | Quando | Cosa scrive |
|---|---|---|---|
| App nuove | `tools/app_nuove_trending.py` | ogni giorno 06:41 | `docs/proposte/app-nuove/AAAA-MM-GG.json` (schede proposte) e `.md` (rapporto), solo se c'è almeno una proposta |
| Rinnovo del controllo | `tools/controllo_automatico_mensile.py` | il giorno 1 e il 15 di ogni mese, 04:17 | `auto-checked-platforms.json`, `esiti.json`, `lettura-mac.json`, `senza-app.json` |

## Dove girano (UNA macchina per giro)

Su una macchina con `gh` loggato dove `gh pr create` è permesso. **Ogni giro su una macchina sola**: due macchine con lo stesso timer pusherebbero lo stesso ramo e il secondo push fallirebbe.

- **App nuove**: AX42 (timer systemd dell'utente) oppure un Mac, non tutti e due.
- **PATH**: launchd e systemd partono con un PATH quasi vuoto (e su macOS `flock` non c'è: il lucchetto è un link simbolico con pid e ora di partenza); `giro-con-pr.sh` aggiunge Homebrew e cargo, il plist ha il suo PATH, e se manca `git`, `gh`, `python3` (o `cargo` per il rinnovo) esce con 7 dicendo quali.
- **Rinnovo del controllo**: SOLO un Mac, con `cargo` (`launchd`, plist in `deploy/`). Le letture Mac vogliono un Mac: da una macchina diversa lo script con `--apri-pr` si
  rifiuta (`--consenti-senza-mac` lo forza, ma i pacchetti Mac cambiati perdono «Installa»). Non installare `shiftanything-controllo-mensile.timer` su AX42.
- Su VPS1 un controllo blocca `gh pr create`: lì lo script va lanciato SENZA `--apri-pr` (`giro-con-pr.sh NOME --senza-pr`). Senza `--apri-pr` la copia NON si sporca:
  le proposte stanno in `CACHE/NOME/proposte/` e il risultato del rinnovo in `CACHE/NOME/risultato/`, il testo della PR in `CACHE/NOME/pr/pr.md`. Con `--apri-pr` e `gh` che fallisce
  (login scaduto, hook) lo script esce con 1 e systemd lo ritenta: il ramo resta pushato e il giro dopo apre solo la PR che mancava (con il testo di prima, conteggi compresi).
- Una copia già modificata a mano fa fermare lo script subito (uscita 1; il wrapper esce 5) senza toccare niente. Un giro che non arriva in fondo (errore, SIGTERM di systemd
  per il tempo massimo, Ctrl-C) riporta i suoi file com'erano (anche dall'indice), così il giro dopo trova una copia pulita.

```bash
gh repo clone pampa-stack/shiftanything "$HOME/shiftanything-automatico"          # una volta: la copia dedicata
# Linux (AX42), SOLO come utente (le unità hanno ConditionUser=!root e il wrapper esce con 6 da root); con linger acceso partono anche senza login:
loginctl enable-linger "$USER"
mkdir -p ~/.config/systemd/user
cp "$HOME/shiftanything-automatico/deploy/shiftanything-app-nuove."{service,timer} ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now shiftanything-app-nuove.timer
# Mac (rinnovo del controllo): launchd agent dell'utente
cp "$HOME/shiftanything-automatico/deploy/it.promptica.shiftanything-controllo-mensile.plist" ~/Library/LaunchAgents/
launchctl bootstrap "gui/$(id -u)" ~/Library/LaunchAgents/it.promptica.shiftanything-controllo-mensile.plist
# prova a mano, senza PR e senza sporcare la copia:
"$HOME/shiftanything-automatico/deploy/giro-con-pr.sh" app-nuove --senza-pr
```

`giro-con-pr.sh` prende un blocco (un giro alla volta), parte sempre da `origin/main` con la copia pulita e lancia lo script con `--apri-pr`.

## App nuove: da dove legge e cosa scarta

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

## Rinnovo mensile: l'ordine

`picks` (cargo) → letture Mac (su un Mac; altrove si riusa `lettura-mac.json` e la PR lo scrive) → `build` → archivi Linux + `linux-merge` → `windows-da-esiti` → `check` → test del controllo
automatico → commit dei soli file del controllo. Un passo che fallisce ferma lo script prima del commit. Perché il 1 e il 15 e non una volta al mese: un esito vale 30 giorni, e con un giro al mese (31 giorni nei mesi lunghi) più il
tempo per unire la PR gli esiti scadrebbero prima del giro dopo, e «Installa» sparirebbe per qualche giorno. Ogni 14-17 giorni c'è sempre margine. Il nome
«controllo-mensile» è rimasto quello della richiesta. La PR riporta i conteggi prima e dopo: va guardata e unita nei giorni stessi.
