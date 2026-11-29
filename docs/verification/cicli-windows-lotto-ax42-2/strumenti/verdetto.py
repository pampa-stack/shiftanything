"""Legge i cycle.log di apps-ax42.json e dice, per ogni app, se il ciclo è passato per davvero: nessun errore, i tre passi PASS, le due righe
VERIFIED con byte e SHA-256 uguali alla ricevuta della VM, il file sintetico intatto, l'eseguibile e le voci di disinstallazione assenti, nessun
processo rimasto, due aperture con una finestra e le due catture. Una cartella rimasta è ammessa solo se i file rimasti sono elencati.
Il ciclo non si ferma da solo su questi controlli (solo su STEP_FAILED): il verdetto si legge qui, dopo.  python3 verdetto.py [cartella-del-lotto]"""
import json, os, re, sys
lotto = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
apps = json.load(open(os.path.join(lotto, 'strumenti', 'apps-ax42.json')))
bad = 0
for a in apps:
    d = os.path.join(lotto, a['id']); problemi = []
    try: t = open(os.path.join(d, 'cycle.log'), encoding='utf-8').read()
    except OSError: print(f"{a['id']}: MANCA cycle.log"); bad += 1; continue
    if re.search(r'^(ERROR:|STEP_FAILED|CYCLE_STOPPED|TIMEOUT)', t, re.M): problemi.append('errore nel log')
    for passo in ('install', 'update', 'uninstall', 'launch'):
        if not re.search(rf'^PASS {passo} ', t, re.M): problemi.append(f'manca PASS {passo}')
    if len(re.findall(r'^PASS launch ', t, re.M)) != 2: problemi.append('le aperture non sono due')
    v = re.findall(r'^VERIFIED (\S+) \S+ bytes=(\d+) sha256=([0-9a-f]{64})$', t, re.M)
    if len(v) != 2: problemi.append('servono due righe VERIFIED')
    if 'MARKER_PRESERVED' not in t or 'MARKER_CHANGED' in t: problemi.append('file sintetico non intatto')
    if not re.search(r'^EXE_PRESENT .* = False$', t, re.M) or re.search(r'^EXE_PRESENT .* = True$', t, re.M): problemi.append('eseguibile ancora presente')
    if '\nUNINSTALL_ENTRIES_LEFT=0' not in t: problemi.append('voci di disinstallazione rimaste')
    if '\nPROCESSES_LEFT=0' not in t: problemi.append('processi rimasti')
    if len(re.findall(r'^WINDOW \d+ \d+ \d+ \d+ ', t, re.M)) != 2 or 'NO_WINDOW' in t: problemi.append('serve una finestra in ogni apertura')
    left = re.search(r'^FOLDER_LEFT .* = True$', t, re.M)
    if left and not re.search(r'^LEFT_FILE ', t, re.M): problemi.append('cartella rimasta senza elenco dei file')
    for n in ('open-old.png', 'open-new.png'):
        if not os.path.exists(os.path.join(d, n)): problemi.append(f'manca {n}')
    # ricevuta della VM: gli SHA-256 delle due righe VERIFIED devono stare in hashes-computed.tsv
    tsv = open(os.path.join(lotto, 'hashes-computed.tsv'), encoding='utf-8').read()
    for nome, byte, sha in v:
        if f'{nome}\t{byte}\t{sha}' not in tsv: problemi.append(f'{nome}: byte o SHA-256 diversi da quelli misurati sull\'AX42')
    note = ' (cartella rimasta, file elencati)' if left else ''
    print(f"{a['id']}: {'PASS' if not problemi else 'FAIL: ' + '; '.join(problemi)}{note}")
    bad += bool(problemi)
print(f"{len(apps) - bad} su {len(apps)} cicli passati")
sys.exit(1 if bad else 0)
