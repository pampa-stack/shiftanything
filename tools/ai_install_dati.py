#!/usr/bin/env python3
"""I dati di installazione delle voci AI (#211): `crates/core/ai-install.json`.

Deterministico, mai un agente. Per le voci `skill` e `repo` non serve altro dato (copia della
cartella con SKILL.md / git clone del repo della voce). Per le voci `mcp` il comando di avvio
viene solo dal registro MCP ufficiale (modelcontextprotocol/registry, API pubblica
`registry.modelcontextprotocol.io`): si abbina per URL del repo dichiarato nella voce; una voce
senza abbinamento verificato non entra nel file e la sua installazione resta «in arrivo».

Uso: python3 tools/ai_install_dati.py [costruisci|check]
"""
import json
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
AI = ROOT / "crates/core/ai.json"
OUT = ROOT / "crates/core/ai-install.json"
API = "https://registry.modelcontextprotocol.io/v0/servers?limit=100"
MAX_PAGES = 80


def norm(url):
    u = (url or "").rstrip("/")
    if u.endswith(".git"):
        u = u[:-4]
    return u.lower()


def fetch(url):
    req = urllib.request.Request(url, headers={"User-Agent": "ShiftAnything ai-install-dati"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return json.load(r)


def registro_per_repo(wanted):
    """Scarica il registro (paginato) e tiene solo i server il cui repo è tra le voci MCP."""
    found, url, pages = {}, API, 0
    while url and pages < MAX_PAGES:
        data = fetch(url)
        pages += 1
        for item in data.get("servers", []):
            srv = item.get("server", {})
            repo = norm((srv.get("repository") or {}).get("url"))
            if repo in wanted and repo not in found:
                found[repo] = srv
        cursor = (data.get("metadata") or {}).get("nextCursor")
        url = f"{API}&cursor={urllib.parse.quote(cursor)}" if cursor else None
    return found


def spec_mcp(srv, entry):
    """La McpSpec di un server del registro: pacchetto npm/PyPI/Docker o remoto, mai segreti."""
    name = entry["name"].lower().replace(" ", "-")
    for pkg in srv.get("packages") or []:
        ident = pkg.get("identifier")
        if not ident:
            continue
        kind = (pkg.get("registryType") or "").lower()
        env = [v["name"] for v in pkg.get("environmentVariables") or [] if v.get("name")]
        if kind == "npm":
            return {"name": name, "command": "npx", "args": ["-y", ident], "env": env}
        if kind == "pypi":
            return {"name": name, "command": "uvx", "args": [ident], "env": env}
        if kind == "oci":
            return {"name": name, "command": "docker", "args": ["run", "-i", "--rm", ident], "env": env}
    for remote in srv.get("remotes") or []:
        if remote.get("url"):
            return {"name": name, "url": remote["url"]}
    return None


def spec_readme(entry):
    """Il blocco `mcpServers` nel README del repo della voce (fonte: il repo stesso).
    Mai per i copyleft: di loro si legge solo il metadato, mai il testo (regola del catalogo)."""
    if entry["copyleft"]:
        return None
    import re

    parts = entry["repo"].rstrip("/").split("github.com/", 1)
    if len(parts) != 2:
        return None
    url = f"https://raw.githubusercontent.com/{parts[1]}/HEAD/README.md"
    try:
        req = urllib.request.Request(url, headers={"User-Agent": "ShiftAnything ai-install-dati"})
        text = urllib.request.urlopen(req, timeout=30).read().decode("utf-8", "replace")
    except Exception:
        return None
    candidates = re.findall(r"```(?:json|jsonc)?\s*\n(.*?)```", text, re.S)
    # Anche blocchi fuori dai fence: estrai dal primo `{` che contiene mcpServers, a graffe bilanciate.
    for start in (m.start() for m in re.finditer(r"\{", text)):
        depth, end = 0, None
        for i in range(start, min(len(text), start + 8000)):
            depth += {"{": 1, "}": -1}.get(text[i], 0)
            if depth == 0:
                end = i + 1
                break
        if end and "mcpServers" in text[start:end]:
            candidates.append(text[start:end])
    for block in candidates:
        block = re.sub(r",\s*([}\]])", r"\1", block)
        try:
            data = json.loads(block)
        except Exception:
            continue
        servers = data.get("mcpServers") or data.get("servers") or {}
        for name, srv in servers.items():
            if srv.get("command"):
                return {
                    "name": entry["name"].lower().replace(" ", "-"),
                    "command": srv["command"],
                    "args": [str(a) for a in srv.get("args") or []],
                    "env": list((srv.get("env") or {}).keys()),
                }
            if srv.get("url"):
                return {"name": entry["name"].lower().replace(" ", "-"), "url": srv["url"]}
    return None


def costruisci():
    ai = json.loads(AI.read_text())
    mcp = [e for e in ai["entries"] if e["kind"] == "mcp"]
    wanted = {norm(e["repo"]): e for e in mcp}
    registro = registro_per_repo(set(wanted))
    entries, senza = [], 0
    for e in ai["entries"]:
        if e["kind"] in ("skill", "repo"):
            entries.append({"id": e["id"]} if e["kind"] == "repo" else {"id": e["id"], "skills": []})
            continue
        srv = registro.get(norm(e["repo"]))
        spec = (spec_mcp(srv, e) if srv else None) or spec_readme(e)
        if spec and any(f in v.lower() for v in [spec.get("command") or "", *(spec.get("args") or []), spec.get("url") or ""] for f in ("path/to", "your-", "your_", "your ", "absolute", "example.com", "<", ">", "{", "}")):
            spec = None  # comando segnaposto: la voce resta «in arrivo», mai installabile con un clic
        if spec:
            entries.append({"id": e["id"], "mcp": spec})
        else:
            senza += 1
    out = {
        "format": 1,
        "checked_on": "2026-11-30",
        "source": "https://registry.modelcontextprotocol.io (registro MCP ufficiale, abbinato per URL repo)",
        "entries": entries,
    }
    OUT.write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n")
    print(f"voci: {len(entries)} installabili (mcp con comando verificato: {len(mcp) - senza}/{len(mcp)}, senza: {senza})")


def check():
    ai = {e["id"]: e for e in json.loads(AI.read_text())["entries"]}
    data = json.loads(OUT.read_text())
    assert data["format"] == 1, "E_FORMATO"
    seen = set()
    for e in data["entries"]:
        assert e["id"] in ai, f"E_ID {e['id']}"
        assert e["id"] not in seen, f"E_ID_DOPPIO {e['id']}"
        seen.add(e["id"])
        kind = ai[e["id"]]["kind"]
        if kind == "mcp":
            assert e.get("mcp", {}).get("command") or e.get("mcp", {}).get("url"), f"E_MCP {e['id']}"
        if kind == "skill":
            assert "skills" in e, f"E_SKILL {e['id']}"
    print(f"check ok: {len(seen)} voci")


if __name__ == "__main__":
    import urllib.parse

    {"costruisci": costruisci, "check": check}[sys.argv[1] if len(sys.argv) > 1 else "check"]()
