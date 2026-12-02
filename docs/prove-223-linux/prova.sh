#!/usr/bin/env bash
# Prova senza GUI di #223 su Linux: bridge MCP reale (`tools/mcp_catalogo.py`) + esecutore nativo
# (`ai_automation_live`) dentro una HOME finta del worktree, verificata dai CLI veri (`claude`, `codex`).
#   bash docs/prove-223-linux/prova.sh
# Tutto sta sotto target/ai-223-prova del worktree (ignorato da git): nessuna configurazione reale
# viene toccata.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
mkdir -p "$ROOT/target"
PROVA="$(mktemp -d "$ROOT/target/ai-223-prova-XXXXXX")"
mkdir -p "$PROVA/home/.config" "$PROVA/home/progetto" "$PROVA/fuori-home" "$PROVA/state" "$PROVA/bridge"
export CARGO_TARGET_DIR="$ROOT/target"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
export PATH="$HOME/.cargo/bin:$PATH"
cd "$ROOT"

cargo build -p artcraft-launcher-native --example ai_automation_live
BIN="$CARGO_TARGET_DIR/debug/examples/ai_automation_live"
FAKE="$PROVA/home"
STATE="$PROVA/state"
BRIDGE="$PROVA/bridge"
PROJ="$FAKE/progetto"

echo '== 1. Avvio senza --automation-read-root / --automation-write-root: rifiutato'
if "$BIN" --home "$FAKE" --state "$STATE" --bridge "$BRIDGE" publish 2>/dev/null; then
  echo 'ERRORE: il binario doveva rifiutare avvio senza radici' >&2
  exit 1
fi
echo 'OK: ai_automation_live rifiuta avvio senza --automation-read-root / --automation-write-root'

echo '== 2. Ciclo completo via bridge MCP stdio (stato, conferma, rifiuto, fuori radici, installa, rimuovi, annulla, skill, repo, apri)'
uv run --with mcp==1.30.0 python - "$ROOT" "$PROVA" "$BIN" "$FAKE" "$STATE" "$BRIDGE" "$PROJ" <<'PY'
import asyncio
import json
import os
import subprocess
import sys
from pathlib import Path
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client

root, prova, binary, fake, state_dir, bridge, proj = sys.argv[1:8]


def run_exec(*extra, check=True):
    cmd = [
        binary,
        "--automation-read-root", prova,
        "--automation-write-root", prova,
        "--home", fake,
        "--state", state_dir,
        "--bridge", bridge,
        *extra,
    ]
    res = subprocess.run(cmd, capture_output=True, text=True)
    if check and res.returncode != 0:
        raise RuntimeError(f"executor failed ({res.returncode}): {res.stderr}\n{res.stdout}")
    return res


async def main():
    run_exec("publish")
    env = {**os.environ, "HOME": fake}
    params = StdioServerParameters(
        command=sys.executable,
        args=[
            str(Path(root) / "tools" / "mcp_catalogo.py"),
            "--automation-read-root", root,
            "--automation-write-root", prova,
            "--bridge-root", bridge,
        ],
        env=env,
    )
    async with stdio_client(params) as (reader, writer):
        async with ClientSession(reader, writer) as session:
            await session.initialize()

            async def call(name, **kwargs):
                res = await session.call_tool(name, kwargs)
                assert not res.isError, res
                return res.structuredContent

            # a) Stato iniziale: non vuoto, not_installed su claude-code e codex
            st = await call("get_ai_status", entry_id="ai-modelcontextprotocol--servers")
            assert st["entries"], st
            states = {t["tool"]: t["state"] for t in st["entries"][0]["tools"]}
            assert states["claude-code"] == "not_installed" and states["codex"] == "not_installed", states
            print("PASS stato iniziale:", states)

            # b) Operazione fuori dalle radici e fuori dalla HOME: rifiutate senza accodare
            out = await call(
                "request_ai_action",
                operation="install",
                entry="ai-modelcontextprotocol--servers",
                scope="project",
                tools=["claude-code"],
                project="/tmp",
            )
            assert out["error"] == "path_outside_automation_roots", out
            assert not (Path(bridge) / "ai-request.json").exists()
            out_home = await call(
                "request_ai_action",
                operation="install",
                entry="ai-modelcontextprotocol--servers",
                scope="project",
                tools=["claude-code"],
                project=str(Path(prova) / "fuori-home"),
            )
            assert out_home["error"] == "path_outside_home", out_home
            assert not (Path(bridge) / "ai-request.json").exists()
            print("PASS rifiuto fuori radici e fuori HOME:", out, out_home)

            # c) Conferma richiesta: accoda -> nessun file scritto -> rifiuta -> ancora nessun file
            q_rej = await call(
                "request_ai_action",
                operation="install",
                entry="ai-modelcontextprotocol--servers",
                scope="global",
                tools=["claude-code", "codex"],
            )
            assert "request_id" in q_rej and q_rej["completed"] is False, q_rej
            assert not (Path(fake) / ".claude.json").exists()
            assert not (Path(fake) / ".codex" / "config.toml").exists()
            run_exec("process", "--reject")
            st_rej = await call("get_request_status", request_id=q_rej["request_id"])
            assert st_rej["state"] == "rejected", st_rej
            assert not (Path(fake) / ".claude.json").exists()
            print("PASS conferma richiesta e rifiuto:", st_rej)

            # d) Installa MCP globale (claude-code, codex) con conferma
            q_glob = await call(
                "request_ai_action",
                operation="install",
                entry="ai-modelcontextprotocol--servers",
                scope="global",
                tools=["claude-code", "codex"],
            )
            run_exec("process", "--approve")
            st_glob = await call("get_request_status", request_id=q_glob["request_id"])
            assert st_glob["state"].startswith("completed:"), st_glob
            st_after = await call("get_ai_status", entry_id="ai-modelcontextprotocol--servers")
            states_after = {t["tool"]: t["state"] for t in st_after["entries"][0]["tools"]}
            assert states_after["claude-code"] == "installed" and states_after["codex"] == "installed", states_after
            print("PASS install MCP globale:", states_after)

            # e) Annulla (operation=cancel) su installazione registrata: ripristina lo stato pre-installazione
            q_undo = await call(
                "request_ai_action",
                operation="cancel",
                entry="ai-modelcontextprotocol--servers",
                scope="global",
                tools=["claude-code"],
            )
            run_exec("process", "--approve")
            st_undo = await call("get_ai_status", entry_id="ai-modelcontextprotocol--servers", tool="claude-code")
            assert st_undo["entries"][0]["tools"][0]["state"] == "not_installed", st_undo
            assert not (Path(fake) / ".claude.json").exists()
            # Reinstalla claude-code globale per i controlli CLI finali
            q_re = await call(
                "request_ai_action",
                operation="install",
                entry="ai-modelcontextprotocol--servers",
                scope="global",
                tools=["claude-code"],
            )
            run_exec("process", "--approve")
            print("PASS annulla ripristina configurazione MCP e reinstallazione OK")

            # f) Installa MCP di progetto (claude-code, codex) + rimozione registrata di codex
            q_proj = await call(
                "request_ai_action",
                operation="install",
                entry="ai-modelcontextprotocol--servers",
                scope="project",
                tools=["claude-code", "codex"],
                project=proj,
            )
            run_exec("process", "--approve")
            assert (Path(proj) / ".mcp.json").is_file()
            assert (Path(proj) / ".codex" / "config.toml").is_file()
            q_rem = await call(
                "request_ai_action",
                operation="remove",
                entry="ai-modelcontextprotocol--servers",
                scope="project",
                tools=["codex"],
                project=proj,
            )
            run_exec("process", "--approve")
            assert "mcp-reference-servers" not in (Path(proj) / ".codex" / "config.toml").read_text(encoding="utf-8")
            print("PASS install MCP di progetto e rimozione registrata:", Path(proj) / ".mcp.json")

            # g) Skill globale (ai-obra--superpowers)
            q_skill = await call(
                "request_ai_action",
                operation="install",
                entry="ai-obra--superpowers",
                scope="global",
                tools=["claude-code", "codex"],
            )
            run_exec("process", "--approve")
            assert (Path(fake) / ".claude" / "skills").is_dir()
            assert (Path(fake) / ".agents" / "skills").is_dir()
            print("PASS install skill globale")

            # h) Repo clone + apri solo percorso registrato (percorso libero rifiutato!)
            q_repo = await call(
                "request_ai_action",
                operation="install",
                entry="ai-openinterpreter--openinterpreter",
                scope="project",
                project=proj,
            )
            run_exec("process", "--approve")
            assert (Path(proj) / "openinterpreter" / ".shiftanything-install.json").is_file()
            bad_open = await call(
                "request_ai_action",
                operation="open",
                entry="ai-openinterpreter--openinterpreter",
                scope="project",
                project=proj,
            )
            assert bad_open["error"] == "invalid_ai_request", bad_open
            q_open = await call(
                "request_ai_action",
                operation="open",
                entry="ai-openinterpreter--openinterpreter",
                scope="project",
            )
            opened = json.loads(run_exec("process", "--approve", "--dry-open").stdout)
            assert opened["opened"].endswith("/progetto/openinterpreter"), opened
            print("PASS repo clone e apri su percorso registrato:", opened["opened"])


asyncio.run(main())
PY

echo '== 3. I CLI veri rileggono la configurazione scritta nella HOME finta'
echo '--- claude mcp list (globale)'
HOME="$FAKE" claude mcp list </dev/null
echo '--- codex mcp list (globale)'
HOME="$FAKE" codex mcp list </dev/null
echo '--- claude mcp list (nel progetto)'
(cd "$PROJ" && HOME="$FAKE" claude mcp list </dev/null)
echo '--- skill installate'
ls "$FAKE/.claude/skills" "$FAKE/.agents/skills"
echo '--- marker repo clonato'
ls "$PROJ/openinterpreter/.shiftanything-install.json"

echo "PROVA #223 COMPLETATA: tutto in $PROVA"
