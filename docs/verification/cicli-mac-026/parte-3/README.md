# Cicli Mac 0.26 — parte 3

Prove sul solo MacBook Air Apple Silicon assegnato dal MAIN, da SSH, il
7–8 dicembre 2026. Segue la [parte 2](../parte-2/README.md), PR #320.
Nessuna immagine Mac e nessun sorgente delle app terze letto.

## Frescobaldi

Pacchetti ufficiali di frescobaldi/frescobaldi:
[4.0.5](frescobaldi-v4.0.5-preflight.txt), [4.0.7](frescobaldi-v4.0.7-preflight.txt),
[byte e SHA-256](frescobaldi.tsv). Entrambi universal con arm64, firma profonda
valida, Gatekeeper Notarized Developer ID e nessuna chiave permesso rilevata.
La 4.0.6 non espone un asset Mac nelle pagine release/expanded_assets lette;
la precedente per il ciclo è quindi 4.0.5.

Il bundle conserva l'identificatore `org.frescobaldi.frescobaldi`, ma il team
Developer ID cambia da `BHA4S4TC77` a `TB8M9U92AJ`. Il codice provvisorio riusava la regola
esistente per MacShot: team precedente soltanto sulla precisa scheda e sul
pacchetto 4.0.5 revisionato (tag, versione, URL, nome, byte e digest). Gli altri
pacchetti richiedevano il team attuale, senza una scelta generica fra due team.
Rimanevano i controlli di firma, identità, notarizzazione e policy
sulla copia prima di sostituire l'app. Il test provvisorio copriva altre identità, team,
versioni e un digest diverso. I pacchetti MSI Windows restano conservati.

Il [primo tentativo](frescobaldi-before-budget-fix.txt) installa4.0.5 in155.331s
e aggiorna4.0.7 in123.274s. I filtri aggiuntivi esauriscono il budget totale
di300s prima di Apri: nessuna apertura, nessun prompt, profilo tolto e preferenze
personali invariate. Non è stato contato come ciclo completo.

[#321](https://github.com/pampa-stack/shiftanything/issues/321): il helper ora
accetta `--timeout` positivo e limitato a1800s, conserva300s predefiniti e rifiuta
i valori invalidi prima di leggere o scrivere i portachiavi. Il runner lo
espone con `SHIFT_CYCLE_SECONDS`; la riprova Frescobaldi usa900s. Non cambiano
i timeout nativi di firma e Gatekeeper. Test helper11 verdi.

La [riprova](frescobaldi-after-budget-fix.txt) completa installazione142.549s,
aggiornamento139.826s, apertura AX38nodi (Senza nome – Frescobaldi) e
rimozione0.124s. Nessuna finestra di sistema, sei preflight TCC silenziosi e
nessun prompt; portachiavi personale invariato e profilo tolto.

Il controllo esterno FALLISCE: nuovo nome
`~/Library/Preferences/org.frescobaldi.frescobaldi.plist` nella home reale.
[#323](https://github.com/pampa-stack/shiftanything/issues/323): nessun contenuto
letto, nessuna cancellazione esterna effettuata dalla prova. Il MAIN riferisce
aver verificato data/ora e rimosso soltanto quel percorso. Il launcher passa già
HOME/CFFIXED_USER_HOME a una nuova istanza con `open --env`; la causa precisa
non è provata. HOME privato non costituisce una sandbox del sistema operativo.

Frescobaldi resta esclusa: rimosse le modifiche provvisorie a ricetta, piattaforme
e installer. Nessuna qualifica Mac aggiunta. Il budget del helper permette
correttamente il controllo finale e ne conserva l'esito negativo.

## Wireshark — esclusa

[5.0.0](wireshark-5.0.0-preflight.txt) e [4.6.10](wireshark-4.6.10-preflight.txt)
dall'[archivio ufficiale](https://www.wireshark.org/download/osx/all-versions/):
universal arm64, firma Developer ID team `7Z6EMTD2C6`, notarizzazione valida,
nessuna chiave permesso rilevata. Mai aperte durante il preflight. Byte e digest
misurati coincidono con le righe DMG dei manifest ufficiali
[5.0.0](https://www.wireshark.org/download/src/all-versions/SIGNATURES-5.0.0.txt) e
[4.6.10](https://www.wireshark.org/download/src/all-versions/SIGNATURES-4.6.10.txt).
Questo confronto non dichiara verificata la firma PGP dei manifest.

Prima di costruire una nuova fonte publisher è stata fatta una sola
[apertura preliminare](wireshark-preliminary-open.txt) della 5.0.0, **non un ciclo
nativo**, con il medesimo wrapper esterno, broker Keychain privato e controlli
firma/Gatekeeper/permessi, finestre di sistema, AX, TCC e nuovi nomi esterni.
La sola app è copiata dal DMG in Applications privato con gli stessi argomenti
della copia nativa ordinaria (`ditto --norsrc --noextattr --noacl`), poi lanciata
con `open -n -g --env HOME=<profile> --env CFFIXED_USER_HOME=<profile>`.
Il primo piano riguarda soltanto il processo privato; nessun controllo dell'app
viene premuto. Al termine stop dei processi, spostamento della copia nel Cestino
privato e rimozione dell'intero profilo dal wrapper. Nessun pacchetto aggiuntivo
ChmodBPF/path helper eseguito, nessuna richiesta di cattura o privilegi.

AX154nodi: finestra iniziale con avviso inline di mancanza dei permessi di
cattura locale e proposta di ChmodBPF. Nessuna finestra di sistema, quattro
preflight TCC silenziosi, nessun prompt. Il processo ausiliario dumpcap nasce
automaticamente dall'app: non è stata avviata una cattura. Entrambi i processi
sono stati chiusi. Portachiavi personale invariato e profilo tolto.

Il controllo esterno FALLISCE: nuovo nome
`~/Library/Preferences/org.wireshark.Wireshark.plist` nella home reale, segnalato
al MAIN senza leggerne il contenuto o cancellarlo. Le aperture vengono fermate.
Il MAIN riferisce di aver verificato data/ora e rimosso soltanto quel percorso
(255byte, nessun processo residuo, assenza ricontrollata dopo5s).
Stesso problema di isolamento segnalato in #323; causa precisa non provata.
Wireshark resta esclusa: nessuna fonte nativa nuova, ricetta o qualifica aggiunta.

## Ultimi candidati GitHub, senza apertura

[Yubico Authenticator7.5.0](yubico-7.5.0-preflight.txt): universal arm64,
Developer ID `LQA3CS5MM7`, notarizzata. Il filtro rileva
`com.apple.security.app-sandbox` e si ferma prima dell'apertura: il container
usa la Library personale e non è compatibile con questo profilo reindirizzato.
La presenza dell'entitlement non è stata chiamata richiesta TCC osservata.

[gmpublisher3.0.0](gmpublisher-3.0.0-preflight.txt): universal arm64, ma nessun
TeamIdentifier e firma rigorosa fallita (code object is not signed at all).
Filtro fermato prima di Gatekeeper e permessi; app mai aperta.

Dopo il difetto CFPreferences osservato non si assume più che la sola assenza
di chiavi permesso provi l'isolamento delle preferenze. Per questi due bundle
il rifiuto avviene già sui filtri statici precedenti; nessuna apertura aggiuntiva
per cercare scritture di domini. Non si dichiara deducibile dai soli simboli del
binario il percorso effettivo usato da CFPreferences. Un ulteriore candidato
che superi i filtri richiede un controllo del dominio delle preferenze prima
di autorizzare l'apertura; l'assenza di prove non vale come PASS.

La riserva GitHub letta comprende inoltre Aerialv4.2.0/v4.1.12/v4.1.11 e
Mouziv0.2.1/v0.2.0/v0.1.6: nessun asset standalone DMG/app.zip arm64 trovato
nelle pagine release/expanded_assets selezionate. Non si dichiara assente ogni
altra forma di distribuzione. Altri editori esterni al canale GitHub rimangono
candidati da valutare, senza qualifica implicita.

## Esito del lotto

Nessuna nuova qualifica in questa parte: **179 Mac**, contro176 all'avvio
complessivo della sessione. Cutter, DashBeam e Wasabi Wallet sono già nelle
PR306 e320 unite dal MAIN. Restano aperti #323 (isolamento preferenze) e #312
(test preesistente che tenta SSH). #265/#266 restano al referto della parte1,
senza correzioni UI dichiarate. La chiusura del lotto è motivata dai filtri e
dal difetto di isolamento riscontrato, senza abbassare i controlli.

Main `aeebf6ca` unito nel ramo parte3 (`713b9d7c`), catalogo rigenerato edizione20
invariata. [Verifiche](verifiche.txt): fmt, clippy tutti i target core/native,
core421/native680 più integrazione18/esempio3, Python48 e helper11, Node11 verdi.
Dopo l'unione: Rust identico, fmt e Python56/helper11/Node11 ripetuti verdi;
due prove visive Explain del nuovo main non eseguite perché manca Chromium.
Nessun test modificato per saltarle e nessuna prova visiva dichiarata.

**Candidate rimaste con PASS statico documentato e senza le esclusioni del
profilo:0.** Il confronto riguarda le riserve e le prove citate nelle tre parti,
al netto delle app già qualificate. Frescobaldi e Wireshark falliscono il
controllo del dominio delle preferenze; Yubico ha App Sandbox; gmpublisher non
supera la firma. OpenRefine3.10.1 della riserva precedente è solo x86_64.
Non è un censimento negativo di ogni distribuzione esterna del catalogo:
FileZilla, KiCad e altri editori non sottoposti a questo preflight non ricevono
un PASS né vengono dichiarati impossibili.
