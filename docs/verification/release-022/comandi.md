# Uscite dei comandi lette insieme alle catture

Le catture mostrano l'interfaccia; versione, firma e origine dei file si leggono dai comandi qui sotto, eseguiti nello stesso momento.

## Prima della pubblicazione

- **Linux** (`linux-022-dopo.png`): `dpkg-query -W shiftanything` → `0.22.0`; `/usr/bin/shiftanything --version` → `shiftanything 0.22.0`.
- **Mac** (`mac-022-dopo-aggiornamento.png`): `CFBundleShortVersionString` → `0.22.0`; `ShiftAnything --version` → `shiftanything 0.22.0`; `spctl -a -vv -t execute` → `source=Notarized Developer ID`, `origin=Developer ID Application: Lorenzo Talamucci (3WAKU8JK5W)`.
- **Windows, Edge** (`win-01`…`win-04`): setup salvato da Edge con `Zone.Identifier` `ZoneId=3`; SHA-256 `46758013fd4a4ff7f053569b7a3adcbede0a16195b9bcd0e9c6e99fe96ac04aa`, uguale alla ricevuta di `release-nsis.ps1`; `Get-AuthenticodeSignature` → `NotSigned`.
- **Windows, installazione** (`win-05`): `HKCU\…\Uninstall\ShiftAnything` `DisplayVersion` → `0.22.0`; processo `ShiftAnything.exe` → `0.22.0`.
- **Windows, aggiornamento** (`win-06`…`win-08`): prima `DisplayVersion` `0.21.0` (setup di prova SHA-256 `1c26904f…`); dopo `DisplayVersion` → `0.22.0`, processo `ShiftAnything.exe` → `0.22.0`.
- **Fedora 43** (`fedora43-portatile-022.png`): contenitore `registry.fedoraproject.org/fedora:43` con `ShiftAnything-0.22.0-linux-amd64.tar.gz` estratto in `/app`; `rpm -q` → `webkit2gtk4.1-2.54.2-1.fc43.x86_64`, `gtk3-3.24.52-1.fc43.x86_64`; Xvfb `1440x960`.

## Dopo la pubblicazione

- **Linux** (`linux-live-*`): DEB scaricato da `releases/download/v0.21.0/ShiftAnything-0.21.0-linux-amd64.deb`, `dpkg-query` → `0.21.0`, canale `linux-x86_64-deb https://github.com/pampa-stack/shiftanything/releases/latest/download/latest.json`; dopo Installa `dpkg-query` → `0.22.0`, `--version` → `shiftanything 0.22.0`.
- **Mac** (`mac-live-*`): DMG `v0.21.0` pubblicato, `--version` → `0.21.0`, `spctl` → `Notarized Developer ID`, canale GitHub; dopo Installa `CFBundleShortVersionString` → `0.22.0`, `spctl` → `Notarized Developer ID`.
- **Windows** (`win-live-*`): Edge aperto su `https://github.com/pampa-stack/shiftanything/releases/latest/download/ShiftAnything-0.22.0-windows-x64-setup.exe` (la scheda visibile dietro il pannello dei download è una pagina già aperta prima); `Zone.Identifier` `HostUrl=https://release-assets.githubusercontent.com/…filename=ShiftAnything-0.22.0-windows-x64-setup.exe`; SHA-256 `46758013…`, uguale a `SHA256SUMS.txt`; dopo l'installazione `DisplayVersion` → `0.22.0`.
- **Landing** (`landing-022-*`): link letti dalla pagina con Playwright: «Scarica per Windows» → `https://github.com/pampa-stack/shiftanything/releases/download/v0.22.0/ShiftAnything-0.22.0-windows-x64-setup.exe`; Mac, Ubuntu e `.tar.gz` verso i file `v0.22.0`; versioni mostrate `0.22.0` su tutte e tre le schede.
