#!/usr/bin/env bash
# Prova dal vivo di #211 su Linux: il motore scrive in una HOME finta, i CLI veri la rileggono.
#   bash docs/prove-211-linux/prova.sh
# Tutto sta sotto target/ai-211-prova del worktree (ignorato da git): nessuna configurazione vera
# viene toccata. I CLI (claude, codex) devono essere installati; npx serve al server di prova.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
PROVA="$ROOT/target/ai-211-prova"
mkdir -p "$PROVA/home/.config" "$PROVA/progetto"
export CARGO_TARGET_DIR="$ROOT/target"
export PATH="$HOME/.cargo/bin:$PATH"
cd "$ROOT"
cargo build -p artcraft-launcher-native --example ai_install_live
BIN="$CARGO_TARGET_DIR/debug/examples/ai_install_live"
FAKE="$PROVA/home"

echo '== MCP globale: claude-code e codex (ai-modelcontextprotocol--servers)'
"$BIN" install "$FAKE" ai-modelcontextprotocol--servers global "" claude-code,codex
echo '--- claude mcp list'
HOME="$FAKE" claude mcp list </dev/null
echo '--- codex mcp list'
HOME="$FAKE" codex mcp list </dev/null

echo '== MCP di progetto: claude-code nella cartella scelta'
"$BIN" install "$FAKE" ai-modelcontextprotocol--servers project "$PROVA/progetto" claude-code
echo '--- claude mcp list (dentro il progetto)'
(cd "$PROVA/progetto" && HOME="$FAKE" claude mcp list </dev/null)

echo '== Rilevamento: una seconda installazione dice «già installato» senza riscrivere'
"$BIN" install "$FAKE" ai-modelcontextprotocol--servers global "" claude-code,codex

echo '== Skill: copia delle cartelle con SKILL.md (ai-obra--superpowers)'
"$BIN" install "$FAKE" ai-obra--superpowers global "" claude-code,codex
ls "$FAKE/.claude/skills" "$FAKE/.agents/skills"

echo '== Rimozione: la voce sparisce, il resto della configurazione resta'
"$BIN" remove "$FAKE" ai-modelcontextprotocol--servers global "" claude-code,codex
echo '--- claude mcp list (dopo la rimozione)'
HOME="$FAKE" claude mcp list </dev/null
echo '--- codex mcp list (dopo la rimozione)'
HOME="$FAKE" codex mcp list </dev/null

echo '== Annulla: la copia di riserva torna al suo posto'
"$BIN" undo "$FAKE" ai-modelcontextprotocol--servers global "" claude-code,codex
echo '--- claude mcp list (dopo annulla)'
HOME="$FAKE" claude mcp list </dev/null

echo '== Repo: clone marcato nella cartella scelta'
"$BIN" install "$FAKE" ai-openinterpreter--openinterpreter project "$PROVA/progetto" ""
ls "$PROVA/progetto/openinterpreter/.shiftanything-install.json"

echo 'PROVA COMPLETATA: riceve in target/ai-211-prova'