# Prove (#14)

Fase 8/9, 29 novembre 2026. Catture in `docs/verification/chiave-api-14/` (nessuna mostra una chiave).

## Test

| Dove | Cosa | Esito |
|---|---|---|
| AX42, Ubuntu 24.04, Rust stable 1.100.1 | `cargo fmt --all --check`; `cargo clippy -p shiftanything-tauri-proof -p artcraft-launcher-native --all-targets -- -D warnings` | verdi |
| AX42 | `cargo test -p shiftanything-tauri-proof --no-fail-fast` | 51 su 51 prima della revisione; dopo, 54 su 55: il rosso è il test nuovo sui permessi 0500, che come root non può fallire |
| AX42 come root | `cargo test -p artcraft-launcher-native --no-fail-fast` | 677 su 681: i 4 rossi sono le prove dei permessi 0500, che con root non possono fallire (lo dice il test, `backend_nightly_review_tests.rs:50`); ripetuti sull'Air |
| Air, macOS, utente normale | `cargo test -p shiftanything-tauri-proof -p artcraft-launcher-native --no-fail-fast` | 669 su 669 prima della revisione; 675 su 675 dopo le correzioni e l'unione di 6b726dad (7 ignorati) |
| VM Windows 11, Rust 1.95, prima dell'unione di 6b726dad | clippy e test dei due crate | rossi solo per il #64 (4 avvisi in file di native non toccati e `windows_msi_context`), già corretto sulla base |
| VM Windows 11, Rust 1.95, codice finale | `cargo clippy ... --features shiftanything-tauri-proof/windows-lifecycle --all-targets -- -D warnings`; test dei due crate con `--no-fail-fast` | verdi: native 599 + 45 nei test d'integrazione, app Tauri verde |

### I test falliscono senza i controlli

Sull'AX42 ho tolto un controllo alla volta dal codice e rilanciato i test (`cargo test -p shiftanything-tauri-proof local_api`):

| Controllo tolto | Test che diventa rosso |
|---|---|
| Host | `a_foreign_host_is_refused_even_with_a_valid_key` |
| Origin / Sec-Fetch-Site | `browser_requests_are_refused_even_with_a_valid_key` |
| permesso dell'azione | `each_action_needs_its_permission_and_goes_through_the_bridge` |
| permesso `read` | `each_action_needs_its_permission_and_goes_through_the_bridge` |
| ascolto su 127.0.0.1 (messo 0.0.0.0) | `the_server_only_listens_on_loopback` |
| confronto della chiave | `wrong_malformed_or_unlisted_keys_are_refused`, `requests_without_a_valid_key_are_refused` |
| revoca (cache ed elenco insieme) | `a_created_key_is_granted_its_keyring_permissions_until_revoked`, `a_revoked_key_is_refused_and_no_key_reaches_a_file` |
| solo il controllo dell'elenco (dopo la revisione, sull'Air) | `a_key_dropped_from_the_listing_is_refused_even_while_cached` |
| solo la pulizia della cache nella revoca | `revoking_stops_a_key_even_when_the_listing_cannot_be_written` |
| 405 su `OPTIONS` | `browser_requests_are_refused_even_with_a_valid_key` |
| chiave controllata prima di leggere il corpo | `without_a_key_the_body_is_never_awaited` |

11 su 11.

## Prova dal vivo

### Linux (host AX42, utente usa e getta, Xvfb, gnome-keyring)

Profilo isolato con `--lifecycle`. Con l'API spenta la porta non risponde. Accesa: ascolto solo su `127.0.0.1:47615` (`ss -tlnp`). Chiave «agente-prova» con solo lettura creata dalle Impostazioni; `secret-tool` la trova nel Secret Service (servizio `ShiftAnything local API`, account = id).

| Richiesta (curl) | Atteso | Ottenuto |
|---|---|---|
| catalogo, inventario con la chiave | 200 | 200 |
| installare con la sola lettura | 403 | 403 `permission_missing` |
| senza chiave · chiave sbagliata | 401 | 401 · 401 |
| `Host: evil.example:47615` | 421 | 421 |
| `Origin: https://evil.example` | 403 | 403 |
| `open` | 403 | 403 |
| indirizzo di rete della macchina | nessuna risposta | connessione rifiutata |

Seconda chiave «agente-installa» (lettura, installare, togliere): curl chiede di installare LocalSend → la finestra chiede l'approvazione (cattura 2) → approvata → LocalSend 1.19.0 installata; poi curl chiede di toglierla → approvazione (cattura 3) → tolta. Revoca dalla finestra → 401 per entrambe; 0 voci nel portachiavi; `keys.json` vuoto. Ricerca del segreto in `/home`, `/tmp`, `/var/log` e cartella runtime: 0 file.

### Linux, codice finale (dopo la revisione, commit 69269a7)

40 connessioni senza chiave che annunciano un corpo di 8.000 byte e ne mandano 1: tutte rifiutate subito con 401; una richiesta con chiave subito dopo risponde 200 in 8 ms. Senza chiave 401, Host estraneo 421, Origin 403, installare con la sola lettura 403. Revoca dalla finestra: «Chiave revocata: agente-finale» nella regione viva (cattura linux-6), poi 401, 0 voci nel portachiavi, 0 file con la chiave.

### macOS (Pro, binario compilato sull'Air)

Sull'Air mancano i permessi di registrazione schermo e di assistenza per guidare la finestra via ssh, quindi lo stesso binario arm64 è girato sul Pro guidato con `orca computer`. Nel profilo isolato (home finta con `CFFIXED_USER_HOME`) il Keychain non si raggiunge: l'app mostra «System keyring unavailable: … A default keychain could not be found» e non salva niente, come deve. Prova in modalità portatile (dati propri, home vera): chiave «agente-mac» nel Keychain di login (`security find-generic-password`), catalogo e inventario 200, installare 403, senza chiave 401, Host estraneo 421, Origin 403, indirizzo di rete nessuna risposta; revoca → 401 e voce sparita dal Keychain (cattura mac-1). Ricerca del segreto nella cartella portatile e in `~/Library/{Caches,Logs,Saved Application State,WebKit,HTTPStorages}`: 0 file. Una ricerca su tutta la home del Pro è stata fermata dopo 30 minuti senza finire.

### Windows (VM Windows 11 dell'AX42, codice finale)

Build debug con `windows-lifecycle`, avvio in modalità portatile (cartella dati propria), finestra guidata con mouse e tastiera virtuali via QMP (la porta di debug di WebView2 non si è aperta né con la variabile d'ambiente né con la chiave di registro). API accesa, chiave «agente-win» con sola lettura, copiata con «Copy key»: l'agente (curl nel guest) la prende dagli appunti. La chiave sta nella Gestione credenziali (`cmdkey`: `de0bede3dc7a9f7b.ShiftAnything local API`). Catalogo e inventario 200, installare 403, senza chiave 401, Host estraneo 421, Origin 403, indirizzo di rete della VM nessuna risposta; ascolto solo su `127.0.0.1:47615` (`netstat`). Ricerca del segreto nella cartella portatile, `%LOCALAPPDATA%`, `%APPDATA%`, `%TEMP%`: 0 file. Revoca dalla finestra: «Key revoked: agente-win», poi 401, credenziale sparita, elenco vuoto (cattura windows-1). VM lasciata pulita.

## Revisione ufficiale

Claude Sonnet 5.5 in una sessione nuova, sola lettura (commento nella PR). 0 Critical, 0 High, 1 Medium, 4 Low.

| Punto | Verifica | Cosa cambia |
|---|---|---|
| Medium · senza chiave si leggeva il corpo, senza tempo massimo: 32 connessioni lente bloccano l'API | vero | Host, Origin e chiave si controllano dagli header prima di leggere il corpo; corpo entro 10 s (408), connessione entro 60 s. Test `without_a_key_the_body_is_never_awaited` |
| Low · `load()` poteva cancellare una chiave creata nel frattempo | vero | `load()` tiene lo stesso lucchetto di `create()` |
| Low · l'API non controlla il catalogo curato come l'MCP | falso: `validate_state` chiama `Request::validate`, che rifiuta gli id fuori da `curated.json` (`crates/core/src/automation.rs`); il test con `not-an-app` riceve 409 | nessuno |
| Low · dopo la revoca il fuoco va perso e l'esito non è annunciato | vero | stato «Chiave revocata: <nome>» nella regione viva e fuoco sul titolo «Chiavi» |
| Low · `OPTIONS` → 405 e i due controlli della revoca non avevano un test che fallisse da solo | vero | tre test nuovi, provati togliendo il controllo |
| Rischio · un altro programma prende la porta prima dell'app | vero, non è un difetto del codice | `docs/local-api.md`: mandare la chiave solo con le Impostazioni che dicono «Accesa su http://127.0.0.1:47615» |
