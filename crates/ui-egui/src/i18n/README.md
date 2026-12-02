# UI translations

Each `*.tsv` file is one language's catalog; `mod.rs` explains the format and how to add a language.

## Rows left in English

A catalog marked `complete_menus: true` should have every row translated. The only rows that may
stay identical to the English source are listed in `KEPT_IN_ENGLISH` in `tests.rs`, each with a
reason (a product name, a row with no words, a word the language really shares with English).

A new English string without its translations does **not** fail the tests: the feature PR adds
English only and the translations follow (`AGENTS.md`, rule 16). The test
`complete_catalogs_translate_every_row_unless_kept_in_english` prints the rows still in English
as a `warning:` on stderr, with the language and the key.

Before a release, require every translation:

```bash
SHIFT_REQUIRE_TRANSLATIONS=1 cargo test -p artcraft-launcher-ui-egui --lib \
  i18n::tests::complete_catalogs_translate_every_row_unless_kept_in_english
```

Only the value `1` turns the check on. The same test then fails and lists every row that is not translated, with no cut-off (the warning shows the first 60).
