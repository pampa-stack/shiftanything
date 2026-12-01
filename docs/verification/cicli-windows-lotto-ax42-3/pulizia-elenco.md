# Elenco dei percorsi da togliere a fine lavoro (lotto Windows AX42 n. 3)

Scritto **prima** di ogni rimozione, come da regole: solo questi
percorsi, uno a uno, mai glob, mai fuori dalla cartella del lotto
e dalle cartelle proprie di questa sessione, mai in
`/mnt/dati/tmp`. Le ricevute, i log, le catture lette e gli
strumenti del lotto nel repo **non** si tolgono: sono le prove.

## Sull'host AX42 (utente ubuntu)

- `/tmp/shift-win-lotto3-pacchetti/` (6 MSI scaricati per il
  controllo hash; il ciclo in VM riscarica dagli URL ufficiali)
- `/tmp/fase1_filter.py`, `/tmp/fase1_check*.py`,
  `/tmp/fase1_search*.py`, `/tmp/fase1_search*.json`,
  `/tmp/fase1_releases.json`
  (sonde locali della fase 1; gli esiti restano in
  `candidate-fase1.tsv`)
- `/tmp/ql-*.ps1`, `/tmp/ql-*.txt`, `/tmp/ql-*.py`,
  `/tmp/*-probe.txt`, `/tmp/*-pub.txt`,
  `/tmp/ax42-*.ppm`, `/tmp/ax42-*.png`, `/tmp/vnc-shot.png`,
  `/tmp/qaiso` (punto di mount, smontare prima),
  `/tmp/trees/` (cloni `--filter=blob:none` per leggere le
  strutture repo e i percorsi delle icone),
  `/tmp/shift-win-lotto3-src.tar.gz`,
  `/tmp/shift-win-lotto3-releases/`
  (diagnostica e trasporto; gli esiti restano nel lotto)
- `target` del worktree creato da `cargo` con
  `CARGO_TARGET_DIR` dentro il worktree: si chiude con
  `cargo clean` (comando del progetto, non rimozione a mano)

## Nel relay della VM (cartella di root, solo con `sudo`)

- `/var/tmp/shift-win-ax42.QUvioO8u/relay/files/probe-ax42.ps1`
  (copia di lavoro dello strumento del lotto, già nel repo)
- i file `out/sax42-ping-*`, `out/sax42-probe-sniffnet-*` creati
  da questa sessione (i nomi esatti si leggono in `relay/out/`
  prima di toglierli; gli `out/` dei lotti precedenti non si
  toccano)

## Nel guest Windows (solo a VM libera e a cicli finiti)

- `C:\sq\wax\probe\sniffnet` (MSI delle sonde già scaricati)
- `C:\sq\wax\releases` e i job `C:\sq\wax\out` di questo lotto,
  `%APPDATA%\ShiftQaAx42` (file sintetici): come i lotti 1–2,
  resta `C:\sq\target` con l'esempio compilato

## Cosa resta da cancellare (da dichiarare alla regia)

Si compila a fine lavoro: atteso l'elenco sopra svuotato e, se
la VM torna alla 0.23 o ad altri lotti, `C:\sq\target` resta al
suo posto perché lo usano anche loro.
