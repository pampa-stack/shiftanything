# Provate e non accreditate (linux-e)

- **AdGuard Home v1.0.2** (archivio `AdGuardHome_linux_amd64.tar.gz`, SHA-256 `65272303…`): avviata con `-w . -c ./AdGuardHome.yaml --web-addr 127.0.0.1:13000 --no-check-update`, anche con `--no-permcheck`, esce subito con «this is the first launch of adguard home; you must run it as administrator». Il launcher non chiede privilegi per aprire un'app: esclusa.
- **Casdoor v4.34.0**: l'archivio spedisce `conf/app.conf` con `driverName = mysql`; con `driverName=sqlite` e una `dataSourceName` da variabili d'ambiente il programma non si mette in ascolto sulla porta (nessuna risposta in 12 s). Richiede MySQL: esclusa.
- Misure fatte sul host, in una cartella a parte, il 8 dicembre 2026.
