# Revisione finale

Fatta da una sessione Claude nuova, in sola lettura, modello **Claude Opus 5.5**, sul diff del ramo al commit `ddf132fc` (spec, piano, critica, script, risultati). Diversa dalla sessione della critica del piano. Le ho dato il compito e i file, non le mie conclusioni, e le ho detto di non fidarsi della tabella di `critica.md`. 14 punti. Ogni punto l'ho controllato prima di accettarlo; molti li ho verificati con una prova nuova, che sta in `prova/risultati/`.

## Cosa ne ho fatto

| # | Gravità | Punto | Esito |
|---|---|---|---|
| 1 | Alta | Su Windows la guardia di rete non vede le connessioni asincrone (il loop di base è Proactor e connette con `ConnectEx`); sottoprocessi, UDP e giunzioni non sono fra i limiti | **Accettato nel ragionamento, non provato**: non ho Windows. La frase «rete chiusa» vale per Linux e macOS; la guardia forza il loop a selettore su Windows (`WindowsSelectorEventLoopPolicy`) e la spec dice «non provato su Windows». Aggiunti ai limiti i sottoprocessi, l'UDP e le giunzioni NTFS (`os.path.isjunction` nel controllo dei link). |
| 2 | Alta | Il motore cerca la rete per il vocabolario di `tiktoken`; la prova 3 è passata per una cache già piena | **Accettato, ed è peggio di come lo descriveva.** `import adalflow` carica il vocabolario all'avvio: con la guardia e la cache vuota il motore **non parte** (`risultati/avvio-a-cache-vuota.log`). Con il file in `TIKTOKEN_CACHE_DIR` carica senza rete (`risultati/tiktoken-offline.txt`). Nuovo rischio 16, e la prova 3 è dichiarata «non a cache vuota». Resta aperta la licenza del file. |
| 3 | Alta | Due script aprono API che leggono file, senza chiave, su una macchina con IP pubblico | **Accettato.** `upstream_esposto.sh` aveva avviato il motore su `0.0.0.0:18002` per una decina di secondi: ho controllato il registro di uvicorn, **l'unico cliente è stato `127.0.0.1`** (6 richieste mie), ma non posso dire che la porta fosse raggiungibile da fuori né il contrario. Ora lo script avvia lo stesso codice su `127.0.0.1` e mostra `0.0.0.0` dal codice (`grep`); il README e la testata di `avvia_motore.sh` avvertono che `on` è senza chiave. Non fatto: `env -i` per `on` (la guardia già ripulisce l'ambiente; `on` è solo per la prova 2). |
| 4 | Media | I test non provano il ramo `connect`; «ogni controllo ha un test» è falso; WebSocket con un messaggio ASGI non valido; `mutazioni.py` conta anche i crash | **Accettato.** Test aggiunti per `connect` su un indirizzo numerico, `--ollama-host`, lunghezza della chiave, file speciali, tetto di 100.000 voci, `NO_PROXY`/ambiente, scadenza degli IP, percorsi POST con suffisso, `owner` e `repo`. I WebSocket si chiudono con `websocket.close`. `mutazioni.py` ora richiede un test che fallisce e ne scrive il nome: 25 mutazioni, 0 non notate (`risultati/mutazioni.txt`). |
| 5 | Media | Scorciatoie nella guardia (POST per prefisso, IP senza scadenza, `commonpath` su Windows, `owner`/`repo` non validati, embedder non imposto) | **Accettato.** Corretti tutti: POST a percorso esatto con corpo sempre controllato, scadenza di 5 minuti, `ValueError` → 400, `owner` e `repo` validati, `DEEPWIKI_EMBEDDER_TYPE=ollama` imposto e le `DEEPWIKI_*` dell'utente tolte (`--config-dir` rimette quella nostra). La porta degli IP ammessi resta non controllata, scritto. |
| 6 | Media | Numeri con unità sbagliate o senza evidenza; «7 volte» non isolato | **Accettato; «7 volte» ritirato.** 5.335 MiB sono 5,2 GiB; Ollama 1,54 GiB compresso; 214 issue (291 contava anche le PR); valori coerenti. Le misure mancanti ora esistono: `prova/misura_ollama.py`, stesso prompt: 8 thread 66 / 5,4 token/s, 2 thread 82 / 9,8 (fino a 1,8× in scrittura); prompt da 3.813 a 13.462 token con 2 thread: lettura 94 → 38 e scrittura 12,3 → 3,4 (3,6× più lenta); contesto 8.192 → 32.000 raddoppia la memoria (2,3 → 4,9 GiB). La lunghezza del prompt pesa più dei thread. I tempi di scaricamento dei modelli restano letti a terminale, non in un file: lo dice la spec. |
| 7 | Media | «Provato dal vivo» dice più di quanto c'è (guardia vecchia, nessun link simbolico, nessun tentativo asincrono dal vivo, `git` solo con le domande, `engine.log` con nomi di sessione) | **Accettato.** Rifatte le 19 richieste dal vivo con la guardia committata, link simbolico e WebSocket inclusi (`risultati/guardia-dal-vivo.txt`, script `guardia_dal_vivo.sh`); prova 5 con la guardia committata. «Dentro uvicorn» è un'app finta e la spec lo dice; il tentativo di uscita **del motore vero** è quello di `tiktoken` all'avvio (sincrono, non asincrono). `git`: detto «provato con le domande, letto nel codice per `/wiki/tasks`». Il log è committato ripulito dei due nomi di variabili di sessione dell'agente. La prova 3 non si può rifare con la guardia di allora: detto. |
| 8 | Media | Tempo della strada «domanda» e qualità | **Accettato.** Stima per EE: circa 16 minuti per 22 file (9 domande + indicizzazione), contro 41 della wiki. Giudizio attenuato: la risposta tecnica ha anche imprecisioni (`color_scheme` è anche un metodo, «modulo `terminal_size`» è una libreria) e quella per chi non programma cambia da una prova all'altra. |
| 9 | Media | I dati non stanno in una `home/` con un AppImage; Windows senza `SYSTEMROOT`/`TEMP`; indice per versione richiede una patch | **Accettato.** I dati stanno in una cartella scelta da EE, per versione (`HOME`/`APPDATA` all'avvio), non nel percorso di `remove_tree`; `SYSTEMROOT` e `TEMP` nell'ambiente di Windows; `TIKTOKEN_CACHE_DIR` e `OLLAMA_HOST` imposti dalla guardia. Nessuna patch: la cartella cambia con la versione. |
| 10 | Media | Il pacchetto poggia su ipotesi non provate (AppImage senza finestra, file Windows contati da ruote Linux, `langid`, `remote_host`, organizzazione del repo, firma dei DMG) | **Accettato in gran parte.** Scritte come non provate, con la prova che le deciderebbe; `langid` richiede una ruota nostra; l'organizzazione è nella decisione per Pampa. Sulla frase «nessuna immagine fatta sui Mac nel repo»: la leggo come divieto di mettere nel repo pacchetti, dischi o catture fatti sui Mac; il piano lo scrive. La firma da Linux (`rcodesign`) è indicata come strada **non verificata**. |
| 11 | Media | Licenze: elenco solo Linux, «BSD License» generico mappato a BSD-3, librerie CUDA, `libquadmath` eseguita | **Accettato.** `licenze_pacchetti.py` ora segna il «BSD» generico come da verificare (13 pacchetti); il limite «solo ruote Linux» è scritto; la nota su CUDA è una nota di licenza; scritto che la prova ha eseguito `libquadmath` sul solo computer di prova. |
| 12 | Bassa | IP pubblico in `test-guardia.txt`, cartelle temporanee, socket sull'interfaccia pubblica, proxy | **Accettato.** L'IP non compare più (i test chiudono i socket: niente `ResourceWarning`); i test tolgono le cartelle temporanee (le 695 rimaste sono cancellate); i client usano `ProxyHandler({})`. Resta: i test legano per un attimo un socket sull'indirizzo non loopback della macchina (serve a provare `connect`); lo dice la testata del file. |
| 13 | Bassa | README e comandi non corrispondono agli script | **Accettato.** Corretti, compresa la nota che la prova 1 si riproduce togliendo il nome `:latest` dallo script, e «22 pacchetti con ruote, `langid` solo sorgente». |
| 14 | Media | La tabella di `critica.md` dice «Accettato» per cose non fatte | **Accettato.** Righe 1, 2, 3, 12, 15 e 17 corrette; la bozza letta dal primo revisore è descritta com'era (non committata). |

Il punto che ha cambiato di più il lavoro è il 2: la guardia ha reso visibile un'uscita di rete del motore che senza guardia nessuno avrebbe notato, perché avviene una volta sola, al primo avvio.

## Testo della revisione, com'è

**Giudizio.** La lettura di upstream e del launcher regge: ho ricontrollato una ventina di righe citate e sono giuste. La promessa centrale invece non regge com'è scritta: «rete chiusa con `loop="asyncio"`» vale solo su Linux e macOS, e «il motore non ha bisogno di rete» è smentito da un file che il motore ha scaricato durante la prova 1. Diversi numeri hanno unità sbagliate o non hanno evidenza in `risultati/`. Servono correzioni mirate, non una riscrittura.

Ho eseguito solo `python3 -I specs/explaincraft/prova/test_guardia.py`: 21 test, OK, 1 saltato (uvicorn). Ho fatto solo letture; il test ha aggiunto le sue cartelle temporanee in `/tmp` (punto 12).

1. **Alta. Su Windows la guardia di rete non vede le connessioni asincrone.**
   - Evidenza: uvicorn 0.52.1 con `loop="asyncio"` e senza sottoprocessi sceglie `ProactorEventLoop` (`venv/.../uvicorn/loops/asyncio.py:9-10`). Lì `sock_connect` passa da `_overlapped.ConnectEx` (`/usr/lib/python3.12/asyncio/windows_events.py:576-596`, `proactor_events.py:726-727`) e non genera l'evento `socket.connect`.
   - I nomi restano bloccati da `getaddrinfo`, ma asyncio salta la risoluzione per gli IP letterali (`_ipaddr_info`), quindi una connessione a un IP passa.
   - Non sono scritti fra i limiti: i sottoprocessi (`api/services/wiki/structure.py:58` lancia `git`), l'UDP con `sendto` e le giunzioni NTFS, che `tree_has_links` non vede come link.
   - Cosa cambierei: limitare la frase a Linux e macOS, forzare `SelectorEventLoop` su Windows o chiudere la rete a livello del sistema operativo, aggiungere questi limiti a spec:144 e provarlo su Windows.

2. **Alta. Il motore cerca la rete per `tiktoken` e la prova 3 è passata solo grazie a una cache già piena.**
   - Evidenza: `/tmp/data-gym-cache/9b5ad71b2ce5302211f9c61530b329a4922fc6a4` è stato creato alle 16:10, durante la prova 1 senza guardia. È il `cl100k_base` scaricato da `openaipublic.blob.core.windows.net`.
   - `api/rag/pipeline.py:52-70` lo usa anche con Ollama e, se fallisce, ripiega su `len(text)//4`.
   - Su un computer nuovo, quindi, il motore prova a uscire: la guardia blocca e i conteggi dei token diventano approssimati.
   - Contraddice spec:85 (riga «Rete») e spec:153 («non ha bisogno di rete»). Il README («si toglie tutta `$P`») lascia anche un file fuori dalla cartella della prova.
   - Cosa cambierei: mettere l'encoding nel pacchetto con `TIKTOKEN_CACHE_DIR`, aggiungere la variabile all'ambiente del piano C3 e rifare la prova a cache vuota.

3. **Alta (per chi rifà le prove). Due script aprono API che leggono file, senza chiave.**
   - `upstream_esposto.sh:107-109` avvia `python -m api.main` su `0.0.0.0:18002` senza chiave, su una macchina con IP pubblico (`<indirizzo pubblico della macchina>`, in `test-guardia.txt:15`).
   - Per una decina di secondi chiunque da Internet può elencare e leggere file con `/local_repo/structure` e `/codemap/file`, e usare le chiavi dell'ambiente, che non viene ripulito. L'intestazione «Non invia niente fuori» inganna.
   - `avvia_motore.sh on` resta 40 minuti su `127.0.0.1` con CORS `*` e senza chiave, su una macchina condivisa con «altre sessioni» (`condizioni.txt:4`).
   - Cosa cambierei: `unshare -n` o una regola di firewall, ambiente vuoto (`env -i`) e un avviso nel README.

4. **Media. I test non provano il ramo `connect` del gancio.**
   - `test_connection_outside_loopback…` e il secondo caso di `test_an_allowed_host…` usano `socket.create_connection`, che chiama prima `getaddrinfo`. Il blocco avviene quindi sull'evento di risoluzione, non su `connect`.
   - Il ramo `guardia_motore.py:98-104` lo prova solo `InsideTheServer`, che di base salta. Una mutazione come `if event == "socket.connect": return` passerebbe la suite rapida.
   - «Ogni controllo ha un test» (`test_guardia.py:6`, e spec:139 «test») è falso per: `--ollama-host` loopback (250-252), lunghezza della chiave (254), cartella di lavoro (260-261), file speciali, tetto di 100.000 voci, `NO_PROXY`.
   - Il rifiuto dei WebSocket manda `http.response.start` su uno scope websocket, che non è ASGI valido; il test usa un `send` finto e non se ne accorge.
   - `mutazioni.py:27` conta qualunque uscita diversa da zero come «bene», anche un crash.
   - Cosa cambierei: un test con `socket.socket().connect(("192.0.2.1", 80))`, test per i controlli scoperti, e mutazioni che controllano quale test fallisce.

5. **Media. Scorciatoie nella guardia.**
   - I percorsi POST passano per prefisso, ma il corpo si controlla solo sui percorsi esatti (`guardia_motore.py:176-178`). `POST /wiki/tasks/<x>` passerebbe senza controllo. A questo commit upstream risponde 307 o 404, ma basta una rotta nuova di upstream perché il controllo salti.
   - Altri punti:
     - `allowed_ips` non scade e ignora la porta (la critica chiedeva una scadenza);
     - `commonpath` solleva `ValueError` su dischi diversi di Windows (risposta 500);
     - `owner` e `repo` non sono validati, eppure finiscono nel nome del file di cache (`api/services/wiki/io.py:28`);
     - le variabili `DEEPWIKI_*` non vengono tolte e la guardia non impone `DEEPWIKI_EMBEDDER_TYPE=ollama`: senza l'ambiente costruito da EE, gli incorporamenti tornano a OpenAI e si regge solo sul gancio di rete.
   - Cosa cambierei: controllare il corpo di ogni POST, confronto esatto dei percorsi POST, validare `owner` e `repo`, imporre l'embedder.

6. **Media. Numeri sbagliati o senza evidenza.**
   - Picco «5,3 GiB» (spec:91,193): `peak_rss_mib` vale 5335, cioè 5,2 GiB (5,6 GB).
   - Ollama per Linux «1,57 GiB compresso, 2,5 GB estratto» (spec:101): l'asset pesa 1.649.689.331 B = 1,54 GiB; `du` dà 2,67 GB.
   - «291 issue aperte» (spec:52): la ricerca dà 214 issue e 77 PR. Il 291 conta anche le PR.
   - Nessun file in `risultati/` sostiene:
     - «85 token/s» e «5,4 token/s» (spec:113,193);
     - «4,9 GiB con 32.000» (spec:91,193);
     - «5 e 23 secondi» per scaricare i modelli (spec:102).
     `logs/ollama.log` copre solo la prova 4.
   - «7 volte più veloce perché Ollama sceglie i thread» non è isolato. 5,4/0,76 = 7,1 vale solo per la scrittura (la lettura migliora 2–4 volte). Fra prova 2 e prova 3 cambiano anche `num_ctx` (32.000→8.192) e `top_k` (20→6) (`condizioni.txt:19`).
   - Incoerenze minori: 0,77 (spec:113) contro 0,76 (spec:189); «4–5 s» (spec:111) contro «2,3–5,4 s» (`prove-fallite.md:7`); 274 righe (spec:127) contro 270 (spec:205); «23–40 token/s» contro 23–49 in `prefill.txt`.

7. **Media. «Provato dal vivo» dice più di quanto c'è.**
   - `guardia-dal-vivo.txt` è delle 16:45 (`/out`), quindi prima del commit `61e55ed7` (16:55) e fatto con la guardia vecchia.
   - Non contiene il caso del link simbolico, che spec:135 dà «dal vivo».
   - Per spec:140 («prova dal vivo, anche dentro uvicorn») non c'è nessuna connessione bloccata dal vivo: `prova4-connessioni.txt` mostra solo che nessuno ha tentato di uscire.
   - La pulizia dell'ambiente della prova 4 sta solo in `/var/tmp/.../logs/engine.log`, che contiene anche i nomi dei token della sessione: va riportata redatta, non committata così com'è.
   - «`git` non serve (provato in prova 4)» (spec:81): la prova 4 copre solo la domanda su un indice già fatto, non `/wiki/tasks` senza `git`.
   - La prova 3 ha girato con una guardia che non è nel ramo: non si può rifare.
   - Cosa cambierei: rifare la prova dal vivo con la guardia committata, il link simbolico e un tentativo asincrono di uscita.

8. **Media. Tempo e qualità della strada «domanda».**
   - Misurate 2 domande su un indice già fatto (77 e 93 s; primo pezzo dopo 62 e 66 s). EE ne fa 6 più le 3 FAQ, più l'indicizzazione (187 s): circa 16 minuti allo stesso ritmo. Non è scritto da nessuna parte, e il rischio 1 del piano usa ancora solo i 40,7 minuti della wiki.
   - Spec:199 dice «un solo errore: `color_scheme` è un campo». Ma è anche un metodo (`src/lib.rs:355`), la risposta inventa un «modulo `terminal_size`» (è una libreria esterna, `main.rs:18`), e la risposta italiana inventa una funzione («mostrare solo i caratteri che non sono spazi»).
   - Cosa cambierei: scrivere la stima e attenuare il giudizio.

9. **Media. Dove stanno i dati non torna con la via AppImage.**
   - Rischio 12 e piano B poggiano su `linux::remove_tree`, che tiene `home/` (`install.rs:2290-2301`). Ma quello è il percorso `TarGz` del Flatpak, che il piano scarta (`install.rs:1937-1956`).
   - Con un AppImage non esiste una `home/` dell'app: `adalflow` scrive in `~/.adalflow` dell'utente.
   - Il piano C3 costruisce l'ambiente da zero (`env_clear`) ma su Windows non mette `SYSTEMROOT` e `TEMP`: senza di loro i socket e `os.urandom` di Python falliscono. Mancano anche `TIKTOKEN_CACHE_DIR` e `OLLAMA_HOST`.
   - Mettere la versione del motore nel nome della cartella dell'indice richiede una patch: il percorso `~/.adalflow/databases` è fisso in upstream.

10. **Media. Il pacchetto poggia su ipotesi non provate.** Per ciascuna andrebbe scritta la prova che la decide:
    - un AppImage per un servizio senza finestra, con la chiave sullo standard input, dentro `qualified_linux_appimage_recipe`: non provato (FUSE, «Apri»);
    - i 9.941 file per Windows sono contati sulle ruote Linux;
    - `--only-binary :all: --require-hashes` contro `langid`, che esiste solo come sorgente: la ruota costruita non ha un hash nel lock;
    - il campo `remote_host` di `/api/show` non è mai stato visto su un vero modello «cloud»;
    - l'organizzazione del fork non è detta, mentre `AGENTS.md:74` vuole `storytold/<app>` o un repo fissato di un'app approvata;
    - DMG, firma e notarizzazione «richiedono i computer» (spec:212, plan:37,94): va contro «nessuna immagine fatta sui Mac». Va detto dove si costruisce e firma (per esempio da Linux con `rcodesign`).

11. **Media. Licenze.**
    - `licenze.tsv` copre solo le ruote Linux. Le ruote di numpy e faiss per macOS e Windows portano altre librerie native, non guardate.
    - `licenze_pacchetti.py:113` traduce la categoria generica «BSD License» in `BSD-3-Clause` e la segna «ok», mentre il suo stesso commento dice «da verificare».
    - Il tarball Linux di Ollama porta le librerie CUDA (licenza NVIDIA): spec:101 lo nota, ma non come licenza.
    - Va dichiarato che la prova ha eseguito nello stesso processo `libquadmath` (LGPL); clean-room §4 lo vieta per il prodotto.

12. **Bassa. Dati e rifiuti.**
    - `test-guardia.txt:15,23,26` contiene l'IP pubblico del server: va tolto (regola 20).
    - I test lasciano `/tmp/sorgenti-*`, `fuori-*`, `guardia-e2e-*`: oggi sono circa 695 cartelle, comprese quelle della mia esecuzione.
    - I test e `prova_uvloop.py` ascoltano per un attimo sull'interfaccia pubblica (`hostname -I`).
    - `urllib` in `genera_e_misura.py`, `chiedi_al_motore.py` e nel test segue `HTTP(S)_PROXY`: se un proxy è impostato, la chiave Bearer va al proxy.
    - Cosa cambierei: `TemporaryDirectory`/`addCleanup` e `ProxyHandler({})`.

13. **Bassa. README e comandi non corrispondono agli script.**
    - `comandi.txt:12-14` dice che la prova 1 era `on` «com'è». Ma `avvia_motore.sh:49-52` scrive già `nomic-embed-text:latest`, quindi il fallimento della prova 1 non si riproduce.
    - Il README parla di «tre modi on/guardia/leggera»: `leggera` è un'opzione e `off` è un modo.
    - `upstream_esposto.sh` dice «lo fermi da te», ma il `trap` lo ferma da solo.
    - «23 pacchetti nativi, ruote sì» (spec:83) conta anche `langid`, che è Python puro e non ha ruote da nessuna parte (`ruote-per-piattaforma.tsv:11`).

14. **Media. La tabella di `critica.md` dice «Accettato» per cose non fatte.**
    - #2: togliere `uvloop` e `httptools` dal pacchetto e un test con `httpx.AsyncClient` non sono fatti. Il test usa un IP letterale, che non passa dalla strada di anyio.
    - #3: la scadenza degli IP ammessi manca.
    - #17: il doppio conteggio delle pagine condivise non ha risposta.
    - #12: l'uscita con codice 2 di «Apri» non è trattata.
    - #1 dice «274, non 160», mentre la critica dice «160: sono 191».
    - La modifica non committata di `critica.md` cambia quale bozza è stata letta, e git non lo può confermare (`61e55ed7` ha già la guardia da 274 righe e nessuna `critica.md`). Va committata o spiegata.
    - #15: lo scostamento dalla regola 11 è dichiarato solo per la guardia Python. L'HTML e il JS scritti a mano dell'app Tauri (piano B, `build.rs`) non sono dichiarati. Anche i testi dell'interfaccia sono solo in italiano, mentre la regola 16 vuole l'inglese come chiave.

Nota sul testo: i numeri di riga si riferiscono al commit `ddf132fc`; spec, piano e script sono cambiati dopo.
