# Prova Linux della PR #551

Commit di prodotto `0028e635`, 2026-12-12 07:52 UTC. Build: `~/lavori/cargo-slot cargo build -p artcraft-launcher` (riuscita). Sessione Linux Xvfb 1600×1000, senza gestore di finestre, profilo isolato. Con `dbus-run-session` è stato abilitato `org.a11y.Status.IsEnabled`; il binario desktop è stato avviato nel display virtuale.

`xwininfo -root -tree` riporta la finestra `"Sh*ftAnything"`, 1213×823. La [cattura della sola finestra](finestra-linux.png), eseguita con `ffmpeg -f x11grab -video_size 1213x823 -i :189 -frames:v 1 ...`, è stata aperta e letta: l'intestazione visibile dice **Sh*ftAnything**. Senza gestore di finestre il titolo X11 è rilevato da `xwininfo`, non da una decorazione sulla cattura.

Nella stessa sessione, lettura dell'albero AccessKit via AT-SPI (`Atspi.get_desktop(0)` e attraversamento dei figli):

```text
'main' | desktop frame
  'artcraft-launcher' | application
    '' | frame
      '' | panel
        'Sh*ftAnything' | image
        'Sh*ftAnything' | label
        'Sh*ftAnything' | label
```

Il **ruolo della finestra è `frame` e il nome accessibile è vuoto**: il titolo X11 e l'intestazione sono corretti, ma il nome accessibile della finestra non è dimostrato e risulta assente in questa prova. Il controllo della cattura `python3 tools/controllo_catture.py file ...` passa.

Non sono stati verificati i nomi all'interno dei pacchetti, altri sistemi operativi, la navigazione da tastiera o l'intero audit di accessibilità. Nessun codice prodotto è stato modificato.
