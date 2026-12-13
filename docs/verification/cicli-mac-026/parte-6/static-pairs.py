#!/usr/bin/env python3
"""Assigned Air only: inspect both official packages for each candidate, never open apps."""
import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import sys
import time

REPO = Path(__file__).resolve().parents[4]


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def published_receipt(result, package):
    """Native metadata alone cannot override a mismatched publisher receipt."""
    problems = []
    for key in ('bytes', 'sha256'):
        expected = package.get(key)
        if expected is not None and result.get(key) != expected:
            problems.append(key)
    result['published_receipt'] = {key: package.get(key) for key in ('bytes', 'sha256')}
    if problems:
        result['static_pass'] = False
        result['stop'] = (result.get('stop', '') + '; ' if result.get('stop') else '') + 'ricevuta pubblicata diversa o non misurata: ' + ', '.join(problems)
    elif result.get('app_id') == 'gui-for-singbox' and package.get('sha256'):
        # Both bundles report 1.0.0. The verified archive identifies the release (#451).
        result['tested_version'] = package['version']
        result['tested_version_source'] = package['tag']
    return result


def tasks(document, *, app=None):
    assert document['complete'] and document['cards_scanned'] == 142
    rows = [r for r in document['rows'] if r['pair']]
    assert len(rows) == document['candidate_pairs'] == 64
    order = {'firma': 0, 'altro': 1, 'TCC': 2, 'sandbox': 3, 'installatore': 4}
    for row in sorted(rows, key=lambda r: order[r['first_filter_group']]):
        if app is not None and row['id'] != app:
            continue
        assert len(row['pair']) == 2
        for index, package in enumerate(row['pair']):
            yield row, index, package


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--app', help='repeat both releases for one app in a separate receipt directory')
    args = parser.parse_args()
    if args.app is not None and not re.fullmatch(r'[a-z0-9-]+', args.app):
        parser.error('invalid app id')
    proof = REPO / '.prova/proof'
    assert REPO.name == 'shift-025' and os.uname().machine == 'arm64'
    assert (proof / '.shift-owned').is_file() and (proof / '.air-authorized').is_file()
    document = json.loads((REPO / 'docs/verification/cicli-mac-026/parte-6/coppie.json').read_text())
    scheduled = list(tasks(document, app=args.app))
    if not scheduled:
        parser.error('no matching candidate pair')
    total = len(scheduled)
    root = REPO / '.prova/parte-6' / ('static' if args.app is None else 'static-' + args.app)
    assert not root.is_symlink() and root.resolve() == root
    with (REPO / '.prova/parte-6/cleanup-paths.txt').open('a') as plan:
        plan.write(str(root) + '\n')
    root.mkdir(mode=0o700, exist_ok=True)
    source = REPO / 'docs/verification/mac-ssh-keychain-280/permission-keys.sh'
    destination = root / 'permission-keys.sh'
    assert not destination.is_symlink()
    if destination.exists():
        assert destination.read_bytes() == source.read_bytes()
    else:
        destination.write_bytes(source.read_bytes())
    helper = load('static_air', REPO / 'docs/verification/cicli-mac-026/parte-4/static-air.py')
    observer = load('observer', proof / 'preliminary-open.py')
    observer.system_windows(proof)
    results = []
    for row, index, package in scheduled:
        assert not any(proof.glob('profile-*')), 'STOP profilo privato attivo'
        assert shutil.disk_usage(root).free > 9 * 1024**3, 'STOP meno di 9 GiB liberi'
        observer.system_windows(proof)
        key = row['id'] + ('-previous' if index == 0 else '-current')
        receipt = root / (key + '.json')
        assert not receipt.is_symlink()
        if receipt.exists():
            result = json.loads(receipt.read_text())
            assert result['official_package'] == package, 'STOP cache pacchetto diverso'
        else:
            print('START', key, package['name'], flush=True)
            item = {'id': key, 'url': package['url'], 'filename': package['name'], 'download_timeout': 300}
            result = helper.inspect(root, item, allow_qt=True)
            result.update(app_id=row['id'], pair_index=index, first_filter_group=row['first_filter_group'], official_package=package)
            published_receipt(result, package)
            with (REPO / '.prova/parte-6/cleanup-paths.txt').open('a') as plan:
                plan.write(str(receipt) + '\n')
            receipt.write_text(json.dumps(result, indent=2, ensure_ascii=False) + '\n')
        observer.system_windows(proof)
        results.append(result)
        passed = sum(bool(r.get('static_pass')) for r in results)
        print(f"{len(results)}/{total} {key}: " + ('STATIC PASS' if result.get('static_pass') else result['stop']) + f'; pacchetti PASS {passed}', flush=True)
        (root / 'summary.json').write_text(json.dumps({'at_utc': time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()), 'complete': len(results) == total, 'packages': results}, ensure_ascii=False, indent=2) + '\n')
    print(f'COMPLETE: {total} pacchetti ispezionati; nessuna app aperta', flush=True)
    return 0


if __name__ == '__main__':
    sys.exit(main())
