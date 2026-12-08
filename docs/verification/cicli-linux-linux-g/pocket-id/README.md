# Pocket ID — Linux x64, v2.19.2 → v2.19.3 (un solo programma, senza estensione; senza finestra)

Ciclo nativo completo l'8 dicembre 2026 nel guest QEMU/KVM (Ubuntu 24.04.5 x64, utente normale), con il `NativeBackend` e un profilo usa e getta; sonda costruita dal commit della riga `BUILT-FROM` di [lifecycle.log](lifecycle.log) (con lo SHA-256 del binario).

«Apri» = risponde: 1411 `/healthz` → 204 ([vecchia](open-old-answer.txt), [nuova](open-new-answer.txt)). `ss` vede solo `127.0.0.1` ([listen-all-old.txt](listen-all-old.txt), [listen-all-new.txt](listen-all-new.txt)); alla chiusura del launcher nessuno ascolta e nessun processo resta.

**Pacchetti.** `pocket-id_linux_amd64` (80,273,568 byte, `85881ea87d78710c34f127b2d849d27dd7e69963723d9e590f66de26e87fc4fb`) e `pocket-id_linux_amd64` (80,273,568 byte, `9c70adaaa4e4490c8b4db882de724f8a0672573ca50ba59d5250d3b40ab72a6b`); digest uguale in quattro fonti ([hashes.tsv](hashes.tsv)). Il programma installato è uguale, byte per byte, a quello dell'archivio (`entry-old.sha256`, `entry-new.sha256`).

**La chiave di questa installazione** (`ENCRYPTION_KEY`). Il launcher la fa la prima volta che il programma parte (32 byte casuali dal sistema, scritti in esadecimale in un file nuovo con modo 0o600 dentro `data/`) e la passa al programma per variabile d'ambiente: mai come argomento, mai in un log. Alla riga `KEY ok` del log, mentre il servizio gira: il file ha modo 600, la chiave non compare nei referti, nei log del servizio né in nessun elenco di argomenti di nessun processo (il valore non è stampato e non è mai in un elenco di argomenti, nemmeno di chi lo cerca: i controlli lo leggono dal suo file). L'aggiornamento la conserva (`DATA SAME after update` include il suo hash); la rimozione che lascia `data/` lascia anche la chiave (`KEY kept by the removal, with the data`; `DATA SAME after removal`): la chiave fa parte dei dati e si cancella solo con loro. Reinstallato sopra i dati rimasti il programma riparte con la stessa chiave (`KEY same after the reinstall over the data the removal left`).

Il nome del dominio di accesso (WebAuthn) deve essere un nome e non un IP, perciò l'indirizzo dichiarato è `http://localhost:1411` mentre il programma ascolta solo su `127.0.0.1`.

Il resto del ciclo: installa la vecchia, apri, aggiorna, riapri, `--listen 0.0.0.0:…` rifiutato, rimuovi a servizio fermo, e a servizio acceso. Dati tenuti: `data/` (database, caricamenti, chiavi di firma) e la chiave `data/.encryption-key`. Nessuna voce di menu, nessuna immagine (non c'è finestra). Licenza GPL-3.0: nessun sorgente letto.
