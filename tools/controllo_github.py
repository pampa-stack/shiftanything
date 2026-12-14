"""Lettura raggruppata delle release pubbliche per il controllo automatico."""

import json
import re
import subprocess
import time
from datetime import datetime, timezone

ASSETS = '''tagName isDraft isPrerelease publishedAt url
releaseAssets(first: 25, after: %s) {
  nodes { name size digest downloadUrl }
  pageInfo { hasNextPage endCursor }
}'''


ADULT_TERMS = re.compile(
    r"(?<![^\W_])(?:nsfw|hentai|porn(?:ography|ographic)?|xxx|adult[\s_-]+content)(?![^\W_])", re.IGNORECASE,
)


def adult_reason(metadata):
    if any(metadata.get(flag) is True for flag in ("isNsfw", "is_nsfw", "nsfw")):
        return "contenuti per adulti: flag GitHub"
    topics = metadata.get("topics") or []
    if isinstance(topics, list) and any(isinstance(topic, str) and ADULT_TERMS.search(topic) for topic in topics):
        return "contenuti per adulti: topic GitHub"
    description = metadata.get("description")
    if isinstance(description, str) and ADULT_TERMS.search(description):
        return "contenuti per adulti: descrizione GitHub"
    return ""


HARM_TERMS = re.compile(
    r"(?<![^\W_])(?:phishing|phisher|pishing|(?:info|password|cookie|token|crypto|credential|session)[\s_-]*stealers?|stealers?|"
    r"remote[\s_-]+access[\s_-]+troj\w+|(?:rat|rats)(?=[\s_-]*(?:builder|client|server|payload|malware|trojan))|"
    r"keyloggers?|ransomware|botnets?|ddos(?:er|ing)?|ddos[\s_-]*booter|booter[\s_-]*(?:service|panel)|ip[\s_-]*stresser|"
    r"spam(?:mer|ming)|spam[\s_-]*(?:bots?|tools?|senders?|bomb\w*)|sms[\s_-]*bomb\w*|"
    r"token[\s_-]*grabbers?|ip[\s_-]*grabbers?|credential[\s_-]*(?:harvest\w*|stuffing)|account[\s_-]*checkers?|combo[\s_-]*lists?|"
    r"doxx?(?:ing)?|hwid[\s_-]*spoof\w*|keygens?|cracked|crack(?:s|ing)?(?=[\s_-]*(?:for|of|software|license|activation|tool|patch))|"
    r"aimbots?|wall[\s_-]*hacks?|cheats?(?=[\s_-]*(?:for|menu|engine|client|tool|software))|game[\s_-]*cheats?|hacked[\s_-]+clients?|"
    r"camera[\s_-]*hacking|webcam[\s_-]*hack\w*|(?:grab|steal|capture)s?[^.]{0,40}\btarget'?s?\b|"
    r"malware[\s_-]*(?:builders?|generators?|creators?|droppers?|loaders?|toolkits?|makers?)|(?:write|create|build|develop)\s+malware|"
    r"fully[\s_-]+undetectable|rootkit[\s_-]*builders?|trojan[\s_-]*(?:builders?|horses?|generators?|payloads?)|"
    r"(?:bypass(?:es|ing)?|circumvent\w*|defeat\w*)\s+(?:the\s+)?(?:\w+\s+){0,2}"
    r"(?:verification|age[\s_-]*(?:check|gate|verification|restriction)s?|captchas?|paywalls?|licen[sc]es?|activation|trial|kyc|otp|2fa|drm)\b)(?![^\W_])",
    re.IGNORECASE,
)
# Parole che da sole non rendono difensivo uno strumento: «research tool» descrive anche chi fa spam.
STRONG_DEFENSIVE = re.compile(
    r"\b(?:detect\w*|protect\w*|prevent\w*|defen[cs]\w*|block\w*|filter\w*|anti[\s_-]?\w+|mitigat\w*|scanner|"
    r"decrypt\w*|recover\w*|removal|remov\w*|forensic\w*|sandbox\w*|honeypot\w*|avoid\w*)\b",
    re.IGNORECASE,
)
# Chi produce, elude o distribuisce: se il termine dannoso è l'oggetto di uno di questi, nessuna parola difensiva lo scusa.
TOOL_NOUN = re.compile(
    r"(?:builders?|generators?|creators?|makers?|senders?|bombers?|grabbers?|stealers?|booters?|stressers?|droppers?|"
    r"loaders?|crackers?|spoofers?|launchers?|crypters?|packers?|injectors?|keygens?|evasion|evad\w+|bypass\w*|obfuscat\w*)",
    re.IGNORECASE,
)
TOOL_OF = re.compile(TOOL_NOUN.pattern + r"\W+(?:for|of)\W+(?:(?:a|an|the|your|any)\W+)?$", re.IGNORECASE)
# La difesa vale solo se la parola difensiva regge il termine dannoso: niente «with», «using», «this» in mezzo.
DEFENDED_TERM = re.compile(
    r"(?:prevent\w*|protect\w*|detect\w*|block\w*|against|anti[\s_-]?)\W+"
    r"(?:(?!(?:with|using|via|by|through|this|that|which)\b)\w+\W+){0,6}?"
    r"(?:crack|pirat|phish|spam|malware|ransom|botnet|ddos|keylog|(?:info)?steal|bypass|cheat|keygen|bomb|grab|troj|rootkit)\w*"
    r"(?:\W+(?:or|and)\W+\w+)?", re.IGNORECASE,
)
_TOKEN = re.compile(r"\w+|[.;,:!?()]")


def _is_tool_object(text, match):
    """Il termine dannoso è l'oggetto di uno strumento che lo produce, elude o distribuisce.

    Conta un nome di strumento dentro il termine composto («malware builders»), nelle due parole dopo,
    o subito prima con «for/of» («builder for ransomware»). Un nome seguito da una parola difensiva
    («spam sender detection») è la cosa rilevata, non lo strumento.
    """
    if TOOL_OF.search(text[:match.start()]):
        return True
    inside = _TOKEN.findall(match.group(0))
    tokens = inside + _TOKEN.findall(text[match.end():])[:3]
    # Un termine da solo («stealer») non è lo strumento: conta l'ultima parola solo nei composti.
    first = len(inside) - 1 if len(inside) > 1 else len(inside)
    for i in range(first, min(len(inside) + 2, len(tokens))):
        if not tokens[i].isalnum() and tokens[i] != "_":
            if i >= len(inside):
                break  # la punteggiatura chiude la frase
            continue
        if TOOL_NOUN.fullmatch(tokens[i]) and not (i + 1 < len(tokens) and STRONG_DEFENSIVE.fullmatch(tokens[i + 1])):
            return True
    return False


def _guarded_by_defense(text, match):
    """Una parola difensiva forte sta entro due parole dal termine dannoso."""
    before = re.findall(r"\w+", text[:match.start()])[-2:]
    after = re.findall(r"\w+", text[match.end():])[:2]
    return any(STRONG_DEFENSIVE.fullmatch(word) for word in before + after)


def _strip_defended(pattern, text):
    """Toglie «protect against phishing» ecc., ma non quando il termine è l'oggetto di un builder, kit o simili."""
    return pattern.sub(lambda hit: hit.group(0) if _is_tool_object(text, hit) else " ", text)


def harmful_reason(metadata):
    """Strumenti dannosi dichiarati: phishing, stealer, RAT, keylogger, ransomware, botnet, DDoS, spam, bypass di verifiche, crack e cheat."""
    topics = metadata.get("topics") or []
    parts = [metadata.get("description"), metadata.get("name"), *(topics if isinstance(topics, list) else [])]
    text = " ".join(part for part in parts if isinstance(part, str))
    if not HARM_TERMS.search(text):
        return ""
    # «spam filter», «ransomware decryptor», «protect against phishing»: la difesa toglie il termine coperto,
    # poi il termine dannoso si ricontrolla su quello che resta.
    text = _strip_defended(re.compile(r"anti[\s_-]*phish\w*", re.I), text)
    text = _strip_defended(DEFENDED_TERM, text)
    found = list(HARM_TERMS.finditer(text))
    if all(_guarded_by_defense(text, hit) and not _is_tool_object(text, hit) for hit in found):
        return ""
    return "strumento dannoso dichiarato"


def request(query):
    response = subprocess.run(
        ["gh", "api", "--hostname", "github.com", "graphql", "--include", "--input", "-"],
        input=json.dumps({"query": query}), capture_output=True, text=True, timeout=120, check=False,
    )
    header, separator, body = response.stdout.partition("\n\n")
    try:
        reply = json.loads(body if separator else header)
    except ValueError:
        reply = {"message": "risposta non JSON"}
    headers = {}
    for line in header.splitlines()[1:]:
        key, colon, value = line.partition(":")
        if colon:
            headers[key.lower()] = value.strip()
    if headers.get("x-ratelimit-remaining") == "0" and headers.get("x-ratelimit-reset", "").isdigit():
        reply["reset"] = datetime.fromtimestamp(int(headers["x-ratelimit-reset"]), timezone.utc).isoformat()
    diagnostic = response.stderr.lower()
    if "secondary rate limit" in diagnostic or "(http 429)" in diagnostic:
        retry = headers.get("retry-after", "")
        reply["secondary_limit"] = int(retry) if retry.isdigit() else 60
    return reply


class Releases:
    def __init__(self, query=request, wait=time.sleep):
        self.query, self.wait = query, wait
        self.calls = self.points = 0
        self.budget = None

    def _after_reset(self, reset):
        delay = (datetime.fromisoformat(reset) - datetime.now(timezone.utc)).total_seconds()
        self.wait(max(1, delay + 1))

    def _read(self, fields):
        query = "{rateLimit {cost remaining resetAt} " + " ".join(fields) + "}"
        # Una connessione paginata per alias. Lascia margine anche per altre
        # operazioni che condividono la stessa quota.
        if self.budget and self.budget["remaining"] <= len(fields) + 1:
            self._after_reset(self.budget["resetAt"])
        for attempt in range(2):
            self.calls += 1
            reply = self.query(query)
            data = reply.get("data") or {}
            self.budget = data.get("rateLimit") or self.budget
            if data.get("rateLimit"):
                self.points += data["rateLimit"]["cost"]
            errors = reply.get("errors", [])
            secondary = reply.get("secondary_limit")
            reset = reply.get("reset")
            limited = any(error.get("type") == "RATE_LIMITED" for error in errors)
            limited |= bool(reset and reply.get("message"))
            if secondary and attempt == 0:
                self.wait(max(60, secondary))
                continue
            if not (limited or secondary):
                if reply.get("message"):
                    raise RuntimeError("GitHub GraphQL ha rifiutato la richiesta")
                return data, errors
            if attempt == 0 and (reset or self.budget):
                self._after_reset(reset or self.budget["resetAt"])
            else:
                raise RuntimeError("quota GitHub GraphQL esaurita; riprendere dalla stessa cache")

    def read(self, repos, save):
        """Salva ogni release completa, anche se un altro alias della richiesta fallisce."""
        pending = {repo: (None, None) for repo in repos}
        failures = {}
        while pending:
            fields, keys = [], {}
            for index, (repo, (release, cursor)) in enumerate(pending.items()):
                owner, name = map(json.dumps, repo.split("/"))
                selector = "latestRelease" if release is None else f"release(tagName: {json.dumps(release['tag_name'])})"
                alias = f"r{index}"
                repo_metadata = ("description repositoryTopics(first: 100) { nodes { topic { name } } } "
                                 if release is None else "")
                fields.append(f"{alias}: repository(owner: {owner}, name: {name}) {{ "
                              "isPrivate stargazerCount licenseInfo { spdxId } "
                              f"{repo_metadata}{selector} {{ {ASSETS % json.dumps(cursor)} }} }}")
                keys[alias] = repo
            data, errors = self._read(fields)
            by_alias = {}
            for error in errors:
                path = error.get("path") or []
                if not path or path[0] not in keys:
                    raise RuntimeError("errore generale nella risposta GitHub GraphQL")
                by_alias.setdefault(path[0], []).append(error)
            for alias, repo in keys.items():
                previous, cursor = pending.pop(repo)
                node = data.get(alias)
                errors = by_alias.get(alias, [])
                if errors:
                    if previous is None and all(e.get("type") == "NOT_FOUND" and e["path"] == [alias] for e in errors):
                        save(repo, {"unavailable": True})
                    else:
                        failures[repo] = "risposta GitHub incompleta"
                    continue
                if not isinstance(node, dict):
                    failures[repo] = "repository assente dalla risposta GitHub"
                    continue
                if node["isPrivate"]:
                    save(repo, {"unavailable": True})
                    continue
                metadata = {"stars": node["stargazerCount"], "license": (node["licenseInfo"] or {}).get("spdxId")}
                if previous is None:
                    topics = (node.get("repositoryTopics") or {}).get("nodes") or []
                    reason = adult_reason({**node, "topics": [item["topic"]["name"] for item in topics]})
                    if reason:
                        metadata["excluded"] = reason
                release = node.get("latestRelease" if previous is None else "release")
                if release is None:
                    if previous is None:
                        save(repo, {"missing": True, **metadata})
                    else:
                        failures[repo] = "release cambiata durante la lettura"
                    continue
                value = previous or {
                    "tag_name": release["tagName"], "draft": release["isDraft"],
                    "prerelease": release["isPrerelease"], "published_at": release["publishedAt"],
                    "html_url": release["url"], "assets": [], **metadata,
                }
                assets = release["releaseAssets"]
                value["assets"].extend({
                    "name": item["name"], "size": item["size"], "digest": item["digest"],
                    "browser_download_url": item["downloadUrl"],
                } for item in assets["nodes"])
                page = assets["pageInfo"]
                if page["hasNextPage"]:
                    if not page["endCursor"] or page["endCursor"] == cursor:
                        raise RuntimeError("cursore GitHub mancante")
                    pending[repo] = value, page["endCursor"]
                else:
                    save(repo, value)
        return failures
