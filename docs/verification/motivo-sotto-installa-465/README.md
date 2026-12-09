# Il tasto Installa dice il motivo giusto (#465)

Cattura fatta su Linux (Xvfb 1440×900, profilo isolato, solo la finestra dell'app), letta prima del commit.

| File | Cosa si vede |
|---|---|
| `tauri-motivo-it.png` | Catalogo in italiano. Ghidra non ha un pacchetto controllato: sotto «Rilasci GitHub» si legge «Nessun pacchetto controllato per questo sistema.». VectorCraft, FilmCraft, LightCraft, PdfCraft ed EffectCraft hanno «Installa». Le anteprime sono vuote perché la cattura è presa prima che finiscano di caricare. |

Provenienza: `media-provenance.json`. Il motivo arriva dal dato firmato (`install_reasons` nello snapshot, `auto_check::not_offered`); la pagina lo scrive e basta.
Non coperto: «Pacchetto compatibile non disponibile ora.» (app con controllo valido ma release senza il file controllato, o Flatpak assente) resta la frase generica di prima. Ticket a parte.
