# Footer senza Reddit (PRO-437)

Cattura dell'8 dicembre 2026 su Linux x86_64 (VPS2) dentro `Xvfb`, della sola finestra Chromium a `1440×900`, letta prima del commit, dalle pagine di questo ramo.

`it-1440-footer.png`: in basso a destra il footer mostra, dopo «Powered by Promptica», le icone LinkedIn, Instagram, X e Discord. Reddit non c'è.

Prove a testo: `node tools/verify_tauri_social.mjs` (it ed en) verifica che il footer non nomini Reddit, che il clic sull'indirizzo Reddit non arrivi al bridge e che gli altri indirizzi vi arrivino; il test Rust del bridge rifiuta l'id `reddit`.

La cattura della sezione Prompticraft (8 dicembre 2026, Xvfb, sola finestra, letta) mostra nella community il solo tasto Discord spento; non è stata aggiunta al repo.
