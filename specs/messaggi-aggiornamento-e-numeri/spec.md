# Messaggio chiaro per l'aggiornamento Linux e numeri in Trova app (#46, #39)

Ramo `f/messaggi-aggiornamento-e-numeri`, base `f/pro-371-next-verification`.

## Pezzo → repo che lo fa già

| Pezzo | Repo | Esito |
| --- | --- | --- |
| Formato compatto dei numeri (`Intl.NumberFormat`) | API standard del browser, nessuna repo | già usata; si riusa, non si riscrive |
| Codici di uscita da un processo figlio | `std::process::exit`, convenzione `sysexits.h` | si usa 65 (`EX_DATAERR`) |
| Traduzione dei testi dell'app | l'app Tauri non ha un catalogo: i testi stanno in `native.js` / `discoveries.js` con `it ? … : …` | si segue questa strada, nessuna libreria nuova |

Nessuna dipendenza nuova.

## #46 — pacchetto cambiato durante la password

Oggi: il DEB cambia mentre `pkexec` chiede la password → il passo di root rifiuta (giusto) ed esce con 1 →
`signed.rs` lo legge come `installation_failed` → l'interfaccia dice «Aggiornamento non riuscito», uguale a un guasto di apt.

Criteri di finito:
1. Il passo di root esce con un codice dedicato (65) solo quando il controllo `package_changed` fallisce. Ogni altro errore resta con il codice di prima.
2. `signed.rs` trasforma 65 in `package_changed`; 126 e 127 restano `installation_cancelled` / `installation_permissions`; il resto resta `installation_failed`.
3. `native.js` mostra, per `package_changed`, in IT «Il pacchetto è cambiato durante la richiesta della password. Nessuna modifica fatta.» e in EN «The package changed while the password was requested. No changes were made.».
4. Test: il pacchetto cambiato prima della copia è ancora rifiutato e l'installer non parte; un installer che fallisce resta `installation_failed`; l'eseguibile vero, lanciato come lo lancia `pkexec`, esce con 65; il codice 65 diventa `package_changed`; `native.js` ha il testo in IT e EN.
5. La sicurezza non cambia: stessi controlli, stesso ordine, stessa copia in cartella di root.

Non tocca: la copia, l'hash, `dpkg-deb`, `apt-get`, il permesso polkit.

## #39 — numeri e nomi in Trova app

Oggi: Trova app usa `Intl` compatto («40,3K» in italiano, «40.3K» in inglese); il catalogo ha «40.3k» scritto a mano
nell'HTML in entrambe le lingue (una cifra decimale, `k` minuscola, `M` sopra il milione).

Criteri di finito:
1. Un solo formatter (`window.shiftFormat.count(numero, lingua)`) in `catalog.js`, con il formato del catalogo: sotto 1.000 il numero intero; da 1.000 una cifra decimale + `k`; da 1.000.000 una cifra decimale + `M`; separatore decimale della lingua attiva («40,3k» in IT, «40.3k» in EN).
2. Trova app, Kit di lavoro e le stelle del catalogo (pagina e schede) usano quel formatter. Il numero intero nel `title`/`aria-label` usa il separatore della lingua attiva.
3. Il sottotitolo dell'autore in Trova app passa da `shiftFormat.author(testo, lingua)`: in IT «X contributors», «X and contributors», «X & contributors» diventano «X e collaboratori»; in EN resta com'è. «Team» e i nomi propri non cambiano.
4. Test Node (in `tools/tests/`) sul formatter, sui casi limite (999, 1.000, 999.950, 1.000.000) e sul testo dell'autore.
5. Catture lette (PNG aperto) di Trova app in IT e EN e del messaggio nuovo.

Non tocca: gli `.html` generati, il catalogo Rust, `curated.json`. La colonna autore del catalogo resta com'è (fuori dalla richiesta della issue).

## Prova dal vivo

Compilazione e test su VPS1 con sysroot utente (nessun pacchetto di sistema installato). Catture: Chromium headless
sulla pagina vera (`it.html`/`en.html`) con `window.__TAURI__` simulato — diverso dal WebKit dell'app; scritto nella PR.
