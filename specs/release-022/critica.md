# Critica del piano 0.22.0

Revisione in sola lettura di Claude (Sonnet 5.5) in una sessione nuova, senza il contesto dell'autore, il 29 nov 2026 (eccezione di Pampa del 23 nov: revisione Claude a contesto pulito). Letti: mandato, `plan.md`, `novita.md`, `specs/beta-021/`, script e prove della PR #17. Esito: 1 Critical, 3 High, 5 Medium, 4 Low. Numeri delle note controllati e corretti: Windows 50 (42 nuove), 45 app con versione nuova.

| # | Gravità | Problema | Decisione |
|---|---|---|---|
| 1 | Critical | La 0.21.0 Windows di prova ha l'host compilato; il guest non ha mai raggiunto ts.net | Accolto: host scelto e provato con `curl.exe` prima della build di prova (passo 7) |
| 2 | High | Il passaggio Linux 0.21.0 → 0.22.0 usa ancora `pkexec apt-get` della 0.21.0 | Accolto: nota «dalla 0.22.0 in poi» e rischio nel piano |
| 3 | High | Nessuna prova Windows dopo la pubblicazione | Accolto: Edge da GitHub, utente standard nuovo, updater `idle` (passo 11) |
| 4 | High | Testi cambiati dopo `R` rifanno le build | Accolto: testi chiusi prima di `R` (Ordine, punto 1) |
| 5 | Medium | I file sono 9 + `SHA256SUMS.txt`, non 10 + 1 | Accolto |
| 6 | Medium | «Si aggiorna da solo» è falso: l'installazione parte dal pulsante | Accolto: «controlla da solo e la installa con un clic» |
| 7 | Medium | La password di amministratore serve anche per aggiornare e rimuovere; 42 cicli su 50 fatti dal motore come Administrator | Accolto: «installare, aggiornare o rimuovere», «con il motore del launcher» |
| 8 | Medium | Le note non citano l'avviso di Edge, l'unico osservato | Accolto |
| 9 | Medium | Setup 0.22.0 da Edge sovrascrive la 0.21.0 di prova; `ShiftQa50` ha già una 0.21.0 | Accolto: due utenti standard nuovi |
| 10 | Low | Air: il target condiviso sovrascrive il binario; manca una soglia di spazio | Accolto: copia con SHA-256 e soglia 12 GB |
| 11 | Low | `dpkg -i` si ferma su `libfuse2t64` in un guest pulito | Accolto: `apt-get install ./…deb` |
| 12 | Low | Firma con la Tauri CLI di npm mai provata; manca `TAURI_SIGNING_PRIVATE_KEY_PATH` | Accolto: firma di prova con chiave usa-e-getta |
| 13 | Low | Smart App Control non provato nella VM | Accolto: fonte Microsoft nel piano; la frase resta (è in `RELEASE.md` della #17) |
