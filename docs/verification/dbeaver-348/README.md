# Prima finestra di DBeaver Community 26.2.5.2

Il 13 dicembre 2026 la finestra iniziale «Product Configuration» era presente sia sul MacBook Pro sia nella VM Windows x64. La sonda utilizzata nel ciclo Windows interrogava soltanto `Process.MainWindowHandle`. Sul processo DBeaver quel valore era zero anche quando Win32 elencava il dialogo di configurazione. [Issue #348](https://github.com/pampa-stack/shiftanything/issues/348)

## MacBook Pro

macOS 26.4 (25E246), arm64, launcher alla testa `856e197d`. DMG ufficiale da 124461569 byte, SHA-256 `84aa5edce7f78aa7c9bac8204956968cbdc6e194208a5654134ccbc6e29af60e`. La prova ha eseguito `install_dmg` su una cartella Applications temporanea, con il team atteso `42B6MDKMW8` e la versione attesa 26.2.5.2. Il backend ha riconosciuto il bundle e lo ha aperto con `install::launch`, home e workspace dedicati. [Release ufficiale](https://github.com/dbeaver/dbeaver/releases/tag/26.2.5.2)

| Ora UTC | Osservazione |
| --- | --- |
| 03:47:55 | Il comando di apertura del bundle è terminato con successo. |
| 03:48:09 | CoreGraphics elencava per il PID del bundle una finestra a schermo di livello zero, 600 × 450. |
| 03:48:35 | CoreGraphics riportava ancora 600 × 450. Accessibility restituiva il titolo «Product Configuration». |

Il processo della prova è stato chiuso. I rilievi sono testuali.

## Windows x64

Nella VM AX42 la prova ha verificato lo ZIP ufficiale da 126292719 byte, SHA-256 `c18ce1f6b7bde503a4532eb7a4c5120a41d8546776d45303d7bd1dce806667ea`. Ha estratto una copia temporanea, avviato direttamente il suo eseguibile con profilo e workspace nuovi e interrogato le finestre del PID avviato. Nel job `issue348-native-win-0450`, a 40 e a 60 secondi, il processo aggiornato con `Refresh()` restituiva `MainWindowHandle = 0`. A entrambi i rilievi `EnumWindows` trovava «Product Configuration», 600 × 450, con `IsWindowVisible = true` e un proprietario Win32.

Una seconda esecuzione (job `issue348-real-main-fix-0452`) ha applicato le due versioni di `Win` allo stesso PID e allo stesso dialogo, dopo 40 secondi. La funzione di `main` ha restituito `NO_WINDOW`. La funzione corretta ha restituito `WINDOW 347 76 933 519 Product Configuration` (bordi DWM). A fine prova restavano zero processi avviati dal job.

Il [test mirato](../cicli-windows-025/strumenti/test-owned-dialog.ps1) apre un dialogo modale prima di mostrare la finestra principale e chiama la stessa funzione `Win` usata nei cicli. Si esegue in una sessione desktop Windows con `powershell -NoProfile -File .\test-owned-dialog.ps1` dalla cartella dello script.

| Sonda | Esito del test Windows |
| --- | --- |
| `main` a `856e197d` | `Expected the visible first-run dialog, got ### window NO_WINDOW`, uscita 1. |
| Sonda corretta | `PASS visible owned dialog found with MainWindowHandle zero`, uscita 0. |

La prova riguarda l'apertura e la sua misurazione. Il crash Java segnalato nella prova storica, i residui dopo la rimozione e il ciclo Windows completo restano da verificare.
