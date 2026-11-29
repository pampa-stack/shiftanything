# The local explanation module of section Explain (#120)

`artcraft_launcher_core::explain` (pure) and `artcraft_launcher_native::explain` (desktop) ask the explanation engine about a source folder and save what it says in the **v2 explanation format** of the Explain explanations work (`docs/spiegazioni-ee.md` on `f/ee-spiegazioni-120`, commit `d9c303e7`). No screen uses it yet. Full specification: [specs/explaincraft-modulo-ee](../specs/explaincraft-modulo-ee/spec.md).

> **State.** The module works and is tested against a fake Ollama and a fake engine, but with `qwen3:1.7b` it does **not** reach the quality bar we set (90 % of kept claims true, none false at the base level): see [the results](../specs/explaincraft-modulo-ee/prova/RISULTATI.md). It must not be presented as ready to produce explanations on its own.

## What a run does

1. Checks Ollama (`GET /api/tags`, `POST /api/show`): on this computer only; `nomic-embed-text:latest` and `qwen3:1.7b` present, with the tested digest, not cloud models.
2. Checks the source folder: no links, no files with several names, no special files, at most 100,000 entries; named `<id>-<commit, 12 characters>` (the engine keeps one index per folder name).
3. Starts the engine with an environment built from nothing, a random key on the first line of its standard input, and reads its ready line.
4. Checks that the engine refuses a wrong key (401), a request from a web page (403) and a provider that is not Ollama (400) before it sends a source.
5. Has the engine index the folder, asks nine questions (logic, code, design system at the base and advanced level, three frequently asked questions), keeps only claims whose citation is true in the folder, builds the entry, saves it, stops the engine.

If a part and level has no verified claim there is no entry, and the error says which question and why. An entry that could not carry the three frequently asked questions (the v2 needs all three) is saved without `faq`, `Report::complete()` is false and the sheet lists what is missing.

## What it proves and what it does not

A citation is the file, the line, the quote and the file's git sha, found in the folder. The model only names a file and copies a line; the module finds the line number itself. **This proves the line exists in that file. It does not prove the sentence is true.** An explanation is written by a small model, and the interface must say so. Local entries have `mode: "local"`: the signing tool of the Explain work refuses that value, and they are written under the data folder only.

## What the engine's start-up program must do

| | |
|---|---|
| Arguments the module adds | `--read-root DIR --workdir DIR --ollama-host http://127.0.0.1:PORT` and one `--allow-model NAME` per model. The installed layout (`--app-dir`, `--config-dir`, `--tiktoken-cache`, the port) is the program's own, or `EngineLaunch::fixed_args` |
| Environment | `PATH` (an empty folder), `LOG_FILE_PATH`, `NODE_ENV`, `HOME` and `TMPDIR` (Windows: `APPDATA`, `USERPROFILE`, `LOCALAPPDATA`, `TEMP`, `TMP`, `SYSTEMROOT`, `SYSTEMDRIVE`). Nothing else |
| Key | 64 hexadecimal characters, first line of standard input |
| Ready | one line `{"ready":true,"port":N}` on standard output, after it listens |
| Exit | by itself when standard input closes; on Unix the module also kills its process group |
| Requests | `Authorization: Bearer KEY`, `Host: 127.0.0.1:PORT`, no `Origin`; `POST /repo/prepare` answers events (`done`, `error`), `POST /chat/completions/stream` answers text, `425` when the source is not indexed |

## Limits

Windows and macOS are written and not run. On Windows the engine is not put in a job object, so a helper it started can outlive it, and files with several names are not detected. Downloading and extracting the source at a commit is a separate piece (its own rule in `docs/install-sources.md`): until it exists the module cannot tell that the folder is that commit, and the entry's `blob` comes from the folder's bytes, which `export-subst` or an `eol` attribute can make differ from the commit's.
