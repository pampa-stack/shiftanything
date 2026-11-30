# Piano #150
1. Ramo `f/tag-explain-150` dal base 47a6e8f7.
2. Test rossi prima (repo git locali, `file://`, senza rete): 6 casi del criterio di finito.
3. `tools/ee_spiegazioni.py`: `code_repo(card)`, `list_tags`, `tag_with_version`, `latest_stable_tag`, `resolve_source(card)`; `prepara` e `prepara_docs` la chiamano (oggi hanno lo stesso ciclo copiato due volte); `entry_from_response`, `rifare`, `check_card_match`, `docs_hosts`/`docs_page_urls` usano il repo del codice.
4. `ee/sorgenti.json` con la riga di plausible-ce; il controllo di forma nei test.
5. `docs/spiegazioni-ee.md`: la regola. Se `tools/doc-hashes.json` è legato al documento, rigenerato dallo strumento che lo scrive.
6. Prova dal vivo: `resolve_source` sulle 6 schede reali (`ls-remote`).
7. Controlli: `python3 -m unittest discover tools/tests` con jsonschema da wheel con sha256 verificato (cartella `temp/` ignorata, via PYTHONPATH); i fallimenti già presenti (3 errori noti di `test_ee_spiegazioni` nel contenitore) provati sul base.
8. Revisione GLM, commento nella PR.
Ritorno indietro: revert; nessuna voce esistente cambia (le 3 schede non hanno voci).
