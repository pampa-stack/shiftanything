# Cicli Mac 0.26, parte 6: ricerca delle coppie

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

## Risultato, 8 dicembre 2026 alle 20:48 UTC

**142 schede elaborate, 64 coppie candidate, 0 nuove qualifiche.** [Riepilogo per filtro](coppie.md), [tabella completa](coppie.tsv), [fonti e ricevute pubblicate](coppie.json).
Primo filtro precedente delle coppie: firma 38, sandbox 0, TCC 9, installatore 0, altro 17. Sulle 142 schede i gruppi contano rispettivamente 65, 8, 21, 8 e 40.

La prima ricerca ha usato 156 chiamate API. Ricalcolo completo dalla cache con `--offline`: 0 nuove richieste; cache assente ferma il comando. Conservati byte pubblicati per 124 pacchetti su 128 e SHA256 per 119; gli altri restano ignoti. Per 26 schede una o più fonti hanno dato errore: i dettagli restano per riga. Le 78 schede senza coppia individuata non sono dichiarate prive di una seconda versione. Il conteggio è stato comunicato al MAIN prima di qualunque ciclo; nessun binario scaricato o aperto durante la ricerca.

La #442 corregge il raggruppamento: “Developer ID notarizzato; App Sandbox, container personale” conta come sandbox, mentre “nessun Developer ID; AppleEvents” mantiene firma come primo blocco. Test ROSSO prima del fix, 13 test dello strumento verdi dopo sull’Air; suite Python degli strumenti: 84 verdi. Fmt, clippy e core reali sull’Air: 474 unit e 2 integrazioni verdi, 1 ignored storico. [Ricevuta dei controlli](checks.txt). PR dello strumento separata dalle future qualifiche app.

## Filtro statico successivo

Dopo il conteggio, MAIN ha autorizzato il filtro Air su entrambe le versioni delle 64 coppie. [Avanzamento e ricevute](preflight.md), dichiarato parziale finché non termina. Runner `static-pairs.py`: prima le firme già escluse, poi altro e TCC; una versione alla volta, nessuna apertura, gate CG/AX tra pacchetti e stop su finestra di sistema. Riuso del filtro parte4 con Qt ammesso soltanto alla strada A; permessi e sandbox restano bloccanti. Confronto delle ricevute pubblicate prima di accettare un PASS, cancellazione del solo workdir iscritto nel piano dopo smontaggio. I cicli potranno cominciare solo dopo tutto il filtro e soltanto per coppie con due PASS.

### Ripetizione mirata per GUI.for.SingBox (#451)

Su VPS1 sono state rilette le due `Info.plist` direttamente dagli ZIP ufficiali. I digest SHA-256 e le dimensioni coincidono con quelli pubblicati e con le ricevute originali. Entrambe le plist sono lunghe 1.085 byte ed entrambi i campi di versione del bundle riportano `1.0.0`. La versione provata (`tested_version`) deriva dal tag ufficiale (`tested_version_source`) del pacchetto con digest verificato.

| Ricevuta originale | Byte dello ZIP | Tag ufficiale | Versione provata |
|---|---:|---|---|
| [Precedente](static-receipts/gui-for-singbox-previous.json) | 5.491.696 | `v1.28.1` | `1.28.1` |
| [Attuale](static-receipts/gui-for-singbox-current.json) | 5.568.133 | `v1.29.0` | `1.29.0` |

Dalla radice del checkout `shift-025` sull’Air autorizzato, ripetere il filtro nativo per i soli due pacchetti.

```sh
python3 docs/verification/cicli-mac-026/parte-6/static-pairs.py --app gui-for-singbox
```

Le nuove ricevute e il riepilogo vengono scritti in `.prova/parte-6/static-gui-for-singbox/`. L’esito nativo di architettura, firma, Gatekeeper e dei successivi controlli applicabili è ancora da misurare.

## Filtro completo

Il filtro è terminato: **128 pacchetti, una coppia con due PASS: Frpc-Desktop 2.1.0→2.1.1**. Le altre 63 coppie restano escluse per gli asset selezionati; nessuna delle 17 coppie “altro” o delle 9 TCC ha due PASS. [Tutte le ricevute](preflight.md). Nessuna app aperta e nessuna qualifica aggiunta in questa PR. Gate finale CG/AX passato, preferenze portachiavi invariate dallo snapshot statico, workdir vuoti. MAIN dispone il solo ciclo Frpc in PR separata, poi stop; la #441 verrà segnata pronta dopo quel ciclo. Main674c3801 unita: Mac183/Linux351/Windows124, crescita Windows proveniente da main.

[Cosa manca ai gruppi esclusi](gruppi-da-sbloccare.md): 12/18/8 pacchetti corrispondono a 6/9/4 schede, con 0 qualifiche garantite. Limite componente Vikunja/veans tracciato nella [#447](https://github.com/pampa-stack/shiftanything/issues/447); le 64 coppie sono candidate di pacchetti, non prova dell’identità di 64 app. Il solo ciclo Frpc è nella PR separata [#446](https://github.com/pampa-stack/shiftanything/pull/446).

Il solo ciclo Frpc è ora concluso con esito PASS nella #446: Mac184 in quella PR, mentre questa conserva0 qualifiche nuove. Suite completa e pulizia nella relativa ricevuta checks.txt. Dopo lo STOP MAIN3d50 nessun’altra app o filtro avviato; scratch Air parte6/frpc e target Rust propri rimossi dopo archivio privato e verifica finale CG/AX.
