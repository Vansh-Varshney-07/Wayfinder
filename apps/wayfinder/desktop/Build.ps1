param(
    [string] $ToolchainBin
)

$ErrorActionPreference = 'Stop'
$manifest = Join-Path $PSScriptRoot 'Cargo.toml'
$output = Join-Path $PSScriptRoot 'target'
$cargoArgs = @('build', '--locked', '--manifest-path', $manifest, '--target-dir', $output)
$cargo = 'cargo'
$python = Get-Command python.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
if ($python) {
    $env:WAYFINDER_PROVIDER_PYTHON = $python.Source
}

if ($ToolchainBin) {
    $bin = (Resolve-Path -LiteralPath $ToolchainBin).Path
    $env:Path = "$bin;$env:Path"
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = Join-Path $bin 'gcc.exe'
    $rustupDir = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $env:USERPROFILE '.rustup' }
    $gnuRust = Join-Path $rustupDir 'toolchains/stable-x86_64-pc-windows-gnu/bin'
    $cargo = Join-Path $gnuRust 'cargo.exe'
    $env:RUSTC = Join-Path $gnuRust 'rustc.exe'
    $imports = Join-Path $gnuRust '../lib/rustlib/x86_64-pc-windows-gnu/lib/self-contained'
    $env:LIBRARY_PATH = (Resolve-Path -LiteralPath $imports).Path
}

& $cargo @cargoArgs
if ($LASTEXITCODE -ne 0) {
    throw "Wayfinder compilation failed (exit code $LASTEXITCODE)."
}

$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../../..')).Path
$exe = Join-Path $output 'debug/wayfinder.exe'
$shell = New-Object -ComObject WScript.Shell
$shortcut = $shell.CreateShortcut((Join-Path $root 'Wayfinder Legacy.lnk'))
$shortcut.TargetPath = $exe
$shortcut.WorkingDirectory = Split-Path -Parent $exe
$shortcut.IconLocation = "$exe,0"
$shortcut.Description = 'Open the legacy Wayfinder desktop'
$shortcut.Save()
Write-Output $exe
