# Piano: controlli delle PR su VPS

Spec: `spec.md` in questa cartella. Ticket #33 e #20.

## Pezzi

| File | Cosa | Perché qui |
|---|---|---|
| `deploy/controlli-pr.sh` | Entrata del timer: blocco `flock`, soglia di disco, copia dedicata al ramo principale, immagine Docker presente (la costruisce se manca o se il `Dockerfile` è cambiato), poi lancia `tools/controlli_pr.py`. | Stesso stile di `sentinella-giornaliera.sh`, codici di uscita 2-6 documentati. |
| `tools/controlli_pr.py` | Tutta la logica: elenco PR e filtri, lettura degli status, estrazione `git archive`, preparazione, esecuzione nel contenitore, confronto col ramo base, scrittura status e gist, pulizia. Solo libreria standard; `gh`, `git` e `docker` come programmi esterni, mai `shell=True`. | Testabile offline con `gh` e `docker` finti, come i test della sentinella. |
| `deploy/controlli-pr/Dockerfile` | Ubuntu 24.04 + pacchetti della CI e di Tauri 2 + mingw + rustup (clippy, rustfmt, wasm32, `x86_64-pc-windows-gnu`). | Il codice della PR non gira sull'host. Nessuna modifica alla toolchain della macchina. |
| `deploy/shiftanything-controlli-pr.service` / `.timer` | Oneshot, `TimeoutStartSec=4h`, timer `OnBootSec=5min` + `OnUnitInactiveSec=10min`, `User=ubuntu`, `Nice`, `IOSchedulingClass=idle`. | Il timer non si sovrappone: riparte 10 minuti dopo la fine del giro. |
| `tools/tests/test_controlli_pr.py` | Filtri, righe-chiave, confronto col base, giro intero con `gh`/`docker` finti, blocco, disco, ambiente senza segreti. | Criteri di finito 2-6. |
| `docs/controlli-pr.md` | Come si installa, cosa serve, come si legge un esito, come si prova a mano. | |

## Ordine di costruzione

1. Righe-chiave e confronto (funzioni pure) con test: sono la parte che sbaglia in silenzio.
2. Filtri PR e lettura degli status.
3. Estrazione della testa, preparazione e contenitore (con Docker vero, una prova a mano su un progetto piccolo).
4. Scrittura status e gist; pulizia e tetti.
5. `controlli-pr.sh` e le unità.
6. Prova dal vivo su una PR aperta.

## Metriche e soglie «online»

Non è un servizio online: l'unione la fa Pampa; il timer lo installa lui. Soglie per dire «funziona» prima: giro dal vivo su 1 PR con 8 status visibili nella pagina; secondo giro senza rifare niente; tempo del primo giro (a freddo) e del secondo (a caldo) misurati e scritti nella documentazione.

## Ritorno indietro

Niente migrazioni. Si ferma con `systemctl disable --now shiftanything-controlli-pr.timer`; gli status già scritti restano (sono solo informazione). Cartella di stato cancellabile intera (`/mnt/dati/lavori/controlli-pr-stato`).

## Rischi che il piano accetta

- Un giro a freddo compila l'intero workspace (stimato in decine di minuti, misura al punto 3 del piano); la prima PR dopo l'installazione sarà lenta.
- Le macchine di altre chat condividono CPU e RAM: i limiti del contenitore sono 4 CPU e 10 GB.
- L'immagine pesa 3,6 GB su `/` (93 % pieno, 16 GB liberi il 29 nov): la soglia di 6 GB liberi su `/` ferma il giro prima di riempirla.
