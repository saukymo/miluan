# Publish only an already built release. Works with Windows PowerShell 5.1.
$ErrorActionPreference='Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$source=Join-Path $PWD 'target\release\miluan.exe'
$check=Start-Process $source -ArgumentList '--check-data' -Wait -PassThru
if ($check.ExitCode -ne 0) {throw 'Embedded resource check failed'}
$dest=Join-Path $PWD 'Miluan.exe'
if ((Get-Process -Name Miluan -ErrorAction SilentlyContinue | Where-Object Path -eq $dest)) {throw 'Exit Miluan before upgrading'}
Copy-Item $source $dest -Force
$name= -join ([char[]]@(0x5947,0x5883,0x624b,0x518c))
$link=Join-Path ([Environment]::GetFolderPath('Desktop')) "$name.lnk"
$shell=New-Object -ComObject WScript.Shell
$entry=$shell.CreateShortcut($link)
if ((Test-Path $link) -and $entry.TargetPath -ne $dest){throw "Unrelated shortcut already present at $link"}
$entry.TargetPath=$dest
$entry.WorkingDirectory=$PWD.Path
$entry.IconLocation="$dest,0"
$entry.Description='Midway of Madness - N5'
$entry.Save()
$shell.CreateShortcut($link) | Select-Object FullName,TargetPath,WorkingDirectory
