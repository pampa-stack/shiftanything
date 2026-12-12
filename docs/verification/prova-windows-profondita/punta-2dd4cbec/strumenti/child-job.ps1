# The detached child of the stand-in setup (case 3 with a job check). It says where it is, then writes the file after 5 s.
param([int]$SetupPid = 0)
$started = Get-Date
Add-Type -TypeDefinition @"
using System; using System.Runtime.InteropServices;
public static class J {
  [DllImport("kernel32.dll")] public static extern bool IsProcessInJob(IntPtr p, IntPtr job, out bool r);
  [DllImport("kernel32.dll")] public static extern IntPtr GetCurrentProcess();
  [DllImport("kernel32.dll", SetLastError = true)] public static extern bool QueryInformationJobObject(IntPtr job, int cls, IntPtr buf, int len, IntPtr ret);
}
"@
$inJob = $false; [void][J]::IsProcessInJob([J]::GetCurrentProcess(), [IntPtr]::Zero, [ref]$inJob)
$lines = @("CHILD_PID=$PID", "SETUP_PID_ARGUMENT=$SetupPid", "SETUP_PID_ALIVE=$([bool](Get-Process -Id $SetupPid -ErrorAction SilentlyContinue))", "CHILD_IN_A_JOB=$inJob")
# a null job handle asks about the job of the calling process; class 3 = process id list, class 9 = extended limit information
$buf = [Runtime.InteropServices.Marshal]::AllocHGlobal(8 + 8 * 64)
if ([J]::QueryInformationJobObject([IntPtr]::Zero, 3, $buf, 8 + 8 * 64, [IntPtr]::Zero)) {
  $n = [Runtime.InteropServices.Marshal]::ReadInt32($buf, 4); $ids = @(); for ($i = 0; $i -lt $n; $i++) { $ids += [Runtime.InteropServices.Marshal]::ReadInt64($buf, 8 + 8 * $i) }
  $names = ($ids | ForEach-Object { $p = Get-Process -Id $_ -ErrorAction SilentlyContinue; "$_=$(if ($p) { $p.ProcessName } else { 'gone' })" }) -join ','
  $lines += "JOB_PROCESSES=$names (the child's own pid $PID is in the list: $($ids -contains $PID); the setup's pid $SetupPid is in the list: $($ids -contains $SetupPid))"
} else { $lines += "JOB_PROCESSES_UNREADABLE error=$([Runtime.InteropServices.Marshal]::GetLastWin32Error())" }
$ext = [Runtime.InteropServices.Marshal]::AllocHGlobal(144)
if ([J]::QueryInformationJobObject([IntPtr]::Zero, 9, $ext, 144, [IntPtr]::Zero)) {
  $flags = [Runtime.InteropServices.Marshal]::ReadInt32($ext, 16)
  $lines += ('JOB_LIMIT_FLAGS=0x{0:x} kill_on_close={1} breakaway_ok={2} silent_breakaway_ok={3}' -f $flags, [bool]($flags -band 0x2000), [bool]($flags -band 0x800), [bool]($flags -band 0x1000))
} else { $lines += "JOB_LIMITS_UNREADABLE error=$([Runtime.InteropServices.Marshal]::GetLastWin32Error())" }
New-Item -ItemType Directory -Force 'C:\sq\w7\out' | Out-Null
$lines | Set-Content 'C:\sq\w7\out\child-job.txt' -Encoding ASCII
$wait = 5 - ((Get-Date) - $started).TotalSeconds; if ($wait -gt 0) { Start-Sleep -Milliseconds ([int]($wait * 1000)) }
Set-Content 'C:\ProgramData\w7probe\child-dropped.txt' 'written by the detached powershell child of the stand-in setup' -Encoding ASCII
