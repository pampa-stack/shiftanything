# Critica del piano (#31)

Fase 4/9, 29 novembre 2026.

**Modello vero usato:** Claude (agent `codex-consultant`). `codex exec` non è stato lanciato: la guardia ha bloccato i comandi dell'agent, e Codex resta fermo fino al 3 dicembre 2026. Manca la critica di un'altra famiglia; si applica l'eccezione di Pampa del 23 novembre.

Esito: 2 High, 3 Medium, 2 Low. Cosa ne ho fatto, dopo averli controllati alla fonte:

| Punto della critica | Verifica | Cosa cambia |
|---|---|---|
| High · il tetto totale non limita la memoria (`updater.rs:730-737` accumula tutto in un `Vec`) | vero: limita il tempo, non i byte | Il tetto resta (30 minuti) ma è scritto come tetto di tempo. La memoria resta limitata dalla dimensione del file firmato, che sta sul nostro indirizzo https. Un limite di byte vorrebbe riscrivere lo scaricamento del plugin: fuori dalle 4 correzioni, da proporre a parte |
| High · il test del punto 2 non gira: `https_only(true)` rifiuta `http://127.0.0.1`, e con i valori reali durerebbe 30 minuti | vero | `limits(client, idle)` prende il tempo come parametro e non mette `https_only`; `check()` la chiama dopo `https_only`. Il test usa 1 s e pezzi ogni 100 ms. Resta da provare a mano che `check()` la usi (il codice la nomina una volta sola) |
| Medium · «`read_timeout` già presente» | era una frase del piano scritta male: c'è il `configure_client`, non il tempo | Corretto nel piano |
| Medium · `fs::copy` segue i link dopo il controllo con `symlink_metadata` (TOCTOU) | vero (`archive_tree.rs:163,179`) | I file si legano con `hard_link` (non segue link) e, se non si può, si copiano aprendo con `NOFOLLOW` (`rustix`, già dipendenza). I link si ricreano, mai seguiti |
| Medium · copia dei plugin raddoppia lo spazio | vero | Con `hard_link` non si usa spazio; la copia resta come ripiego, e se manca spazio l'aggiornamento fallisce prima dello scambio, con la copia vecchia intatta |
| Medium · se il plugin incluso cambia nome, il vecchio passa per «dell'utente» | vero | `shipped` elenca tutti i nomi inclusi nelle versioni con ricevuta e si aggiunge, non si toglie; scritto nel commento del campo. Un file con i nomi installati non serve finché le ricevute sono due |
| Low · `root.starts_with(paths.apps())` in `remove()` è sempre vero | vero | Non toccato: serve a niente ma non fa danno; fuori dal perimetro |
| Low · il «10 KiB di zeri» non era verificato | verificato: `tar` 0.4.46 si ferma al primo blocco di zeri (`archive.rs:301-309`); l'archivio Umi-OCR 2.1.5 ha 1.049 byte di zeri alla fine su 1.106.208.768 | Limite di 1 MiB confermato |
| Low · stelle e date non verificabili | verificate con `gh api` il 29 novembre | già nella tabella |

`read_timeout` copre davvero le due attese: l'arrivo degli header (`client.rs:3082`) e ogni pezzo del corpo (`body.rs:389-403`).
