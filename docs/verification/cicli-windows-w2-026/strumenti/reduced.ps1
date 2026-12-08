# Runs a command line with a reduced copy of this process's token: the Administrators group is deny-only, the privileges are removed
# and the integrity level is Medium, so the program runs as the same account but NOT elevated (what a UAC-filtered or standard
# user's launcher is). It starts in this session's desktop, so its windows can be captured. Returns the exit code.
if (-not ([System.Management.Automation.PSTypeName]'Reduced2').Type) {
  Add-Type @"
using System; using System.Runtime.InteropServices;
public static class Reduced2 {
  [StructLayout(LayoutKind.Sequential)] struct SAA { public IntPtr Sid; public uint Attr; }
  [StructLayout(LayoutKind.Sequential)] struct TML { public SAA Label; }
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)] struct SI { public int cb; public string r, d, t; public int x, y, xs, ys, xc, yc, fill, flags; public short show, res2; public IntPtr res2p, hin, hout, herr; }
  [StructLayout(LayoutKind.Sequential)] struct PI { public IntPtr hProcess, hThread; public int pid, tid; }
  [DllImport("advapi32.dll", SetLastError=true)] static extern bool OpenProcessToken(IntPtr p, uint a, out IntPtr t);
  [DllImport("advapi32.dll", SetLastError=true)] static extern bool CreateRestrictedToken(IntPtr t, uint f, uint nd, SAA[] d, uint np, IntPtr p, uint nr, IntPtr r, out IntPtr n);
  [DllImport("advapi32.dll", SetLastError=true, CharSet=CharSet.Unicode)] static extern bool ConvertStringSidToSid(string s, out IntPtr sid);
  [DllImport("advapi32.dll", SetLastError=true)] static extern bool SetTokenInformation(IntPtr t, int c, ref TML i, int len);
  [DllImport("advapi32.dll", SetLastError=true, CharSet=CharSet.Unicode)] static extern bool CreateProcessAsUser(IntPtr t, string app, string cmd, IntPtr pa, IntPtr ta, bool inh, uint fl, IntPtr env, string dir, ref SI si, out PI pi);
  [DllImport("kernel32.dll")] static extern IntPtr GetCurrentProcess();
  [DllImport("kernel32.dll")] static extern uint WaitForSingleObject(IntPtr h, uint ms);
  [DllImport("kernel32.dll")] static extern bool GetExitCodeProcess(IntPtr h, out uint c);
  public static int Run(string cmd, uint timeoutMs) { return Run(cmd, timeoutMs, true, true, 0x08000000); }
  public static int Run(string cmd, uint timeoutMs, bool dropPriv, bool lowerIl, uint flags) {
    IntPtr tok; if (!OpenProcessToken(GetCurrentProcess(), 0x2 | 0x8 | 0x1 | 0x80 | 0x20, out tok)) throw new Exception("OpenProcessToken " + Marshal.GetLastWin32Error());
    IntPtr admins; ConvertStringSidToSid("S-1-5-32-544", out admins);
    SAA[] dis = new SAA[] { new SAA { Sid = admins, Attr = 0 } };
    IntPtr nt; if (!CreateRestrictedToken(tok, dropPriv ? 0x1u : 0u, 1, dis, 0, IntPtr.Zero, 0, IntPtr.Zero, out nt)) throw new Exception("CreateRestrictedToken " + Marshal.GetLastWin32Error());
    IntPtr med; ConvertStringSidToSid("S-1-16-8192", out med);
    TML tml = new TML { Label = new SAA { Sid = med, Attr = 0x20 } };
    if (lowerIl && !SetTokenInformation(nt, 25, ref tml, Marshal.SizeOf(typeof(TML)))) throw new Exception("SetTokenInformation " + Marshal.GetLastWin32Error());
    SI si = new SI(); si.cb = Marshal.SizeOf(typeof(SI)); si.d = "winsta0\\default";
    PI pi; if (!CreateProcessAsUser(nt, null, cmd, IntPtr.Zero, IntPtr.Zero, false, flags, IntPtr.Zero, null, ref si, out pi)) throw new Exception("CreateProcessAsUser " + Marshal.GetLastWin32Error());
    uint w = WaitForSingleObject(pi.hProcess, timeoutMs); uint code; GetExitCodeProcess(pi.hProcess, out code);
    return w == 0 ? (int)code : -999;
  }
}
"@
}
