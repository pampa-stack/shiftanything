# Critica del piano (fase 4) e revisione finale (fase 8)

**Critica del piano:** un agente Claude in sessione nuova, in sola lettura, ha letto `spec.md` e `plan.md` e il codice
(`platform.rs`, `install.rs`, `detect.rs`, `packages.rs`, `backend.rs`). Non è una casa diversa dall'autore: Codex e GLM
non avevano quota quel giorno, lo dico qui e nella PR.

| Gravità | Punto | Cosa è cambiato |
|---|---|---|
| Alta | `Command::Launch` per un DEB cerca `/usr/bin/<id>` ma i programmi hanno altri nomi (`clash-verge`, `input-remapper-gtk`, `/usr/sbin/rescuezilla`) | la ricetta porta `executable`; `detect::binary_on_path` accetta anche un percorso intero |
| Alta | il nome del pacchetto Debian non è l'id (`clash-verge`) e `candidate_names` scarta ogni altro pacchetto | la ricetta porta `package`, letto da `candidate_names` solo per il repository rivisto; test |
| Alta | l'id di Vibe è `vibe-transcribe` | tabella per id reale |
| Alta | `recipe_platform_verified` non deve cambiare fuori da Linux x64; il ramo di Vibe in `pick_asset` ritorna `None` senza `Dmg` per ogni piattaforma | scorciatoia in cima, guardia `platform == linux_x64`, prima dei rami Dmg; matrice prima/dopo su tutte le app e sei sistemi (`matrice-prima-dopo.txt`): cambiano solo le celle Linux x64 |
| Alta | il profilo isolato non guarda dpkg | cicli con `NativeBackend::new` nel guest; `InstallExpected` con la release messa in cache (vecchia, poi nuova) |
| Media | `reviewed_recipe_on` vale solo per gli AppImage | include il lotto |
| Media | ricevute: punto di estensione `release_from_value`; una release nuova senza ricevuta non si installa mai | `linux_lot::add_digests` e il cancello; l'app offre l'ultima release con ricevuta (#105) |
| Media | un pacchetto della distribuzione con lo stesso nome (`input-remapper`) | provato nel guest: apt installa il file scaricato (versione più alta); scritto nel README |
| Media | `apt-get install -y --allow-downgrades` esegue script da root e prende dipendenze dai repository | la ricevuta fissa il solo `.deb`; la regola polkit è solo del guest; limite scritto nella PR |
| Bassa | conteggi dei test AppImage e `docs/install-sources.md` | il conteggio diventa relativo alle ricette del lotto; una frase nel documento |

Poi: i tre AppImage prima dei DEB, il rifiuto di pkexec come stato chiaro senza finta riuscita (fase `refuse` nel guest e
test nativo già presente), le app senza ricetta unica (`chainner`, `input-remapper`, `rescuezilla`, `codenomad`) come costanti
`CraftApp` (come ha fatto il lotto VPS1).
