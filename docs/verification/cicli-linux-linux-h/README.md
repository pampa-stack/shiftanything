# Cicli Linux — lotto H (8 dicembre 2026)

**Verificate: 0.** Linux x64 resta a 351. Per nuova direzione di Pampa (8 dic) le prove app per app nei guest si fermano; qui resta il supporto `.deb` e il censimento.

## Censimento da script
`tools/censimento_linux_x64.py` legge le pagine web di GitHub (mai l'API; 502 richieste, cache locale). Su 618 schede, 351 verificate, **267 non verificate: 47 candidate** (pacchetto Linux x64 ufficiale nell'ultima release stabile): 35 con le ricette attuali, 9 solo `.deb`, 3 Flathub (già escluse). **220 scarti**: 113 release senza file su GitHub, 77 nessun file per Linux, 22 senza release stabile, 6 solo Mac/Windows, 2 formati non installabili. Elenco completo: [censimento.md](censimento.md), [censimento.json](censimento.json). Molte delle 47 hanno già un'esclusione nei lotti B–G (finestra, database esterno, un solo rilascio, porta oltre il loopback).

## `.deb` senza root
`archive_tree::unpack_deb`: il `.deb` è un archivio `ar`; si leggono solo le intestazioni (nomi semplici, misure decimali, ogni membro dentro il file, massimo 16), si richiede `debian-binary` «2.x» e un solo `data.tar` (semplice, `.gz`, `.xz`, `.zst`). Si scompatta **solo** la cartella indicata dalla ricetta (`deb_root`), che diventa la cartella dell'app; il resto è letto, contato nei limiti, mai scritto, e nessuno script del pacchetto gira. Regole di tar e zip invariate (niente collegamenti fuori, niente `..`, niente percorsi assoluti, setuid tolto, copia installata intatta se ostile). Nessuna libreria nuova (`xz` e `zstd` di sistema, come `xz` già era). Test: `a_deb_is_opened_without_root_and_only_its_app_folder_is_installed`, `a_hostile_deb_is_refused_…` (27 casi). Il crate non ha uno «sweep» di input ostili separato: i casi sono nel test. Clippy `-D warnings` e test di `archive_tree` e `archivi_linux` verdi.

## Provati a mano, senza root
| App | Esito |
|---|---|
| Grafana OSS | parte da `usr/share/grafana` su `127.0.0.1:3000` |
| Calibre-Web | parte da `opt/calibre-web` su `127.0.0.1:8083` |
| Etherpad | no: serve `nodejs` ≥ 24 di sistema |
| Euro Office | no: nginx, postgres, xvfb |
| OpenSnitch, Arkime, UTM, Input Remapper | no: servizio di sistema con root, o dipendenze di sistema |
| Everywhere | un solo rilascio stabile |
| Zoraxy | no: apre `*:5487` oltre il loopback |

## Ciclo di Grafana (incompleto, non accreditato)
Guest QEMU/KVM Ubuntu 24.04.5, riga `BUILT-FROM commit=2c646bbf…` in [grafana-parziale/ciclo.log](grafana-parziale/ciclo.log). Passati: installa 13.3.2, apri (127.0.0.1:3000 solo), aggiorna a 13.4.0 con dati uguali, riapri, rifiuto di `0.0.0.0`, rimuovi a servizio fermo con dati uguali, reinstalla e apri. **Fallito**: rimozione a servizio acceso («Quit it, then try again»): [issue #448](https://github.com/pampa-stack/shiftanything/issues/448). Alla prima partenza Grafana ha impiegato più di 90 s con il disco del guest a fsync reale; con `cache=unsafe` 7 s. Le ricette di Grafana e Calibre-Web (Calibre-Web non provata nel guest) **non sono nel codice**: stanno in [ricette-da-provare.rs.txt](ricette-da-provare.rs.txt), perché una ricetta senza ciclo completo non entra. Nessuna riga in `verified-versions.json`. Strumenti: [strumento](strumento/).
