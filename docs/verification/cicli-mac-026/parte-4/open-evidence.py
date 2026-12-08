"""Read-only evidence for exactly the private app PID; never clicks or captures images."""
import re
import subprocess


def evidence(root, pid, run=subprocess.run):
    if not re.fullmatch(r'[1-9][0-9]*', pid):
        raise RuntimeError('STOP invalid private PID')
    def probe(name):
        result = run([str(root / name), pid, 'tree'] if name == 'ax' else [str(root / name), pid],
                     capture_output=True, text=True, timeout=20)
        state = result.stdout + result.stderr
        if result.returncode == 77:
            raise RuntimeError('STOP AX observer unavailable; no permission requested')
        return result.returncode, state
    status, state = probe('ax')
    if status == 0 and 'AXWindow' in state:
        return 'AX window', state
    if status != 1 or 'NO WINDOWS' not in state or 'trusted=true' not in state:
        raise RuntimeError('STOP app AX failed: ' + state[-1400:])
    ax_status, roles = probe('ax-roles')
    if ax_status == 0 and 'AXWindow' in roles:
        return 'AX roles', state + roles
    menu_only = ax_status == 0 and 'AXMenuBar' in roles
    no_roles = ax_status == 1 and 'NO WINDOW OR MENU BAR' in roles
    if not (menu_only or no_roles):
        raise RuntimeError('STOP app AX roles failed: ' + roles[-1400:])
    cg_status, windows = probe('window-info')
    if cg_status == 0 and any(line.startswith('CGWINDOW pid=' + pid + ' ') for line in windows.splitlines()):
        return 'CG onscreen window', state + roles + windows
    raise RuntimeError('STOP no AX or onscreen private window: ' + (state + roles + windows)[-1400:])
