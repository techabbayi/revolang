# REVOLANG Windows Local Installer — installs revo.exe, revo-lsp.exe, revo-idle.exe, logo, examples, docs, VS Code ext, Desktop shortcut, and User PATH.
$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$InstallRoot = Join-Path $env:LOCALAPPDATA "REVOLANG"
$InstallDir = Join-Path $InstallRoot "bin"
$AssetsDst = Join-Path $InstallRoot "assets"
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
New-Item -ItemType Directory -Force -Path $AssetsDst | Out-Null

$ReleaseDir = Join-Path $Root "target\release"
Copy-Item (Join-Path $ReleaseDir "revo.exe") $InstallDir -Force
Copy-Item (Join-Path $ReleaseDir "revo-lsp.exe") $InstallDir -Force
if (Test-Path (Join-Path $ReleaseDir "revo-idle.exe")) {
    Copy-Item (Join-Path $ReleaseDir "revo-idle.exe") $InstallDir -Force
}
if (Test-Path (Join-Path $Root "assets\revo.ico")) {
    Copy-Item (Join-Path $Root "assets\revo.ico") $AssetsDst -Force
    Copy-Item (Join-Path $Root "assets\revo-logo.png") $AssetsDst -Force
}

$ExamplesDir = Join-Path $InstallRoot "examples"
New-Item -ItemType Directory -Force -Path $ExamplesDir | Out-Null
Copy-Item (Join-Path $Root "examples\*.revo") $ExamplesDir -Force

$DocsDir = Join-Path $InstallRoot "docs"
New-Item -ItemType Directory -Force -Path $DocsDir | Out-Null
Copy-Item (Join-Path $Root "docs\guide\REVOLANG-COMPLETE-GUIDE.md") $DocsDir -Force
Copy-Item (Join-Path $Root "docs\cli-reference.md") $DocsDir -Force
Copy-Item (Join-Path $Root "docs\stdlib-reference.md") $DocsDir -Force

# Desktop shortcut for REVOLANG IDLE
if (Test-Path (Join-Path $InstallDir "revo-idle.exe")) {
    $WshShell = New-Object -ComObject WScript.Shell
    $ShortcutPath = Join-Path ([Environment]::GetFolderPath("Desktop")) "REVOLANG IDLE.lnk"
    $Shortcut = $WshShell.CreateShortcut($ShortcutPath)
    $Shortcut.TargetPath = Join-Path $InstallDir "revo-idle.exe"
    $Shortcut.WorkingDirectory = $InstallRoot
    $Shortcut.IconLocation = Join-Path $AssetsDst "revo.ico"
    $Shortcut.Description = "REVOLANG Desktop IDE"
    $Shortcut.Save()
    Write-Output "Created Desktop shortcut: $ShortcutPath"
}

# VS Code extension
$VsCodeExtRoot = Join-Path $env:USERPROFILE ".vscode\extensions"
if (Test-Path $VsCodeExtRoot) {
    $TargetExt = Join-Path $VsCodeExtRoot "revolang.revolang-vscode-0.1.0"
    if (Test-Path $TargetExt) { Remove-Item $TargetExt -Recurse -Force }
    Copy-Item (Join-Path $Root "vscode-extension") $TargetExt -Recurse -Force
    Write-Output "Installed REVOLANG VS Code extension to $TargetExt"
}

$TemplatesDir = Join-Path $InstallRoot "templates"
New-Item -ItemType Directory -Force -Path $TemplatesDir | Out-Null
$TemplateFile = Join-Path $TemplatesDir "new_file.revo"
Copy-Item (Join-Path $Root "templates\new_file.revo") $TemplateFile -Force

# Register .revo system file type + Right-Click -> New -> REVOLANG File (like Python .py — no admin needed)
$ClassesRoot = "HKCU:\Software\Classes"
$ExtKey = "$ClassesRoot\.revo"
$ProgKey = "$ClassesRoot\REVOLANG.SourceFile"
$RevoExe = Join-Path $InstallDir "revo.exe"
$IdleExe = Join-Path $InstallDir "revo-idle.exe"
$IconFile = Join-Path $AssetsDst "revo.ico"

New-Item -Path $ExtKey -Force | Out-Null
Set-ItemProperty -Path $ExtKey -Name "(Default)" -Value "REVOLANG.SourceFile"
Set-ItemProperty -Path $ExtKey -Name "Content Type" -Value "text/plain"
Set-ItemProperty -Path $ExtKey -Name "PerceivedType" -Value "text"

New-Item -Path "$ExtKey\ShellNew" -Force | Out-Null
Set-ItemProperty -Path "$ExtKey\ShellNew" -Name "FileName" -Value $TemplateFile

New-Item -Path $ProgKey -Force | Out-Null
Set-ItemProperty -Path $ProgKey -Name "(Default)" -Value "REVOLANG File"
Set-ItemProperty -Path $ProgKey -Name "FriendlyTypeName" -Value "REVOLANG File"

New-Item -Path "$ProgKey\DefaultIcon" -Force | Out-Null
Set-ItemProperty -Path "$ProgKey\DefaultIcon" -Name "(Default)" -Value "$IconFile,0"

New-Item -Path "$ProgKey\shell\open" -Force | Out-Null
Set-ItemProperty -Path "$ProgKey\shell\open" -Name "(Default)" -Value "Run with REVOLANG"
New-Item -Path "$ProgKey\shell\open\command" -Force | Out-Null
Set-ItemProperty -Path "$ProgKey\shell\open\command" -Name "(Default)" -Value "`"$RevoExe`" `"%1`""

New-Item -Path "$ProgKey\shell\EditWithIdle" -Force | Out-Null
Set-ItemProperty -Path "$ProgKey\shell\EditWithIdle" -Name "(Default)" -Value "Edit with REVOLANG IDLE"
New-Item -Path "$ProgKey\shell\EditWithIdle\Icon" -Force | Out-Null
Set-ItemProperty -Path "$ProgKey\shell\EditWithIdle\Icon" -Name "(Default)" -Value "$IconFile,0"
New-Item -Path "$ProgKey\shell\EditWithIdle\command" -Force | Out-Null
Set-ItemProperty -Path "$ProgKey\shell\EditWithIdle\command" -Name "(Default)" -Value "`"$IdleExe`" `"%1`""

# Notify Windows Explorer to refresh .revo icons and file type immediately
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ShellRefresh {
    [DllImport("shell32.dll")]
    public static extern void SHChangeNotify(int wEventId, int uFlags, IntPtr dwItem1, IntPtr dwItem2);
}
"@
[ShellRefresh]::SHChangeNotify(0x08000000, 0x0000, [IntPtr]::Zero, [IntPtr]::Zero)
Write-Output "Registered .revo system file type (REVOLANG Source File)"

# User PATH
$UserPath = [System.Environment]::GetEnvironmentVariable("Path", "User")
if (-not $UserPath) { $UserPath = "" }
if ($UserPath.Split(";") -notcontains $InstallDir) {
    $NewPath = if ($UserPath.EndsWith(";") -or $UserPath -eq "") { "$UserPath$InstallDir" } else { "$UserPath;$InstallDir" }
    [System.Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
    Write-Output "Added $InstallDir to User PATH."
} else {
    Write-Output "$InstallDir is already on User PATH."
}

Write-Output "Installed REVOLANG + REVOLANG IDLE to $InstallRoot"
