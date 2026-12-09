#!/usr/bin/env python3
"""Find official stable Mac package pairs; never download or launch application code.

Release metadata is evidence, never instructions. A pair still needs the Air's
signature, permission, architecture and isolation gates before any native cycle.
Only stdlib and the already authenticated gh CLI; no token is read by this tool.
"""
import argparse
import collections
import csv
import datetime
import hashlib
from html.parser import HTMLParser
import json
from pathlib import Path
import re
import subprocess
import sys
import urllib.error
import urllib.parse
import urllib.request

sys.path.insert(0, str(Path(__file__).resolve().parent))
import standard_installabile as standard  # il componente della scheda (#447)

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_INPUT = ROOT / 'docs/verification/cicli-mac-026/parte-6/input-142.json'
UNSTABLE = re.compile(r'(?:^|[^a-z])(?:alpha|beta|rc\d*|pre(?:release)?|preview|nightly|snapshot|canary|continuous|experimental|daily|dev(?:elopment)?)(?:$|[^a-z])', re.I)
VERSION = re.compile(r'(?<!\d)(\d+(?:[._-]\d+){1,3})(?!\d)')
MAX_BYTES = 8 * 1024 * 1024
GROUPS = ('firma', 'sandbox', 'TCC', 'installatore', 'altro')


class Refused(RuntimeError):
    pass


def secure_url(url):
    p = urllib.parse.urlsplit(url)
    sensitive = re.search(r'(?:^|&)(?:token|access_token|signature|sig|auth|key|x-amz-[^=]*|x-goog-[^=]*)=', p.query, re.I)
    return p.scheme == 'https' and bool(p.hostname) and not p.username and not p.password and not p.fragment and not sensitive


def normalized_version(value):
    matches = VERSION.findall(value)
    return re.sub(r'[_-]', '.', matches[0]) if matches else ''


def package(url, name, version, *, size=None, digest=None, source=''):
    """Architecture is a publisher filename claim, not a Mach-O measurement."""
    if not secure_url(url) or UNSTABLE.search(version) or UNSTABLE.search(name):
        return None
    name = urllib.parse.unquote(name)
    lower = name.lower()
    path = urllib.parse.unquote(urllib.parse.urlsplit(url).path).lower()
    if re.search(r'windows|win32|win64|linux|android|freebsd', lower):
        return None
    if not lower.endswith(('.dmg', '.zip')) or any(x in lower for x in ('symbols', 'debug', 'source', 'checksums')):
        return None
    if not re.search(r'mac|darwin|osx|\.dmg$', lower + ' ' + path):
        return None
    if not re.search(r'arm64|aarch64|apple.?silicon|universal', lower):
        return None
    if re.search(r'universal[-_]i386[-_]x86_64|universal[-_]x86_64[-_]i386', lower):
        return None
    stable = normalized_version(version)
    if not stable:
        return None
    sha = digest[7:].lower() if isinstance(digest, str) and digest.startswith('sha256:') and re.fullmatch(r'[0-9a-fA-F]{64}', digest[7:]) else None
    return {'version': stable, 'tag': version, 'name': name, 'url': url, 'bytes': size if type(size) is int and size > 0 else None,
            'sha256': sha, 'source': source, 'architecture_evidence': 'nome ufficiale arm64/aarch64/AppleSilicon/universal; non misurato'}


def github_packages(repo, releases, app_id=None):
    """Only the card's own component: a release may ship another program beside it (#447)."""
    names = standard.aliases({'id': app_id, 'repo': 'https://github.com/' + repo}, former=(repo.split('/')[0],))
    out = []
    prefix = 'https://github.com/' + repo + '/releases/'
    for r in releases:
        tag = r.get('tag_name', '')
        if r.get('draft') is not False or r.get('prerelease') is not False or not isinstance(tag, str) or UNSTABLE.search(tag):
            continue
        source = r.get('html_url', '')
        if not source.startswith(prefix + 'tag/') or not secure_url(source):
            continue
        for a in r.get('assets', []):
            name, url = a.get('name', ''), a.get('browser_download_url', '')
            if not isinstance(name, str) or not isinstance(url, str) or not url.startswith(prefix + 'download/'):
                continue
            if not standard.same_component(name, names):
                continue
            p = package(url, name, tag, size=a.get('size'), digest=a.get('digest'), source=source)
            if p:
                p['published_at'] = r.get('published_at') or r.get('created_at') or ''
                out.append(p)
    return out


def select_pair(packages):
    # Versions of the same stable release (v1.2/1.2, arm/universal) are not an update.
    unique = {}
    for p in sorted(packages, key=lambda x: (x.get('published_at', ''), tuple(int(n) for n in x['version'].split('.'))), reverse=True):
        unique.setdefault(p['version'], p)
    picked = list(unique.values())[:2]
    return list(reversed(picked)) if len(picked) == 2 else []


def permissions_in(value):
    if isinstance(value, dict):
        return ' '.join(str(v) if k == 'permissions' else permissions_in(v) for k, v in value.items())
    if isinstance(value, list):
        return ' '.join(permissions_in(v) for v in value)
    return ''


def first_group(row, root=ROOT):
    reason = row['current_obstacle']
    text = reason.casefold()
    receipt = row.get('receipt')
    permissions = ''
    if receipt:
        path = (root / 'docs/verification/cicli-mac-026/parte-5' / receipt).resolve()
        if not path.is_relative_to(root.resolve()):
            raise Refused('Ricevuta fuori repository')
        if path.suffix == '.json' and path.is_file():
            data = json.loads(path.read_text())
            attempts = data.get('attempts', [])
            permissions = permissions_in(attempts[-1] if attempts else data)
    # Specific evidence beats the old generic "TCC/AppleEvents/App Sandbox" label.
    signature_failed = (('firma' in text and any(w in text for w in ('assente', 'invalida', 'non valida')))
                        or 'nessun developer id' in text or 'teamidentifier non impostato' in text
                        or 'notarizzazione developer id non accettata' in text)
    if signature_failed:
        # A page requiring consent did not reach a signature check.
        if not any(w in text for w in ('non lette', 'consenso', 'richieste tcc')):
            return 'firma'
    if 'com.apple.security.app-sandbox' in permissions or 'sandbox nel helper' in text or 'container personale' in text:
        return 'sandbox'
    if any(w in permissions for w in ('Contents/Library/LoginItems', 'Contents/Library/LaunchServices', 'Contents/Library/SystemExtensions', 'com.apple.developer.system-extension.install')):
        return 'installatore'
    if permissions.replace('PERMISSION none', '').strip() or 'richieste tcc' in text or 'appleevents/input' in text:
        return 'TCC'
    if 'pkg' in text and ('soltanto pkg' in text or text.startswith('pkg ')):
        return 'installatore'
    return 'altro'


class Links(HTMLParser):
    def __init__(self):
        super().__init__()
        self.links = []

    def handle_starttag(self, tag, attrs):
        if tag == 'a':
            href = dict(attrs).get('href')
            if href:
                self.links.append(href)


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


class Reader:
    def __init__(self, cache, api_budget=400, offline=False):
        self.cache = Path(cache)
        self.cache.mkdir(parents=True, exist_ok=True)
        self.calls = 0
        self.budget = api_budget
        self.offline = offline

    def cached(self, key, get):
        path = self.cache / (hashlib.sha256(key.encode()).hexdigest() + '.json')
        if path.is_file():
            return json.loads(path.read_text())
        if self.offline:
            raise Refused('Cache incompleta per replay offline; nessuna richiesta eseguita')
        value = get()
        path.write_text(json.dumps(value, ensure_ascii=False) + '\n')
        return value

    def api(self, repo, page):
        if not re.fullmatch(r'[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+', repo):
            raise Refused('Repository GitHub non canonico')
        endpoint = f'repos/{repo}/releases?per_page=100&page={page}'
        def get():
            if self.calls >= self.budget:
                raise Refused('Budget API raggiunto: nessuna ulteriore richiesta')
            self.calls += 1
            r = subprocess.run(['gh', 'api', '--method', 'GET', endpoint], capture_output=True, timeout=90)
            if r.returncode:
                if b'403' in r.stderr or b'429' in r.stderr or b'rate limit' in r.stderr.lower():
                    raise Refused('Limite API GitHub: scansione fermata senza retry')
                return {'error': 'GitHub API non disponibile; exit ' + str(r.returncode), 'releases': []}
            if len(r.stdout) > MAX_BYTES:
                return {'error': 'Pagina API oltre8MiB', 'releases': []}
            data = json.loads(r.stdout)
            if not isinstance(data, list):
                return {'error': 'Risposta API non lista', 'releases': []}
            # Do not keep descriptions, author identities, scripts or source archive links.
            fields = ('tag_name', 'draft', 'prerelease', 'html_url', 'published_at', 'created_at')
            reduced = [{**{k: x.get(k) for k in fields}, 'assets': [{k: a.get(k) for k in ('name', 'browser_download_url', 'size', 'digest')} for a in x.get('assets', [])]} for x in data]
            return {'releases': reduced, 'error': ''}
        return self.cached('github:' + endpoint, get)

    def page(self, url, hosts):
        def get():
            current = url
            for _ in range(5):
                if not secure_url(current) or urllib.parse.urlsplit(current).hostname not in hosts:
                    return {'error': 'Redirect fuori host ufficiali revisionati', 'links': []}
                try:
                    opener = urllib.request.build_opener(NoRedirect())
                    req = urllib.request.Request(current, headers={'User-Agent': 'ShiftAnything-Mac-Pair-Census/0.26'})
                    with opener.open(req, timeout=25) as response:
                        if 'text/html' not in response.headers.get('Content-Type', ''):
                            return {'error': 'Non HTML: nessun binario scaricato', 'links': []}
                        body = response.read(MAX_BYTES + 1)
                        if len(body) > MAX_BYTES:
                            return {'error': 'Pagina oltre8MiB', 'links': []}
                    parser = Links()
                    parser.feed(body.decode('utf-8', 'replace'))
                    links = [urllib.parse.urljoin(current, x) for x in parser.links]
                    return {'error': '', 'resolved': current, 'links': list(dict.fromkeys(x for x in links if secure_url(x) and urllib.parse.urlsplit(x).hostname in hosts))}
                except urllib.error.HTTPError as error:
                    if error.code in (301, 302, 303, 307, 308) and error.headers.get('Location'):
                        current = urllib.parse.urljoin(current, error.headers['Location'])
                        continue
                    return {'error': 'HTTP ' + str(error.code), 'links': []}
                except (OSError, ValueError):
                    return {'error': 'Pagina non leggibile', 'links': []}
            return {'error': 'Troppi redirect', 'links': []}
        return self.cached('page:' + url + ':' + ','.join(sorted(hosts)), get)


def scan(row, reader, max_pages=3, web_budget=8):
    packages, inspections, errors = [], [], []
    bounded = False
    repo = row['repo']
    if repo.startswith('https://github.com/'):
        repo = repo.removeprefix('https://github.com/').rstrip('/')
        for page in range(1, max_pages + 1):
            response = reader.api(repo, page)
            inspections.append(f'https://api.github.com/repos/{repo}/releases?per_page=100&page={page}')
            if response['error']:
                errors.append(response['error'])
                break
            releases = response['releases']
            packages.extend(github_packages(repo, releases, row.get('id')))
            if select_pair(packages) or len(releases) < 100:
                break
            bounded = page == max_pages
    if not select_pair(packages):
        seeds = list(dict.fromkeys(u for u in [row.get('website', '')] + row['sources'] if secure_url(u) and 'github.com' != urllib.parse.urlsplit(u).hostname))
        # Only publisher hosts and exact delegated artifact hosts already in the census.
        hosts = {urllib.parse.urlsplit(u).hostname for u in seeds + row.get('arm_asset_evidence', []) if secure_url(u)}
        hosts |= {'www.' + h for h in list(hosts) if not h.startswith('www.')}
        queue, seen = list(seeds), set()
        while queue and len(seen) < web_budget:
            url = queue.pop(0)
            if url in seen or not secure_url(url):
                continue
            seen.add(url)
            inspections.append(url)
            response = reader.page(url, hosts)
            if response['error']:
                errors.append(url + ': ' + response['error'])
                continue
            for link in response['links']:
                if not secure_url(link) or urllib.parse.urlsplit(link).hostname not in hosts:
                    continue
                name = urllib.parse.unquote(urllib.parse.urlsplit(link).path.rsplit('/', 1)[-1])
                candidate = package(link, name, name, source=response.get('resolved', url))
                if candidate:
                    packages.append(candidate)
                elif not re.search(r'\.(?:zip|dmg|pkg|exe|gz|bz2|xz|zst|msi|deb|rpm|tar|pdf)(?:$|\?)', link, re.I) and re.search(r'archive|previous|older|stable|releases|download|macos|/mac/', link, re.I):
                    if not re.search(r'/blob/|/tree/|/commit/|/src/|/source/', link):
                        queue.append(link)
        bounded = bounded or bool(queue)
    pair = select_pair(packages)
    return {**row, 'first_filter_group': first_group(row), 'pair': pair, 'stable_package_versions_found': sorted({x['version'] for x in packages}),
            'inspected_sources': inspections, 'lookup_errors': errors, 'search_bounded': bounded,
            'status': 'coppia candidata; filtro Air ancora obbligatorio' if pair else 'nessuna coppia individuata entro le fonti e il budget indicati'}


def write_report(rows, out, *, complete, api_calls):
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    groups = {g: sum(r['first_filter_group'] == g for r in rows) for g in GROUPS}
    pair_groups = {g: sum(bool(r['pair']) and r['first_filter_group'] == g for r in rows) for g in GROUPS}
    document = {'at_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'complete': complete, 'cards_scanned': len(rows),
                'candidate_pairs': sum(bool(r['pair']) for r in rows), 'qualified_apps': 0, 'first_filter_groups': groups,
                'pairs_by_first_filter_group': pair_groups, 'github_api_calls_this_run': api_calls,
                'scope': 'Solo metadati/fonti ufficiali; nessun binario scaricato/aperto. Coppia non significa installabile o qualificata; architettura dichiarata nel nome. Le versioni non trovate non sono dichiarate inesistenti. Firme/TCC/sandbox richiedono comunque nuovo filtro Air.', 'rows': rows}
    (out / 'coppie.json').write_text(json.dumps(document, ensure_ascii=False, indent=2) + '\n')
    lines = ['# Coppie Mac: risultato dello script', '',
             f"Stato: {'completo' if complete else 'PARZIALE'}, {len(rows)}/142 schede elaborate; {document['candidate_pairs']} coppie candidate, 0 app qualificate.", '',
             '| Primo filtro | Schede | Coppie candidate |', '| --- | ---: | ---: |']
    for group in GROUPS:
        lines.append(f'| {group} | {groups[group]} | {pair_groups[group]} |')
    lines.extend(['', 'I gruppi descrivono il primo filtro già documentato. Coppia candidata non significa installabile: filtro Air ancora obbligatorio per entrambe le versioni. Byte/SHA vuoti nel TSV significano non pubblicati, non verifica riuscita.', '',
                  '[Tabella di tutte le 142 schede](coppie.tsv) · [Dati e fonti per scheda](coppie.json)', '', 'Coppie candidate:'])
    for group in GROUPS:
        picked = [r for r in rows if r['first_filter_group'] == group and r['pair']]
        for r in picked:
            old, new = r['pair']
            lines.append(f"- **{r['id']}**, {old['version']}→{new['version']}, gruppo {group}: {r['current_obstacle']}")
    (out / 'coppie.md').write_text('\n'.join(lines) + '\n')
    with (out / 'coppie.tsv').open('w', newline='') as f:
        writer = csv.writer(f, delimiter='\t', lineterminator='\n')
        writer.writerow(['id', 'gruppo primo filtro', 'motivo primo filtro', 'versione precedente', 'versione corrente', 'byte precedente', 'byte corrente', 'sha256 precedente', 'sha256 corrente', 'url precedente', 'url corrente', 'esito ricerca', 'errori ricerca'])
        for r in rows:
            old, new = r['pair'] if r['pair'] else ({}, {})
            writer.writerow([r['id'], r['first_filter_group'], r['current_obstacle'], old.get('version', ''), new.get('version', ''), old.get('bytes') or '', new.get('bytes') or '', old.get('sha256') or '', new.get('sha256') or '', old.get('url', ''), new.get('url', ''), r['status'], ' | '.join(r['lookup_errors'])])
    return document


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--input', type=Path, default=DEFAULT_INPUT)
    parser.add_argument('--out', type=Path, required=True)
    parser.add_argument('--cache', type=Path, required=True)
    parser.add_argument('--api-budget', type=int, default=400, choices=range(1, 501), metavar='1..500')
    parser.add_argument('--offline', action='store_true', help='Ricalcola solo dalla cache; cache mancante è STOP, mai richiesta nuova')
    args = parser.parse_args(argv)
    rows = json.loads(args.input.read_text())['cards']
    if len(rows) != 142 or len({r['id'] for r in rows}) != 142:
        raise Refused('Input diverso dalle142schede uniche assegnate')
    verified = json.loads((ROOT / 'apps/shiftanything-tauri-proof/verified-platforms.json').read_text())['macos']['arm64']
    if any(r['id'] in verified for r in rows):
        raise Refused('Input contiene app già verificate su Mac')
    reader, results = Reader(args.cache, args.api_budget, offline=args.offline), []
    try:
        for row in rows:
            results.append(scan(row, reader))
            write_report(results, args.out, complete=False, api_calls=reader.calls)
            print(f"{len(results)}/142 {row['id']}: {'COPPIA' if results[-1]['pair'] else 'nessuna coppia individuata'}", flush=True)
    except Refused:
        write_report(results, args.out, complete=False, api_calls=reader.calls)
        raise
    report = write_report(results, args.out, complete=True, api_calls=reader.calls)
    print(json.dumps({k: v for k, v in report.items() if k != 'rows'}, ensure_ascii=False, indent=2))
    return 0


if __name__ == '__main__':
    try:
        sys.exit(main())
    except Refused as error:
        print('STOP ' + str(error), file=sys.stderr)
        sys.exit(2)
