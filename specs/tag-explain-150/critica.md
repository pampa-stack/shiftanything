# Critica del piano #150 (Claude a contesto pulito, sola lettura, 29 nov 2026)
Fatta da un agente Claude senza il contesto di questa chat, con permesso di leggere il repo e lanciare `git ls-remote`. Stessa famiglia dell'autore del piano; la revisione del codice dice se si è usato GLM o no.

| Rilievo | Gravità | Cosa si è fatto |
|---|---|---|
| L'«ultima stabile» valeva per ogni scheda con repo della release diverso: per nextcloud-desktop avrebbe preso v35.0.4 se v35.0.3 sparisse | alta | Solo con la riga esplicita `"tag": "ultima-stabile"` (invoke-community). Test: senza la riga si rifiuta. |
| Più tag che finiscono con la versione: scelta silenziosa | media | Rifiuto, con test. |
| Fonti che non sono `/releases/tag/` (122 schede, Flathub…) | media | Test con fonte Flathub: si provano versione e v+versione. |
| Usi di `card["repo"]` non elencati (selezione per stelle, `prepara`, `docs_page_urls`, `prepara_docs`) | media | Tutti passano da `code_repo`; il grep non ne trova altri. |
| Prompt con release v1.8.5 e tag v6.14.4 contraddittorio | media | Nota in testa al prompt (`tag_note`). |
| `tools/aggiorna_release.py:295` ha già una logica simile | bassa | Non toccato (altro strumento, altra PR); scritto qui. |
| L'ultima stabile dai tag, non da `releases/latest` | bassa | Scritto nel documento; oggi coincidono (v6.14.4). |
