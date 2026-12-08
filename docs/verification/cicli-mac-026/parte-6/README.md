# Cicli Mac0.26, parte6: ricerca delle coppie

Mainb1447756 contiene la #420, Mac183/Linux351/Windows115. Il MAIN assegna le142 schede ARM con primo filtro bloccante e seconda release non cercata. [Input congelato](input-142.json), ricavato dal censimento parte5;130fonti GitHub e12distribuzioni esterne. Nessun nuovo ciclo o qualifica in questa fase.

`tools/coppie_mac.py` legge le release ufficiali tramite `gh api` (autorizzazione esplicita per questo lotto) e, se serve, le pagine del distributore ufficiale. Richieste sequenziali/cache su disco, massimo3pagineGitHub da100release per repository, budget massimo400richiesteAPI per esecuzione (CLI permette fino500),8pagineHTML per scheda,25s per pagina,8MiB per risposta. Nessun polling, stop senza retry a403/429/rate-limitAPI; cache riusata. Non legge token, non scarica o lancia binari, rifiuta MIME nonHTML e URL con credenziali/firme temporanee; nessun sorgente dell’app letto.

Solo release esplicitamente non draft/non prerelease; tag/nomi beta/rc/nightly/dev esclusi. Solo DMG/ZIP con architettura arm64/aarch64/AppleSilicon/universal dichiarata nel nome e contesto Mac, nientePKG,Intel-only,simboli/debug/sorgenti o pacchetti Windows/Linux. Le varianti della stessa versione non fanno una coppia. Nelle pagineHTML la versione è estratta dal nome del file; release non individuabili così restano non trovate, senza inventarle. Ordine GitHub per data pubblicazione entro il budget letto, ordine numerico per fileHTML: non si dichiara di avere esaurito ogni archivio storico.

La tabella conserva il **primo motivo reale del filtro precedente**, raggruppato in firma/sandbox/TCC/installatore/altro. L’etichetta generica TCC/AppleEvents/AppSandbox viene precisata con i metadati dei permessi nella ricevuta già raccolta. Byte/SHA restano vuoti se non pubblicati nell’API: non vengono dedotti da un nome o inventati. Una coppia trovata è **candidata**, non prova di installabilità: serve ancora il filtro Air attuale per entrambe le versioni prima di qualunque apertura. Non aggira firma,notarizzazione,permessi,AppSandbox o guardia ricorsiva.

Comando riproducibile dalla radice del worktree (solo metadati):

```bash
python3 tools/coppie_mac.py --cache .prova/parte-6/http --out docs/verification/cicli-mac-026/parte-6
```

Il JSON `complete` indica che tutte142le schede sono state elaborate, non che ogni fonte abbia risposto o che la ricerca di tutte le release sia esaustiva: errori e budget esauriti sono per-riga. Il TSV elenca tutte le schede, comprese quelle senza coppia, e conserva byte/SHA quando pubblicati. Nessun file qualifiche/versioni modificato. Conteggio da comunicare al MAIN prima di avviare cicli.

Fonti del contratto API: [release GitHub](https://docs.github.com/en/rest/releases/releases), [richieste seriali/cache/limiti](https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api). Test con soli metadati/HTML sintetici nostri, senza codice o asset di prodotti terzi.
