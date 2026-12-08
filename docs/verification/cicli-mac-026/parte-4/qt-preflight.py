#!/usr/bin/env python3
"""Static packages only; MAIN explicitly admitted these Qt apps under method A."""
import importlib.util
import json
import os
from pathlib import Path
import sys

APPROVED = {'frescobaldi', 'scribus', 'kid3', 'mesh-lab', 'jasp', 'glaxnimate', 'librepcb', 'labplot'}
root = Path.cwd().resolve()
assert os.uname().machine == 'arm64' and root.name == 'parte-4' and root.parent.name == '.prova'
assert (root / '.shift-owned').is_file() and (root / '.air-authorized').is_file()
spec = importlib.util.spec_from_file_location('static_air', root / 'static-air.py')
static = importlib.util.module_from_spec(spec)
spec.loader.exec_module(static)
output = root / 'out-qt'
output.mkdir(exist_ok=True)
for item in json.loads(Path(sys.argv[1]).read_text()):
    assert item['app_id'] in APPROVED
    target = output / (item['id'] + '.json')
    assert not target.exists(), 'Refuse to replace an earlier receipt'
    result = static.inspect(root, item, allow_qt=True)
    target.write_text(json.dumps(result, indent=2) + '\n')
    print(item['id'], 'STATIC PASS' if result.get('static_pass') else result['stop'], flush=True)
