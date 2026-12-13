# Run in a Windows desktop session. The fixture shows a modal dialog before its owner's main window.
param([string]$Common = (Join-Path $PSScriptRoot 'common.ps1'))
$ErrorActionPreference = 'Stop'
. $Common

$dir = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString('N')))
$Proc = 'Dialog' + [guid]::NewGuid().ToString('N')
$program = Join-Path $dir.FullName "$Proc.exe"
$ready = Join-Path $dir.FullName 'ready'
$child = $null
try {
    Add-Type -ReferencedAssemblies System.Windows.Forms -OutputType WindowsApplication -OutputAssembly $program -TypeDefinition @'
using System;
using System.IO;
using System.Windows.Forms;
public static class FirstRunDialog {
    [STAThread]
    public static void Main() {
        using (var owner = new Form())
        using (var dialog = new Form()) {
            dialog.Text = "First run fixture";
            dialog.Shown += delegate { File.WriteAllText("ready", "dialog shown"); };
            dialog.ShowDialog(owner);
        }
    }
}
'@
    $child = Start-Process -FilePath $program -WorkingDirectory $dir.FullName -PassThru
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while (!(Test-Path -LiteralPath $ready) -and !$child.HasExited -and $timer.Elapsed.TotalSeconds -lt 15) {
        Start-Sleep -Milliseconds 100
    }
    $child.Refresh()
    if (!(Test-Path -LiteralPath $ready) -or $child.HasExited -or $child.MainWindowHandle -ne 0) {
        throw 'Fixture did not reach the owned-dialog-only state'
    }
    $observed = @(Win)
    if (!($observed -match '^WINDOW .* First run fixture$')) {
        throw "Expected the visible first-run dialog, got $($observed -join ' ')"
    }
    'PASS visible owned dialog found with MainWindowHandle zero'
} finally {
    if ($child -and !$child.HasExited) { $child.Kill(); $child.WaitForExit() }
    Remove-Item -LiteralPath $dir.FullName -Recurse -Force
}
