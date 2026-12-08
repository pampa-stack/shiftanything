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


def permission_evidence(lines, identifiers, expected_requests=None):
    """Attribute grants by subject/responsible/accessing; a requesting app alone is not its AX observer."""
    identifiers = {value.casefold() for value in identifiers}
    requests = {}
    for line in lines.splitlines():
        match = MESSAGE.search(line)
        if not match:
            continue
        record = requests.setdefault(match.group(1), {'services': set(), 'subjects': set(), 'values': set(), 'reasons': set(), 'roles': {}, 'prompt': False})
        if 'AUTHREQ_CTX:' in line and (service := re.search(r'service=(kTCCService\w+)', line)):
            record['services'].add(service.group(1))
        if 'AUTHREQ_SUBJECT:' in line and (subject := re.search(r'subject=([^,]+),', line)):
            record['subjects'].add(subject.group(1).casefold())
        if 'AUTHREQ_ATTRIBUTION:' in line:
            for role in ('responsible', 'accessing', 'requesting'):
                if actor := re.search(role + r'=\{TCCDProcess: identifier=([^,]+),', line):
                    record['roles'].setdefault(role, set()).add(actor.group(1).casefold())
        if 'AUTHREQ_RESULT:' in line and (value := re.search(r'authValue=(\d+),', line)):
            record['values'].add(int(value.group(1)))
            if reason := re.search(r'authReason=(\d+),', line):
                record['reasons'].add(int(reason.group(1)))
        if 'PROMPT' in line.upper():
            record['prompt'] = True
    def belongs(record):
        return bool(record['subjects'] & identifiers
                    or any(record['roles'].get(role, set()) & identifiers for role in ('responsible', 'accessing'))
                    or (not record['subjects'] and record['roles'].get('requesting', set()) & identifiers))
    own = {key: value for key, value in requests.items() if belongs(value)}
    # 0 denied / 1 not determined are not a grant; 2 allowed / 3 limited are grants.
    # Unknown formats/values, missing results or mixed subjects fail closed.
    complete = (bool(own) and (expected_requests is None or set(expected_requests) <= requests.keys())
                and all(len(r['services']) == 1 and len(r['values']) == 1
                                and r['values'] <= {0, 1, 2, 3} and len(r['subjects']) <= 1
                                and all(len(actors) == 1 for actors in r['roles'].values())
                                and (expected_requests is None or bool(r['roles']))
                                and (bool(r['subjects']) or bool(r['roles'].get('responsible')) or bool(r['roles'].get('accessing')))
                                for r in requests.values()))
    granted = sorted(key for key, value in own.items() if value['values'] & {2, 3})
    prompted = sorted(key for key, value in requests.items() if value['prompt'])
    rows = [{'msgID': key, 'services': sorted(r['services']), 'subjects': sorted(r['subjects']),
             'authValues': sorted(r['values']), 'authReasons': sorted(r['reasons']), 'roles': {role: sorted(values) for role, values in r['roles'].items()}} for key, r in sorted(own.items())]
    return {'complete': complete, 'granted': granted, 'prompted': prompted, 'requests': rows}


class TccPermissions:
    def __init__(self, login_home):
        self.login_home = Path(login_home)
        # Fixed start, before the baseline: each query covers the whole cycle so far.
        self.start = datetime.datetime.now().strftime('%Y-%m-%d %H:%M:%S')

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
        attribution = self.read(' OR '.join('eventMessage CONTAINS[c] "identifier=' + value + ',"' for value in bundles))
        requests = sorted({match.group(1) for line in attribution.splitlines() if 'AUTHREQ_ATTRIBUTION:' in line
                           for match in [MESSAGE.search(line)] if match})
        if len(requests) > 512:
            raise RuntimeError('STOP too many TCC requests')
        if not requests:
            print('TCC EPERM evidence incomplete: no attributed requests; STOP', flush=True)
            return False
        lines = self.read(' OR '.join('eventMessage CONTAINS "msgID=' + value + ',"' for value in requests))
        # The predicate is bounded, but validate exact request IDs rather than substring matches.
        lines = '\n'.join(line for line in lines.splitlines()
                          if (match := MESSAGE.search(line)) and match.group(1) in requests)
        evidence = permission_evidence(lines, bundles, requests)
        print('TCC EPERM evidence', json.dumps(evidence, sort_keys=True), flush=True)
        allowed = opaque_notice_allowed(evidence, directory, self.login_home)
        print('TCC EPERM directory', str(directory), 'notice_allowed', allowed, flush=True)
        return allowed
