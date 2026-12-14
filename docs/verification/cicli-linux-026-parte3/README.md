# Cicli Linux 0.26 — parte 3

Tre pacchetti ufficiali di app con ID a–m provati su Ubuntu 24.04 x64 in un guest dedicato: il backend nativo ha installato, aperto, aggiornato, riaperto e rimosso ogni app. Il log per app registra il commit del codice della sonda e gli hash dei dati sintetici prima e dopo; non verifica il feed live. I referti espongono i limiti delle finestre e delle funzioni non provate.

| App | Formato | Ciclo | Prova |
|---|---|---|---|
| Blinko | AppImage | 1.8.8 → 1.8.9 | [referto](blinko/README.md) |
| Capptivo | AppImage | 1.0.3 → 1.0.4 | [referto](capptivo/README.md) |
| Frpc Desktop | DEB | 2.0.2 → 2.0.3 | [referto](frpc-desktop/README.md) |

Non accreditate: Game Save Manager, AppImage e DEB della versione precedente non si aprono ([#333](https://github.com/pampa-stack/shiftanything/issues/333)); Mouzi propone la home del guest come cartella osservata in modalità automatica ([#336](https://github.com/pampa-stack/shiftanything/issues/336)); EasyTier avvia un processo privilegiato e lascia cache non accessibile all'utente ([#337](https://github.com/pampa-stack/shiftanything/issues/337)).

## EasyTier — cache e privilegi

Nel guest Ubuntu 24.04 x64, entrambi i DEB ufficiali (2.4.5 e 2.6.4) si aprono e il guest autorizza l'avvio del processo privilegiato tramite polkit. Dopo le aperture e la rimozione, alcune sottocartelle di `~/.cache/mesa_shader_cache` sono di `root:root` con modo `0700`. L'inventario dei residui, eseguito come utente del desktop, si ferma con `Permission denied`.

La [traccia dell'AppImage 2.4.5](../cicli-linux-lotto-ax42/easytier-non-verificata/diagnosi.txt) mostra che l'eseguibile avvia `pkexec` e passa esplicitamente la home dell'utente al processo rilanciato. Per i DEB resta da rilevare quale processo crea le directory e quale cache usa dopo il passaggio a polkit. Un cambio di ambiente nel launcher avrebbe effetto solo se il processo privilegiato lo rispettasse anche dopo il rilancio.

Per la riprova, partire da una home nuova in un guest isolato, con la normale politica polkit del desktop. Rilevare proprietario e modo delle directory prima dell'apertura, dopo ogni avvio e dopo la rimozione, registrando l'UID del processo che crea eventuali nuove directory. Ripetere l'apertura dalla voce di sistema per verificare anche il percorso indipendente dal launcher. Accreditare il ciclo quando l'app si apre, il processo privilegiato usa una cache separata dalla home personale e l'inventario finale si completa come utente del desktop. Misurare i residui prima di qualsiasi pulizia del guest.

Il [ciclo di prova](../cicli-linux-lotto-ax42/strumento/ciclo-guest.sh) ora assegna a EasyTier una home temporanea. Su Ubuntu con systemd ogni apertura termina insieme ai suoi processi figli. Dopo la rimozione del pacchetto, `proof-home-after-remove.txt` conserva UID, GID, modo e percorso dei residui prima della pulizia. Il controllo finale percorre la home del desktop come utente normale.

Nel guest di prova `shift-launcher-qa`, eseguire come utente del desktop `bash test-easytier-cache.sh` dalla [cartella dello strumento](../cicli-linux-lotto-ax42/strumento). Il test usa sudo senza password come il ciclo e controlla sia la chiusura normale sia un errore durante l'apertura. La [ricevuta sul Pro](easytier-cache-pro.txt) registra anche la prova con i due DEB ufficiali. Il ciclo del launcher resta da accreditare.
