"""Rebuild the editorial comparison input from the documented public sources."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from hashlib import sha256
import json
from pathlib import Path
import subprocess
from urllib.request import urlopen


def descriptions(rows):
    fields = []
    for index, row in enumerate(rows):
        owner, name = row["repo"].removeprefix("https://github.com/").split("/")
        fields.append(f"r{index}: repository(owner:{json.dumps(owner)}, name:{json.dumps(name)}) {{ description }}")
    query = "{" + "\n".join(fields) + "}"
    response = subprocess.check_output(["gh", "api", "graphql", "-f", f"query={query}"])
    data = json.loads(response)["data"]
    return [data[f"r{index}"]["description"] for index in range(len(rows))]


def comparison(row, description):
    documentation = row["documentation"]
    address = documentation["source"]
    project, ref_and_path = address.removeprefix("https://github.com/").split("/blob/", 1)
    if project.casefold() != row["repo"].removeprefix("https://github.com/").casefold():
        raise ValueError(f"{row['identity']}: il README appartiene a un altro repository")
    url = f"https://raw.githubusercontent.com/{project}/{ref_and_path}"
    with urlopen(url, timeout=20) as response:
        readme = response.read(400_001).decode("utf-8")
    if (sha256(readme.encode()).hexdigest() != documentation["sha256"]
            or sha256((description or "").encode()).hexdigest() != documentation["github_description_sha256"]):
        raise ValueError(f"{row['identity']}: i riferimenti pubblici sono cambiati dopo la verifica")
    return row["repo"].lower(), {"readme": readme, "github_description": description}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("candidati", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    rows = json.loads(args.candidati.read_text(encoding="utf-8"))["candidates"]
    result = {}
    with ThreadPoolExecutor(max_workers=8) as pool:
        for index in range(0, len(rows), 30):
            batch = rows[index:index + 30]
            result.update(pool.map(comparison, batch, descriptions(batch)))
    args.out.write_text(json.dumps(result, ensure_ascii=False) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
