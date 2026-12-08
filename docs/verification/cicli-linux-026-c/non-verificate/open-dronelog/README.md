# Open DroneLog — Linux x64, non verificata

L'installazione dell'AppImage [3.4.0](https://github.com/arpanghosh8453/open-dronelog/releases/tag/3.4.0) riesce (ricevuta e digest coincidono), ma l'apertura no: l'app si chiude subito perché le librerie incluse chiedono `GLIBC_2.43`, mentre Ubuntu 24.04 ha la 2.39 ([registro](install-e-apertura.txt)). Il launcher riporta l'errore in chiaro, non un successo. Non provata su una distribuzione con glibc più recente, che il lavoro non aveva; il difetto riguarda questa build, non è provato per altre versioni. Il guest è stato ripulito a mano dei file dell'app. Non conta come verificata.
La ricetta e le ricevute di prova di Open DroneLog sono state tolte da `linux_lot.rs` dopo l'esito: un'app non verificata non va offerta.
