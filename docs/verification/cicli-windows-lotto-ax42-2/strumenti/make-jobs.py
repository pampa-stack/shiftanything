"""Writes the three job scripts of each app of apps-ax42.json into jobs/: <app>-a.ps1 installs the old
version and opens it, -b updates and opens, -c removes and checks. python3 make-jobs.py [app ...]"""
import json, os, sys
here = os.path.dirname(os.path.abspath(__file__))
apps = json.load(open(os.path.join(here, 'apps-ax42.json')))
only = set(sys.argv[1:])
os.makedirs(os.path.join(here, 'jobs'), exist_ok=True)
def q(s): return "'" + s.replace("'", "''") + "'"
for a in apps:
    if only and a['id'] not in only: continue
    head = (f"$App = {q(a['id'])}; $Proc = {q(a['proc'])}; "
            f"$Exes = @({', '.join(q(x) for x in a['exes'])}); "
            f"$Names = @({', '.join(q(x) for x in a['names'])}); "
            f"$Prefix = {q(a['prefix']) if a.get('prefix') else '$null'}\n"
            ". C:\\sq\\wax\\common-ax42.ps1\n")
    bl = (a['before_launch'] + "\n") if a.get('before_launch') else ''
    al = (a['after_launch'] + "\nStart-Sleep 4\n") if a.get('after_launch') else ''
    a_job = head + f"V detect\nV install, {q(a['old'])}\n" + (
        "\"### marker\"; New-Item -ItemType Directory -Force (Split-Path $marker) | Out-Null; 'synthetic user data' | Set-Content $marker; \"MARKER_WRITTEN $marker\"\n" +
        bl + "V launch\nStart-Sleep 25\n" + al + "\"### open old\"; Procs\nWin\n")
    b_job = head + ("Close-App\n" + f"V update, {q(a['new'])}\n" +
        "\"### signature\"; foreach ($x in $Exes) { if (Test-Path $x) { $s = Get-AuthenticodeSignature $x; $o = if ($s.SignerCertificate -and $s.SignerCertificate.Subject -match '(?:^|, )O=([^,]+)') { $Matches[1] } else { $null }; \"SIGNATURE $x status=$($s.Status) signer=$(if ($o -and $o -ne 'Open Source Developer') { $o } elseif ($s.SignerCertificate) { '(persona fisica, omesso)' } else { 'nessuno' })\" } }\n" +
        bl + "V launch\nStart-Sleep 25\n" + al + "\"### open new\"; Procs\nWin\n")
    c_job = head + "Close-App\nV uninstall\nCheck\n"
    for suffix, text in (('a', a_job), ('b', b_job), ('c', c_job)):
        open(os.path.join(here, 'jobs', f"{a['id']}-{suffix}.ps1"), 'w', newline='\n').write(text)
print('ok')
