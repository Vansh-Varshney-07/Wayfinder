param([Parameter(Mandatory)][string]$Archive,[switch]$RequireSignature)
$ErrorActionPreference = 'Stop'
$archivePath = (Resolve-Path -LiteralPath $Archive).Path
$hash = (Get-FileHash -LiteralPath $archivePath -Algorithm SHA256).Hash.ToLowerInvariant()
if ([IO.Path]::GetFileNameWithoutExtension($archivePath) -ne "Wayfinder-preview-$($hash.Substring(0,12))") {
    throw 'Package filename and digest disagree.'
}
$stage = Join-Path $PSScriptRoot ("target/smoke-" + [guid]::NewGuid().ToString('N'))
Expand-Archive -LiteralPath $archivePath -DestinationPath $stage
$root = Join-Path $stage 'Wayfinder'
$manifest = Get-Content -Raw -LiteralPath (Join-Path $root 'SHA256.json') | ConvertFrom-Json
$files = @(Get-ChildItem -LiteralPath $root -File -Recurse -Force)
if ($files.Count -ne @($manifest.psobject.Properties).Count + 1) {throw 'Unexpected package contents.'}
foreach ($file in $files) {
    $name = $file.FullName.Substring($root.Length+1).Replace('\','/')
    if ($name -eq 'SHA256.json') {continue}
    if ((Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash -ne $manifest.$name) {throw "Digest mismatch for $name"}
}
$exe = Join-Path $root 'Wayfinder.exe'
$signature = (Get-AuthenticodeSignature -LiteralPath $exe).Status
if ($RequireSignature -and $signature -ne 'Valid') {throw "Release blocked by signature status $signature"}
$original = $env:WAYFINDER_DESKTOP_DATA
$originalProfile = $env:WEBVIEW2_USER_DATA_FOLDER
try {
    $env:WAYFINDER_DESKTOP_DATA = Join-Path $stage 'test-data'
    $env:WEBVIEW2_USER_DATA_FOLDER = Join-Path $stage 'test-browser'
    $process = Start-Process -FilePath $exe -PassThru -WorkingDirectory $root -WindowStyle Hidden
    try {
        $deadline = [DateTime]::UtcNow.AddSeconds(25)
        do {
            Start-Sleep -Milliseconds 500
            $process.Refresh()
            if ($process.HasExited) {throw "Early exit $($process.ExitCode)"}
            $ready = $process.MainWindowHandle -ne 0 -and $process.Responding -and (Test-Path -LiteralPath $env:WAYFINDER_DESKTOP_DATA)
        } until ($ready -or [DateTime]::UtcNow -ge $deadline)
        if (!$ready) {throw 'No responding desktop window.'}
        if (!$process.CloseMainWindow() -or !$process.WaitForExit(15000) -or $process.ExitCode -ne 0) {throw 'Desktop did not exit cleanly.'}
        Write-Output "Verified $($files.Count) files, startup and clean exit. Signature $signature. SHA256 $hash"
    } finally {
        if (!$process.HasExited) {$process.Kill(); $process.WaitForExit()}
    }
} finally {
    $env:WAYFINDER_DESKTOP_DATA = $original
    $env:WEBVIEW2_USER_DATA_FOLDER = $originalProfile
}
