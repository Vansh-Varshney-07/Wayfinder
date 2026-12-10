param(
    [string] $ToolchainBin,
    [switch] $StageOnly
)

$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '../../..')).Path
$dist = Join-Path $PSScriptRoot 'dist'
$files = @(
    'docs/design/wayfinder-work-preview.html',
    'docs/design/wayfinder-companion.png',
    'apps/wayfinder/desktop/assets/Inter-Regular.ttf',
    'apps/wayfinder/desktop/assets/Inter-Bold.ttf',
    'apps/wayfinder/desktop/assets/Inter-OFL.txt'
)

foreach ($relative in $files) {
    $source = Join-Path $repo $relative
    $target = Join-Path $dist $relative
    New-Item -ItemType Directory -Path (Split-Path -Parent $target) -Force | Out-Null
    Copy-Item -LiteralPath $source -Destination $target
    if ((Get-FileHash -LiteralPath $source).Hash -ne (Get-FileHash -LiteralPath $target).Hash) {
        throw "Staged asset differs from source: $relative"
    }
}

if ($StageOnly) {
    Write-Output (Join-Path $dist $files[0])
    return
}

$cargo = 'cargo'
$targetDir = Join-Path $PSScriptRoot 'target'
if ($ToolchainBin) {
    $bin = (Resolve-Path -LiteralPath $ToolchainBin).Path
    $env:Path = "$bin;$env:Path"
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = Join-Path $bin 'gcc.exe'
    $rustupDir = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $env:USERPROFILE '.rustup' }
    $toolchain = Join-Path $rustupDir 'toolchains/stable-x86_64-pc-windows-gnu'
    $cargo = Join-Path $toolchain 'bin/cargo.exe'
    $env:RUSTC = Join-Path $toolchain 'bin/rustc.exe'
    $env:LIBRARY_PATH = Join-Path $toolchain 'lib/rustlib/x86_64-pc-windows-gnu/lib/self-contained'
    # GNU windres does not quote the include argument when the build directory has spaces.
    if ($targetDir -match '\s') {
        New-Item -ItemType Directory -Path $targetDir -Force | Out-Null
        Add-Type -Namespace WayfinderBuild -Name Win32 -MemberDefinition @"
[System.Runtime.InteropServices.DllImport("kernel32.dll", CharSet = System.Runtime.InteropServices.CharSet.Unicode)]
public static extern uint GetShortPathName(string path, System.Text.StringBuilder result, uint capacity);
"@
        $shortPath = [Text.StringBuilder]::new(32768)
        $length = [WayfinderBuild.Win32]::GetShortPathName($targetDir, $shortPath, $shortPath.Capacity)
        if ($length -eq 0 -or $length -ge $shortPath.Capacity -or $shortPath.ToString() -match '\s') {
            throw 'GNU windres needs a build path without spaces. Use the MSVC toolchain or a checkout with a short path.'
        }
        $targetDir = $shortPath.ToString()
    }
}

$manifest = Join-Path $PSScriptRoot 'Cargo.toml'
& $cargo build --locked --manifest-path $manifest --target-dir $targetDir
if ($LASTEXITCODE) {
    throw "Wayfinder WebView build failed (exit code $LASTEXITCODE)."
}

$exe = Join-Path $PSScriptRoot 'target/debug/wayfinder-webview.exe'
$shell = New-Object -ComObject WScript.Shell
$shortcut = $shell.CreateShortcut((Join-Path $repo 'Wayfinder Preview.lnk'))
$shortcut.TargetPath = $exe
$shortcut.WorkingDirectory = Split-Path -Parent $exe
$shortcut.Description = 'Open the exact Wayfinder design preview'
$shortcut.Save()
Write-Output $exe
