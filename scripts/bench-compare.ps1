param(
    [int]$Warmup = 1,
    [int]$Runs = 5
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$revo = Join-Path $root "target\release\revo.exe"
$benchRevo = Join-Path $root "benchmarks\bench.revo"
$benchPy = Join-Path $root "benchmarks\bench.py"
$benchJs = Join-Path $root "benchmarks\bench.js"
$benchC = Join-Path $root "benchmarks\bench.c"

function Measure-Runs([string]$Label, [scriptblock]$Action) {
    for ($i = 0; $i -lt $Warmup; $i++) { & $Action | Out-Null }
    $times = @()
    for ($i = 0; $i -lt $Runs; $i++) {
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        & $Action | Out-Null
        $sw.Stop()
        $times += $sw.Elapsed.TotalMilliseconds
    }
    $sorted = $times | Sort-Object
    $median = $sorted[[int]($sorted.Count / 2)]
    $min = $sorted[0]
    $max = $sorted[-1]
    [PSCustomObject]@{
        Runtime  = $Label
        MedianMs = [math]::Round($median, 2)
        MinMs    = [math]::Round($min, 2)
        MaxMs    = [math]::Round($max, 2)
    }
}

$cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name
Write-Host "REVOLANG Cross-Language Benchmark (fib(24) + sum(1..10000))"
Write-Host "CPU: $cpu | Warmup: $Warmup | Runs: $Runs"
Write-Host ""

$results = @()
$results += Measure-Runs "REVOLANG AST" { & $revo run $benchRevo }
$results += Measure-Runs "REVOLANG VM" { & $revo run --engine vm $benchRevo }

$revoCranelift = Join-Path $env:TEMP "revo_bench_cl.exe"
& $revo build $benchRevo --backend cranelift --release -o $revoCranelift | Out-Null
$results += Measure-Runs "REVOLANG Native (Cranelift)" { & $revoCranelift }
Remove-Item $revoCranelift -ErrorAction SilentlyContinue

$llvmClang = "C:\Program Files\LLVM\bin\clang.exe"
if (Test-Path $llvmClang) {
    $revoLlvm = Join-Path $env:TEMP "revo_bench_llvm.exe"
    & $revo build $benchRevo --backend llvm --release -o $revoLlvm | Out-Null
    $results += Measure-Runs "REVOLANG Native (LLVM -O3)" { & $revoLlvm }
    Remove-Item $revoLlvm -ErrorAction SilentlyContinue
}

if (Get-Command python -ErrorAction SilentlyContinue) {
    $results += Measure-Runs "Python" { python $benchPy }
}
if (Get-Command node -ErrorAction SilentlyContinue) {
    $results += Measure-Runs "Node.js" { node $benchJs }
}
$gcc = (Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\BrechtSanders.WinLibs*" -Directory -ErrorAction SilentlyContinue | Select-Object -First 1)
if ($gcc) {
    $gccExe = Join-Path $gcc.FullName "mingw64\bin\gcc.exe"
    if (Test-Path $gccExe) {
        $cExe = Join-Path $env:TEMP "revo_bench_c.exe"
        & $gccExe -O3 $benchC -o $cExe | Out-Null
        $results += Measure-Runs "C (gcc -O3)" { & $cExe }
        Remove-Item $cExe -ErrorAction SilentlyContinue
    }
}

$results | Sort-Object MedianMs | Format-Table -AutoSize
