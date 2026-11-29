# Revisione del lavoro (Claude a contesto pulito, sola lettura; GLM e Codex senza quota)

Un sotto-agente in sessione nuova ha riletto il diff, i 15 `cycle.log`, le ricevute, le schede e il README, senza modificare niente. Dodici punti; per ognuno cosa si è fatto.

| # | Punto | Esito |
|---|---|---|
| 1 | Il ciclo può passare quando dovrebbe fallire: `Check` non lancia errori, `Win` ritorna senza finestra, `cycle-ax42.sh` si ferma solo su `STEP_FAILED`. | **Accolto in parte.** Il ciclo resta com'è (cambiarlo adesso vorrebbe dire rifare i 15 cicli); i controlli si fanno dopo con `strumenti/verdetto.py` (nessun errore, tre `PASS`, due `VERIFIED` con byte e SHA-256 uguali alle misure dell'AX42, file sintetico intatto, eseguibile, voci e processi assenti, due finestre, due catture, cartella rimasta solo con l'elenco dei file): 15 su 15 (`verdetti.txt`). Dichiarato nel README. |
| 2 | `candidate-44.tsv`: Ferrite «scelta», Koharu «riserva non servita», stelle vecchie. | **Accolto.** Ferrite scartata con il motivo, Koharu scelta al suo posto, stelle riscritte il 29 novembre. |
| 3 | HuLa tra le app con release ogni pochi giorni; la sua versione è del 19 gennaio. | **Accolto.** Il README dice le date vere di HuLa e Game Save Manager. |
| 4 | Le catture di Open DroneLog mostrano il nome della persona nel banner dell'app; in gmpublisher un soprannome. | **Provato e rimasto: da decidere.** Nella 3.3.3 il banner si chiude con la X, nella 3.4.0 no («Remove banner» apre la pagina del badge dei sostenitori: provato nella VM, clic compresi, poi tolto Edge e l'app). Il nome è il credito che l'app scrive da sola, ed è anche nel `LICENSE` della repo. Scritto nel README e nella PR come scelta aperta (sostituire l'app, se non va bene). |
| 5 | `ferrite/last.out` tracciato; il log non dice che l'MSI è stato tolto. | **Accolto.** `last.out` tolto, aggiunto `ferrite/rimozione.log`. |
| 6 | La firma di MarkerOn detta «autogenerata» senza prova. | **Accolto.** «Non fidata (`UnknownError`), non so da chi sia emessa». |
| 7 | `make-jobs.py` stampa qualunque `O=` diverso da «Open Source Developer». | **Dichiarato.** La frase del README ora dice cosa fa davvero (il testo del certificato, non chi sia il firmatario); i 15 log sono stati riletti. |
| 8 | README: «quattro» app con editore persona nella riga 15, cinque nei limiti; `plan.md` cita `probes.md`. | **Accolto.** Quattro con il nome di una persona e Mimi con un nome utente; `sonde/` nel piano. |
| 9 | Licenze nel README attribuite male. | **Accolto.** Una licenza per app. |
| 10 | Sito di Linux Command Library in `http`. | **Accolto.** `https://linuxcommandlibrary.com` (risponde 200). |
| 11 | Le schede di HuLa e Frpc Desktop non dicono che servono un account e un server. | **Accolto.** Aggiunto alle due descrizioni (IT e EN). |
| 12 | L'editore `Unknown` di Linux Command Library è generico. | **Accolto.** Commento in `release.rs`: il nome registrato `LinuxCommandLibrary` è quello che la distingue. |

Senza difetti, per la revisione: le 30 ricevute (nome, byte, SHA-256 uguali a `hashes-computed.tsv`, ai digest di GitHub e alle righe `VERIFIED`), le ricette contro i log, tempi, firme e file rimasti nel README, i nomi di persone fisiche (solo in `release.rs` e negli indirizzi dei repo), i profili SH*FTER, le 88 voci, l'edizione e le 618 schede nelle pagine.
