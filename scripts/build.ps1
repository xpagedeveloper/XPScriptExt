# Requires Rust stable (rustup) and Visual Studio C++ Build Tools on Windows.
[CmdletBinding()]
param(
    [ValidateSet('Debug', 'Release')]
    [string]$Configuration = 'Release',
    [switch]$SkipTests
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $root
try {
    Get-Command cargo -ErrorAction Stop | Out-Null
    Get-Command rustc -ErrorAction Stop | Out-Null
    $buildArgs = @('build', '--locked')
    if ($Configuration -eq 'Release') { $buildArgs += '--release' }
    & cargo @buildArgs
    if ($LASTEXITCODE -ne 0) { throw "Cargo build failed ($LASTEXITCODE)" }
    if (-not $SkipTests) {
        & cargo test --locked
        if ($LASTEXITCODE -ne 0) { throw "Cargo tests failed ($LASTEXITCODE)" }
    }
    $profile = $Configuration.ToLowerInvariant()
    $target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
    Write-Host "Compiler output: $(Join-Path $target "$profile/xpscriptext.exe")"
}
finally { Pop-Location }
