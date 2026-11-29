# Prove (#14)

Fase 8/9, 29 novembre 2026. Catture in `docs/verification/chiave-api-14/` (nessuna mostra una chiave).

## Test

| Dove | Cosa | Esito |
|---|---|---|
| AX42, Ubuntu 24.04, Rust stable 1.100.1 | `cargo fmt --all --check`; `cargo clippy -p shiftanything-tauri-proof -p artcraft-launcher-native --all-targets -- -D warnings` | verdi |
| AX42 | `cargo test -p shiftanything-tauri-proof --no-fail-fast` | 51 su 51 |
| AX42 come root | `cargo test -p artcraft-launcher-native --no-fail-fast` | 677 su 681: i 4 rossi sono le prove dei permessi 0500, che con root non possono fallire (lo dice il test, `backend_nightly_review_tests.rs:50`); ripetuti sull'Air |
| Air, macOS, utente normale | `cargo test -p shiftanything-tauri-proof -p artcraft-launcher-native --no-fail-fast` | 669 su 669, 7 ignorati |
| VM Windows 11, Rust 1.95 | test dei due crate con `--features windows-lifecycle --no-fail-fast` | tutti verdi tranne `windows_msi_context::uncertain_msi_updates_do_not_download_or_start_an_installer` (file e percorso non toccati da questo ramo) |
| VM Windows, Rust 1.95 | clippy | rosso solo per 4 avvisi `nonminimal_bool`/`collapsible_match` in `crates/native/src/{http,install,nightly_profile,nightly_transaction}.rs`, non toccati; gli stessi con 1.95 su Linux, verdi con la stable |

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
| revoca (cache ed elenco) | `a_created_key_is_granted_its_keyring_permissions_until_revoked`, `a_revoked_key_is_refused_and_no_key_reaches_a_file` |

7 su 7.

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

### macOS (Pro, binario compilato sull'Air)

Sull'Air mancano i permessi di registrazione schermo e di assistenza per guidare la finestra via ssh, quindi lo stesso binario arm64 è girato sul Pro guidato con `orca computer`. Nel profilo isolato (home finta con `CFFIXED_USER_HOME`) il Keychain non si raggiunge: l'app mostra «System keyring unavailable: … A default keychain could not be found» e non salva niente, come deve. Prova in modalità portatile (dati propri, home vera): chiave «agente-mac» nel Keychain di login (`security find-generic-password`), catalogo e inventario 200, installare 403, senza chiave 401, Host estraneo 421, Origin 403, indirizzo di rete nessuna risposta; revoca → 401 e voce sparita dal Keychain (cattura mac-1).

### Windows

Build dell'app verde nella VM. Prova dal vivo da completare quando la release 0.22 libera la VM.
