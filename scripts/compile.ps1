[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$Source,
    [string]$Output,
    [ValidateSet('Debug', 'Release')]
    [string]$Configuration = 'Release'
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$sourcePath = (Resolve-Path -LiteralPath $Source).ProviderPath
if ($Output) {
    $outputPath = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Output)
}
Push-Location -LiteralPath $root
try {
    $cargoArgs = @('run', '--locked')
    if ($Configuration -eq 'Release') { $cargoArgs += '--release' }
    $cargoArgs += @('--', 'compile', $sourcePath)
    if ($Output) { $cargoArgs += @('-o', $outputPath) }
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) { throw "XPScriptExt compilation failed ($LASTEXITCODE)" }
}
finally { Pop-Location }
