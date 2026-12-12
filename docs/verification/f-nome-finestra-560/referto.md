# Nome accessibile della finestra: prova Linux della PR #566

Commit di prodotto `6903b414`, 2026-12-12 18:07:57 UTC. Build: `~/lavori/cargo-slot cargo build -p artcraft-launcher`, riuscita. Il launcher egui è stato avviato sotto `dbus-run-session` in Xvfb Linux 1600×1000, senza gestore di finestre e con profilo temporaneo isolato. Prima dell'avvio, `gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled '<true>'` ha attivato AT-SPI.

La lettura dell'albero AccessKit via AT-SPI (`Atspi.get_desktop(0)`, quindi i figli) ha restituito:

```text
'main' | desktop frame
  'artcraft-launcher' | application
    'Sh*ftAnything' | frame
      '' | panel
        '' | unknown
        'Sh*ftAnything' | image
        'Sh*ftAnything' | label
        'Sh*ftAnything' | label
```

**Esito:** il nome accessibile della finestra con ruolo `frame` è `Sh*ftAnything`. Anche `xwininfo -root -tree` ha rilevato il titolo X11 `Sh*ftAnything` e una finestra di 1213×823 pixel.

La [cattura della finestra](finestra-linux.png) è stata ottenuta nella stessa sessione con `ffmpeg -f x11grab -video_size 1213x823 -i :191 -frames:v 1 ...`, aperta e letta: l'intestazione visibile dice `Sh*ftAnything`. Il controllo `python3 tools/controllo_catture.py file docs/verification/f-nome-finestra-560/finestra-linux.png` passa.

Non sono stati verificati altri sistemi operativi, i nomi nei pacchetti, la navigazione da tastiera o l'intero audit di accessibilità. Nessun codice prodotto è stato modificato.
