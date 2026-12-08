# Strumento del lotto C

Stessa sonda e stessi script del [lotto AX42](../../cicli-linux-lotto-ax42/strumento) (`linux-cycle.rs` non modificato, compilato come `crates/native/src/bin/linux-cycle.rs`, `cargo build --locked --release`). Le sonde sono due commit: `a30189e4` (Wasabi; ricette di Wasabi, ueli e Open DroneLog) e `056e05cc` (Koharu e ueli; aggiunge la ricetta di Koharu); gli eseguibili hanno hash diversi, scritti in ogni `ciclo.txt`. Differenze, tutte negli script:

- `ciclo-guest.sh` scrive nel log lo SHA-256 dei dati sintetici (un file e un'impostazione) prima e dopo ogni passo (`DATA SHA-256 …`) e il commit con l'hash dell'eseguibile della sonda (`PROBE commit …`).
- `mostra.sh` dopo la chiusura della finestra ferma anche i processi rimasti dell'app (il lanciatore AppImage, un Tor incluso): senza, il launcher rifiutava giustamente di aggiornare un'app «in esecuzione» (Wasabi, primo tentativo).
- `mostra.sh` può inviare una scorciatoia da tastiera (`SHIFT_LOT_KEYS`) per le app che partono nascoste; il tasto inviato è registrato in `*-keys.txt`.

Il guest è una VM QEMU/KVM Ubuntu 24.04 x64 (2 vCPU, 6 GiB) creata per questo lavoro, con `kernel.apparmor_restrict_unprivileged_userns=0`, `libopengl0`, `libgtk-4-1`, `libfuse2t64`, Xvfb e xfwm4 senza compositing. L'apertura avviene senza rete (regola iptables per l'utente, solo loopback), con profilo del guest usa e getta.
