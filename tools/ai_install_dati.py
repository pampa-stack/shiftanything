#!/usr/bin/env python3
"""I dati di installazione delle voci AI (#211): `crates/core/ai-install.json`.

Deterministico, mai un agente. Per le voci `skill` e `repo` la sorgente è un tag fisso con commit e
SHA-256 dell'archivio, presi da `tools/ai_install_sorgenti.py` (cache JSON). Per le voci `mcp` il comando
di avvio viene dal registro MCP ufficiale (`registry.modelcontextprotocol.io`, abbinato per URL del repo)
o dal blocco `mcpServers` del README del repo; il pacchetto è sempre a una versione esatta (quella del
registro, o l'ultima di npm / PyPI letta al momento), mai `@latest`.
Ogni voce senza un modo sicuro di installarsi va in `unavailable` con il motivo scritto in IT e EN:
`entries` contiene solo voci con Installa vero, `unavailable` tutte le altre, mai una voce in entrambi.

Uso: python3 tools/ai_install_dati.py costruisci --sorgenti CACHE [--registro CACHE]
     python3 tools/ai_install_dati.py check
"""
import argparse
import json
import re
import sys
import urllib.parse
import urllib.request
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
AI = ROOT / "crates/core/ai.json"
OUT = ROOT / "crates/core/ai-install.json"
API = "https://registry.modelcontextprotocol.io/v0/servers?limit=100&version=latest"
MAX_PAGES = 1500  # il registro ha oltre 30.000 server (300 pagine di prova non bastano)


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


MOTIVI = {
    "tag_assente": ("Il progetto non pubblica versioni con un tag: non installiamo un ramo che cambia ogni giorno.", "The project publishes no tagged version: we do not install a branch that changes every day."),
    "tag_non_risolto": ("Non siamo riusciti a risalire dal tag al suo codice: non si installa.", "We could not resolve the tag to its code: it is not installed."),
    "archivio_troppo_grande": ("L'archivio della versione pesa oltre 64 MiB: troppo per installarlo con un clic.", "The version's archive is over 64 MiB: too large to install in one click."),
    "download_fallito": ("L'archivio della versione non si è potuto scaricare e controllare.", "The version's archive could not be downloaded and checked."),
    "non_github": ("Il codice non è su GitHub: per ora si installa solo da lì.", "The code is not on GitHub: for now we only install from there."),
    "skill_assente": ("Nella versione pubblicata non c'è nessuna cartella con SKILL.md: non c'è niente da copiare.", "The published version has no folder with SKILL.md: there is nothing to copy."),
    "troppe_skill": ("La versione contiene oltre 200 skill: non si copiano tutte con un clic.", "The version holds over 200 skills: they are not all copied in one click."),
    "skill_non_valide": ("Nella versione pubblicata nessuna cartella con SKILL.md ha un nome che il launcher può installare.", "In the published version no folder with SKILL.md has a name the launcher can install."),
    "mcp_senza_comando": ("Né il registro MCP ufficiale né il README dichiarano un comando di avvio verificabile.", "Neither the official MCP registry nor the README declares a verifiable start command."),
    "mcp_segnaposto": ("Il comando dichiarato contiene un segnaposto da compilare a mano: non si scrive in automatico.", "The declared command contains a placeholder to fill in by hand: it is not written automatically."),
    "mcp_versione_non_fissata": ("Il comando non indica una versione esatta e non si riesce a fissarne una: non si installa.", "The command names no exact version and none can be pinned: it is not installed."),
}
SEGNAPOSTO = ("path/to", "your-", "your_", "your ", "absolute", "example.com", "<", ">", "{", "}")
VERSIONE_ESATTA = re.compile(r"^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?$")


def percorso_skill_valido(s):
    """La forma di un percorso skill, come `valid_skill_path` in Rust: relativo con
    `/` solo, niente `.`/`..`, mai assoluto o con separatori strani, mai spazi o
    controlli. La radice `""` vale sempre. Le fixture (`tests/…`) restano a `sorgenti`."""
    if not isinstance(s, str):
        return False
    if s == "":
        return True
    if len(s) > 512 or "\0" in s or "\\" in s:
        return False
    if s.startswith("/") or s.endswith("/") or "//" in s:
        return False
    if any(c.isspace() or ord(c) < 32 for c in s):
        return False
    return all(p not in ("", ".", "..") for p in s.split("/"))


def segnaposto(spec):
    testi = [spec.get("command") or "", *(spec.get("args") or []), spec.get("url") or ""]
    return any(f in t.lower() for t in testi for f in SEGNAPOSTO)


def ultima_npm(pacchetto):
    try:
        return fetch(f"https://registry.npmjs.org/{urllib.parse.quote(pacchetto, safe='@')}/latest").get("version")
    except Exception:
        return None


def ultima_pypi(pacchetto):
    try:
        return fetch(f"https://pypi.org/pypi/{urllib.parse.quote(pacchetto)}/json")["info"]["version"]
    except Exception:
        return None


def fissa_versione(spec):
    """Il comando con la versione esatta del pacchetto (`npx`, `uvx`), o None se non si fissa.
    Un URL remoto non ha codice da fissare: resta com'è. Docker e altri comandi: solo se il tag è esatto."""
    if spec.get("url"):
        return spec
    comando, args = spec.get("command"), list(spec.get("args") or [])
    if comando == "npx":
        for i, a in enumerate(args):
            if a.startswith("-"):
                continue
            nome, _, ver = a.rpartition("@") if a.rfind("@") > 0 else (a, "", "")
            if not nome:
                nome, ver = a, ""
            if not VERSIONE_ESATTA.match(ver):
                ver = ultima_npm(nome)
            if not ver or not VERSIONE_ESATTA.match(ver):
                return None
            args[i] = f"{nome}@{ver}"
            return {**spec, "args": args}
        return None
    if comando == "uvx":
        for i, a in enumerate(args):
            if a.startswith("-"):
                continue
            nome, sep, ver = a.partition("==")
            if not (sep and VERSIONE_ESATTA.match(ver)):
                ver = ultima_pypi(nome)
            if not ver or not VERSIONE_ESATTA.match(ver):
                return None
            args[i] = f"{nome}=={ver}"
            return {**spec, "args": args}
        return None
    if comando == "docker":
        immagine = args[-1] if args else ""
        if "@sha256:" in immagine or re.search(r":\d+\.\d+\.\d+", immagine):
            return spec
        return None
    return None


def spec_mcp(srv, entry):
    """La McpSpec di un server del registro: pacchetto npm/PyPI/Docker o remoto, mai segreti."""
    name = entry["name"].lower().replace(" ", "-")
    for pkg in srv.get("packages") or []:
        ident = pkg.get("identifier")
        if not ident:
            continue
        kind = (pkg.get("registryType") or "").lower()
        env = [v["name"] for v in pkg.get("environmentVariables") or [] if v.get("name")]
        ver = pkg.get("version")
        if kind == "npm":
            return {"name": name, "command": "npx", "args": ["-y", f"{ident}@{ver}" if ver and ver != "latest" else ident], "env": env}
        if kind == "pypi":
            return {"name": name, "command": "uvx", "args": [f"{ident}=={ver}" if ver and ver != "latest" else ident], "env": env}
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
        if not isinstance(data, dict):
            continue
        servers = data.get("mcpServers") or data.get("servers") or {}
        if not isinstance(servers, dict):
            continue
        for name, srv in servers.items():
            if not isinstance(srv, dict):
                continue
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


def costruisci(sorgenti_path, registro_path=None):
    ai = json.loads(AI.read_text())
    mcp = [e for e in ai["entries"] if e["kind"] == "mcp"]
    wanted = {norm(e["repo"]): e for e in mcp}
    if registro_path and Path(registro_path).exists():
        registro = json.loads(Path(registro_path).read_text())
    else:
        registro = registro_per_repo(set(wanted))
        if registro_path:
            Path(registro_path).write_text(json.dumps(registro))
    sorgenti = json.loads(Path(sorgenti_path).read_text())
    entries, non, usati = [], [], set()
    for e in ai["entries"]:
        if e["kind"] in ("skill", "repo"):
            src = sorgenti.get(e["id"])
            if src is None:
                raise SystemExit(f"E_SORGENTE_MANCANTE {e['id']}: eseguire prima tools/ai_install_sorgenti.py")
            if "sha256" not in src:
                non.append({"id": e["id"], "reason": src["motivo"]})
                continue
            voce = {"id": e["id"], "source": {k: src[k] for k in ("tag", "commit", "archive", "sha256", "bytes")}, "verified_by_us": False}
            if e["kind"] == "skill":
                # I percorsi che `valid_skill_path` rifiuta (uno spazio, un `..`) si
                # scartano prima di scrivere: uno solo basterebbe a far fallire
                # `install_catalog()` per tutte le voci. Una voce non nomina mai due
                # skill con lo stesso nome di cartella: la seconda sostituirebbe la
                # prima in silenzio e l'esito conterebbe cartelle che non ci sono.
                # Si tiene la prima occorrenza, in modo stabile. La radice "" si installa
                # dalla cartella sorgente (`ai-cache/<id>`), quindi prende tutto l'id,
                # mai il suffisso: "" non collide con `skills/<suffisso>`.
                viste, uniche = set(), []
                for s in src["skills"]:
                    if not percorso_skill_valido(s):
                        continue
                    dest = e["id"] if s == "" else s.rsplit("/", 1)[-1]
                    if dest not in viste:
                        viste.add(dest)
                        uniche.append(s)
                if not uniche:
                    non.append({"id": e["id"], "reason": "skill_non_valide"})
                    continue
                voce["skills"] = uniche
            entries.append(voce)
            continue
        srv = registro.get(norm(e["repo"]))
        spec = (spec_mcp(srv, e) if srv else None) or spec_readme(e)
        if not spec:
            non.append({"id": e["id"], "reason": "mcp_senza_comando"})
        elif segnaposto(spec):
            non.append({"id": e["id"], "reason": "mcp_segnaposto"})
        else:
            fissato = fissa_versione(spec)
            if fissato is None or segnaposto(fissato):
                non.append({"id": e["id"], "reason": "mcp_versione_non_fissata"})
            else:
                entries.append({"id": e["id"], "mcp": fissato, "verified_by_us": False})
    for n in non:
        usati.add(n["reason"])
    out = {
        "format": 1,
        "checked_on": date.today().isoformat(),
        "source": "tag e hash: GitHub (release stabile o tag-versione più alto, archivio codeload.github.com); MCP: registro MCP ufficiale e README del repo, versione esatta",
        "entries": entries,
        "unavailable": non,
        "reasons": {c: {"it": MOTIVI[c][0], "en": MOTIVI[c][1]} for c in sorted(usati)},
    }
    OUT.write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n")
    print(f"con Installa: {len(entries)} su {len(ai['entries'])}; senza, con motivo: {len(non)}")
    for tipo in ("repo", "skill", "mcp"):
        ids = {e["id"] for e in ai["entries"] if e["kind"] == tipo}
        print(f"  {tipo}: {sum(1 for x in entries if x['id'] in ids)}/{len(ids)} con Installa")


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
        else:
            src = e.get("source") or {}
            assert re.fullmatch(r"[0-9a-f]{64}", src.get("sha256", "")) and re.fullmatch(r"[0-9a-f]{40}", src.get("commit", "")) and src.get("tag"), f"E_SORGENTE {e['id']}"
        if kind == "skill":
            assert e.get("skills"), f"E_SKILL {e['id']}"
            # Come il controllo Rust (`check_skills`): la forma di `percorso_skill_valido`
            # (la radice "" prende tutto l'id della voce, cartella sorgente `ai-cache/<id>`)
            # e mai due skill con lo stesso nome di cartella.
            viste = set()
            for s in e["skills"]:
                assert percorso_skill_valido(s), f"E_SKILL_PERCORSO {e['id']}: {s}"
                parti = [] if s == "" else s.split("/")
                # Mai fixture di prova come skill vere (cartelle di test o `site/public`).
                assert not any(p in ("tests", "test", "fixtures", "__tests__", "node_modules", ".git") for p in parti), f"E_SKILL_FIXTURE {e['id']}: {s}"
                assert not (s == "site/public" or s.endswith("/site/public") or "/site/public/" in s), f"E_SKILL_FIXTURE {e['id']}: {s}"
                dest = e["id"] if s == "" else s.rsplit("/", 1)[-1]
                assert dest not in viste, f"E_SKILL_DOPPIA {e['id']}: {dest}"
                viste.add(dest)
    for u in data["unavailable"]:
        assert u["id"] in ai and u["id"] not in seen, f"E_NON {u['id']}"
        assert u["reason"] in data["reasons"], f"E_MOTIVO {u['id']}"
        seen.add(u["id"])
    assert seen == set(ai), f"E_COPERTURA mancano {sorted(set(ai) - seen)[:5]}"
    print(f"check ok: {len(data['entries'])} con Installa, {len(data['unavailable'])} con motivo, {len(seen)} voci coperte")


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("comando", nargs="?", default="check", choices=["costruisci", "check"])
    p.add_argument("--sorgenti")
    p.add_argument("--registro")
    a = p.parse_args()
    if a.comando == "check":
        check()
    else:
        if not a.sorgenti:
            sys.exit("serve --sorgenti CACHE (da tools/ai_install_sorgenti.py)")
        costruisci(a.sorgenti, a.registro)
