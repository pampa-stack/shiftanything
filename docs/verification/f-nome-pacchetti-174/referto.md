# Prova Linux della PR #551

Verifica: 2026-12-12 07:31 UTC. Commit esaminato: `0028e635` (ramo `f/nome-pacchetti-174`).

Il comando `~/lavori/cargo-slot cargo build -p artcraft-launcher` è rimasto in attesa di uno slot Cargo condiviso: entrambi erano occupati da altri lavori. È stato interrotto prima dell'avvio di Cargo; non ha creato `target` in questo worktree. Xvfb e AT-SPI sono disponibili.

Non sono stati compilati o avviati l'app e la finestra; non sono stati letti PNG, titolo, intestazione o albero AccessKit. Nessuna cattura è stata prodotta. La prova dal vivo rimane da eseguire; non è possibile dichiararla superata. Nessun `cargo clean` è stato necessario perché Cargo non è partito e il worktree non aveva un target.
