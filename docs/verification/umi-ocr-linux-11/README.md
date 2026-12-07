# Umi-OCR 2.1.4 → 2.1.5 su Linux x64 (issue #11)

Il 29 novembre 2026 NativeBackend di questo ramo ha installato Umi-OCR dall'archivio ufficiale `.tar.xz` della v2.1.4, l'ha aperto, aggiornato alla v2.1.5, riaperto e rimosso, in un guest Ubuntu 24.04 x64 usa e getta su AX42. Le impostazioni dell'utente sono rimaste: la lingua scelta dopo la prima apertura (giapponese) è quella con cui si riapre la v2.1.5, e la rimozione lascia solo i dati dell'utente. [Prima](previous.png) · [Dopo](current.png) · [Log](lifecycle.log)

## Archivi

GitHub non pubblica un digest per questi file. Gli hash sono stati calcolati con `sha256sum` sui file scaricati nel guest il 29 novembre e coincidono con le ricevute di `pending::UMI_OCR_ARCHIVES` (scritte il 28 novembre da un altro download):

| Release | File | Byte | SHA-256 |
|---|---|---|---|
| v2.1.4 | `Umi-OCR_Linux_Paddle_2.1.4.tar.xz` | 277.414.412 | `0dae3a93eb4fc8da23097944f403d143430ec27a91ce3fa563ac5d363b69246e` |
| v2.1.5 | `Umi-OCR_Linux_Paddle_2.1.5.tar.xz` | 277.369.884 | `7ff32e5dc818d67171820545100433c86e7e71155f9bad0851fad2ced9588f9b` |

Gli hash del download stanno in [umi-ocr/](umi-ocr/). Il ciclo controlla che la ricevuta che il launcher legge per la release (`release::add_reviewed_digests` → `pending::reviewed_archive_digest`) sia uguale all'hash del file scaricato, e il launcher rifà lo stesso controllo sui byte che scarica lui. Tutte e due le versioni hanno l'archivio Linux, quindi il ciclo è quello chiesto (2.1.4 → 2.1.5). La v2.1.3 ha un archivio con un altro nome (`Umi-OCR_Debian_x64_Paddle_2.1.3.tar.xz`) e nessuna ricevuta.

## Cosa è stato provato

| Passo | Risultato |
|---|---|
| Installa 2.1.4 | Scaricati 277.414.412 byte, archivio estratto in `<dati>/shiftanything/apps/umi-ocr`, record `TarXz` con voce di menu e icona tra i file. Il rilevamento legge la cartella installata come 2.1.4. |
| Voce di menu | `ai.storyteller.umi-ocr.desktop` con `Exec="…/apps/umi-ocr/umi-ocr.sh" %F`, `Icon=ai.storyteller.umi-ocr` (l'icona di Umi-OCR a 128 px, vedi ATTRIBUTION.md), `Categories=Graphics;Scanning;OCR;` e `StartupWMClass=Umi-OCR`, la classe che la finestra dichiara (`WM_CLASS "main_linux.py", "Umi-OCR"`). [Testo](desktop-entry.txt) |
| Apri 2.1.4 | Finestra «Umi-OCR v2.1.4», interfaccia inglese, «Current version 2.1.4». Nessuna cartella `home` creata dentro la cartella dell'app: si apre con la home dell'utente, come dal menu. [PNG](previous.png) |
| Aggiorna con l'app aperta | Rifiutato prima del download: «Umi-OCR is running. Quit it, then try again.» Nessun byte scaricato, record ancora 2.1.4. |
| Dati dell'utente | Dopo l'apertura: lingua cambiata in `ja_JP` in `UmiOCR-data/.pre_settings`, un plugin finto in `UmiOCR-data/plugins/shift-qa-plugin`. `.settings` e `themes.json` sono quelli scritti o portati dall'app. |
| Aggiorna a 2.1.5 | Scaricati 277.369.884 byte. `.settings`, `.pre_settings`, `themes.json` e il plugin hanno lo stesso SHA-256 prima e dopo. La voce di menu è identica. Il rilevamento legge 2.1.5. |
| Apri 2.1.5 | Finestra «Umi-OCR v2.1.5» in giapponese («現在のバージョン • 2.1.5»): la lingua scelta prima dell'aggiornamento è rimasta. [PNG](current.png) |
| Rimuovi | Voce di menu e icona cancellate, record tolto, rilevamento vuoto. Nella cartella restano solo `.settings`, `.pre_settings`, `themes.json` e il plugin dell'utente, con lo stesso SHA-256 di prima. [Elenco](left-after-uninstall.txt) |

Il ciclo è passato 8 volte; i primi giri non avevano ancora il cambio di lingua, l'icona e la prova con l'app aperta. Quello registrato è sul codice finale del ramo: `SHIFT_QA_SETTLE=20 bash run.sh`, 80 secondi. Una release di Umi-OCR salvata in cache prima della ricevuta, senza digest, riprende il digest quando esce dalla cache: lo copre un test di `source.rs` (fallisce senza la correzione), non il ciclo.

**Libreria mancante.** Con il pacchetto `libxcb-icccm4` tolto dal guest (`dpkg -r --force-depends`), `SHIFT_QA_ONLY_REFUSAL=1 bash run.sh` passa: l'installazione è rifiutata prima del download con «Umi-OCR needs system libraries that aren't installed: libxcb-icccm.so.4. On Ubuntu or Debian install them with: sudo apt install libxcb-icccm4», senza file scaricati né cartella o voce di menu. Poi il pacchetto è stato rimesso. [Log](refusal.log)

## Limiti

- Umi-OCR carica 7 librerie dal sistema (`pending::UMI_OCR_LIBRARIES`) che Ubuntu 24.04 non ha di serie. Il launcher non le installa: controlla che ci siano prima del download e, se ne manca una, dice quali pacchetti installare. Le cerca nelle cartelle di sistema di Debian, Ubuntu, Fedora, openSUSE e Arch e conta solo i file che sono librerie a 64 bit per x86-64 (intestazione ELF), perché su alcuni sistemi `/usr/lib` contiene quelle a 32 bit; solo Ubuntu 24.04 è stato provato.
- `umi-ocr.sh` (dell'autore) non mette tra virgolette il proprio percorso: se la cartella dei dati del launcher ha uno spazio nel percorso, l'installazione è rifiutata prima del download con un messaggio. Questo caso è coperto da un test, non dal ciclo.
- Ogni passo gira in Bubblewrap con un profilo usa e getta; le aperture hanno solo il loopback (Umi-OCR apre il suo server su `127.0.0.1:1224`). Il riconoscimento del testo non è stato provato.

## Riproduzione

1. Guest Ubuntu 24.04 x64 chiamato `shift-launcher-qa`, utente senza privilegi, con `xvfb xauth xdotool x11-utils xfwm4 python3-pil bubblewrap dbus xz-utils fonts-noto-cjk` e i 7 pacchetti sopra. Su Ubuntu 24.04 Bubblewrap vuole `kernel.apparmor_restrict_unprivileged_userns=0`.
2. Copiare `verify.rs` in `crates/native/src/bin/umi-ocr-cycle.rs` e compilare `cargo build --locked -p artcraft-launcher-native --bin umi-ocr-cycle`; copiare l'eseguibile come `verify` accanto a `run.sh`.
3. In `umi-ocr/` accanto a `run.sh`: le risposte di GitHub per le due release (`gh api repos/hiroi-sora/Umi-OCR/releases/tags/v2.1.4 > v2.1.4.json`, idem per v2.1.5) e `sha256sum` dei due archivi scaricati (`v2.1.4.sha256`, `v2.1.5.sha256`).
4. `SHIFT_QA_SETTLE=20 bash run.sh`. Il profilo di prova viene cancellato alla fine anche se il ciclo fallisce. Per il rifiuto: togliere uno dei 7 pacchetti, `SHIFT_QA_ONLY_REFUSAL=1 bash run.sh`, poi rimetterlo.

Il guest era una copia di `shift-batch230-guest` (stesso `prep-vm.sh`, 8 vCPU e 10 GiB) creata per questo lavoro e cancellata alla fine: la chiave del guest `shift-batch230` sulla porta 46021 non c'era né sul Mac Pro né sull'AX42.
