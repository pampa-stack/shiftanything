# Provenance of the Ollama fixtures

`ollama-tags.json` and `ollama-show-qwen3.json` are answers of Ollama v0.40.19 (the `ollama-linux-amd64` release of
`ollama/ollama`, MIT) recorded on 2026-11-29 from a prototype instance on Linux x64 that had run `ollama pull
nomic-embed-text` and `ollama pull qwen3:1.7b`: `GET /api/tags` (the `qwen3-2t` helper model and the modification
dates removed) and `POST /api/show` for `qwen3:1.7b` (license text, modelfile, template, parameters, model_info and
tensors removed, as the `_note` says). They are our own recordings of a public API, not shipped. The fields
`remote_host` and `remote_model` are not in them (no cloud model was available); their names come from Ollama's
`api/types.go` at v0.40.19, lines 939-940 (`ShowResponse`) and 1056-1057 (`ListModelResponse`).
