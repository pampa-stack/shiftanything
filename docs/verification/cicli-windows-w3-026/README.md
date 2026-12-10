# Setup .exe su Windows e cicli (lotto W3, 0.26)

Cicli sulla VM Windows A (Windows 11 x64) di app con un setup `.exe` NSIS mai verificate su Windows x64, come **utente standard** (`W3Std`, fuori dal gruppo Administrators; la password è fatta a caso in memoria e non è mai scritta), con il verificatore costruito dal commit del ramo e la riga `BUILT-FROM` in ogni passo di ogni log (#430). Come nel lotto W2 ([README](../cicli-windows-w2-026/README.md)): installa la versione precedente col motore del launcher, apre e cattura la finestra, aggiorna, riapre, rimuove; snapshot di HKLM, Program Files, ProgramData, Menu Start di tutti e servizi prima e dopo; l'utente standard non può scrivere in HKLM.

**Esito: 9 verificate** (versione provata in `verified-versions.json`):

| App | Versioni | Verificatore (`BUILT-FROM commit`) |
|---|---|---|
| [Actual Budget](actual/cycle.log) | 26.11.0 → 26.12.0 | `c347a951` (build 3) |
| [Zettlr](zettlr/cycle.log) | 4.10.0 → 4.11.0 | `c347a951` (build 3) |
| [DeepChat](deepchat/cycle.log) | 1.1.4 → 1.1.5 | `c347a951` (build 3) |
| [OpenWork](openwork-desktop/cycle.log) | 0.18.75 → 0.18.76 | `d9a65f9c` (build 4) |
| [OpenChamber](openchamber/cycle.log) | 2.8.2 → 2.9.0 | `d9a65f9c` (build 4) |
| [Jitsi Meet](jitsi-meet/cycle.log) | 2026.8.0 → 2026.10.0 | `d9a65f9c` (build 4) |
| [Paseo](paseo/cycle.log) | 0.20.1 → 0.20.2 | `54543d40` (build 5) |
| [AiderDesk](aiderdesk/cycle.log) | 0.94.0 → 0.95.0 | `54543d40` (build 5) |
| [Jan](jan/cycle.log) | 0.8.7 → 0.8.8 | `54543d40` (build 5) |

Le righe `BUILT-FROM commit=… launcher-binary-sha256=…` complete sono nei log e in `built-from-3.txt`, `built-from-4.txt` e `built-from-5.txt`; ogni job le confronta col record scritto dalla build nel guest e con quello atteso dall'host, e il ciclo si rifiuta senza.

**Il digest.** Ogni pacchetto ha il digest che la pagina della release pubblica; il verificatore lo confronta col file scaricato (`VERIFIED … bytes=… sha256=…`) e le ricevute della tabella portano nome, byte e SHA-256.

**Le catture** sono della sola finestra dell'app, fatte dal guest e lette una a una. Actual mostra la versione in basso a destra (`App: v26.11.0` poi `v26.12.0`), Zettlr «Update complete! v4.11.0». Quella di OpenWork 0.18.75 mostra il pulsante «Restart to update» dell'app stessa; Paseo 0.20.1 il riquadro «Update available v0.20.2» e Jan 0.8.7 «New Version 0.8.8», che nelle catture dopo l'aggiornamento non ci sono più; AiderDesk passa da una schermata di benvenuto a 5 passi a una a 7.

## Cosa hanno insegnato i cicli

**Alcune app si aggiornano da sole quando le si chiude.** Con una release più nuova già pubblicata, l'app vecchia scarica la nuova setup e, appena si chiude, la lancia (electron-updater, `autoInstallOnAppQuit`). Se in quel momento arriva la setup del launcher, le due si pestano i piedi e la setup NSIS esce con codice 2 (`update failed after 5s: The NSIS installer stopped with code 2`). Provato su OpenWork: l'aggiornamento silenzioso a freddo riesce, quello dopo aver avviato e chiuso l'app esce con 2 (con un `old-uninstaller` e una setup già in corso nel guest). Per le app così il ciclo ferma l'app subito, senza la chiusura che farebbe partire l'aggiornamento (`"force_close": true` nella configurazione, `$ForceClose` nel job): OpenWork, OpenChamber e Jitsi Meet falliscono senza e passano con. È la stessa causa, con ogni probabilità, dei codici 2 di AiderDesk, Paseo e Jan del lotto W2: rifatti qui con la chiusura forzata passano tutti e tre (non li ho rifatti senza, quindi la causa per loro resta una deduzione).

**Due difetti dello strumento, corretti con i loro test:** il controllo `BUILT-FROM` di `cycle.sh` non vedeva le righe perché il guest chiude le righe con CR LF; `Std-Ensure` si fidava della password ricordata anche dopo che l'utente era stato rimosso e rifatto.

## Provate e non contate

| App | Perché |
|---|---|
| AnythingLLM | la setup non finisce entro i 15 minuti del probe (396 MB): non provata |
| Actual, Zettlr, DeepChat… | verificate (sopra) |

(I probe di OpenChamber, Zettlr, Jitsi Meet, Actual, DeepChat e OpenWork: per utente, nessuna scrittura in HKLM, Program Files o ProgramData.)

## Strumenti

[strumenti](strumenti): come in W2 (`w3common.ps1`, `build.sh` con `build-job.ps1`, `make-jobs.py`, `make-config.py`, `add-setup-app.py`, `cycle.sh`, `clean-std.ps1`) più `make-probe.py` (sonda come utente standard) e la chiusura forzata; configurazioni in [apps-config](apps-config).
