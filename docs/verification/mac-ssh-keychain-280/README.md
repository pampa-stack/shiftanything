# Portachiavi privato nelle prove Mac da SSH — #280

7 dicembre 2026, Air assegnato dal MAIN, macOS26.6.2 arm64. Nessuna immagine.
Il metodo precedente non creava Library/Preferences e non dimostrava quale
portachiavi usasse un'app avviata da LaunchServices. Una CLI sbloccata in SSH
non dimostra che lo sia anche nella sessione grafica.

| Funzione | Esito e prova |
| --- | --- |
| Crea portachiavi di prova | PASS: percorso nel profilo marcato, rifiuta riuso e symlink |
| Password | Casuale 256bit, soltanto memoria, stdin di security-i e socket Unix600; mai argv/env/file/log |
| Preferenze isolate | PASS: Library/Preferences presente, default/lista user esattamente il portachiavi privato |
| Portachiavi personale | Default e lista reali letti prima/dopo e invariati; nessuna scrittura o lettura di elementi personali |
| Verifica CLI indipendente | PASS: Security.framework vede default privato sbloccato e lista effettiva privata+System.keychain di sistema |
| Avvio grafico senza broker | FAIL atteso: l'app propria via LaunchServices vede il portachiavi privato bloccato; nessun dialogo, interazione Security.framework disabilitata |
| Broker nella sessione grafica | PASS: app nostra senza chiavi permesso, sblocca solo il percorso privato; password ricevuta in memoria e buffer azzerato |
| Seconda app via LaunchServices | PASS: processo separato conferma default privato, lista privata+System, sblocco |
| Chiusura broker | PASS: EOF sul socket termina il processo; nessun broker rimasto |
| Koharu / Doop | Da verificare, non contate; il successo dell'helper non chiude #280 |

`keychain-session.py <profilo-assoluto> -- <comando> [argomenti]` richiede il
marker `.shift280-profile`. Prima del comando esegue entrambe le verifiche
Security.framework; il broker resta vivo solo durante la prova. I tre helper
compilati e `launch-probe.sh` devono essere nella cartella padre del profilo.
`run-air.sh`/`run-air-inner.sh` riprendono il ciclo precedente, aggiungendo questo
controllo; una finestra di sistema ferma la prova, senza alcuna risposta.

I sorgenti sono nostri: AX e ciclo derivano dai nostri strumenti
`mac-testo-lotto-pro` e dal ramo cicli7dic; nessun sorgente delle app letto.
Le API SecKeychain sono deprecate da Apple: il compilatore lo segnala e non
nascondiamo le segnalazioni. Non è un cambiamento del prodotto distribuito.

Verifica iniziale: 4 test Python PASS; ampliamento delle guardie in corso.
Cicli app, generatori e conteggi saranno dichiarati solo dopo l'esecuzione.
