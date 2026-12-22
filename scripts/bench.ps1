# Multi-run warmed REVOLANG benchmark suite (AST Interpreter vs Bytecode VM vs Cranelift Native EXE).
param(
    [string]$File = "benchmarks\bench.revo",
    [int]$Warmup = 1,
    [int]$Runs = 5
)

$revo = "target\release\revo.exe"
if (-not (Test-Path $revo)) {
    cargo +stable-x86_64-pc-windows-gnu build --release -p revo-cli
}

function Get-Stats([double[]]$Samples) {
    $sorted = $Samples | Sort-Object
    $n = $sorted.Count
    $median = if ($n % 2 -eq 1) {
        $sorted[[int][math]::Floor($n / 2)]
    } else {
        ($sorted[$n / 2 - 1] + $sorted[$n / 2]) / 2.0
    }
    [PSCustomObject]@{
        Median = $median
        Min    = $sorted[0]
        Max    = $sorted[$n - 1]
    }
}

Write-Output "=== REVOLANG Warmed Benchmark: $File (warmup=$Warmup, runs=$Runs) ==="
Write-Output ("CPU: " + (Get-CimInstance Win32_Processor | Select-Object -First 1 -ExpandProperty Name))
Write-Output ("OS:  " + [System.Environment]::OSVersion.VersionString)

# Warm-up runs (also lets OS/AV scan the freshly built binary once before timing)
$exe = "benchmarks\bench_native.exe"
$compileTime = (Measure-Command { & $revo build $File --release -o $exe | Out-Null }).TotalMilliseconds
for ($w = 0; $w -lt $Warmup; $w++) {
    & $revo run --engine ast $File | Out-Null
    & $revo run --engine vm $File | Out-Null
    & ".\$exe" | Out-Null
}

$astSamples = @()
$vmSamples = @()
$natSamples = @()

for ($i = 0; $i -lt $Runs; $i++) {
    $astSamples += (Measure-Command { & $revo run --engine ast $File | Out-Null }).TotalMilliseconds
    $vmSamples  += (Measure-Command { & $revo run --engine vm $File | Out-Null }).TotalMilliseconds
    $natSamples += (Measure-Command { & ".\$exe" | Out-Null }).TotalMilliseconds
}

Remove-Item $exe -ErrorAction SilentlyContinue

$ast = Get-Stats $astSamples
$vm  = Get-Stats $vmSamples
$nat = Get-Stats $natSamples

Write-Output ("Native compile (1x): {0:N1} ms" -f $compileTime)
Write-Output ("AST Interpreter:     median {0:N1} ms  (min {1:N1}, max {2:N1})" -f $ast.Median, $ast.Min, $ast.Max)
Write-Output ("Bytecode VM:         median {0:N1} ms  (min {1:N1}, max {2:N1})" -f $vm.Median, $vm.Min, $vm.Max)
Write-Output ("Native Executable:   median {0:N1} ms  (min {1:N1}, max {2:N1})" -f $nat.Median, $nat.Min, $nat.Max)
