# ZIP ufficiali: architettura verificata, ciclo non eseguito

Il 7 dicembre, letta la lista dei file ZIP e l'intestazione ELF dei rispettivi AppImage senza eseguire le app o leggere il loro sorgente:

| Release e archivio | Byte | SHA-256 misurato | File interno |
|---|---:|---|---|
| [Sioyek 2.0.0, portable](https://github.com/ahrm/sioyek/releases/tag/v2.0.0) | 57.583.838 | `3f90659c1f29705de680b3607ae247582eab8860015c208d364a0f3fc15d3222` | `Sioyek-x86_64.AppImage`, ELF 64 bit, macchina x86-64 |
| [Restic Browser 0.3.2](https://github.com/emuell/restic-browser/releases/tag/v0.3.2) | 71.741.518 | `02aa841b26cac7f5b0d787fb6051396719e56a0225d7a2872a800c3bc1520581` | `restic-browser.AppImage`, ELF 64 bit, macchina x86-64 |
| [Restic Browser 0.3.3](https://github.com/emuell/restic-browser/releases/tag/v0.3.3) | 80.201.028 | `6f59a1b392d7e48bcacecd161e831305e1ce7172f5a6a20df69154405ca54167` | `Restic-Browser.AppImage`, ELF 64 bit, macchina x86-64 |

Gli SHA-256 sono misurati sui download, non attribuiti a un checksum pubblicato. Il launcher non installa AppImage annidati in ZIP: disponibilità e architettura non costituiscono un ciclo di installazione, aggiornamento e rimozione. Il Flatpak Sioyek resta escluso per il runtime a fine vita.
