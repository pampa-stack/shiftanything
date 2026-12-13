# Lettura statica dei pacchetti Mac su Linux

La lettura controlla il digest e la dimensione dell'asset, individua le app e legge identità, architetture e forma di installazione senza avviare gli eseguibili. Il profilo utente indica la destinazione della ricetta di copia. Il lettore risale da `LC_CODE_SIGNATURE` al blob CMS e chiede a OpenSSL di verificare il collegamento al CodeDirectory e individuare il certificato che ha firmato. Registra il Team ID quando l'OU del firmatario Developer ID Application coincide con il Team ID del CodeDirectory su tutte le architetture del binario. Il launcher applica su macOS i controlli di firma, catena Apple, Gatekeeper e notarizzazione al momento di installare.

Il lettore segue la documentazione pubblica del formato Mach-O e di OpenSSL. [Mach-O File Format Reference, 2009, mach_header e fat_header](https://leopard-adc.pepas.com/documentation/DeveloperTools/Conceptual/MachORuntime/Reference/reference.html), [Apple TN3126, Code signature storage](https://developer.apple.com/documentation/technotes/tn3126-inside-code-signing-hashes), [OpenSSL 3.0, cms](https://docs.openssl.org/3.0/man1/openssl-cms/).

Su Ubuntu 24.04 servono `curl`, `7zip`, `libarchive-tools`, `llvm-18`, `bubblewrap` e `openssl`. La sandbox applica percorsi di sola lettura salvo l'area di estrazione, senza rete. I DMG sono letti senza mount. Il supporto pkg copre XAR con Payload leggibile da libarchive. Il lettore analizza destinazioni e script senza usarli.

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

## Ricette confrontate con l'Air

`lettura_statica_mac_confronta.py --recipe-only` seleziona le ricevute Air con i sette dati richiesti per la ricetta: identificatore del bundle, nome dell'eseguibile, insieme delle architetture, archivi annidati, numero di app, scope e Team ID. La copia di un singolo bundle alla radice dell'archivio documenta lo scope utente. Il Team ID Air viene da `codesign`. Un confronto conta solo se Linux ha riverificato i byte e tutti e sette i dati coincidono.

AX42 ha letto 70 dei 75 asset con ricevuta completa, con 66 digest riconfermati e **52 coincidenze complete**. Dopo il superamento della soglia il giro è passato alla coda #581, con cinque immagini grandi ancora prive di referto. Il [referto CMS](confronto-cms.json) conserva i valori Air e Linux per asset.

Le ricevute Air contengono anche i risultati di `codesign --verify`, di Gatekeeper e della notarizzazione, i permessi ed entitlement TCC/AppleEvents/App Sandbox, la rilevazione di Qt, gli import e le destinazioni delle preferenze e gli strumenti di estrazione utilizzati sull'Air. I risultati di fiducia dipendono da macOS e si ricontrollano all'installazione. Permessi, framework, sonde sulle preferenze e aggiornatori descrivono il comportamento dell'app o controlli ulteriori dell'Air. Gli estrattori descrivono l'ambiente di misura. La ricetta di copia usa i sette dati strutturali.

Per rigenerare il confronto passa `--recipe-only` sia nella preparazione dell'elenco sia nel confronto. Per rigenerare il catalogo dalla coda Homebrew misurata:

```bash
python3 tools/catalogo_mac_linux.py \
  --measured "$CODA_581_CONFORME" --receipts "$ESITI_LINUX" \
  --casks "$DATI_583/homebrew-raw.json" --release-snapshot "$DATI_583/final-cache" \
  --bundles "$BUNDLE_COMPILATI" --licenses target/lettura-mac-linux/licenze.json \
  --baseline "$BASE_CATALOGO" --out target/lettura-mac-linux/generato
```

`CODA_581_CONFORME` contiene la data della misura e le righe della coda #581 con struttura conforme e provenienza `schede` o `candidati`. `BUNDLE_COMPILATI` è il risultato di `cargo run -p artcraft-launcher-core --example auto_check -- bundles` sulla base del catalogo. Il generatore riusa la misura #581 e i metadati #583, abbina la lettura a URL, nome, digest e lunghezza e controlla i conflitti di identità. Per le nuove schede verifica la licenza al tag e sceglie le descrizioni bilingui dalla tassonomia #579 o dalla [redazione per questo lotto](../../../tools/catalogo_mac_linux.tsv), legata al digest del sommario Homebrew. I sommari hanno [attribuzione BSD-2-Clause](../schede-da-script-579/LICENSE.homebrew-cask). Scrive i due dati incorporati e un referto con l'esito di ciascun asset.

## Esito della coda con Team ID

La rilettura CMS ha riconfermato struttura, digest e Team ID per tutti i **341 asset** conformi della #581, per **36.596.501.021 byte**. I pacchetti e le estrazioni sono stati rimossi a fine lettura.

| Origine nella #581 | Letti con Team ID | Nuove offerte |
| --- | ---: | ---: |
| Schede esistenti | 51 | 50 |
| Candidati | 290 | 276 |
| Totale | **341** | **326** |

Dei 276 candidati ammessi, 109 hanno già una scheda nella base aggiornata e 167 entrano nel catalogo. In totale si attivano 159 offerte su schede già presenti e 167 su schede nuove. `install_key_counts` su macOS Apple Silicon passa da **240 a 566**.

Il [referto del catalogo](catalogo-cms.json) conserva anche i 15 esiti esclusi. Sette identità erano già riservate, sette versioni interne differivano dalla release e l'identificatore del bundle di KCC conteneva spazi, che il launcher esclude. Si può usare il referto come `CODA_581_CONFORME` per rigenerare il dato sulla stessa base.

## Misura storica su AX42 prima del Team ID

Il [confronto Air](confronto-air.json) elenca i campi discordanti o assenti per pacchetto. Il campione comprende i 75 asset più piccoli con ricevuta Air compatibile nel repository, deduplicati per URL e SHA-256. Sono stati verificati i byte di 74 asset. FileZilla ha restituito byte incompatibili con la ricevuta Air.

Per **73 su 74** coincidono i campi strutturali disponibili sull'Air. Per NetBird, Linux elenca anche il contenitore ZIP `__MACOSX` e due file AppleDouble. Per **11 su 74** coincidono tutti i campi di esito confrontati, con messaggi di errore di `lipo` normalizzati. Gli altri referti Air includono risultati assenti su Linux, fra cui esito Gatekeeper, firma, permessi, framework Qt e import delle preferenze. La misura storica di 11 esiti completi includeva anche i risultati specifici dell'Air.

Il [confronto con il referto dello standard](confronto-standard.json) identifica 24 asset per nome e SHA-256 nel campione già verificato. Sei ricevute coincidono nei campi di esito. Le differenze riga per riga si rigenerano con `lettura_statica_mac_confronta.py --standard --esiti` e lo stesso file di esiti Linux usato sopra.

## Coda della #581

Tutti i **397** SHA-256 sono stati riconfermati su AX42, per **40.999.412.289 byte** complessivi.

| Provenienza | Asset verificati | Struttura conforme |
| --- | ---: | ---: |
| Schede esistenti | 52 | 51 |
| Candidati fuori catalogo | 345 | 290 |
| Totale | **397** | **341** |

La misura storica precede l'attivazione delle offerte «Installa» da referto Linux. Il [riepilogo della coda](coda-581.json) riporta i motivi degli altri 56 esiti. Sono stati riletti con il lettore finale i 28 DMG rifiutati da 7-Zip, ancora non estraibili. Il diagnostico di 7-Zip 23.01 indicava 20 compressioni non supportate, cinque problemi con collegamenti e tre altri errori. Un ulteriore DMG aveva un plist UDIF indisponibile. I pacchetti e le estrazioni temporanee sono stati rimossi al termine di ogni lettura.
