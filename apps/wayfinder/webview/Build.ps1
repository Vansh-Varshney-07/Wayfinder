param([switch] $Offline)

$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    if (-not (Test-Path -LiteralPath 'node_modules/.bin/tsc.cmd')) {
        & npm.cmd ci --ignore-scripts --no-fund --no-audit
        if ($LASTEXITCODE) { throw "Frontend dependency installation failed ($LASTEXITCODE)." }
    }
    & npm.cmd run check
    if ($LASTEXITCODE) { throw "TypeScript checks failed ($LASTEXITCODE)." }
    & npm.cmd run build
    if ($LASTEXITCODE) { throw "Frontend compilation failed ($LASTEXITCODE)." }
    if (-not $env:WAYFINDER_PROVIDER_PYTHON) {
        $python = Get-Command python.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($python) { $env:WAYFINDER_PROVIDER_PYTHON = $python.Source }
    }
    $arguments = @('build', '--locked')
    if ($Offline) { $arguments += '--offline' }
    & cargo @arguments
    if ($LASTEXITCODE) { throw "Wayfinder Tauri build failed ($LASTEXITCODE)." }
    (Get-Item -LiteralPath 'target/debug/wayfinder-webview.exe').FullName
} finally {
    Pop-Location
}
