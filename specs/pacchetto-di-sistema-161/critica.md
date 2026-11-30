# Critica del piano (fase 4) e revisione del codice (fase 8) — #161

**Chi:** agenti Claude in sessione nuova, in sola lettura (Codex e GLM senza quota, non sono una casa diversa dall'autore). Indicazioni di MAIN sul piano: «registro prima di madison», «indice vecchio o assente: non una supposizione come certezza», «adozione senza history.log».

## Critica del piano → cosa è cambiato

| Gravità | Rilievo | Cosa ho fatto |
|---|---|---|
| Alta | `Installed.version` è già troncata (`parse_package`); la versione grezza sta solo in `Package.version`; `Host::registered` darebbe un pacchetto già «lasciato stare» | registro con la **versione grezza di dpkg** letta con `dpkg-query` dopo l'installazione; `owned_system_package`; la decisione usa `Package.version` grezza |
| Alta | il salvataggio del manifest era condizionato a `changed \|\| release_changed` | aggiunto `owned_changed` |
| Alta | `landed_despite` (gruppo fallito dopo che alcuni membri sono entrati) non scriveva nulla | `remember_landed_system_package` e nuovo rilevamento prima di pubblicare |
| Alta | «indice presente» è globale: se manca solo l'indice della distribuzione, il pacchetto di distro cade in «nessuna sorgente lo conosce» e viene sostituito: il bug del ticket presentato come certezza | **canarino**: `madison dpkg` deve elencare qualcosa, altrimenti `NoIndex`; `capture` = `None` è `NoAnswer`, distinto da `Some("")` |
| Alta | `apt-cache policy` ha intestazioni tradotte | non si usa più `policy`, solo `madison` |
| Alta | `owned_install` e un rilevamento fallito (timeout) aggirano `packages::find` e arrivano a `apt-get install --allow-downgrades` sul pacchetto di distro | `owned_install` fa la stessa domanda; **guardia in `install_at`** con il nome vero (`dpkg-deb -f Package`) e una risposta fresca di apt, prima di chiedere la password; libera il posto nel gruppo |
| Alta | «oggi solo input-remapper» è falso: ~120 id del curated collidono | misurato sui 215 `CraftApp`: **39** collidono; spec corretta, con l'elenco |
| Media | `choose_kinds` dava `Deb` anche per un pacchetto lasciato stare | `Vec::new()` come per il Flatpak di repository |
| Media | «Disinstalla…» sempre attivo, poi falliva; `can_remove: None` vale `true`; tauri-proof solo per NAPS2 | voce spenta con il motivo; `can_remove = Some(false)` e `left_alone` nell'inventario (egui e tauri-proof) |
| Media | aggiungere il campo a `Installed` rompe i letterali | il compilatore li ha elencati; nessuna deriva `Default` |
| Media | test su funzioni pure non provano l'aggancio | `Snapshot::from_parts` e `detect` con manifest iniettati; test che passa da `detect` a `status` |
| Bassa | un registro non potato dopo un `apt remove` esterno; un launcher più vecchio che salva il manifest perde il campo | scritto come limite (il registro vale solo se nome **e** versione coincidono con ciò che dpkg dice ora) |
| Bassa | un PPA elenca solo l'ultima versione | caso `OtherVersion`, testo che non dice «messo a mano» |
| MAIN | chi ha già installato col launcher una di quelle app non deve smettere di ricevere aggiornamenti | **adozione** (caso 6): versione = una release pubblicata con `.deb` installabile → registro scritto; test |

Non adottato: leggere `${db-fsys:Last-Modified}` (legame più forte con l'installazione) e `/var/log/apt/history.log` (MAIN ha scelto l'adozione dalle release).


## Revisione del codice sul diff (fase 8): rilievo → cosa ho fatto

Sessione Claude a contesto pulito, sola lettura, sul diff del ramo (a5edccc6).

| Gravità | Rilievo | Cosa ho fatto |
|---|---|---|
| Media | `owned_by_dpkg` teneva il `\n` finale della versione: `owned_install` non combaciava mai con `madison` né col registro | `packages::first_version` (trim), usata da `owned_by_dpkg`; test |
| Media | l'adozione scambia per del launcher il pacchetto di Ubuntu già superato (`2.0.1-1` installato, `2.0.1-1ubuntu0.1` negli elenchi: stesso numero di una release upstream con `.deb`) | nuova origine `SameNumber`: una sorgente con lo stesso numero di versione e un'altra revisione → mai adottato; test; testo tradotto in 14 lingue |
| Media | il registro prende la versione di dpkg «adesso», non quella su cui si è deciso (un `apt upgrade` durante la richiesta HTTP dell'adozione) | `owned_system_package` scrive solo se la versione di dpkg ora è quella decisa |
| Media | caso 4: un pacchetto di distribuzione che nessun archivio elenca più è preso come proprio | limite dichiarato (spec e PR); chiedere il registro anche lì toglierebbe gli aggiornamenti a chi installò prima del registro |
| Bassa | la guardia lasciava passare `apt-get` se `dpkg-deb -f` non rispondeva | ora rifiuta (nome illeggibile = non installato); test |
| Bassa | la guardia rilegge il manifest dal disco; se il salvataggio fallisce il rifiuto dice «software sources» | non cambiato: il caso richiede un disco che non salva e il rifiuto resta sicuro; scritto |
| Bassa | `detect_all` ripubblica uno stato vecchio se un'installazione finisce nel frattempo; `owned_install` lancia un `apt-cache` per app | non cambiato (stesso schema delle altre rilevazioni; il caso è raro: il proprietario del binario con nome non del catalogo) |
| Bassa | `describe_source` sbaglia per `file:` e `cdrom:` | corretta e testata |
| Bassa | il test dell'inventario non provava il collegamento | `InventoryEntry::note_left_alone` usata da egui e tauri-proof, il test costruisce l'inventario dall'`Installed` vero |
| Bassa | regola 21: il motivo stava solo nel suggerimento; il bottone spento non prende il focus | il nome accessibile contiene il motivo («Uninstall… <motivo>», non abilitato) e la riga della scheda ha come nome «<riga>. <motivo>» |
| — | spec: «una sola chiamata madison» e «test Arch aggiunto» | corretta la spec |
