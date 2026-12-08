"""Read only the tested app's TCC log evidence; no database or permission writes."""
import datetime
import json
from pathlib import Path
import re
import subprocess


MESSAGE = re.compile(r'msgID=([0-9.]+),')
BUNDLE = re.compile(r'[a-z0-9-]+(?:\.[a-z0-9_-]+){2,}', re.I)


# Exact path components, relative to the login home; descendants inherit their owner.
# Full-disk/app-data grants can cover any protected app folder. Unknown grants fail closed.
SERVICE_FOLDERS = {
    'kTCCServiceAddressBook': ('Library/Application Support/AddressBook', 'Library/Containers/com.apple.AddressBook',
                              'Library/Group Containers/group.com.apple.contacts'),
    'kTCCServiceCalendar': ('Library/Calendars', 'Library/Containers/com.apple.iCal', 'Library/Group Containers/group.com.apple.calendar'),
    'kTCCServiceReminders': ('Library/Reminders', 'Library/Containers/com.apple.reminders', 'Library/Group Containers/group.com.apple.reminders'),
    'kTCCServicePhotos': ('Library/Photos', 'Library/Containers/com.apple.Photos', 'Library/Group Containers/group.com.apple.Photos'),
    'kTCCServicePhotosAdd': ('Library/Photos', 'Library/Containers/com.apple.Photos', 'Library/Group Containers/group.com.apple.Photos'),
    'kTCCServiceSystemPolicyAllFiles': ('*',),
    'kTCCServiceSystemPolicyAppData': ('*',),
    'kTCCServiceAccessibility': ('*',),
    'kTCCServiceAppleEvents': ('*',),
    'kTCCServiceFileProviderDomain': ('Library/Application Support/CloudDocs', 'Library/CloudStorage'),
    'kTCCServiceLiverpool': ('Library/Application Support/CloudDocs', 'Library/CloudStorage'),
    'kTCCServiceSystemPolicyDocumentsFolder': ('Documents',),
    'kTCCServiceSystemPolicyDesktopFolder': ('Desktop',),
    'kTCCServiceSystemPolicyDownloadsFolder': ('Downloads',),
}
# Apple-managed stores without a separate app grant of their own; the broad grants above still block.
APPLE_MANAGED_FOLDERS = (
    'Library/Application Support/com.apple.sharedfilelist',
    'Library/Group Containers/group.com.apple.loginwindow.persistent-apps',
    'Library/Application Support/CloudDocs', 'Library/CloudStorage',
    'Library/Mail', 'Library/Containers/com.apple.mail', 'Library/Group Containers/group.com.apple.mail',
    'Library/Messages', 'Library/Containers/com.apple.iChat', 'Library/Group Containers/group.com.apple.messages',
    'Library/Safari', 'Library/Containers/com.apple.Safari', 'Library/Group Containers/group.com.apple.Safari',
)


def opaque_notice_allowed(evidence, directory, login_home):
    if not evidence['complete'] or evidence['prompted']:
        return False
    try:
        relative = str(Path(directory).relative_to(login_home))
    except ValueError:
        return False
    def inside(folder):
        return relative == folder or relative.startswith(folder + '/')
    grants = {service for row in evidence['requests'] if set(row['authValues']) & {2, 3} for service in row['services']}
    if any(service not in SERVICE_FOLDERS or '*' in SERVICE_FOLDERS[service] for service in grants):
        return False
    if any(inside(folder) for service in grants for folder in SERVICE_FOLDERS[service]):
        return False
    known = any(inside(folder) for folders in SERVICE_FOLDERS.values() for folder in folders if folder != '*')
    known = known or any(inside(folder) for folder in APPLE_MANAGED_FOLDERS)
    return known or not grants


def permission_evidence(lines, identifiers, expected_requests=None, application_root=None, process_ids=()):
    """Examine every TCC request, including subject-only and path/PID identities."""
    identifiers = {value.casefold() for value in identifiers}
    process_ids = set(process_ids)
    root = str(application_root).rstrip('/') + '/' if application_root is not None else None

    def actor(text):
        identity = re.search(r'(?:subject|identifier)=([^,}]+)', text)
        path = re.search(r'(?:binary_path|path)=([^,}]+)', text)
        pid = re.search(r'(?<![a-z_])pid=(\d+)', text)
        return (identity.group(1).strip().casefold() if identity else '',
                path.group(1).strip() if path else '', int(pid.group(1)) if pid else None)

    def named(value):
        identity, path, _pid = value
        return identity in identifiers or bool(root and any(item.casefold().startswith(root.casefold()) for item in (identity, path)))

    def belongs(value):
        return named(value) or value[2] in process_ids

    requests = {}
    for line in lines.splitlines():
        match = MESSAGE.search(line)
        if not match or ('AUTHREQ_' not in line and 'PROMPT' not in line.upper()):
            continue
        record = requests.setdefault(match.group(1), {'services': set(), 'subjects': set(), 'values': set(), 'reasons': set(), 'roles': {}, 'prompt': False})
        if len(requests) > 4096:
            raise RuntimeError('STOP too many TCC requests')
        if 'AUTHREQ_CTX:' in line and (service := re.search(r'service=(kTCCService\w+)', line)):
            record['services'].add(service.group(1))
        if 'AUTHREQ_SUBJECT:' in line:
            record['subjects'].add(actor(line))
        if 'AUTHREQ_ATTRIBUTION:' in line:
            for role in ('responsible', 'accessing', 'requesting'):
                if chain := re.search(role + r'=\{TCCDProcess: ([^}]+)\}', line):
                    record['roles'].setdefault(role, set()).add(actor(chain.group(1)))
        if 'AUTHREQ_RESULT:' in line and (value := re.search(r'authValue=(\d+),', line)):
            record['values'].add(int(value.group(1)))
            if reason := re.search(r'authReason=(\d+),', line):
                record['reasons'].add(int(reason.group(1)))
        if 'PROMPT' in line.upper():
            record['prompt'] = True
    # A process identified elsewhere in the interval may also appear only by PID.
    # Requesting app PID is useful identity evidence, but its observer's AX grant stays separate.
    for record in requests.values():
        for value in list(record['subjects']) + [a for actors in record['roles'].values() for a in actors]:
            if named(value) and value[2] is not None:
                process_ids.add(value[2])

    def own(record):
        return (any(belongs(a) for a in record['subjects'])
                or any(belongs(a) for role in ('responsible', 'accessing') for a in record['roles'].get(role, ()))
                or (not record['subjects'] and not any(record['roles'].get(role) for role in ('responsible', 'accessing'))
                    and any(belongs(a) for a in record['roles'].get('requesting', ()))))

    owned = {key: value for key, value in requests.items() if own(value)}
    # Unknown formats/values, partial requests or mixed subjects fail closed.
    complete = (bool(owned) and (expected_requests is None or set(expected_requests) <= requests.keys())
                and all(len(r['services']) == 1 and len(r['values']) == 1
                        and r['values'] <= {0, 1, 2, 3} and len(r['subjects']) <= 1
                        and all(len(actors) == 1 for actors in r['roles'].values())
                        and any(any(a[0] or a[1] or a[2] is not None for a in actors)
                                for actors in [r['subjects'], r['roles'].get('responsible', ()), r['roles'].get('accessing', ())])
                        for r in requests.values()))
    granted = sorted(key for key, value in owned.items() if value['values'] & {2, 3})
    prompted = sorted(key for key, value in requests.items() if value['prompt'])
    def display(value):
        return value[0] or value[1] or 'pid:' + str(value[2])
    rows = [{'msgID': key, 'services': sorted(r['services']), 'subjects': sorted(display(a) for a in r['subjects']),
             'authValues': sorted(r['values']), 'authReasons': sorted(r['reasons']),
             'roles': {role: sorted(display(a) for a in values) for role, values in r['roles'].items()}}
            for key, r in sorted(owned.items())]
    return {'complete': complete, 'granted': granted, 'prompted': prompted, 'requests': rows}


class TccPermissions:
    def __init__(self, login_home, home=None):
        self.login_home = Path(login_home)
        self.application_root = Path(home) / 'Applications' if home is not None else None
        self.process_ids = set()
        # Fixed start, before the baseline: each query covers the whole cycle so far.
        self.start = datetime.datetime.now().strftime('%Y-%m-%d %H:%M:%S')

    def observe_processes(self):
        if self.application_root is None:
            return
        result = subprocess.run(['/bin/ps', '-axo', 'pid=,comm='], capture_output=True,
                                text=True, timeout=10, check=True)
        if result.stderr.strip():
            raise RuntimeError('STOP private process metadata unavailable')
        prefix = str(self.application_root) + '/'
        for line in result.stdout.splitlines():
            fields = line.strip().split(None, 1)
            if len(fields) == 2 and fields[0].isdigit() and fields[1].startswith(prefix):
                self.process_ids.add(int(fields[0]))

    def read(self, predicate):
        result = subprocess.run(['/usr/bin/log', 'show', '--start', self.start, '--style', 'compact',
                                 '--predicate', 'subsystem == "com.apple.TCC" AND (' + predicate + ')'],
                                capture_output=True, text=True, timeout=90, check=True)
        if result.stderr.strip():
            raise RuntimeError('STOP TCC log reader diagnostics; evidence incomplete')
        if len(result.stdout.encode('utf-8')) > 4 * 1024 * 1024:
            raise RuntimeError('STOP TCC evidence exceeds budget')
        return result.stdout

    def __call__(self, identifiers, directory):
        bundles = sorted(value for value in identifiers if BUNDLE.fullmatch(value))
        if not bundles or len(bundles) > 64:
            raise RuntimeError('STOP missing or excessive app TCC identities')
        self.observe_processes()
        # No identifier=/attribution prefilter: subject-only, path-only and PID-only requests count.
        evidence = permission_evidence(self.read('TRUEPREDICATE'), bundles,
                                       application_root=self.application_root, process_ids=self.process_ids)
        print('TCC EPERM evidence', json.dumps(evidence, sort_keys=True), flush=True)
        allowed = opaque_notice_allowed(evidence, directory, self.login_home)
        print('TCC EPERM directory', str(directory), 'notice_allowed', allowed, flush=True)
        return allowed
