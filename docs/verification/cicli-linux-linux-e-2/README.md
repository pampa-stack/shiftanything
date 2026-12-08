# Cicli Linux — linux-e parte 2 (9 dicembre 2026)

Candidate Linux con id da «a» a «m» mai verificate, con due versioni ufficiali che il launcher può installare dopo questo
lavoro. **Verificate: 2** (Linux x64: da 341 a 343).

| App | Pacchetto | Versioni (ricevute) | Esito |
|---|---|---|---|
| Certimate | `.zip` piatto con il programma `certimate` | v0.4.38 → v0.4.39 | ciclo completo: [certimate/](certimate/) |
| Duplicati | `.zip` «cli» con `duplicati-server` | 2.4.1.1 → 2.4.1.2 | ciclo completo: [duplicati/](duplicati/) |

Che cosa è nuovo nel codice: le ricette possono ora avere un archivio `.zip` (`archive_tree::unpack_zip`, riconosciuto
dai primi byte come il gzip), con le stesse regole dei tar (solo file e cartelle, nessun collegamento, nessun nome
fuori dalla cartella o con `\`, nessun percorso doppio, limiti di voci e di byte contati su ciò che si legge davvero,
setuid tolto). Duplicati, che ha le versioni con quattro numeri, ha la versione letta anche dai record del launcher e le
ricevute accettano il suo quarto numero.

Ogni ciclo gira nel mio ospite QEMU/KVM Ubuntu 24.04 con la sonda costruita dallo strumento (`ciclo-servizio.sh`) dal
commit scritto nella riga `BUILT-FROM` di `lifecycle.log`, insieme allo SHA-256 del binario. Per ognuna: `ss` vede
l'ascolto solo su loopback (`listen-*.txt`; Duplicati ascolta anche su `::1`, che è sempre loopback), nessuna voce di
menu, il servizio è fermo alla chiusura del launcher e prima della rimozione, `--listen 0.0.0.0:…` è rifiutato, i dati
dell'utente hanno lo stesso SHA-256 dopo l'aggiornamento e dopo la rimozione.

Duplicati scrive anche fuori dalla sua cartella (le chiavi di protezione dei dati di ASP.NET, in `~/.aspnet`, del
profilo di prova); il suo avvio stampa nel log del servizio un link di accesso a scadenza breve: il log sta nella cartella
di cache dell'utente e non è stato copiato nei referti.

## Le altre candidate a–m, e perché non sono state fatte

Motivi dalla documentazione di ciascuna app e dalle pagine delle release; non sono stati provati in un ciclo.

| App | Motivo |
|---|---|
| AdGuard Home, Casdoor, Listmonk, Docmost, Fleet, Arkime | chiedono l'amministratore, un database (MySQL/PostgreSQL), Redis o Elasticsearch: non partono da sole sulla porta. Vedi `../cicli-linux-linux-e/non-verificate/README.md` |
| Authelia | il `tar.gz` è un solo programma ma non parte senza un file di configurazione con segreti che il launcher non può scrivere per l'utente |
| Etherpad, Euro Office, Grafana, Calibre-Web | solo pacchetti `.deb`/`.rpm` (installano come amministratore e avviano un servizio di sistema) |
| GUI.for.SingBox | `.zip` di un programma con finestra (webkit): il ciclo con finestra non è stato fatto |
| AmneziaVPN | installatore `.run` con privilegi e rete: il launcher non lo installa |
| Firmware (GNOME) | Flatpak con revisione storica: serve un banco nuovo, non fatto |
| EasyTier, DeepTutor, Meetily, Everywhere, Input Remapper, GitHub Desktop | già escluse: [censimento](../cicli-linux-linux-e/README.md) |

## Sul commit dei cicli

`BUILT-FROM` dice `78fb1c05`. Rispetto alla punta della PR cambia solo il codice dei test di `archive_tree.rs` (un alias di
tipo chiesto da clippy), più i dati del manifesto e i documenti: nessuna riga di codice di produzione.
