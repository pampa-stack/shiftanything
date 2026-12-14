#!/usr/bin/env python3
"""Aggiorna «Installa» dalle letture notturne, con un giro completo ogni domenica UTC."""

import argparse
from datetime import datetime, timezone, timedelta
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

import aggiorna_release
import controllo_automatico as controllo
import pr_automatica

ROOT = controllo.ROOT
REPORT = controllo.REPORT
STATE = REPORT / "impronte.json"
COUNTS = REPORT / "counts.json"
NOTES = REPORT / "note-catalogo.md"
FILES = [path.relative_to(ROOT) for path in (
    controllo.AUTO, REPORT / "esiti.json", REPORT / "lettura-mac.json",
    REPORT / "senza-app.json", STATE, COUNTS, NOTES,
)]


class _Releases:
    """Adatta un lettore per repository all'interfaccia batch di grouped_releases."""

    def __init__(self, reader):
        self.reader = reader
        self.calls = 0

    def read(self, repos, save):
        errors = {}
        for repo in repos:
            try:
                save(repo, self.reader(repo))
                self.calls += 1
            except (ValueError, OSError, subprocess.TimeoutExpired) as why:
                errors[repo] = str(why)[:200]
        return errors


def snapshot(cards, verified, work, today, reader=aggiorna_release.github, ref_reader=controllo.standard.flathub_commit):
    """Rilegge i metadati una volta per fonte. Le impronte non contengono date di osservazione."""
    standard = controllo.standard
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        cache = standard.BatchReleaseCache(Path(tmp), today)
        github = _Releases(reader)
        releases, errors = controllo.grouped_releases(controllo.to_ask(cards, verified), cache, github)
        if errors:
            raise controllo.Refused(f"release non disponibili per {len(errors)} schede: {', '.join(sorted(errors))}")
    allowed = standard.flathub_verificati()
    refs, fingerprints = {}, {}
    for card in cards:
        app_id = card["id"]
        release = releases.get(app_id)
        flatpak = standard.flathub_id_of(card)
        systems = [system for system in standard.SYSTEMS if controllo.proven(verified, system, app_id)]
        if release and standard.stable_release(release) and standard.flathub_gate(card, "linux/x64", allowed) and "linux/x64" not in systems:
            if flatpak not in refs:
                commit = ref_reader(flatpak)
                if not commit or not controllo.SHA256_RULE.fullmatch(commit):
                    raise controllo.Refused(f"ref Flathub non disponibile per {app_id}")
                refs[flatpak] = commit
        # L'ordine devoluto da GitHub può cambiare senza una modifica ai file.
        identity = release
        if release and "assets" in release:
            identity = {**release, "assets": sorted(release["assets"], key=lambda asset: asset.get("name") or "")}
        age = standard.age_days(release or {}, today)
        payload = [card, systems, identity, age is not None and age > standard.RELEASE_MAX_DAYS, refs.get(flatpak)]
        fingerprints[app_id] = hashlib.sha256(json.dumps(payload, sort_keys=True).encode()).hexdigest()
    return {"apps": fingerprints, "releases": releases, "flathub": refs, "calls": github.calls}


def scegli(snapshot, previous, today):
    """Al primo giro e alla prima occasione da domenica rilegge l'intero catalogo."""
    previous = previous or {}
    sunday = today - timedelta(days=(today.weekday() + 1) % 7)
    full = previous.get("ultimo_completo", "") < sunday.isoformat()
    apps = snapshot["apps"]
    return {app_id for app_id, value in apps.items() if full or previous["apps"].get(app_id) != value}, full


def conserva(groups, excluded):
    return {group: {app_id: row for app_id, row in rows.items() if app_id not in excluded}
            for group, rows in groups.items()}


def leggi(cards, verified, snapshot, old_auto, old_results, old_mac, today, work, *,
          picks=controllo.launcher_picks, mac_read, linux_read=None, head=None):
    selected = {card["id"] for card in cards}
    current = snapshot["apps"].keys()
    excluded = selected | (old_mac.keys() - current)
    retired = {app_id for arches in old_auto.values() for rows in arches.values() for app_id in rows if app_id not in current}
    retired.update(app_id for rows in old_results.values() for app_id in rows if app_id not in current)
    auto = {system: conserva(arches, selected | retired) for system, arches in old_auto.items()}
    results = conserva(old_results, selected | retired)
    mac = {app_id: row for app_id, row in old_mac.items() if app_id not in excluded}
    if not selected:
        return auto, results, mac

    found = {app_id: release for app_id, release in snapshot["releases"].items() if app_id in selected}
    choices = picks(found)
    reserved = choices.setdefault("_bundles", {})
    for app_id, entry in auto.get("macos", {}).get("arm64", {}).items():
        if "rule" not in entry and entry.get("mac", {}).get("bundle_id"):
            reserved.setdefault(entry["mac"]["bundle_id"], app_id)
    delta = controllo.evaluate(cards, verified, found, choices, today, head=head)
    for app_id, row in controllo.evaluate_flathub(cards, verified, found, today, snapshot["flathub"]).items():
        if not delta["linux/x64"].get(app_id, {}).get("passes"):
            delta["linux/x64"][app_id] = row

    mac_jobs = [{"id": app_id, **{key: row[key] for key in ("url", "asset", "sha256", "bytes")}}
                for app_id, row in delta["macos/arm64"].items() if row["passes"] and controllo.asset_name_ok(row["asset"])]
    if mac_jobs:
        readings = mac_read(mac_jobs)
        if not isinstance(readings, dict) or readings.keys() != {job["id"] for job in mac_jobs}:
            raise controllo.Refused("letture Mac incomplete")
        for job in mac_jobs:
            row = readings[job["id"]]
            if (row.get("sha256") != job["sha256"] or row.get("asset") != job["asset"] or
                    not row.get("rule") or row.get("retry")):
                raise controllo.Refused(f"lettura Mac da ripetere per {job['id']}")
        mac.update(readings)

    linux = (linux_read or (lambda rows: archivi_linux(rows, work)))(delta["linux/x64"])
    previous = {system: conserva(arches, current - selected) for system, arches in old_auto.items()}
    entries = controllo.entries_from_results(cards, verified, delta, choices, mac, previous, today, linux)
    entries = controllo.windows_da_esiti({"systems": delta, "summary": {}}, cards, verified, entries, today, strict=True)
    for system, arches in entries.items():
        for arch, rows in arches.items():
            auto.setdefault(system, {}).setdefault(arch, {}).update(rows)
    for system, rows in delta.items():
        results.setdefault(system, {}).update(rows)
    return auto, results, mac


def archivi_linux(rows, work):
    candidates = {app_id: row for app_id, row in rows.items()
                  if row["passes"] and row["asset"].endswith(controllo.ARCHIVE_SUFFIXES)}
    if not candidates:
        return {}
    with tempfile.TemporaryDirectory(dir=work) as folder:
        task = Path(folder)
        controllo.write({"systems": {"linux/x64": candidates}}, task / "input.json")
        subprocess.run(
            [sys.executable, str(ROOT / "tools/lettura_archivio_linux.py"), "--esiti", task / "input.json",
             "--cartella", task / "pacchetti", "--out", task / "output.json", "--strict"],
            cwd=ROOT, timeout=7200, check=True,
        )
        return controllo.read_json(task / "output.json")


def leggi_mac(host, jobs):
    if not host or not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9._-]*", host):
        raise controllo.Refused("configurare l'alias SSH del Mac del bot con --mac-host")
    result = subprocess.run(
        ["ssh", "-T", "-oBatchMode=yes", "-oStrictHostKeyChecking=yes", "-oConnectTimeout=20",
         "--", host, "shiftanything-mac-read"],
        input=json.dumps(jobs), text=True, stdout=subprocess.PIPE, check=True, timeout=18000,
    )
    return json.loads(result.stdout)


def scrivi_conteggi(work, install, catalog):
    notes = ("# Note del catalogo\n\n"
             f"Catalogo · {catalog} schede\n\nSi installano con un clic: " +
             ", ".join(f"{label} {install[key]['dopo']}" for label, key in
                       (("Mac", "macos/arm64"), ("Linux", "linux/x64"), ("Windows", "windows/x64"))) + ".\n")
    controllo.write({"catalog": catalog, "install": install}, work / COUNTS.name)
    (work / NOTES.name).write_text(notes, encoding="utf-8")
    return notes


def scrivi_risultato(work, auto, results, listed, mac, state, install, catalog, today):
    controllo.write(auto, work / controllo.AUTO.name)
    controllo.write_report(work, results, listed, mac, today)
    controllo.write(state, work / STATE.name)
    return scrivi_conteggi(work, install, catalog)


def testo_pr(mode, today, base, read, total, calls, before, after, notes):
    table = ["| Sistema | Prima | Dopo |", "|---|---:|---:|"]
    table.extend(f"| {key} | {before[key]['dopo']} | {after[key]['dopo']} |" for key in controllo.standard.SYSTEMS)
    return "\n".join([
        f"Giro {mode} del {today}. Schede rilette {read}/{total}, richieste GitHub {calls}.", "",
        "Refs #564", "", *table, "", notes.strip(), "", f"Base per il tag di rollback del MAIN: `{base}`.", "",
        "- [ ] Revisione del commit da una famiglia diversa da quella del costruttore.",
        "- [ ] Suite del MAIN sul candidato.",
        "- [ ] Prova sui bot Linux e Mac con referto allegato.",
        "- [ ] Tag di rollback verificato dal MAIN prima dell'unione.",
    ])


def esito_pr(result, regia):
    status = comunica(result)
    if status or not result["pr"] or not regia:
        return status
    subprocess.run(["orca", "orchestration", "send", "--on", regia, "--to", "bot:Regia", "--type", "status",
                    "--subject", "Sh*ftAnything: candidato del controllo notturno", "--body-file", "-"],
                   input=f"PR dati {result['pr']}\nPasso dopo per il MAIN: revisione di altra famiglia, suite, "
                         "prova sui bot e tag di rollback sulla base indicata nella PR.\n",
                   text=True, check=True, timeout=60)
    return 0


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", type=Path, required=True)
    parser.add_argument("--mac-host", default=os.getenv("SHIFT_NOTTURNO_MAC"), help="alias SSH del Mac Apple Silicon del bot")
    parser.add_argument("--regia-server", default=os.getenv("SHIFT_NOTTURNO_REGIA"), help="server Orca che ospita il bot Regia")
    parser.add_argument("--apri-pr", action="store_true")
    args = parser.parse_args(argv)
    today = datetime.now(timezone.utc).date()
    cache = args.cache.resolve()
    branch = f"f/controllo-notturno-{today}"
    title = f"Controllo automatico del {today}"
    try:
        if cache.is_relative_to(ROOT):
            raise controllo.Refused("la cache deve stare fuori dalla copia del repo")
        cache.mkdir(parents=True, exist_ok=True)
        with pr_automatica.Guardia() as guard:
            pr_automatica.verifica_pulita()
            if args.apri_pr and not pr_automatica.prepara_ramo(branch):
                result = pr_automatica.riprendi(branch, title, cache / "pr" / branch.split("/")[-1],
                                               draft=True, require_body=True)
                return esito_pr(result, args.regia_server)
            if args.apri_pr:
                pending = subprocess.check_output(
                    ["gh", "pr", "list", "--base", "main", "--state", "open", "--limit", "100",
                     "--json", "headRefName,url", "--jq",
                     '.[] | select(.headRefName | startswith("f/controllo-notturno-")) | .url'],
                    cwd=ROOT, text=True, timeout=60,
                ).strip()
                if pending:
                    raise controllo.Refused(f"giro precedente in attesa della catena di prove: {pending}")
            base = pr_automatica.git(["rev-parse", "HEAD"])
            cards, verified = map(controllo.read_json, (controllo.CARDS, controllo.VERIFIED))
            old = controllo.read_json(STATE) if STATE.exists() else {}
            snap = snapshot(cards, verified, cache, today)
            selected, full = scegli(snap, old, today)
            old_auto = controllo.read_json(controllo.AUTO)
            consent = controllo.consent_ids()
            before = controllo.counts(verified, old_auto, today, consent)
            totals = {"catalog": len(cards), "install": before}
            if (not selected and not full and snap["apps"] == old.get("apps") and COUNTS.exists() and NOTES.exists()
                    and controllo.read_json(COUNTS) == totals):
                print(f"{today}: 0/{len(cards)} schede cambiate, {snap['calls']} richieste GitHub. Nessuna PR.")
                return 0
            previous_report = controllo.read_json(REPORT / "esiti.json")
            auto, results, mac = leggi([card for card in cards if card["id"] in selected], verified, snap,
                                       old_auto, previous_report["systems"], controllo.read_json(REPORT / "lettura-mac.json"),
                                       today, cache, mac_read=lambda jobs: leggi_mac(args.mac_host, jobs))
            controllo.validate(auto, set(snap["apps"]), verified)
            after = controllo.counts(verified, auto, today, consent)
            state = {"apps": snap["apps"], "ultimo_completo": today.isoformat() if full else old["ultimo_completo"]}
            listed = controllo.repo_list(cards, verified, results, mac)
            directory = cache / "pr" / branch.split("/")[-1]
            with tempfile.TemporaryDirectory(dir=cache) as temp:
                out = Path(temp)
                notes = scrivi_risultato(out, auto, results, listed, mac, state, after, len(cards),
                                         today if selected or full else datetime.fromisoformat(previous_report["date"]).date())
                body = testo_pr("completo" if full else "incrementale", today, base, len(selected), len(cards),
                                snap["calls"], before, after, notes)
                subprocess.run([sys.executable, "-m", "unittest", "discover", "-s", "tools/tests",
                                "-p", "test_controllo_notturno.py"], cwd=ROOT, check=True, timeout=120)
                if args.apri_pr:
                    guard.attiva(lambda: FILES)
                for path in FILES:
                    if args.apri_pr:
                        (ROOT / path).write_bytes((out / path.name).read_bytes())
                    else:
                        target = cache / "risultato" / path
                        target.parent.mkdir(parents=True, exist_ok=True)
                        target.write_bytes((out / path.name).read_bytes())
                result = pr_automatica.pubblica(branch, title, body, FILES, title, directory,
                                                  apri_pr=args.apri_pr, draft=True)
                guard.finito()
                print(body)
                return esito_pr(result, args.regia_server)
    except (RuntimeError, pr_automatica.Interrotto, controllo.Refused, OSError, ValueError,
            subprocess.SubprocessError) as error:
        print(f"FERMO: {error}", file=sys.stderr)
        return 1


def comunica(result):
    print(f"{result['nota']} {result['pr'] or ''}".strip(), file=sys.stderr if result["errore"] else sys.stdout)
    return int(result["errore"])


if __name__ == "__main__":
    sys.exit(main())
