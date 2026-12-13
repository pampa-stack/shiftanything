"""Confronta le schede del campione con le fonti ufficiali, per un'altra strada da quella del generatore.

    python3 campione.py evidence.json candidati.json feed.json campione.json

Per ogni scheda del campione: la voce nel feed di AppImageHub (stesso repository), la release per tag letta dalla REST API
di GitHub (nome, dimensione e digest del file), il file di licenza al tag (HTTP 200 su raw.githubusercontent.com), la licenza
SPDX del repository e la risposta HTTP del file scaricabile (dimensione dichiarata dal server). Esce con 1 se una riga non torna.
"""
import json
import subprocess
import sys
from urllib.parse import quote
from urllib.request import Request, urlopen


def api(path):
    return json.loads(subprocess.check_output(["gh", "api", "--hostname", "github.com", path]))


def head(url):
    request = Request(url, method="HEAD", headers={"User-Agent": "ShiftAnything-Catalog/1.0"})
    with urlopen(request, timeout=60) as reply:
        return reply.status, int(reply.headers.get("Content-Length") or 0)


def check(row, feed):
    repo = row["repo"].removeprefix("https://github.com/")
    release = row["packages"]["linux/x64"]["release"]
    tag = release["tag"]
    notes = []
    in_feed = [item for item in feed["items"]
               if any(link.get("type") == "GitHub" and link["url"].lower() == repo.lower() for link in item.get("links") or [])]
    if len(in_feed) != 1:
        notes.append("voce del feed non unica o assente")
    official = api(f"repos/{repo}/releases/tags/{quote(tag, safe='')}")
    asset = next((a for a in official["assets"] if a["name"] == release["asset"]), None)
    if official["prerelease"] or official["draft"]:
        notes.append("la release non è stabile")
    if not asset:
        notes.append("file assente dalla release")
    else:
        if asset["size"] != release["bytes"]:
            notes.append("dimensione diversa")
        if asset.get("digest") != "sha256:" + release["sha256"]:
            notes.append("digest diverso")
    licence = row["tagged_license"]
    license_path = licence["source"].split("/blob/", 1)[1]
    status = urlopen(Request(f"https://raw.githubusercontent.com/{repo}/{license_path}",
                             headers={"User-Agent": "ShiftAnything-Catalog/1.0"}), timeout=60).status
    if status != 200:
        notes.append("file di licenza non letto")
    spdx = (api(f"repos/{repo}").get("license") or {}).get("spdx_id")
    if spdx != row["repository_spdx"]:
        notes.append(f"licenza del repository {spdx}")
    code, size = head(release["url"])
    if code != 200 or size != release["bytes"]:
        notes.append(f"download {code} {size}")
    return {"id": row["identity"], "repo": row["repo"], "release": official["html_url"], "tag": tag,
            "asset": release["asset"], "bytes": release["bytes"], "sha256": release["sha256"],
            "license": licence["license"], "license_file": licence["source"],
            "feed": in_feed[0]["name"] if len(in_feed) == 1 else None, "problems": notes}


def main():
    evidence, candidates, feed, out = sys.argv[1:5]
    sample = json.load(open(evidence))["sample"]
    rows = {row["identity"].split(":", 1)[1]: row for row in json.load(open(candidates))["candidates"]}
    feed = json.load(open(feed))
    # L'id della scheda può avere un suffisso; il campione dà gli id delle schede, cioè il nome dopo `appimagehub:`.
    result = [check(rows[name], feed) for name in sample]
    json.dump(result, open(out, "w"), ensure_ascii=False, indent=1)
    bad = [row for row in result if row["problems"]]
    print(f"{len(result) - len(bad)}/{len(result)} schede coincidono con la fonte ufficiale")
    for row in bad:
        print(row["id"], row["problems"])
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
