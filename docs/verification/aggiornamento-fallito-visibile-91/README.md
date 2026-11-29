# Prova dal vivo: il controllo aggiornamenti fallito si vede (#91)

29 nov 2026, VPS2, app Tauri **non isolata** in debug, costruita con l'indirizzo vero degli aggiornamenti
(`https://github.com/pampa-stack/shiftanything/releases/latest/download/latest.json`, la 0.22.0 è l'ultima) e
con `SHIFT_UPDATE_CHECK_PROOF=1` (solo build di debug: salta il controllo «installata come pacchetto», l'installazione resta rifiutata).
Xvfb 1440×900, HOME usa e getta, dentro `bwrap`: **rete staccata** = nessuna interfaccia di rete (certificati e
resolver presenti, come su un computer con la rete caduta); **rete attiva** = `--share-net`. Una cartella nuova per ogni prova.
Script in `prova-dal-vivo/`. Le catture intere sono lette una per una; `barra-*.png` è il ritaglio della barra in basso (ingrandito 2×).

| Caso | Barra in basso (letta) | `launcher_update` nello snapshot per agenti |
|---|---|---|
| IT, rete staccata (`it-rete-staccata.png`) | «Controllo aggiornamenti non riuscito · rete non raggiungibile» | `status: error`, `last_check: {outcome: failed, reason: network}` |
| IT, rete attiva (`it-rete-attiva.png`) | «Aggiornamenti controllati · nessuna novità» | `status: idle`, `last_check: {outcome: up_to_date}` |
| EN, rete staccata (`en-rete-staccata.png`) | «Update check failed · network unreachable» | come sopra |
| EN, rete attiva (`en-rete-attiva.png`) | «Checked for updates · nothing new» | come sopra |

La riga sta accanto a quella dell'elenco verificato (che dice «incorporato nell'app (rete non raggiungibile)» senza rete e
«scaricato ora» con la rete) e non nasconde né l'una né il marchio Promptica. La fascia in alto non compare in nessuno dei 4 casi
(non c'è nessuna novità da installare). L'ora del controllo sta nel `title` della riga, non nel testo.

## Agenti

`prova-dal-vivo/mcp-get-inventory.txt`: con l'app in esecuzione e senza rete, il vero server MCP (`mcp_catalogo.py`, `mcp==1.30.0`) risponde a
`get_inventory` con `stale: false` e `launcher_update.last_check = {outcome: failed, reason: network}`. `/v1/inventory` è provato dal
test `an_agent_reading_the_inventory_sees_that_the_launcher_update_check_failed` (stesso snapshot).

## Trovato dalla prova e corretto

Al primo giro il sandbox non aveva i certificati: il controllo dava «GitHub non risponde» (errore di costruzione del client, non di rete; quel testo oggi si chiama «risposta di GitHub non valida», perché GitHub ha risposto anche con un 404).
Ora un client che non si costruisce è `other` (nessun motivo mostrato) e il test `a_failed_check_is_told_by_why_from_the_errors_the_plugin_really_gives`
lo copre; con la vecchia regola quel test fallisce (`left: "server", right: "other"`).

## Cosa non è provato qui

- I motivi `server` (GitHub risponde male) e `release` (firma mancante, indirizzo del pacchetto non fidato) sono provati dai test con errori veri
  del client, non dal vivo.
- Windows e macOS: stesso codice, non rifatto sul Mac né sulla VM Windows.
