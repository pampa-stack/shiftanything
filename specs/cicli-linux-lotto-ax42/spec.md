# Cicli Linux AX42: app con pacchetto DEB o tar.gz (lavoro figlio di SHIFTANYTHING - MAIN)

## Obiettivo
Portare da «non verificate» a «verificate» su Linux x64 le app del catalogo che hanno un pacchetto
Linux x64 ufficiale (AppImage, DEB o tar.gz), con un ciclo vero di `NativeBackend`: installa la versione
precedente, apri, aggiorna, apri, rimuovi. Un'app che fallisce resta non verificata e la PR scrive il motivo.
Il lotto richiesto è di 15 app.

## Misure di partenza (origin/f/pro-371-next-verification, c756a3c0, 29 novembre 2026)
- `verified-platforms.json`: Linux x64 283 app. Schede `delivery: desktop` non verificate su Linux: 139
  (45 con «linux» nei pacchetti della scheda, 94 senza; tutte e 139 controllate con `gh api repos/<repo>/releases`).
- **Escluse perché le prende il lotto in corso su VPS1** (`origin/f/cicli-linux-lotto-29nov`, 3eff11a2):
  le 13 app di `LINUX_LOT_APPIMAGES` (LocalAI, Karing, Whispering, Locally Uncensored, AiderDesk, Atomic Chat,
  OpenMausBot, OpenClaw, OpenHands Canvas, bolt.diy, Rizzo-PII, Nimbalyst, AnythingLLM), le tre tentate e tolte
  in `rimuovi_app.py` (Doop, Sonic Visualiser, eSearch), e per prudenza le altre con un AppImage stabile in due
  release di fila (DeepChat, EasyTier) o in una sola (CodeNomad, Meetily, GanttProject). Anche Sunshine e Outline VPN.
- **Tutto l'universo AppImage è quindi del lotto VPS1.** Restano solo DEB e tar.gz. Il launcher oggi non offre
  nessun DEB di terzi: `parse_asset_name` legge solo i nomi `<app>-<versione>-<os>-<arch>` della suite Craft, e
  `.tar.gz` vuole `bin/<id>` dentro l'archivio (`install.rs`, `unpack_tree`).

## Candidate (due release stabili di fila con lo stesso tipo di pacchetto x86_64, digest GitHub presente)
| App | Pacchetto | Vecchia → nuova | Esito della prova di fattibilità |
|---|---|---|---|
| Clash Verge Rev | `Clash.Verge_<v>_amd64.deb` | 2.5.9 → 2.5.10 | pilota |
| Vibe | `vibe_<v>_amd64.deb` | 3.3.5 → 3.3.8 | da provare |
| PDFsam Basic | `pdfsam-basic_<v>-1_amd64.deb` | 6.0.10 → 6.0.11 | da provare |
| chaiNNer | `chaiNNer_<v>-x64-linux-debian.deb` | 0.26.0 → 0.26.1 | da provare, serve scheda-ricetta nuova |
| Input Remapper | `input-remapper-<v>.deb` | 2.2.0 → 2.2.1 | da provare, serve ricetta nuova |
| Rescuezilla | `rescuezilla_<v>-1_all.deb` | 2.6.1 → 2.6.2 | da provare, serve ricetta nuova |
Scartate con il motivo: Filee, TaskExplorer, OpenRefine, Cardinal, textgen (`.tar.gz` senza `bin/<id>`: servirebbe
un formato di archivio nuovo, come il `.tar.xz` di Umi-OCR, per app); Sioyek, Restic Browser, GUI.for.SingBox (`.zip`
Linux, che il launcher non installa); Amnezia VPN (`.run`); Everywhere e Ollama (`.tar.zst`); koboldcpp e Magpie
(un solo binario); OpenSnitch (il DEB è solo il demone, l'interfaccia è un altro pacchetto); Subtitle Edit, Meshroom,
Open Brush (solo beta o nightly); UTM (DEB per iOS).
**Il tetto realistico è quindi 6, non 15.** Lo scrivo qui e nella PR.

## Criteri di finito (per ogni app)
1. Ciclo su codice della PR: install → open → update → open → remove, versione prima e dopo letta dal
   rilevamento del launcher e dal titolo della finestra o dal contenuto mostrato.
2. SHA-256 calcolato con `sha256sum` sul file scaricato = quello che il launcher usa (ricevuta o digest GitHub).
3. Una cattura per versione, SOLO della finestra, da Xvfb nel guest, letta (PNG aperto) prima del commit.
4. Dati sintetici dell'utente intatti dopo aggiornamento e rimozione (hash prima/dopo).
5. L'app entra in `verified-platforms.json` nello stesso commit della sua prova.
6. Nessuna immagine fatta sui Mac. Tag mai pushati. `5985503d…` non è antenato di HEAD prima di ogni push.
7. Alla fine: edizione nuova dell'elenco (`tools/catalogo_remoto.py build`, `catalog-edition.json`),
   generatori e test verdi, `cargo clean`, guest e cartelle tolti.

## Fuori scope
Provare le funzioni delle app (proxy, trascrizione, scansione); firma di produzione dell'elenco; i cicli già fatti;
un formato di archivio nuovo per i `.tar.gz`; le app del lotto VPS1.

## Esito (29 novembre 2026, fine lavoro)
Perimetro corretto da MAIN dopo le misure: le 5 AppImage non nel lotto VPS1 (DeepChat, EasyTier, CodeNomad, Meetily, GanttProject)
entrano, DEB di terzi con ricevuta per versione solo su Linux x64, tar.gz senza `bin/<id>` fuori. Traguardo 11 app.
**Verificate 8:** DeepChat, CodeNomad (AppImage); Clash Verge Rev, Vibe, PDFsam Basic, chaiNNer, Input Remapper, Rescuezilla (DEB).
**Non verificate 3:** EasyTier (la 2.4.5 non apre una finestra: si rilancia con pkexec e la copia root non trova WebKitNetworkProcess),
Meetily e GanttProject (un solo pacchetto stabile). Dettagli e prove: `docs/verification/cicli-linux-lotto-ax42/README.md`.
