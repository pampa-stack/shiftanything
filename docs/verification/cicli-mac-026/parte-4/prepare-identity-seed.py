#!/usr/bin/env python3
"""Seed metadata only, from both previously reviewed notarized receipts."""
import json
import os
from pathlib import Path
import re
import sys

from identity_entry_guard import reviewed_identifiers


def main(argv):
    root = Path(argv[0])
    app_id = argv[1]
    if (not root.is_absolute() or root.is_symlink() or root.resolve() != root
            or root.stat().st_uid != os.getuid() or not (root / '.shift-owned').is_file()
            or not re.fullmatch(r'[a-z0-9-]+', app_id)):
        raise RuntimeError('STOP identity seed outside owned proof')
    source = root / 'prepared-recipes.json'
    if source.is_symlink() or source.stat().st_size > 1024 * 1024:
        raise RuntimeError('STOP invalid reviewed recipe metadata')
    recipes = json.loads(source.read_text())['recipes']
    matching = [recipe for recipe in recipes if recipe['id'] == app_id]
    if len(matching) != 1:
        raise RuntimeError('STOP missing or duplicate reviewed identity recipe')
    identifiers = reviewed_identifiers(matching[0])
    target = root / ('app-identities-' + app_id + '.json')
    if target.is_symlink() or (target.exists() and (not target.is_file() or target.stat().st_uid != os.getuid())):
        raise RuntimeError('STOP unsafe identity seed target')
    value = json.dumps({'app_id': app_id, 'identifiers': sorted(identifiers)}, indent=2) + '\n'
    if target.exists() and target.read_text() != value:
        raise RuntimeError('STOP existing identity seed differs from reviewed receipts')
    if not target.exists():
        with target.open('x') as stream:
            stream.write(value)
    print('PASS identity seed before profile', app_id, json.dumps(sorted(identifiers)), flush=True)


if __name__ == '__main__':
    main(sys.argv[1:])
