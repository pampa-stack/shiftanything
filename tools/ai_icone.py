#!/usr/bin/env python3
"""Local AI icons (#272): explicit acquisition, offline normalization and verification.

Only repository-page image metadata is inspected, never source files. Each page
and each selected image is requested once, with a pause and a persistent cache;
there are no API calls, retries or polling. Do not rerun acquisition to retry
failures. Existing records are reused. Pillow is needed only for normalization.
Owner avatars are pinned by hash (#338): a fresh acquisition that downloads an
avatar differing from the registered one keeps the registered icon and reports
the id until --accept-avatar-change is given.
Reviewed owner portraits are excluded by the manifest even with that option.
"""
import argparse
from datetime import datetime, timezone
import hashlib
from html import unescape
from html.parser import HTMLParser
from io import BytesIO
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import time
from urllib.parse import quote, unquote, urlparse
from urllib.request import Request, urlopen
from urllib.error import HTTPError, URLError

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / 'assets/ai-icons'
MANIFEST = ASSETS / 'SOURCES.json'
FRONTEND = ROOT / 'apps/shiftanything-tauri-proof/frontend'
SIZE = 64
LIMIT = 4 * 1024 * 1024
AVATAR_EXCLUDED_REASON = 'Owner avatar excluded after portrait review (#338); no usable repository logo.'


def digest(data):
    return hashlib.sha256(data).hexdigest()


class Images(HTMLParser):
    def __init__(self):
        super().__init__()
        self.images = []

    def handle_starttag(self, tag, attrs):
        if tag == 'img':
            self.images.append(dict(attrs))


def page_metadata(page, repo):
    """Return only a commit and a README/tree logo URL belonging to this repo."""
    commits = re.findall(r'"currentOid":"([0-9a-f]{40})"', page)
    if not commits:
        return None, None
    commit = commits[0]
    readmes = []
    paths = []

    def visit(value):
        if isinstance(value, dict):
            if isinstance(value.get('richText'), str):
                readmes.append(value['richText'])
            if value.get('contentType') == 'file' and isinstance(value.get('path'), str):
                paths.append(value['path'])
            for key, child in value.items():
                if key != 'richText':
                    visit(child)
        elif isinstance(value, list):
            for child in value:
                visit(child)

    for script in re.findall(r'<script[^>]*type="application/json"[^>]*>(.*?)</script>', page, re.S):
        try:
            visit(json.loads(script))
        except ValueError:
            continue
    owner_repo = urlparse(repo).path.strip('/')
    for readme in readmes:
        parser = Images()
        parser.feed(readme)
        for image in parser.images:
            url = unescape(image.get('data-canonical-src') or image.get('src', ''))
            identity = image.get('alt', '') + ' ' + url
            if re.search(r'sponsor|badge|partner|donat|powered.by|shields\.io', identity, re.I):
                continue
            if not re.search(r'logo|(?:^|[/_. -])icon(?:[/_. -]|$)', identity, re.I):
                continue
            parsed = urlparse(url)
            path = unquote(parsed.path).strip('/')
            if parsed.hostname == 'raw.githubusercontent.com' and path.lower().startswith(owner_repo.lower() + '/'):
                parts = path.split('/', 3)
                if len(parts) == 4:
                    tail = parts[3]
                    if parts[2] == 'refs' and tail.startswith('heads/'):
                        tail = tail.split('/', 2)[-1]
                    return commit, f'https://raw.githubusercontent.com/{owner_repo}/{commit}/{quote(tail, safe="/")}'
            if parsed.hostname == 'github.com' and path.lower().startswith(owner_repo.lower() + '/'):
                parts = path.split('/', 4)
                if len(parts) == 5 and parts[2] in ('raw', 'blob'):
                    # Modern GitHub raw URLs can include refs/heads/<branch>.
                    tail = parts[4]
                    if parts[3] == 'refs' and tail.startswith('heads/'):
                        tail = tail.split('/', 2)[-1]
                    return commit, f'https://raw.githubusercontent.com/{owner_repo}/{commit}/{quote(tail, safe="/")}'
    for path in paths:
        if re.fullmatch(r'(?:logo|icon)(?:[-_.][\w-]+)?\.(?:png|webp|jpg|svg)', path, re.I):
            return commit, f'https://raw.githubusercontent.com/{owner_repo}/{commit}/{quote(path, safe="/")}'
    return commit, None


def request_once(url, pause):
    time.sleep(pause)
    try:
        req = Request(url, headers={'User-Agent': 'ShiftAnything-icons/272', 'Accept': '*/*'})
        with urlopen(req, timeout=12) as response:
            data = response.read(LIMIT + 1)
            if len(data) > LIMIT:
                return None, 'exceeds 4 MiB'
            return data, None
    except HTTPError as error:
        if error.code in (429, 403):
            raise RuntimeError(f'Acquisition stopped on HTTP {error.code}: {url}') from error
        return None, f'HTTP {error.code}'
    except (URLError, TimeoutError, OSError) as error:
        return None, type(error).__name__


def normalize(data, cache=None):
    from PIL import Image
    if b'<svg' in data[:4096]:
        # No external resources, scripts or entities in SVG conversion.
        text = data.decode('utf-8')
        if re.search(r'<!ENTITY|<!DOCTYPE|<script|(?:href|url)\s*[=(]\s*["\']?(?!#)', text, re.I):
            raise ValueError('SVG with external resources or declarations')
        # File input: the convert SVG delegate cannot find its temporary file
        # when the image arrives on stdin (#338); limits, timeout and TMPDIR stay.
        directory = str((cache or ASSETS).resolve())
        fd, svg_path = tempfile.mkstemp(dir=directory, prefix='icona-', suffix='.svg')
        try:
            with os.fdopen(fd, 'wb') as svg_file:
                svg_file.write(data)
            environment = dict(os.environ, TMPDIR=directory)
            result = subprocess.run(['convert', '-limit', 'memory', '256MiB', '-limit', 'map', '256MiB',
                                     '-limit', 'area', '16MP', '-limit', 'disk', '256MB',
                                     '-background', 'none', f'svg:{svg_path}', '-resize', '64x64', 'png:-'],
                                    capture_output=True, timeout=15, check=True, env=environment)
            data = result.stdout
        finally:
            os.unlink(svg_path)
    with Image.open(BytesIO(data)) as original:
        if original.width * original.height > 16_000_000:
            raise ValueError('image pixel budget exceeded')
        image = original.convert('RGBA')
        image.thumbnail((SIZE, SIZE), Image.Resampling.LANCZOS)
        canvas = Image.new('RGBA', (SIZE, SIZE))
        canvas.alpha_composite(image, ((SIZE - image.width) // 2, (SIZE - image.height) // 2))
        out = BytesIO()
        canvas.save(out, 'PNG', optimize=True)
        return out.getvalue()


# Our own five-by-seven letter forms: no font files or third-party artwork.
GLYPHS = dict(zip('ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789', '''
01110/10001/10001/11111/10001/10001/10001
11110/10001/10001/11110/10001/10001/11110
01111/10000/10000/10000/10000/10000/01111
11110/10001/10001/10001/10001/10001/11110
11111/10000/10000/11110/10000/10000/11111
11111/10000/10000/11110/10000/10000/10000
01111/10000/10000/10111/10001/10001/01111
10001/10001/10001/11111/10001/10001/10001
11111/00100/00100/00100/00100/00100/11111
00111/00010/00010/00010/10010/10010/01100
10001/10010/10100/11000/10100/10010/10001
10000/10000/10000/10000/10000/10000/11111
10001/11011/10101/10101/10001/10001/10001
10001/11001/10101/10011/10001/10001/10001
01110/10001/10001/10001/10001/10001/01110
11110/10001/10001/11110/10000/10000/10000
01110/10001/10001/10001/10101/10010/01101
11110/10001/10001/11110/10100/10010/10001
01111/10000/10000/01110/00001/00001/11110
11111/00100/00100/00100/00100/00100/00100
10001/10001/10001/10001/10001/10001/01110
10001/10001/10001/10001/10001/01010/00100
10001/10001/10001/10101/10101/11011/10001
10001/10001/01010/00100/01010/10001/10001
10001/10001/01010/00100/00100/00100/00100
11111/00001/00010/00100/01000/10000/11111
01110/10001/10011/10101/11001/10001/01110
00100/01100/00100/00100/00100/00100/01110
01110/10001/00001/00010/00100/01000/11111
11110/00001/00001/01110/00001/00001/11110
00010/00110/01010/10010/11111/00010/00010
11111/10000/10000/11110/00001/00001/11110
01110/10000/10000/11110/10001/10001/01110
11111/00001/00010/00100/01000/01000/01000
01110/10001/10001/01110/10001/10001/01110
01110/10001/10001/01111/00001/00001/01110
'''.strip().splitlines()))


def initials(name):
    from PIL import Image, ImageDraw
    image = Image.new('RGB', (SIZE, SIZE), '#1c2027')
    draw = ImageDraw.Draw(image)
    letters = (re.sub('[^A-Z0-9]', '', name.upper()) + 'AI')[:2]
    for offset, letter in enumerate(letters):
        for y, row in enumerate(GLYPHS[letter].split('/')):
            for x, pixel in enumerate(row):
                if pixel == '1':
                    left, top = 10 + offset * 24 + x * 4, 18 + y * 4
                    draw.rectangle((left, top, left + 3, top + 3), fill='#e2e6ed')
    out = BytesIO()
    image.save(out, 'PNG', optimize=True)
    return out.getvalue()


def acquire(cache, pause, accept_avatar_change=False):
    """Download icons for entries missing a cache record; return changed avatar ids.

    Owner avatars are not pinned to a version upstream (#338), so a fresh
    acquisition compares the downloaded avatar hash with the registered one in
    SOURCES.json. When they differ, the id is returned and the registered icon
    is left in place until the change is accepted with ``accept_avatar_change``;
    the cache record is not stored, so the next run checks the avatar again.
    When no download succeeds, the registered logo or eligible avatar is kept
    instead of degrading to initials. SOURCES.json is replaced atomically at the
    end, so an interrupted run leaves the baseline and exclusions readable.
    """
    cache.mkdir(parents=True, exist_ok=True)
    ASSETS.mkdir(parents=True, exist_ok=True)
    entries = json.loads((ROOT / 'crates/core/ai.json').read_text())['entries']
    try:
        manifest = json.loads(MANIFEST.read_text())
    except FileNotFoundError:
        manifest = {'icons': []}
    registered = {record['id']: record for record in manifest['icons']}
    exclusions = manifest.get('owner_avatar_exclusions', {})
    changed = []
    records = []
    for index, entry in enumerate(entries):
        avatar_excluded = entry['id'] in exclusions
        filename = f'{entry["id"]}.png'
        icon_file = ASSETS / filename
        record_file = cache / (entry['id'] + '.json')
        record = json.loads(record_file.read_text()) if record_file.exists() else None
        if avatar_excluded and record is not None:
            # A cache from before the review may describe an image we replaced.
            if (record['kind'] == 'owner-avatar' or not icon_file.is_file()
                    or digest(icon_file.read_bytes()) != record['sha256']):
                record = None
        if record is None:
            record = {'id': entry['id'], 'title': entry['name'], 'author': entry['author'], 'repo': entry['repo'],
                      'retrieved_at': datetime.now(timezone.utc).isoformat(), 'attempts': [],
                      'license': None, 'license_note': 'Image licence not declared; project code licence is not assumed.',
                      'use': 'Project identification only, explicitly authorized in #272.'}
            metadata_file = cache / (entry['id'] + '.metadata.json')
            if metadata_file.exists():
                metadata = json.loads(metadata_file.read_text())
            else:
                page, error = request_once(entry['repo'], pause)
                commit, logo = page_metadata(page.decode('utf-8', errors='replace'), entry['repo']) if page else (None, None)
                metadata = {'commit': commit, 'logo': logo, 'error': error}
                metadata_file.write_text(json.dumps(metadata) + '\n')
            record['attempts'].append({'url': entry['repo'], 'purpose': 'README image metadata', 'error': metadata['error']})
            record['commit'] = metadata['commit']
            logo = metadata['logo']
            record['project_license'] = entry['license']
            record['logo_discovery'] = logo or 'No repository-hosted README/root logo found in the available page.'
            data = None
            sources = [('repository-logo', logo)]
            if not avatar_excluded:
                sources.append(('owner-avatar', f'https://github.com/{entry["repo"].split("/")[3]}.png'))
            for kind, url in sources:
                if not url:
                    continue
                raw, error = request_once(url, pause)
                if raw:
                    try:
                        data = normalize(raw, cache)
                    except (ValueError, OSError, subprocess.SubprocessError) as problem:
                        error = type(problem).__name__
                record['attempts'].append({'url': url, 'purpose': kind, 'error': error})
                if data:
                    record.update(kind=kind, source=url, source_sha256=digest(raw))
                    break
            if data is None:
                data = initials(entry['name'])
                record.update(kind='generated-initials', source='tools/ai_icone.py:initials',
                              license='MIT OR Apache-2.0', license_note='Original script and letter forms by ShiftAnything contributors.',
                              fallback_reason=AVATAR_EXCLUDED_REASON if avatar_excluded else
                              'No usable repository logo or GitHub owner avatar after one attempt per source.')
            previous = registered.get(entry['id'])
            eligible_kinds = ('repository-logo',) if avatar_excluded else ('repository-logo', 'owner-avatar')
            if ('source_sha256' not in record and previous is not None
                    and previous.get('kind') in eligible_kinds):
                record['attempts'].append({'url': entry['repo'], 'purpose': 'icon review',
                                           'error': 'No usable download; kept the registered icon.'})
                record.update(kind=previous['kind'], source=previous['source'],
                              source_sha256=previous.get('source_sha256'), file=previous['file'],
                              sha256=previous['sha256'], bytes=previous['bytes'], size=previous['size'],
                              license=previous.get('license'), license_note=previous.get('license_note'))
                record.pop('fallback_reason', None)
                records.append(record)
                print(f'{index + 1}/{len(entries)} {record["id"]}: kept registered icon after download error', flush=True)
                continue
            if (record.get('kind') == 'owner-avatar' and previous is not None
                    and previous.get('kind') == 'owner-avatar'
                    and previous.get('source_sha256') != record.get('source_sha256')):
                changed.append(entry['id'])
                if not accept_avatar_change:
                    record['attempts'].append({'url': record['source'], 'purpose': 'owner-avatar review',
                                               'error': 'Avatar differs from the registered hash; kept the registered icon.'})
                    record['avatar_change_held'] = {'source': record['source'],
                                                    'source_sha256': record['source_sha256'],
                                                    'retrieved_at': record['retrieved_at']}
                    record.update(kind=previous['kind'], source=previous['source'],
                                  source_sha256=previous['source_sha256'], file=previous['file'],
                                  sha256=previous['sha256'], bytes=previous['bytes'], size=previous['size'])
                    records.append(record)
                    print(f'{index + 1}/{len(entries)} {record["id"]}: owner-avatar change held for review', flush=True)
                    continue
            icon_file.write_bytes(data)
            record.update(file=f'assets/ai-icons/{filename}', sha256=digest(data), bytes=len(data), size=[SIZE, SIZE],
                          transform='Contained, centered on transparent 64x64 canvas, optimized PNG; generated initials use opaque dark background.')
            record_file.write_text(json.dumps(record, indent=2, ensure_ascii=False) + '\n')
        records.append(record)
        print(f'{index + 1}/{len(entries)} {record["id"]}: {record["kind"]}', flush=True)
    manifest.update(format=1, total_bytes=sum(r['bytes'] for r in records), icons=records)
    with tempfile.TemporaryDirectory(dir=MANIFEST.parent, prefix='.ai-icons-') as directory:
        staged_manifest = Path(directory) / MANIFEST.name
        staged_manifest.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')
        staged_manifest.replace(MANIFEST)
    return changed


def install():
    """Copy into the frontend's bundled media tree: no request at generation/runtime."""
    import shutil
    records = json.loads(MANIFEST.read_text())['icons']
    target = FRONTEND / 'media/ai-icons'
    target.mkdir(parents=True, exist_ok=True)
    for record in records:
        shutil.copyfile(ROOT / record['file'], target / Path(record['file']).name)
    return {record['id']: f'media/ai-icons/{Path(record["file"]).name}' for record in records}


def verify():
    records = json.loads(MANIFEST.read_text())
    entries = json.loads((ROOT / 'crates/core/ai.json').read_text())['entries']
    expected = {e['id'] for e in entries}
    icons = records['icons']
    if len(icons) != len(expected) or {r['id'] for r in icons} != expected:
        raise ValueError('AI icon coverage differs from catalog')
    total = 0
    by_id = {entry['id']: entry for entry in entries}
    exclusions = records.get('owner_avatar_exclusions', {})
    for record in icons:
        entry = by_id[record['id']]
        if record['repo'] != entry['repo'] or record['file'] != f'assets/ai-icons/{entry["id"]}.png':
            raise ValueError(f'Icon belongs to a different entry: {record["id"]}')
        if not record['source'] or not record['retrieved_at'] or not record['license_note']:
            raise ValueError(f'Incomplete provenance: {record["id"]}')
        if record['kind'] not in ('repository-logo', 'owner-avatar', 'generated-initials'):
            raise ValueError(f'Unknown icon source: {record["id"]}')
        if record['kind'] == 'owner-avatar':
            if record['id'] in exclusions:
                raise ValueError(f'Excluded owner avatar: {record["id"]}')
            if record['source'] != f'https://github.com/{entry["repo"].split("/")[3]}.png':
                raise ValueError(f'Avatar belongs to a different owner: {record["id"]}')
        if record['kind'] != 'generated-initials' and not re.fullmatch('[0-9a-f]{64}', record.get('source_sha256', '')):
            raise ValueError(f'Missing original content hash: {record["id"]}')
        data = (ROOT / record['file']).read_bytes()
        if not data.startswith(b'\x89PNG\r\n\x1a\n') or data[16:24] != SIZE.to_bytes(4, 'big') * 2:
            raise ValueError(f'Invalid PNG size: {record["id"]}')
        if digest(data) != record['sha256'] or len(data) != record['bytes'] or len(data) > 32768:
            raise ValueError(f'Icon content changed without provenance: {record["id"]}')
        if record['kind'] == 'repository-logo' and not re.match(r'https://raw\.githubusercontent\.com/[^/]+/[^/]+/[0-9a-f]{40}/', record['source']):
            raise ValueError(f'Unpinned project image: {record["id"]}')
        if record['kind'] == 'generated-initials' and not record.get('fallback_reason'):
            raise ValueError(f'Undeclared fallback: {record["id"]}')
        bundled = FRONTEND / 'media/ai-icons' / Path(record['file']).name
        if bundled.read_bytes() != data:
            raise ValueError(f'Frontend image differs from source: {record["id"]}')
        total += len(data)
    if total != records['total_bytes']:
        raise ValueError('Total byte count differs from manifest')
    print(f'{len(icons)} AI icons verified; {total} bytes ({total / 1024:.1f} KiB), {total * 2} bytes including frontend copies')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('command', choices=('acquire', 'install', 'verify'))
    parser.add_argument('--cache', type=Path)
    parser.add_argument('--pause', type=float, default=0.5)
    parser.add_argument('--accept-avatar-change', action='store_true',
                        help='Replace registered owner avatars whose download differs from the registered hash (#338).')
    args = parser.parse_args()
    if args.command == 'acquire':
        if args.cache is None or not args.cache.resolve().is_relative_to(ROOT):
            parser.error('--cache must be inside this worktree')
        if args.pause < 0.5:
            parser.error('--pause must be at least 0.5 seconds')
        changed = acquire(args.cache, args.pause, args.accept_avatar_change)
        if changed:
            outcome = 'avatar updated' if args.accept_avatar_change else 'avatar change held for review'
            print(f'{len(changed)} {outcome}: {", ".join(changed)}')
    elif args.command == 'install':
        install()
    else:
        verify()


if __name__ == '__main__':
    main()
