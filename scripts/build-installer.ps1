# Builds assets, REVOLANG IDLE (revo-idle.exe), and dist\REVOLANG-Setup-0.1.0.exe
$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Push-Location $Root
try {
    # 1. Generate brand logo, .ico, and Inno Setup wizard BMP assets
    Write-Output "Step 1/4: Generating REVOLANG logo & installer assets..."
    & (Join-Path $PSScriptRoot "generate-assets.ps1")

    # 2. Ensure Rust release binaries exist
    if (-not (Test-Path "target\release\revo.exe") -or -not (Test-Path "target\release\revo-lsp.exe")) {
        Write-Output "Step 2/4: Building REVOLANG Rust release binaries..."
        cargo build --release --offline -p revo-cli -p revo-lsp
    } else {
        Write-Output "Step 2/4: Using existing target\release\revo.exe & revo-lsp.exe"
    }

    # 3. Compile native REVOLANG IDLE GUI (revo-idle.exe) using built-in .NET csc.exe
    Write-Output "Step 3/4: Compiling REVOLANG IDLE (target\release\revo-idle.exe)..."
    $Csc = "C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
    if (-not (Test-Path $Csc)) {
        $Csc = "C:\Windows\Microsoft.NET\Framework\v4.0.30319\csc.exe"
    }
    if (-not (Test-Path $Csc)) {
        throw "Could not find .NET Framework csc.exe"
    }
    & $Csc /nologo /target:winexe /optimize+ "/win32icon:assets\revo.ico" "/out:target\release\revo-idle.exe" /r:System.dll /r:System.Drawing.dll /r:System.Windows.Forms.dll "ide\RevoIdle.cs"
    if ($LASTEXITCODE -ne 0) {
        throw "csc.exe failed with exit code $LASTEXITCODE"
    }

    # 4. Compile Inno Setup 6 multi-step installer
    $IsccCandidates = @(
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
        "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
        "C:\Program Files\Inno Setup 6\ISCC.exe"
    )
    $Iscc = $IsccCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $Iscc) {
        throw "Inno Setup 6 (ISCC.exe) not found."
    }

    Write-Output "Step 4/4: Compiling Setup Wizard with $Iscc ..."
    & $Iscc "installer\revolang.iss"
    if ($LASTEXITCODE -ne 0) {
        throw "ISCC failed with exit code $LASTEXITCODE"
    }

    $SetupExe = Get-ChildItem "dist\REVOLANG-Setup-*.exe" | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    $Hash = (Get-FileHash $SetupExe.FullName -Algorithm SHA256).Hash
    Write-Output ""
    Write-Output "SUCCESS: $($SetupExe.FullName)"
    Write-Output ("Size:    {0:N2} MB" -f ($SetupExe.Length / 1MB))
    Write-Output "SHA-256: $Hash"
} finally {
    Pop-Location
}
