# Prova viva: canali terzi con hash (Windows, VM A)

Metodo: esempio `verify_windows_standard` (stesso percorso del tasto Installa:
voce firmata → download → controllo SHA-256 → installazione per utente →
rimozione), compilato per Windows dal ramo `f/canali-terzi-hash`, eseguito
nella VM A (DESKTOP-36VK9R3) come utente standard W7Std, una sessione alla
volta dentro `flock ~/lavori/vm-a.lock`. Voci `winget` firmate in
`strumenti/dati-prova/` (tag, file, SHA-256 del manifest, indirizzo autore).

## Esiti (log/)

| App | File e hash | Download + hash | Installazione | Rimozione |
|---|---|---|---|---|
| LibrePCB 2.1.1 | inno dentro l'autore, SHA-256 del manifest | sì | per utente W7Std, versione 2.1.1, chiave uninstall | PASS, chiavi vuote |
| OpenTTD 15.3 | nullsoft dentro l'autore, SHA-256 del manifest | sì (installer avviato) | rifiutata: chiede diritti di amministratore, il launcher non li chiede mai | macchina invariata |
| CloudCompare v2.13.2 | inno dentro l'autore, SHA-256 del manifest | sì, 342 MB | rifiutata: Inno esce con codice 2 senza diritti di amministratore | macchina invariata |
| AionUi 2.2.2 | nullsoft dentro l'autore, SHA-256 del manifest | sì, 180 MB | rifiutata: il file è un archivio autoestraente, non un setup | macchina invariata |
| PortMaster 2.2.9 | nullsoft dentro l'autore, SHA-256 del manifest | timeout due volte, macchina invariata | non tentata oltre | non provata |

Ogni rifiuto è detto con una frase, niente è stato installato né cambiato.
Nessun dialogo di sistema è stato cliccato (UAC, SmartScreen): i job girano
senza finestre e scadono da soli.

## Mac (solo riga di comando, nessuna finestra)

Hash SHA-256 verificati su questa macchina per i 3 dmg che passano la regola
stretta (scaricati e confrontati con gli hash dei cask, tutti UGUALI):

- Jellyfin 12.4 arm64 (164 688 052 byte)
- Langflow 1.13.1 aarch64 (97 306 155 byte)
- Yubico Authenticator 7.5.0 (31 924 503 byte)

Manca la lettura statica (`lettura_statica_mac.py` vuole macOS con
`hdiutil`/`codesign`) e manca la prova con finestra: le 3 voci Mac restano
senza tasto finché un Mac non le legge.
