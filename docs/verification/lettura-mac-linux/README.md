# Lettura statica dei pacchetti Mac su Linux

La lettura controlla i byte della release, individua le app e legge identità, architetture e forma di installazione senza avviare gli eseguibili. Il profilo utente indica la destinazione della ricetta di copia. Il comportamento al primo avvio, gli entitlement, la firma e la notarizzazione richiedono i controlli macOS. Una ricevuta Linux conforme ha `structural_pass: true`, `rule: fuori` e i campi firma e team nulli. Il catalogo attuale richiede un team verificato prima di offrire «Installa».

Su Ubuntu 24.04 servono `curl`, `7zip`, `libarchive-tools`, `llvm-18` e `bubblewrap`. La sandbox applica percorsi di sola lettura salvo l'area di estrazione, senza rete. I DMG sono letti senza mount. Il supporto pkg copre XAR con Payload leggibile da libarchive. Il lettore analizza destinazioni e script senza usarli.

```bash
mkdir -p target/lettura-mac-linux
python3 tools/lettura_statica_mac_confronta.py \
  --elenco target/lettura-mac-linux/air.json
systemd-run --user --scope -p MemoryMax=4G python3 tools/lettura_statica_mac_linux.py \
  target/lettura-mac-linux/air.json target/lettura-mac-linux/air-esiti.json \
  --work target/lettura-mac-linux
python3 tools/lettura_statica_mac_confronta.py \
  --esiti target/lettura-mac-linux/air-esiti.json > target/lettura-mac-linux/confronto.json
```

Per ripetere la misura della coda, si usa il referto della #581 già prodotto su AX42. Le chiavi numeriche preservano ogni riga anche in presenza di identificativi ripetuti.

```bash
jq '.lettura_mac + .candidati.lettura_mac | to_entries |
  map(.value + {key: (.key|tostring)}) | sort_by(.bytes)' \
  "$REFERTO_581" > target/lettura-mac-linux/coda.json
systemd-run --user --scope -p MemoryMax=4G python3 tools/lettura_statica_mac_linux.py \
  target/lettura-mac-linux/coda.json target/lettura-mac-linux/coda-esiti.json \
  --work target/lettura-mac-linux
```

## Misura su AX42

Il [confronto Air](confronto-air.json) elenca i campi discordanti o assenti per pacchetto. Il campione comprende i 75 asset più piccoli con ricevuta Air compatibile nel repository, deduplicati per URL e SHA-256. Sono stati verificati i byte di 74 asset. FileZilla ha restituito byte incompatibili con la ricevuta Air.

Per **73 su 74** coincidono i campi strutturali disponibili sull'Air. Per NetBird, Linux elenca anche il contenitore ZIP `__MACOSX` e due file AppleDouble. Per **11 su 74** coincidono tutti i campi di esito confrontati, con messaggi di errore di `lipo` normalizzati. Gli altri referti Air includono risultati assenti su Linux, fra cui esito Gatekeeper, firma, permessi, framework Qt e import delle preferenze. La verifica della parità completa su 50 pacchetti resta aperta.

Il [confronto con il referto dello standard](confronto-standard.json) identifica 24 asset per nome e SHA-256 nel campione già verificato. Sei ricevute coincidono nei campi di esito. Le differenze riga per riga si rigenerano con `lettura_statica_mac_confronta.py --standard --esiti` e lo stesso file di esiti Linux usato sopra.

## Coda della #581

Tutti i **397** SHA-256 sono stati riconfermati su AX42, per **40.999.412.289 byte** complessivi.

| Provenienza | Asset verificati | Struttura conforme |
| --- | ---: | ---: |
| Schede esistenti | 52 | 51 |
| Candidati fuori catalogo | 345 | 290 |
| Totale | **397** | **341** |

Nessuna nuova offerta «Installa» è stata attivata. Il [riepilogo della coda](coda-581.json) riporta i motivi degli altri 56 esiti. Sono stati riletti con il lettore finale i 28 DMG rifiutati da 7-Zip, ancora non estraibili. Il diagnostico di 7-Zip 23.01 indicava 20 compressioni non supportate, cinque problemi con collegamenti e tre altri errori. Un ulteriore DMG aveva un plist UDIF indisponibile. I pacchetti e le estrazioni temporanee sono stati rimossi al termine di ogni lettura.
