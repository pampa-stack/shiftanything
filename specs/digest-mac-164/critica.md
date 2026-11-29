# Critica del piano (fase 4) e revisione (fase 8) — #164

**Chi:** un agente Claude in sessione nuova, in sola lettura, ha letto `spec.md`, `plan.md`, il diff e il codice (`platform.rs`, `release.rs`, `mac_receipts.rs`). Non è una casa diversa dall'autore: Codex e GLM non hanno quota, lo dico qui e nella PR.

| Gravità | Punto | Cosa è cambiato |
|---|---|---|
| Alta | `receipted_package` non guarda l'architettura: draw.io (che non è in `recipe_platform_verified` solo-arm64 come Handy) su un Mac Intel avrebbe scelto il DMG arm64 con ricevuta; la spec diceva «Intel invariato» | filtro nel ramo Mac di `receipted_package` per i repository di Handy e draw.io; asserzione Intel nel test |
| Media | il test usava `drawio-<v>-macos-*.dmg`, nome che `community_dmg_format` non leggeva nemmeno prima; il nome generico vero è `draw.io-<v>-macos-<arch>.dmg` (stem `draw.io`) | nomi corretti e test con `app.stems()`; dei due casi di digest (casuale, assente) il secondo era già rifiutato da `tag_prefix` per draw.io: la parte rossa per draw.io è il digest casuale, per Handy tutti i nomi |
| Media | il ripiego #105 promesso dalla spec non era provato | asserzione su `reviewed_recipe_on` per Mac |
| Bassa | la tesi «nessun manifesto» regge (`sums_asset` cerca solo `SHA256SUMS.txt`; `apply_sums` è chiamata solo dal canale nightly) ma è un limite | scritto in spec come limite noto |

Verificato dal revisore senza difetti: nessun altro percorso accetta un DMG Mac di Handy o draw.io senza ricevuta (`receipted_package` precede il ramo generico e ritorna per ogni DMG); Windows e Linux non cambiano; `Handy_0.10.2_aarch64.dmg` e `draw.io-arm64-32.7.4.dmg` restano scelti. Regressione voluta: Handy 0.10.3 e draw.io 32.7.5 non si installano finché non c'è la ricevuta.

**Prova che il test è rosso senza la correzione:** con `release.rs` com'era, `handy takes handy-9.8.7-macos-universal.dmg with digest Some("cccc…") and no receipt` (`left: Some("handy-9.8.7-macos-universal.dmg")`, `right: None`); con la correzione passa.

## Revisione del codice sul diff (fase 8): rilievo → cosa ho fatto

Sessione Claude a contesto pulito, sola lettura, sul diff della PR #166 (testo nel commento della PR).

| Gravità | Rilievo | Cosa ho fatto |
|---|---|---|
| Media | il filtro Intel di `receipted_package` è codice morto; la critica del piano e la spec lo dicevano un buco | verificato togliendolo (test verde lo stesso); filtro, frasi in spec e critica corretti |
| Media | niente test su URL di fork, prerelease, versione spostata per le due app | aggiunti al test (`platform.rs`) |
| Bassa | nome `drawio-<v>-macos-arm64.dmg` sbagliato nei documenti | corretto (`draw.io-<v>-macos-<arch>.dmg`, e i nomi veri) |
| Bassa | `perimetro.md` non dice da dove vengono le ricevute | citati `pro-371.md` (Handy) e `drawio-native-cycle.log` |
| Bassa | «nessun digest» è una misura del 30 novembre scritta come fatto; il limite del manifesto non è in `install-sources.md` | datata e limite scritto |
| — | `perimetro.md:24` («nessuna ha una ricevuta») | non è un difetto: riguarda i 20 AppImage Linux, non il Mac |
