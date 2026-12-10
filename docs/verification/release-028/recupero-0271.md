# Copie della v0.27.1 per il recupero del launcher

I tre installatori manuali della v0.27.1 sono ancora presenti sui banchi. Per ciascuno, lunghezza e SHA-256 della copia coincidono con l’asset GitHub. Su Linux è disponibile anche l’archivio portabile. Il confronto dei file lascia aperta la prova di reinstallazione con il launcher guasto.

## Release GitHub

Rilevazione del 10 dicembre 2026 dalle 21:10 UTC. Repository `pampa-stack/shiftanything`, release `474890702`, tag `v0.27.1`, pubblicata il `2026-12-09T10:22:46Z`, commit `40d15932ca5fece38317101e40ec1c26df9df2bb`. I 12 ID numerici, le lunghezze e i digest provengono dai campi `assets[].id`, `.size` e `.digest` dell’API REST. Piattaforma e impiego provengono dai nomi degli asset e dai target del manifest originale. [API della release](https://api.github.com/repos/pampa-stack/shiftanything/releases/tags/v0.27.1) · [Pagina di download](https://github.com/pampa-stack/shiftanything/releases/tag/v0.27.1) · [Provenienza delle build](https://github.com/pampa-stack/shiftanything/blob/9600cd89af83df00690603b389eb1d95ca2887f0/docs/verification/release-0271/builds.json)

| Asset ID | Nome | Versione | Sistema e architettura | Uso | Byte | SHA-256 dichiarato da GitHub |
|---:|---|---|---|---|---:|---|
| 854860288 | `counts.json` | 0.27.1 | Multipiattaforma | Conteggi della release | 396 | `cf3705853b835087dd0764a77786d2cef983e3f383faee9deef43d59d55d50bd` |
| 855837639 | `latest-0.27.1-originale.json` | 0.27.1 | Multipiattaforma | Manifest originale, offre 0.27.1 | 1957 | `09af5e73037b2d5092e7b835f68326bc0cef0d0c0cd7ad362f344ec9d8abb3af` |
| 855837785 | `latest.json` | 0.26.0 | Multipiattaforma | Manifest ponte, offre 0.26.0 | 1957 | `c5be994997b54ed95e4ea9762c7cc22547192beab6a486bed20888538ae09ae4` |
| 854810137 | `SHA256SUMS.txt` | 0.27.1 | Multipiattaforma | Elenco SHA-256 dell’editore | 943 | `90bc2fd72e0c90c4f7e2f5b26a615b4d6d183556ff5fd7b89c42d68b17d2510d` |
| 854507091 | `ShiftAnything-0.27.1-linux-amd64.deb` | 0.27.1 | Linux amd64 | Installazione Debian/Ubuntu e updater | 51598512 | `131af422ab47603866c7bff8bbf70b98fe566d8c696137dfa4b51c92762cc741` |
| 854809795 | `ShiftAnything-0.27.1-linux-amd64.deb.sig` | 0.27.1 | Linux amd64 | Firma updater | 448 | `89015f9973dfe3f5ed2cb0a4cc9735d6bb4a9e4dbee294818924720d3ec82fcc` |
| 854809778 | `ShiftAnything-0.27.1-linux-amd64.tar.gz` | 0.27.1 | Linux amd64 | Archivio portabile Linux | 56076847 | `9baa07a24a747024d7594f55be3f01b64b84cc22ac45a194fadd4060bd781170` |
| 854809793 | `ShiftAnything-0.27.1-macos-arm64.app.tar.gz` | 0.27.1 | macOS arm64 | Archivio app per updater Mac | 56246217 | `0a0f91ce91c3e86534260997da69fb183425767518c2595fe25237e4972d4091` |
| 854809791 | `ShiftAnything-0.27.1-macos-arm64.app.tar.gz.sig` | 0.27.1 | macOS arm64 | Firma updater | 460 | `23d4b239b382262ddfb89269f05a92360e9c1701c06d8102de0048de7a4a14d7` |
| 854809788 | `ShiftAnything-0.27.1-macos-arm64.dmg` | 0.27.1 | macOS arm64 | Installazione manuale Mac | 59891523 | `a914f612a00abca5caf3fcaec0745202a1437df7cb1f346b8c4934ac39538613` |
| 854507093 | `ShiftAnything-0.27.1-windows-x64-setup.exe` | 0.27.1 | Windows x64 | Installazione Windows e updater | 50667953 | `55b00fce52b109ea8d2484263000d3e8857352e55362a486c02d8d1acae6043e` |
| 854810013 | `ShiftAnything-0.27.1-windows-x64-setup.exe.sig` | 0.27.1 | Windows x64 | Firma updater | 456 | `99b75693199e7d7dc8db280e281e023cba04264b79be9deebc282acd57da05a2` |

## Copie già presenti

Le misure sono state raccolte su AX42, VPS1 e Air il 10 dicembre 2026. La colonna ID identifica l’asset confrontato, anche quando il nome storico del file è diverso. Le copie temporanee sono utilizzabili finché il banco le conserva.

| Banco e cartella | Nome locale | Asset ID | Byte misurati | SHA-256 calcolato sulla copia |
|---|---|---:|---:|---|
| AX42 · `r0271chk/` | `SHA256SUMS.txt` | 854810137 | 943 | `90bc2fd72e0c90c4f7e2f5b26a615b4d6d183556ff5fd7b89c42d68b17d2510d` |
| AX42 · `r0271chk/` | `ShiftAnything-0.27.1-linux-amd64.deb` | 854507091 | 51598512 | `131af422ab47603866c7bff8bbf70b98fe566d8c696137dfa4b51c92762cc741` |
| AX42 · `r0271chk/` | `ShiftAnything-0.27.1-linux-amd64.deb.sig` | 854809795 | 448 | `89015f9973dfe3f5ed2cb0a4cc9735d6bb4a9e4dbee294818924720d3ec82fcc` |
| AX42 · `r0271chk/` | `ShiftAnything-0.27.1-macos-arm64.app.tar.gz` | 854809793 | 56246217 | `0a0f91ce91c3e86534260997da69fb183425767518c2595fe25237e4972d4091` |
| AX42 · `r0271chk/` | `ShiftAnything-0.27.1-macos-arm64.app.tar.gz.sig` | 854809791 | 460 | `23d4b239b382262ddfb89269f05a92360e9c1701c06d8102de0048de7a4a14d7` |
| AX42 · `r0271chk/` | `ShiftAnything-0.27.1-windows-x64-setup.exe` | 854507093 | 50667953 | `55b00fce52b109ea8d2484263000d3e8857352e55362a486c02d8d1acae6043e` |
| AX42 · `r0271chk/` | `ShiftAnything-0.27.1-windows-x64-setup.exe.sig` | 854810013 | 456 | `99b75693199e7d7dc8db280e281e023cba04264b79be9deebc282acd57da05a2` |
| AX42 · `r0271chk/` | `latest.json` | 855837639 | 1957 | `09af5e73037b2d5092e7b835f68326bc0cef0d0c0cd7ad362f344ec9d8abb3af` |
| AX42 · `v0271/` | `ShiftAnything-0.27.1-linux-amd64.tar.gz` | 854809778 | 56076847 | `9baa07a24a747024d7594f55be3f01b64b84cc22ac45a194fadd4060bd781170` |
| AX42 · `v0271/` | `ShiftAnything-0.27.1-macos-arm64.app.tar.gz` | 854809793 | 56246217 | `0a0f91ce91c3e86534260997da69fb183425767518c2595fe25237e4972d4091` |
| AX42 · `v0271/` | `ShiftAnything-0.27.1-windows-x64-setup.exe` | 854507093 | 50667953 | `55b00fce52b109ea8d2484263000d3e8857352e55362a486c02d8d1acae6043e` |
| Air · `agg-0271/` | `SHA256SUMS.txt` | 854810137 | 943 | `90bc2fd72e0c90c4f7e2f5b26a615b4d6d183556ff5fd7b89c42d68b17d2510d` |
| Air · `agg-0271/` | `ShiftAnything-0.27.1-macos-arm64.dmg` | 854809788 | 59891523 | `a914f612a00abca5caf3fcaec0745202a1437df7cb1f346b8c4934ac39538613` |
| VPS1 · `download/` | `SHA256SUMS.txt` | 854810137 | 943 | `90bc2fd72e0c90c4f7e2f5b26a615b4d6d183556ff5fd7b89c42d68b17d2510d` |
| VPS1 · `download/` | `ShiftAnything-0.27.1-linux-amd64.deb` | 854507091 | 51598512 | `131af422ab47603866c7bff8bbf70b98fe566d8c696137dfa4b51c92762cc741` |
| VPS1 · `download/` | `ShiftAnything-0.27.1-linux-amd64.tar.gz` | 854809778 | 56076847 | `9baa07a24a747024d7594f55be3f01b64b84cc22ac45a194fadd4060bd781170` |
| VPS1 · `download/` | `ShiftAnything-0.27.1-macos-arm64.dmg` | 854809788 | 59891523 | `a914f612a00abca5caf3fcaec0745202a1437df7cb1f346b8c4934ac39538613` |
| VPS1 · `download/` | `ShiftAnything-0.27.1-windows-x64-setup.exe` | 854507093 | 50667953 | `55b00fce52b109ea8d2484263000d3e8857352e55362a486c02d8d1acae6043e` |
| VPS1 · `download/` | `latest-0.27.1-originale.json` | 855837639 | 1957 | `09af5e73037b2d5092e7b835f68326bc0cef0d0c0cd7ad362f344ec9d8abb3af` |
| VPS1 · `download/` | `latest.json` | 855837785 | 1957 | `c5be994997b54ed95e4ea9762c7cc22547192beab6a486bed20888538ae09ae4` |

Su VPS1 `download/` appartiene alla prova `prova-028-link-fissi-fpgjpppu`. Su AX42 `r0271chk/` è il banco di verifica della 0.27.1 e `v0271/` è la copia temporanea. Su Air `agg-0271/` conserva il DMG ufficiale. Per ripetere il confronto basta misurare la lunghezza del file e calcolare `sha256sum` oppure `shasum -a 256` sul percorso indicato. I quattro piccoli metadati recuperati da GitHub durante questo inventario sono esclusi dalle copie preesistenti.

## Manifest ponte e altri file

L’elenco storico `SHA256SUMS.txt` contiene otto voci per pacchetti e firme, più una riga `latest.json`. Quella riga identifica il manifest originale oggi conservato come `latest-0.27.1-originale.json` (ID 855837639). Il `latest.json` corrente della v0.27.1 (ID 855837785) offre il ponte 0.26.0. Entrambi misurano 1957 byte e hanno digest diversi. [Checksum storici](https://github.com/pampa-stack/shiftanything/blob/9600cd89af83df00690603b389eb1d95ca2887f0/docs/verification/release-0271/SHA256SUMS.txt) · [Ponte #497](https://github.com/pampa-stack/shiftanything/issues/497)

Il DMG locale Air della candidata #553 misura 61556720 byte, SHA-256 `183f0b3cf0a0d524205d67611efc4293ca5946834167a4c65875f4f883ae803b`. Il nome riporta 0.27.1, ma il prodotto viene dal commit candidato `4ea5d95b`. Le copie 0.26.0 e 0.27.0 e il bundle `.app` scompattato sul banco AX42 sono altri input. Per `counts.json` manca una copia preesistente confrontata sui tre banchi. Le firme `.sig` sono confrontate come file. La verifica crittografica storica è registrata nel referto della v0.27.1. [Referto firme](https://github.com/pampa-stack/shiftanything/blob/9600cd89af83df00690603b389eb1d95ca2887f0/docs/verification/release-0271/signatures.txt)

## Collaudo proposto con il launcher che non si avvia

Il 10 dicembre alle 21:33:51 UTC la Muse titolare su AX42 ha confrontato i referti conservati. Queste quattro prove restano da eseguire. Il prerequisito comune è una macchina di prova ripristinabile con un profilo isolato già popolato. Occorre registrare il percorso del profilo, una preferenza salvata e una ricevuta con dati di prova, poi documentare il tentativo di avvio fallito e il relativo esito. Un processo semplicemente chiuso può ripartire e non dimostra il guasto.

| Via di rientro | Prerequisito sul banco | Cosa deve risultare dopo il recupero |
|---|---|---|
| DMG macOS arm64 · 854809788 | Air, destinazione di prova separata dalla copia in uso, DMG ufficiale verificato e bundle accettato da Gatekeeper | Sostituire il solo bundle di prova. Dopo lo smontaggio del DMG, il processo deve partire dalla destinazione ripristinata. Leggere versione 0.27.1 da `Info.plist` e dal launcher avviato. |
| DEB Linux amd64 · 854507091 | Sistema Debian/Ubuntu di prova, gestore pacchetti utilizzabile con i normali permessi di amministrazione | Reinstallare il DEB con il gestore del sistema. Confrontare versione 0.27.1 in `dpkg-query`, percorso dell’eseguibile del processo e versione letta dal launcher riaperto. |
| Tar Linux amd64 · 854809778 | Directory separata e profilo di prova, glibc ≥ 2.39, GTK 3 e WebKitGTK 4.1 | Estrarre l’archivio e avviare `./shiftanything`. Verificare che il processo parta da quella directory e mostri 0.27.1. Questa via recupera l’uso della copia portabile. Per dichiarare riparato anche il pacchetto di sistema serve una prova distinta. |
| Setup Windows x64 · 854507093 | Ambiente Windows di prova con profilo per utente, setup ammesso dalle protezioni attive e titolare presente per gli eventuali consensi | Eseguire il setup dallo stesso account. Rilevare processo e percorso installato, versione dell’eseguibile 0.27.1 e `DisplayVersion` della voce di disinstallazione utente. Un rifiuto del setup o del sistema resta un esito bloccato. |

Per ciascuna via il profilo riaperto deve restituire la preferenza e la ricevuta registrate prima del guasto. I log della v0.27.1 documentano gli indicatori di versione dopo un aggiornamento da un launcher funzionante. Il ponte #497 mantiene `latest.json` con la 0.26.0 per i client legacy. Dalla 0.28 il percorso previsto per chiave usa `latest-<ID>.json`. Il rientro manuale qui proposto deve partire dal pacchetto già verificato anche quando il launcher non riesce a leggere alcun manifest. Referto AX42 SHA-256 `bee665857101f4db86efe103f792486fa885dec4d02162e973685feb1b7350e2`. [Collaudo storico sui tre sistemi](https://github.com/pampa-stack/shiftanything/blob/9600cd89af83df00690603b389eb1d95ca2887f0/docs/verification/release-0271/README.md) · [Istruzioni del tar portabile](https://github.com/pampa-stack/shiftanything/blob/9600cd89af83df00690603b389eb1d95ca2887f0/packaging/linux/portable-README.md)
