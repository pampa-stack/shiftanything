# Critica del piano #172 (rifatta, 30 nov 2026)

Fatta da un Claude (agente `general-purpose`, famiglia Claude) a contesto pulito, in sola lettura (Read, Grep, Glob), sul piano e sul diff non committato. Autore del piano: GLM, poi ripreso da Claude Sonnet 5.5. La critica che GLM aveva scritto qui (da «claude -p», testo integrale non conservato) è sostituita da questa. Costo: i token dell'agente, nessuna spesa esterna. Casa diversa dall'autore del piano: sì (GLM). Il controllo con un modello di un'altra famiglia (Codex) lo fa la revisione del codice, fase 7.

| # | Rilievo | Gravità | Cosa si è fatto |
|---|---|---|---|
| 1 | `CraftApp::by_id` ha un ramo per `EXAMPLE_APP` («è codice di produzione»; la vecchia critica diceva di non allargare `by_id`). | alta | Tenuto, ma solo dietro `cfg(any(test, feature = "test-support"))`: nessun binario lo contiene (provato con `cargo tree -e features` e `strings`, esiti nella PR). Motivo: senza, 3 punti di prodotto (`versions.rs`, ordine di `CatalogUpdated`, `start_job`) andrebbero cambiati solo per i test, che è peggio. Segnalato alla regia: se lo vieta, i test che passano da `by_id` tornano su MaterialCraft. |
| 2 | Commenti, spec e piano parlavano di modifiche a `versions.rs` e di «by_id non allargato» che non esistono. | media | Spec (voce 2-3) e piano (passo 6 e scelte) riallineati. |
| 3 | `crates/core/tests/it` compila senza `cfg(test)` e non vedrebbe la feature con `cargo test -p core` da solo. | media | Nessun test di quella cartella usa l'app d'esempio (grep a 0): non serve la dipendenza su se stesso. Se un domani serve, si aggiunge. |
| 4 | Manca la prova automatica che la feature sia spenta nei binari. | media | Fatta a mano e scritta nella PR (`cargo tree -p artcraft-launcher -e features -i artcraft-launcher-core` e `-p artcraft-launcher-web`, `strings` su una build non di test). Un controllo fisso in CI è un lavoro a parte: ticket. |
| 5 | `add_entry_for_test` mette la scheda in coda; un `Event::CatalogUpdated` la sposta in testa (`app.rs`, `sort_by_key` con `None` davanti). | media | Il prodotto non cambia. Il banco di prova non manda `CatalogUpdated`; documentato nel commento dell'hook. |
| 6 | `discover_management` fa `by_id(id).unwrap()`; i banchi con `examplecraft` non hanno guardia sulla scheda. | media | `versions_harness_for` ha un `assert!` che la scheda c'è e non cade nella scoperta; `by_id` ora trova l'app. Lingue (`german`, ecc.) completate nel lavoro. |
| 7 | Commento `platform.rs:1260` e righe `EXEMPT` di MaterialCraft (Mac e Linux) dicono ancora «app d'esempio dei test». | media | Riscritte (commit dedicato). |
| 8 | Il test di guardia controllava `by_id(id).is_none()`, falso con il ramo di test. | media | Riscritto: controlla il catalogo vero (`hosted_catalog::apps()`, per id e per repo). |
| 9 | Nessun test della base cade per la sola presenza della costante. | bassa | Confermato dal giro di test. |
| 10 | Nessuna modifica di prodotto nascosta oltre a `add_entry_for_test`. | bassa | `grep add_entry apps/` a 0, scritto nella PR. |
| 11 | `backend.rs:4277` (`a_pinned_app…`) resta su `by_id(APP)`. | bassa | Resta. |
| 12 | Rimando rustdoc a `EXAMPLE_APP` fuori dalla feature. | bassa | I rimandi stanno solo in commenti dentro codice con la stessa feature; `cargo doc` controllato alla fine. |

## Trovato durante la ripresa (non dalla critica)
- `stable_install_plan_rejects_nightly_even_if_old_settings_pinned_it` era stato spostato da GLM: cade (1 rosso su 721 in `native`) perché MaterialCraft ha un canale Nightly separato (`SEPARATE_NIGHTLY_CHANNELS`) e l'app d'esempio no. Il test prova proprio quella regola: torna su MaterialCraft.
- 3 errori di tipo in `backend.rs` (`check("openclaw", …)`): corretti.
