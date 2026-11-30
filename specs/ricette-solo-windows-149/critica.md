# Critica del piano #149 (Claude a contesto pulito, sola lettura, 29 nov 2026)
Fatta da un agente Claude senza il contesto di questa chat, con permesso di leggere il repo ed eseguire lo script di scansione. Stessa famiglia dell'autore del piano.

| Rilievo | Gravità | Cosa si è fatto |
|---|---|---|
| I numeri 38 = 21 + 17 sono giusti (eseguito lo script) | – | Confermati. |
| «Offre» è misurato sul gate `recipe_platform_verified` (default `true`), non su `pick_asset`: per molte schede il difetto è un default permissivo, non un'offerta reale | media | Scritto così nella PR. |
| Il test accetta «gate vero e prova» senza controllare la ricetta | media | Provato: usare `reviewed_recipe_on` come «ricetta» fa fallire 30 app che hanno ricette di altro tipo (controlli sugli asset ufficiali). Il test resta sulla prova (lista o Flathub); il confronto uno a uno con la lista per le 22 schede corrette c'è. |
| MaterialCraft e MailCraft offerte su tutti i sistemi: il mandato dice «tutte» | alta | Provato: sono le app di esempio dei test del motore (`linux_receipts::EXEMPT`) e delle finestre (3 test di `tests/ui.rs` rompono se Windows non le offre). Restano eccezioni scritte, con il motivo; serve un'app di prova dedicata (ticket da aprire). Le 15 app ufficiali: scelta di prodotto (toglierebbe Mac Intel, Linux arm64 e FreeBSD a chi li usa), va a Pampa. |
| Il sospetto di `curated.rs` ~369 vale per 65 app, non per 5 | alta | Test `every_flathub_routed_card_is_offerable...` su tutte le schede con rotta Flathub. |
| `offered_on` non guarda il canale Stable di `routes_to_flathub` | bassa | Dichiarato come limite. |
| `pick_asset`, `backend.rs:2832`, Tauri non cambiano: Tauri e launcher divergono su Ksnip e simili su Linux | bassa | Dichiarato nella PR. |
| `scan_tmp.rs` non tracciato | bassa | Tolto dall'albero prima del commit. |
