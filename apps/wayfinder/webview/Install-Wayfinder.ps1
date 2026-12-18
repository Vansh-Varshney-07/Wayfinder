# Supply a SHA-256 digest from a trusted release record, independently of the archive.
[CmdletBinding(DefaultParameterSetName='Install')]
param(
    [Parameter(Mandatory,ParameterSetName='Install')][string]$Archive,
    [Parameter(Mandatory,ParameterSetName='Install')][ValidatePattern('^[a-fA-F0-9]{64}$')][string]$ExpectedSHA256,
    [Parameter(Mandatory,ParameterSetName='Rollback')][switch]$Rollback,
    [switch]$TestProfile
)
$ErrorActionPreference = 'Stop'
$root = if ($TestProfile) {Join-Path $PSScriptRoot 'target/install-test'} else {Join-Path $env:LOCALAPPDATA 'Programs/Wayfinder'}
$releases = Join-Path $root 'releases'
[void][IO.Directory]::CreateDirectory($releases)
$stage = $null
$lock = [IO.File]::Open((Join-Path $root 'update.lock'),'OpenOrCreate','ReadWrite','None')
try {
    $shortcut = Join-Path $root 'Wayfinder.lnk'
    $previous = Join-Path $root 'Previous.lnk'
    $shell = New-Object -ComObject WScript.Shell
    if ($Rollback) {
        if (!(Test-Path -LiteralPath $previous)) {throw 'No previous installation.'}
        $exe = $shell.CreateShortcut($previous).TargetPath
        $release = Split-Path -Parent (Split-Path -Parent $exe)
        $id = Split-Path -Leaf $release
        if ($id -notmatch '^[a-f0-9]{64}$' -or $exe -ne (Join-Path $releases "$id\Wayfinder\Wayfinder.exe")) {throw 'Invalid rollback destination.'}
        $Archive = Join-Path $release 'package.zip'
        $ExpectedSHA256 = $id
    }
    $id = $ExpectedSHA256.ToLowerInvariant()
    $folder = Join-Path $releases $id
    $stage = Join-Path $releases ([guid]::NewGuid().ToString('N'))
    [void][IO.Directory]::CreateDirectory($stage)
    $zip = Join-Path $stage 'package.zip'
    Copy-Item -LiteralPath $Archive -Destination $zip
    if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne $id) {throw 'Package digest mismatch. Installation unchanged.'}
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $package = [IO.Compression.ZipFile]::OpenRead($zip)
    try {
        $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
        $expanded = 0L
        foreach ($entry in $package.Entries) {
            $name = $entry.FullName.Replace('\','/')
            $expanded += $entry.Length
            if ($expanded -gt 2GB -or $seen.Count -ge 10000) {throw 'Package is too large.'}
            if (!$name.StartsWith('Wayfinder/',[StringComparison]::Ordinal) -or
                $name -match '[:*?"<>|\x00-\x1f]|(^|/)(\.{1,2}|[^/]+[. ])(/|$)|//' -or
                !$seen.Add($name.TrimEnd('/'))) {throw 'Unexpected or duplicate package path.'}
        }
        if (!$seen.Contains('Wayfinder/Wayfinder.exe') -or !$seen.Contains('Wayfinder/SHA256.json')) {
            throw 'Missing release files.'
        }
    } finally { $package.Dispose() }
    Expand-Archive -LiteralPath $zip -DestinationPath $stage
    $app = Join-Path $stage 'Wayfinder'
    $manifest = Get-Content -LiteralPath (Join-Path $app 'SHA256.json') -Raw | ConvertFrom-Json
    $files = @(Get-ChildItem -LiteralPath $app -Recurse -File -Force)
    if ($files.Count -ne @($manifest.psobject.Properties).Count + 1) {throw 'Unexpected release contents.'}
    foreach ($file in $files) {
        $name = $file.FullName.Substring($app.Length+1).Replace('\','/')
        if ($name -eq 'SHA256.json') {continue}
        if ((Get-FileHash -LiteralPath $file.FullName).Hash -ne $manifest.$name) {throw "Invalid $name"}
    }
    $candidate = Join-Path $app 'Wayfinder.exe'
    if (!(Test-Path -LiteralPath $candidate -PathType Leaf)) {throw 'Missing executable.'}
    if (!$TestProfile -and (Get-AuthenticodeSignature -LiteralPath $candidate).Status -ne 'Valid') {throw 'Production installation requires a valid signature.'}
    if (!$TestProfile -and (Test-Path -LiteralPath $shortcut)) {
        $current = $shell.CreateShortcut($shortcut).TargetPath
        $installedSignature = Get-AuthenticodeSignature -LiteralPath $current
        $candidateSignature = Get-AuthenticodeSignature -LiteralPath $candidate
        if ($installedSignature.Status -ne 'Valid' -or
            $installedSignature.SignerCertificate.Subject -ne $candidateSignature.SignerCertificate.Subject) {
            throw 'Cannot verify update publisher against installed version.'
        }
    }
    if (Test-Path -LiteralPath $folder) {
        $existing = @(Get-ChildItem -LiteralPath (Join-Path $folder 'Wayfinder') -File -Recurse -Force)
        if ($existing.Count -ne $files.Count) {throw 'Existing release needs repair.'}
        foreach ($file in $files) {
            $target = Join-Path $folder $file.FullName.Substring($stage.Length+1)
            if ((Get-FileHash -LiteralPath $target).Hash -ne (Get-FileHash -LiteralPath $file.FullName).Hash) {throw 'Existing release needs repair.'}
        }
    } else { [IO.Directory]::Move($stage,$folder) }
    $tempLink = Join-Path $root ([guid]::NewGuid().ToString('N')+'.lnk')
    $link = $shell.CreateShortcut($tempLink)
    $link.WorkingDirectory = Join-Path $folder 'Wayfinder'
    $link.TargetPath = Join-Path $folder 'Wayfinder\Wayfinder.exe'
    $link.Save()
    if (Test-Path -LiteralPath $shortcut) {
        if ($shell.CreateShortcut($shortcut).TargetPath -ne $link.TargetPath) {
            [IO.File]::Replace($tempLink,$shortcut,$previous)
        } else { [IO.File]::Delete($tempLink) }
    } else { [IO.File]::Move($tempLink,$shortcut) }
    Write-Output $link.TargetPath
} finally {
    $lock.Dispose()
    if ($stage -and (Test-Path -LiteralPath $stage)) {
        $resolved = (Resolve-Path -LiteralPath $stage).Path
        $parent = (Resolve-Path -LiteralPath $releases).Path
        if ((Split-Path -Parent $resolved) -ne $parent -or
            (Split-Path -Leaf $resolved) -notmatch '^[a-f0-9]{32}$' -or
            (Get-Item -LiteralPath $resolved).Attributes.HasFlag([IO.FileAttributes]::ReparsePoint)) {
            throw 'Unexpected staging path.'
        }
        Remove-Item -LiteralPath $resolved -Recurse -Force
    }
}
