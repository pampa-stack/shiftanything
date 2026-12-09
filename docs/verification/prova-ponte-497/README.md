# Prova del ponte 0.26.0 — issue #497 — 9 dicembre 2026

Dalle 14:53 UTC l'asset `latest.json` della v0.27.1 è quello della v0.26.0 (firme della chiave vecchia `2507AFA05790C9FB`, versione 0.26.0). Riletto dalla pagina pubblica alle 14:55 UTC: `releases/latest/download/latest.json` risponde versione `0.26.0`, SHA-256 `c5be9949…`, tre piattaforme. Gli asset della release non sono stati toccati.

## Esito

| Copia | Sistema | Prima | Dopo | Tempo | Altro banner dopo |
|---|---|---|---|---|---|
| 0.21.0 (copia della app di Pampa) | Mac Air | banner «Aggiornamento 0.26.0 · in uso 0.21.0» | `Info.plist` 0.26.0, riavviata (PID 97210 → 97467) | 25 s | no |
| 0.24.0 (DMG ufficiale) | Mac Air | idem, in uso 0.24.0 | 0.26.0 (PID 2545 → 3253) | 50 s | no |
| 0.25.0 (DMG ufficiale) | Mac Air | idem, in uso 0.25.0 | 0.26.0 (PID 3718 → 3837) | 25 s | no |
| 0.24.0 (.deb ufficiale) | Ubuntu 24.04 in contenitore, AX42 | banner letto in finestra | dpkg 0.26.0, riavviata (PID 7148 → 8027) | 9 s | no |

Nessun errore di firma in nessuna delle quattro. Windows lo fa un altro lavoro.

## Mac (solo ricevute a testo, nessuna cattura)

Le tre copie stanno in cartelle a parte (`~/lavori/prova-ponte-497/p<versione>/`, ognuna con il suo profilo `HOME=…/home<versione>`, avvio con `open -n --env HOME=`). La 0.21.0 è una copia (`ditto`) di `~/lavori/agg-0271/ShiftAnything-0.21.0.app`, l'originale non è stato spostato. Le DMG 0.24.0 e 0.25.0 sono scaricate in forma anonima e coincidono con `SHA256SUMS.txt` delle loro release (`717ad2fb…`, `988eab22…`); tutte e tre hanno `codesign` valido, Gatekeeper `Notarized Developer ID` e nessuna chiave di permesso in `Info.plist`. L'app di Pampa in `/Applications` (0.27.1, PID 91045) non è stata toccata e girava ancora a fine prova.

Una sola azione di Accessibilità (`AXPress`) sul pulsante **Installa** del banner, per copia ([ax-update.swift](mac/ax-update.swift), uscita in `mac/azione-<versione>.txt`). L'elenco delle finestre ([finestre.swift](mac/finestre.swift), sola lettura) non ha mai mostrato dialoghi di sistema: nessun dialogo di permesso è comparso, nessuno è stato cliccato.

Dopo l'aggiornamento ([dopo-0.21.0](mac/dopo-0.21.0.txt), [0.24.0](mac/dopo-0.24.0.txt), [0.25.0](mac/dopo-0.25.0.txt)), per ognuna: `Info.plist` 0.26.0; binario installato `a239fe8b…`, uguale a quello del DMG 0.26.0 pubblicato (scaricato in forma anonima, `1e046084…` come in `SHA256SUMS.txt`, montato in sola lettura); `codesign` valido e Gatekeeper accettato; snapshot `launcher_update` = `current 0.26.0`, `idle`, `up_to_date`; dopo 40 s più il tempo del controllo, l'albero di Accessibilità non contiene più «Versione in uso» (nessun banner).

## Linux

Contenitore Docker usa e getta `shift-ponte-497` sull'AX42 (Ubuntu 24.04, non privilegiato, nessuna porta, 4 GB), con il DEB 0.24.0 ufficiale (`79827d57…`, uguale a `SHA256SUMS.txt`), polkitd, D-Bus di sistema e Xvfb. Una regola polkit temporanea ([testo](linux/updater-polkit.rules)) autorizzava solo l'installazione del DEB con versione 0.26.0; la prova non verifica il dialogo di autenticazione interattivo. [Prima](linux/prima.png): letto il banner «Aggiornamento Sh*ftAnything 0.26.0 · Versione in uso: 0.24.0»; snapshot `available`/`0.26.0`. Un click con xdotool su **Installa** alle 15:18:01 UTC ([azione](linux/azione.txt)); alle 15:18:10 dpkg era 0.26.0 e l'app riavviata. [Dopo](linux/dopo.txt): CLI e dpkg 0.26.0, binario `b2e27757…` (lo stesso della build 0.26.0 registrata in [release-026](../release-026/README.md)), snapshot `current 0.26.0`, `idle`, `up_to_date`; letta la [finestra dopo](linux/dopo.png): banner sparito, barra «Aggiornamenti controllati · nessuna novità». Contenitore rimosso a fine prova.

## Limiti

- «Non propone altro» vale finché `latest.json` resta quello della 0.26.0: è la finestra ponte voluta. Dopo il 23 dic, con il `latest.json` della 0.27.1, la 0.26.0 vedrà la 0.27.x: quel passaggio (0.26.0 → 0.27.1, chiave nuova) è già provato nel [referto 0.27.1](../release-0271/README.md) e va rifatto sulle copie 0.21/0.24/0.25 dopo il 23 dic, come chiede la #497.
- Il controllo «nessun altro banner» è letto sulla stessa sessione appena riavviata, non dopo ore.
- La prova Mac è sull'Air (Apple Silicon); non ci sono Mac Intel. Non provato: 0.20.4, 0.22, 0.23.
- Le catture sono solo finestre Linux ([provenienza](media-provenance.json)); nessuna immagine dei Mac. Gli script usati stanno in [script/](script/).
- Pulizia: copie, profili, DMG, strumenti e script sull'Air, contenitore e file sull'AX42 rimossi; elenco in `rapporti/stato.md` del lavoro.
