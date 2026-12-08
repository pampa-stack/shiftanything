# Quattro app: cartelle TCC cambiate e concessioni osservate

Stato: **MAIN1ca mantiene le quattro app contate, Mac183; nessuna nuova apertura**. Recupero in sola lettura dal log unificato Air dopo la revisione d73/6f08. Non è stato aperto né letto TCC.db. I vecchi `prompted []` non provavano zero concessioni. Le concessioni di un helper con la app responsabile sono incluse; una concessione AX con soggetto e responsabile sshd appartiene all’osservatore, non alla app.

Gli intervalli coprono nascita→ultima scrittura dei log privati delle riprove, con un secondo di margine. Tutti gli orari delle query sotto sono CET (UTC+1). Le ore dei metadati delle cartelle sono convertite in UTC e sono mtime/ctime del filesystem, **non** l’istante del campione: il vecchio stdout non aveva un timestamp per ogni NOTICE. Nessuna attribuzione della scrittura è dedotta dal solo stat.

Valori `authValue`: 0 negato, 1 non determinato, 2 consentito, 3 limitato; la mappatura è documentata dal manutentore della tabella [Fleet tcc_access](https://fleetdm.com/tables/tcc_access). Il valore 1 non è una concessione, ma nemmeno una prova di un diniego permanente. Il riepilogo prova soltanto gli esiti osservati, non un inventario completo di permessi preesistenti o di servizi mai interrogati.

Il limite “zero identificativi” **non copre l’interno delle cartelle TCC illeggibili**. Decisione MAIN1ca: le cartelle cambiate sharedfilelist (recenti), loginwindow e CloudDocs (iCloud Drive) sono gestite da servizi Apple e non corrispondono alla sola concessione osservata Contatti/AddressBook usata dal helper Apple. Nessuna cartella Contatti risulta cambiata: quattro app mantenute con questo limite. Il helper usa ora una tabella esplicita servizio→cartelle: concessione che copre la cartella cambiata, cartella fuori tabella con qualsiasi concessione, servizio sconosciuto, prompt o prova incompleta sono STOP. Non attribuisce da solo la scrittura al servizio Apple.

## frescobaldi

Intervallo TCC CET: `2026-12-08 18:40:01` → `2026-12-08 18:46:28`. Identità `org.frescobaldi.frescobaldi`.

Cartelle EPERM cambiate (stesso stato opaco; contenuti non letti):

- [frescobaldi-recursive-native-pass.txt:573](frescobaldi-recursive-native-pass.txt#L573) — `<login-home>/Library/Group Containers/group.com.apple.loginwindow.persistent-apps`; dopo: mtime `2026-12-08T17:43:08.416+00:00`, ctime `2026-12-08T17:43:08.416+00:00`.
- [frescobaldi-recursive-native-pass.txt:579](frescobaldi-recursive-native-pass.txt#L579) — `<login-home>/Library/Application Support/com.apple.sharedfilelist`; dopo: mtime `2026-12-08T17:43:07.478+00:00`, ctime `2026-12-08T17:43:07.478+00:00`.
- [frescobaldi-recursive-native-pass.txt:585](frescobaldi-recursive-native-pass.txt#L585) — `<login-home>/Library/Group Containers/group.com.apple.loginwindow.persistent-apps`; dopo: mtime `2026-12-08T17:43:22.619+00:00`, ctime `2026-12-08T17:43:22.619+00:00`.
- [frescobaldi-recursive-native-pass.txt:676](frescobaldi-recursive-native-pass.txt#L676) — `<login-home>/Library/Group Containers/group.com.apple.loginwindow.persistent-apps`; dopo: mtime `2026-12-08T17:44:54.165+00:00`, ctime `2026-12-08T17:44:54.165+00:00`.
- [frescobaldi-recursive-native-pass.txt:680](frescobaldi-recursive-native-pass.txt#L680) — `<login-home>/Library/Application Support/com.apple.sharedfilelist`; dopo: mtime `2026-12-08T17:44:53.206+00:00`, ctime `2026-12-08T17:44:53.206+00:00`.
- [frescobaldi-recursive-native-pass.txt:687](frescobaldi-recursive-native-pass.txt#L687) — `<login-home>/Library/Group Containers/group.com.apple.loginwindow.persistent-apps`; dopo: mtime `2026-12-08T17:45:08.077+00:00`, ctime `2026-12-08T17:45:08.077+00:00`.
- [frescobaldi-recursive-native-pass.txt:726](frescobaldi-recursive-native-pass.txt#L726) — `<login-home>/Library/Application Support/CloudDocs`; dopo: mtime `2026-12-08T17:45:17.358+00:00`, ctime `2026-12-08T17:45:17.358+00:00`.

Variazioni EPERM nominate: 7.

Concessioni con app come soggetto/responsabile/accesso:

- `2026-12-08 18:43:17.582` CET — `kTCCServiceAddressBook`, msgID `42977.2`, authValue `2`, authReason `11`. Responsabile `org.frescobaldi.frescobaldi`; usata/richiesta da `com.apple.SafariPlatformSupport.Helper`; soggetto esplicito `None`. Motivo registrato: 11; nessun prompt né consenso dato durante la prova.
- `2026-12-08 18:43:17.588` CET — `kTCCServiceAddressBook`, msgID `42977.3`, authValue `2`, authReason `11`. Responsabile `org.frescobaldi.frescobaldi`; usata/richiesta da `com.apple.SafariPlatformSupport.Helper`; soggetto esplicito `None`. Motivo registrato: 11; nessun prompt né consenso dato durante la prova.
- `2026-12-08 18:45:03.032` CET — `kTCCServiceAddressBook`, msgID `50229.2`, authValue `2`, authReason `11`. Responsabile `org.frescobaldi.frescobaldi`; usata/richiesta da `com.apple.SafariPlatformSupport.Helper`; soggetto esplicito `None`. Motivo registrato: 11; nessun prompt né consenso dato durante la prova.
- `2026-12-08 18:45:03.035` CET — `kTCCServiceAddressBook`, msgID `50229.3`, authValue `2`, authReason `11`. Responsabile `org.frescobaldi.frescobaldi`; usata/richiesta da `com.apple.SafariPlatformSupport.Helper`; soggetto esplicito `None`. Motivo registrato: 11; nessun prompt né consenso dato durante la prova.

Esiti app/helper recuperati, riga per richiesta (nessun percorso personale):

| Ora CET | msgID | Servizio | authValue | authReason | Soggetto o responsabile |
| --- | --- | --- | --- | --- | --- |
| 2026-12-08 18:43:04.751 | 553.1523 | kTCCServiceDeveloperTool | 0 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:43:09.756 | 42059.1 | kTCCServiceListenEvent | 1 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:43:09.769 | 450.2109 | kTCCServiceListenEvent | 1 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:43:12.928 | 42059.2 | kTCCServiceMicrophone | 1 | 0 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:43:12.933 | 460.184 | kTCCServiceMicrophone | 1 | 0 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:43:12.940 | 460.185 | kTCCServiceScreenCapture | 1 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:43:12.944 | 460.186 | kTCCServiceAudioCapture | 1 | 0 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:43:13.050 | 42977.1 | kTCCServiceListenEvent | 1 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:43:13.054 | 450.2136 | kTCCServiceListenEvent | 1 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:43:15.895 | 450.2161 | kTCCServiceScreenCapture | 1 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:43:15.931 | 43726.1 | kTCCServiceListenEvent | 1 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:43:15.935 | 450.2162 | kTCCServiceListenEvent | 1 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:43:17.582 | 42977.2 | kTCCServiceAddressBook | 2 | 11 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:43:17.588 | 42977.3 | kTCCServiceAddressBook | 2 | 11 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:44:50.534 | 553.1532 | kTCCServiceDeveloperTool | 0 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:44:55.545 | 50064.1 | kTCCServiceListenEvent | 1 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:44:55.548 | 450.2223 | kTCCServiceListenEvent | 1 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:44:58.264 | 50064.2 | kTCCServiceMicrophone | 1 | 0 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:44:58.268 | 460.187 | kTCCServiceMicrophone | 1 | 0 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:44:58.275 | 460.188 | kTCCServiceScreenCapture | 1 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:44:58.278 | 460.189 | kTCCServiceAudioCapture | 1 | 0 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:44:58.358 | 50229.1 | kTCCServiceListenEvent | 1 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:44:58.366 | 450.2246 | kTCCServiceListenEvent | 1 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:45:01.378 | 450.2273 | kTCCServiceScreenCapture | 1 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:45:01.412 | 50311.1 | kTCCServiceListenEvent | 1 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:45:01.416 | 450.2274 | kTCCServiceListenEvent | 1 | 5 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:45:03.032 | 50229.2 | kTCCServiceAddressBook | 2 | 11 | org.frescobaldi.frescobaldi |
| 2026-12-08 18:45:03.035 | 50229.3 | kTCCServiceAddressBook | 2 | 11 | org.frescobaldi.frescobaldi |

Prompt nei 30 msgID attribuiti: 0. Esiti app/helper: 28, concessioni: 4. Gli altri msgID, inclusa AX del nostro osservatore, non sono conteggiati come concessioni della app.

## tigervnc

Intervallo TCC CET: `2026-12-08 18:52:32` → `2026-12-08 19:02:17`. Identità `com.tigervnc.tigervnc`.

Cartelle EPERM cambiate (stesso stato opaco; contenuti non letti):

- [tigervnc-recursive-native-pass.txt:458](tigervnc-recursive-native-pass.txt#L458) — `<login-home>/Library/Application Support/com.apple.sharedfilelist`; dopo: mtime `2026-12-08T18:00:19.282+00:00`, ctime `2026-12-08T18:00:19.282+00:00`.
- [tigervnc-recursive-native-pass.txt:483](tigervnc-recursive-native-pass.txt#L483) — `<login-home>/Library/Group Containers/group.com.apple.loginwindow.persistent-apps`; dopo: mtime `2026-12-08T18:00:20.703+00:00`, ctime `2026-12-08T18:00:20.703+00:00`.
- [tigervnc-recursive-native-pass.txt:505](tigervnc-recursive-native-pass.txt#L505) — `<login-home>/Library/Application Support/com.apple.sharedfilelist`; dopo: mtime `2026-12-08T18:00:41.785+00:00`, ctime `2026-12-08T18:00:41.785+00:00`.
- [tigervnc-recursive-native-pass.txt:508](tigervnc-recursive-native-pass.txt#L508) — `<login-home>/Library/Group Containers/group.com.apple.loginwindow.persistent-apps`; dopo: mtime `2026-12-08T18:00:43.123+00:00`, ctime `2026-12-08T18:00:43.123+00:00`.
- [tigervnc-recursive-native-pass.txt:519](tigervnc-recursive-native-pass.txt#L519) — `<login-home>/Library/Group Containers/group.com.apple.loginwindow.persistent-apps`; dopo: mtime `2026-12-08T18:00:56.410+00:00`, ctime `2026-12-08T18:00:56.410+00:00`.

Variazioni EPERM nominate: 5.

Concessioni con app come soggetto/responsabile/accesso:

- `2026-12-08 19:00:28.894` CET — `kTCCServiceAddressBook`, msgID `66563.2`, authValue `2`, authReason `11`. Responsabile `com.tigervnc.tigervnc`; usata/richiesta da `com.apple.SafariPlatformSupport.Helper`; soggetto esplicito `None`. Motivo registrato: 11; nessun prompt né consenso dato durante la prova.
- `2026-12-08 19:00:51.366` CET — `kTCCServiceAddressBook`, msgID `67053.2`, authValue `2`, authReason `11`. Responsabile `com.tigervnc.tigervnc`; usata/richiesta da `com.apple.SafariPlatformSupport.Helper`; soggetto esplicito `None`. Motivo registrato: 11; nessun prompt né consenso dato durante la prova.

Esiti app/helper recuperati, riga per richiesta (nessun percorso personale):

| Ora CET | msgID | Servizio | authValue | authReason | Soggetto o responsabile |
| --- | --- | --- | --- | --- | --- |
| 2026-12-08 19:00:15.462 | 553.1583 | kTCCServiceDeveloperTool | 0 | 5 | com.tigervnc.tigervnc |
| 2026-12-08 19:00:15.591 | 66545.1 | kTCCServiceListenEvent | 1 | 5 | com.tigervnc.tigervnc |
| 2026-12-08 19:00:15.595 | 450.2342 | kTCCServiceListenEvent | 1 | 5 | com.tigervnc.tigervnc |
| 2026-12-08 19:00:15.902 | 66563.1 | kTCCServiceListenEvent | 1 | 5 | com.tigervnc.tigervnc |
| 2026-12-08 19:00:15.906 | 450.2343 | kTCCServiceListenEvent | 1 | 5 | com.tigervnc.tigervnc |
| 2026-12-08 19:00:27.294 | 450.2440 | kTCCServiceScreenCapture | 1 | 5 | com.tigervnc.tigervnc |
| 2026-12-08 19:00:27.327 | 66851.1 | kTCCServiceListenEvent | 1 | 5 | com.tigervnc.tigervnc |
| 2026-12-08 19:00:27.330 | 450.2441 | kTCCServiceListenEvent | 1 | 5 | com.tigervnc.tigervnc |
| 2026-12-08 19:00:28.894 | 66563.2 | kTCCServiceAddressBook | 2 | 11 | com.tigervnc.tigervnc |
| 2026-12-08 19:00:37.886 | 553.1586 | kTCCServiceDeveloperTool | 0 | 5 | com.tigervnc.tigervnc |
| 2026-12-08 19:00:38.010 | 67035.1 | kTCCServiceListenEvent | 1 | 5 | com.tigervnc.tigervnc |
| 2026-12-08 19:00:38.013 | 450.2452 | kTCCServiceListenEvent | 1 | 5 | com.tigervnc.tigervnc |
| 2026-12-08 19:00:38.302 | 67053.1 | kTCCServiceListenEvent | 1 | 5 | com.tigervnc.tigervnc |
| 2026-12-08 19:00:38.306 | 450.2455 | kTCCServiceListenEvent | 1 | 5 | com.tigervnc.tigervnc |
| 2026-12-08 19:00:49.821 | 450.2552 | kTCCServiceScreenCapture | 1 | 5 | com.tigervnc.tigervnc |
| 2026-12-08 19:00:49.857 | 67313.1 | kTCCServiceListenEvent | 1 | 5 | com.tigervnc.tigervnc |
| 2026-12-08 19:00:49.861 | 450.2553 | kTCCServiceListenEvent | 1 | 5 | com.tigervnc.tigervnc |
| 2026-12-08 19:00:51.366 | 67053.2 | kTCCServiceAddressBook | 2 | 11 | com.tigervnc.tigervnc |

Prompt nei 20 msgID attribuiti: 0. Esiti app/helper: 18, concessioni: 2. Gli altri msgID, inclusa AX del nostro osservatore, non sono conteggiati come concessioni della app.

## librepcb

Intervallo TCC CET: `2026-12-08 19:03:56` → `2026-12-08 19:07:23`. Identità `org.librepcb.LibrePCB`.

Cartelle EPERM cambiate (stesso stato opaco; contenuti non letti):

- [librepcb-recursive-native-pass.txt:459](librepcb-recursive-native-pass.txt#L459) — `<login-home>/Library/Application Support/com.apple.sharedfilelist`; dopo: mtime `2026-12-08T18:05:37.136+00:00`, ctime `2026-12-08T18:05:37.136+00:00`.
- [librepcb-recursive-native-pass.txt:460](librepcb-recursive-native-pass.txt#L460) — `<login-home>/Library/Group Containers/group.com.apple.loginwindow.persistent-apps`; dopo: mtime `2026-12-08T18:05:40.587+00:00`, ctime `2026-12-08T18:05:40.587+00:00`.
- [librepcb-recursive-native-pass.txt:478](librepcb-recursive-native-pass.txt#L478) — `<login-home>/Library/Group Containers/group.com.apple.loginwindow.persistent-apps`; dopo: mtime `2026-12-08T18:05:52.104+00:00`, ctime `2026-12-08T18:05:52.104+00:00`.
- [librepcb-recursive-native-pass.txt:507](librepcb-recursive-native-pass.txt#L507) — `<login-home>/Library/Application Support/com.apple.sharedfilelist`; dopo: mtime `2026-12-08T18:06:01.323+00:00`, ctime `2026-12-08T18:06:01.323+00:00`.
- [librepcb-recursive-native-pass.txt:510](librepcb-recursive-native-pass.txt#L510) — `<login-home>/Library/Group Containers/group.com.apple.loginwindow.persistent-apps`; dopo: mtime `2026-12-08T18:06:15.913+00:00`, ctime `2026-12-08T18:06:15.913+00:00`.

Variazioni EPERM nominate: 5.

Concessioni con app come soggetto/responsabile/accesso:

- Nessuna concessione osservata con queste attribuzioni.

Esiti app/helper recuperati, riga per richiesta (nessun percorso personale):

| Ora CET | msgID | Servizio | authValue | authReason | Soggetto o responsabile |
| --- | --- | --- | --- | --- | --- |
| 2026-12-08 19:05:33.541 | 553.1606 | kTCCServiceDeveloperTool | 0 | 5 | org.librepcb.LibrePCB |
| 2026-12-08 19:05:34.916 | 72115.1 | kTCCServiceListenEvent | 1 | 5 | org.librepcb.LibrePCB |
| 2026-12-08 19:05:34.920 | 450.2597 | kTCCServiceListenEvent | 1 | 5 | org.librepcb.LibrePCB |
| 2026-12-08 19:05:45.461 | 450.2688 | kTCCServiceScreenCapture | 1 | 5 | org.librepcb.LibrePCB |
| 2026-12-08 19:05:45.498 | 72317.1 | kTCCServiceListenEvent | 1 | 5 | org.librepcb.LibrePCB |
| 2026-12-08 19:05:45.503 | 450.2689 | kTCCServiceListenEvent | 1 | 5 | org.librepcb.LibrePCB |
| 2026-12-08 19:05:57.503 | 553.1608 | kTCCServiceDeveloperTool | 0 | 5 | org.librepcb.LibrePCB |
| 2026-12-08 19:05:58.916 | 72788.1 | kTCCServiceListenEvent | 1 | 5 | org.librepcb.LibrePCB |
| 2026-12-08 19:05:58.928 | 450.2711 | kTCCServiceListenEvent | 1 | 5 | org.librepcb.LibrePCB |
| 2026-12-08 19:06:09.356 | 450.2799 | kTCCServiceScreenCapture | 1 | 5 | org.librepcb.LibrePCB |
| 2026-12-08 19:06:09.393 | 73113.1 | kTCCServiceListenEvent | 1 | 5 | org.librepcb.LibrePCB |
| 2026-12-08 19:06:09.397 | 450.2800 | kTCCServiceListenEvent | 1 | 5 | org.librepcb.LibrePCB |

Prompt nei 14 msgID attribuiti: 0. Esiti app/helper: 12, concessioni: 0. Gli altri msgID, inclusa AX del nostro osservatore, non sono conteggiati come concessioni della app.

## kid3

Intervallo TCC CET: `2026-12-08 19:11:21` → `2026-12-08 19:14:32`. Identità `org.kde.kid3`.

Cartelle EPERM cambiate (stesso stato opaco; contenuti non letti):

- [kid3-recursive-native-pass.txt:574](kid3-recursive-native-pass.txt#L574) — `<login-home>/Library/Group Containers/group.com.apple.loginwindow.persistent-apps`; dopo: mtime `2026-12-08T18:12:54.160+00:00`, ctime `2026-12-08T18:12:54.160+00:00`.
- [kid3-recursive-native-pass.txt:590](kid3-recursive-native-pass.txt#L590) — `<login-home>/Library/Application Support/com.apple.sharedfilelist`; dopo: mtime `2026-12-08T18:12:52.046+00:00`, ctime `2026-12-08T18:12:52.046+00:00`.
- [kid3-recursive-native-pass.txt:593](kid3-recursive-native-pass.txt#L593) — `<login-home>/Library/Group Containers/group.com.apple.loginwindow.persistent-apps`; dopo: mtime `2026-12-08T18:13:06.628+00:00`, ctime `2026-12-08T18:13:06.628+00:00`.
- [kid3-recursive-native-pass.txt:748](kid3-recursive-native-pass.txt#L748) — `<login-home>/Library/Group Containers/group.com.apple.loginwindow.persistent-apps`; dopo: mtime `2026-12-08T18:13:21.145+00:00`, ctime `2026-12-08T18:13:21.145+00:00`.
- [kid3-recursive-native-pass.txt:752](kid3-recursive-native-pass.txt#L752) — `<login-home>/Library/Application Support/com.apple.sharedfilelist`; dopo: mtime `2026-12-08T18:13:18.818+00:00`, ctime `2026-12-08T18:13:18.818+00:00`.
- [kid3-recursive-native-pass.txt:755](kid3-recursive-native-pass.txt#L755) — `<login-home>/Library/Group Containers/group.com.apple.loginwindow.persistent-apps`; dopo: mtime `2026-12-08T18:13:33.871+00:00`, ctime `2026-12-08T18:13:33.871+00:00`.

Variazioni EPERM nominate: 6.

Concessioni con app come soggetto/responsabile/accesso:

- Nessuna concessione osservata con queste attribuzioni.

Esiti app/helper recuperati, riga per richiesta (nessun percorso personale):

| Ora CET | msgID | Servizio | authValue | authReason | Soggetto o responsabile |
| --- | --- | --- | --- | --- | --- |
| 2026-12-08 19:12:48.059 | 553.1628 | kTCCServiceDeveloperTool | 0 | 5 | org.kde.kid3 |
| 2026-12-08 19:12:48.433 | 79849.1 | kTCCServiceListenEvent | 1 | 5 | org.kde.kid3 |
| 2026-12-08 19:12:48.436 | 450.2837 | kTCCServiceListenEvent | 1 | 5 | org.kde.kid3 |
| 2026-12-08 19:12:49.003 | 79849.2 | kTCCServiceMicrophone | 1 | 0 | org.kde.kid3 |
| 2026-12-08 19:12:49.006 | 460.190 | kTCCServiceMicrophone | 1 | 0 | org.kde.kid3 |
| 2026-12-08 19:12:49.011 | 460.191 | kTCCServiceScreenCapture | 1 | 5 | org.kde.kid3 |
| 2026-12-08 19:12:49.014 | 460.192 | kTCCServiceAudioCapture | 1 | 0 | org.kde.kid3 |
| 2026-12-08 19:12:59.983 | 450.2934 | kTCCServiceScreenCapture | 1 | 5 | org.kde.kid3 |
| 2026-12-08 19:13:00.028 | 80043.1 | kTCCServiceListenEvent | 1 | 5 | org.kde.kid3 |
| 2026-12-08 19:13:00.031 | 450.2935 | kTCCServiceListenEvent | 1 | 5 | org.kde.kid3 |
| 2026-12-08 19:13:15.015 | 553.1630 | kTCCServiceDeveloperTool | 0 | 5 | org.kde.kid3 |
| 2026-12-08 19:13:15.403 | 81721.1 | kTCCServiceListenEvent | 1 | 5 | org.kde.kid3 |
| 2026-12-08 19:13:15.410 | 450.2948 | kTCCServiceListenEvent | 1 | 5 | org.kde.kid3 |
| 2026-12-08 19:13:16.002 | 81721.2 | kTCCServiceMicrophone | 1 | 0 | org.kde.kid3 |
| 2026-12-08 19:13:16.005 | 460.193 | kTCCServiceMicrophone | 1 | 0 | org.kde.kid3 |
| 2026-12-08 19:13:16.009 | 460.194 | kTCCServiceScreenCapture | 1 | 5 | org.kde.kid3 |
| 2026-12-08 19:13:16.012 | 460.195 | kTCCServiceAudioCapture | 1 | 0 | org.kde.kid3 |
| 2026-12-08 19:13:27.097 | 450.3045 | kTCCServiceScreenCapture | 1 | 5 | org.kde.kid3 |
| 2026-12-08 19:13:27.142 | 83545.1 | kTCCServiceListenEvent | 1 | 5 | org.kde.kid3 |
| 2026-12-08 19:13:27.146 | 450.3046 | kTCCServiceListenEvent | 1 | 5 | org.kde.kid3 |

Prompt nei 22 msgID attribuiti: 0. Esiti app/helper: 20, concessioni: 0. Gli altri msgID, inclusa AX del nostro osservatore, non sono conteggiati come concessioni della app.


[Regressione rossa, 103 test verdi e replay storico con la nuova tabella](tcc-service-guard-checks.txt). Nessuna nuova apertura.

Terza revisione MAIN3a6a: la ricerca iniziale per `identifier=` poteva perdere richieste note soltanto dal soggetto. Il filtro è sostituito dalla lettura di tutte le righe TCC dell’intervallo; nuovo replay con identità bundle, percorso Applications privato e PID propri presenti nei vecchi referti.

Limite ambiente: «le concessioni già presenti prima del ciclo non sono leggibili sull’Air; per queste 4 app non ce ne possono essere di date dall’utente, perché l’app non era mai stata installata fuori dai cicli e ogni richiesta di permesso ferma il ciclo; restano possibili solo concessioni per diritto di firma, che compaiono nei registri del ciclo». Nessun tentativo di aggirarlo.
