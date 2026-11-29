# Messaggio del pacchetto cambiato e numeri in Trova app (#46, #39)

Prova del 29 novembre 2026 su VPS1 (Ubuntu 24.04 x86_64), sul ramo `f/messaggi-aggiornamento-e-numeri`.

## Cosa si vede

| Cattura | Come è stata presa | Cosa mostra |
| --- | --- | --- |
| [Trova app, italiano](trova-app-it.png) | App vera (WebKitGTK 2.52.6) su Xvfb 1440 × 900, profilo isolato, senza rete, clic su «Trova app» e sul primo esempio | «★ 40,3k» e «Collaboratori di OpenWhispr» |
| [Trova app, inglese](trova-app-en.png) | Come sopra, lingua `en` | «★ 40.3k» e «OpenWhispr contributors» |
| [Catalogo, italiano](catalogo-it.png) | Come sopra | «★ 81,7k», «★ 40,3k», «2,9M Flathub»: stesso formato di Trova app |
| [Catalogo, inglese](catalogo-en.png) | Come sopra | «★ 81.7k», «★ 40.3k», «2.9M Flathub» |
| [Pacchetto cambiato, italiano](pacchetto-cambiato-it.png) | `it.html` vera in Chromium headless 149, con lo stato dell'aggiornamento simulato (`package_changed`) | «Il pacchetto è cambiato durante la richiesta della password. Nessuna modifica fatta.» |
| [Pacchetto cambiato, inglese](pacchetto-cambiato-en.png) | `en.html`, stesso metodo | «The package changed while the password was requested. No changes were made.» |

## Cosa non è provato dal vivo

- Il messaggio nuovo è preso in Chromium con lo stato simulato, non nella finestra WebKit: portare l'app in quello stato
  vuole `pkexec`, la richiesta della password e un pacchetto firmato che cambia a metà, cose che non ci sono su VPS1.
  Il percorso dal codice di uscita al testo è coperto dai test (`launcher_update::deb`, `launcher_update::signed`,
  `tests/it/main.rs`): l'eseguibile vero, lanciato come lo lancia `pkexec`, esce con 65.
- Nessuna prova su macOS: le catture della issue #39 vengono da lì.

## Come ripetere

App vera: serve un sysroot utente con WebKitGTK (VPS1 non ha i pacchetti `-dev`; 135 pacchetti, 95 MB scaricati, nessun
pacchetto di sistema installato), `cargo test --no-run` per costruire il binario, Xvfb con un display proprio e
`bwrap --unshare-net` con la cartella `webkit2gtk-4.1` del sysroot montata su `/usr/lib/x86_64-linux-gnu/`.
Messaggio: Chromium headless con `window.__TAURI__` simulato, che risponde `launcher_update_state` con
`{status: 'error', error: 'package_changed', …}`. Gli script di sessione non sono nel repo: hanno percorsi fissi.
