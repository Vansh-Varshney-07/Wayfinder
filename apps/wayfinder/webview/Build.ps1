param([switch] $Offline, [switch] $Verify, [string] $ToolchainBin, [string] $ResourceBin,
      [ValidateSet('dev','test')][string] $Output = 'dev')

$ErrorActionPreference = 'Stop'
$savedEnv = @{}
foreach ($key in 'Path','RUSTUP_TOOLCHAIN','CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER','LIBRARY_PATH','WAYFINDER_PROVIDER_PYTHON') {
    $savedEnv[$key] = [Environment]::GetEnvironmentVariable($key)
}
try {
    if ($ToolchainBin) {
        # Keep the portable compiler settings out of the caller's environment.
        $bin = (Resolve-Path -LiteralPath $ToolchainBin).Path
        $env:Path = "$bin;$env:Path"
        if ($ResourceBin) {
            $resource = (Resolve-Path -LiteralPath $ResourceBin).Path
            $env:Path = "$resource;$env:Path"
        }
        $env:RUSTUP_TOOLCHAIN = 'stable-x86_64-pc-windows-gnu'
        $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = (Get-Item -LiteralPath "$bin/gcc.exe").FullName
        $env:LIBRARY_PATH = (Resolve-Path -LiteralPath "$(rustc --print sysroot)/lib/rustlib/x86_64-pc-windows-gnu/lib/self-contained").Path
    }
    Push-Location -LiteralPath $PSScriptRoot
    try {
        $target = if ($Output -eq 'test') { 'target/verification' } else { 'target' }
        $binary = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot "$target/debug/wayfinder-webview.exe"))
        if (Get-Process -Name wayfinder-webview -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $binary }) {
            throw "Wayfinder is using $binary. Close that instance or select the other -Output (dev or test)."
        }
        if ((@('node_modules/.bin/tsc.cmd','node_modules/solid-js/package.json','node_modules/babel-preset-solid/package.json') |
            Where-Object { -not (Test-Path -LiteralPath $_) })) {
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
        if ($Verify) {
            & python.exe -B ../../../testing/verify_desktop_ui.py --check
            if ($LASTEXITCODE) { throw "Desktop review evidence is out of date." }
            & node.exe --test sources.test.mjs archive.test.mjs agent.test.mjs browser.test.mjs shell.test.mjs
            if ($LASTEXITCODE) { throw "Frontend tests failed." }
            & python.exe -B -m unittest discover -s ../Googleagent -p 'test_*.py'
            if ($LASTEXITCODE) { throw "Provider fixture tests failed." }
            $testArgs = @('test','--locked','--manifest-path','../core/Cargo.toml')
            if ($Offline) { $testArgs += '--offline' }
            & cargo @testArgs
            if ($LASTEXITCODE) { throw "Rust core tests failed." }
        }
        $arguments = @('build', '--locked', '--target-dir', $target)
        if ($Offline) { $arguments += '--offline' }
        if ($Verify) {
            $webTests = @('test') + $arguments[1..($arguments.Length-1)]
            & cargo @webTests
            if ($LASTEXITCODE) { throw "WebView tests failed ($LASTEXITCODE)." }
        }
        & cargo @arguments
        if ($LASTEXITCODE) { throw "Wayfinder Tauri build failed ($LASTEXITCODE)." }

        $exe = Get-Item -LiteralPath $binary
        if ($Output -eq 'test') {
            Get-FileHash -LiteralPath $exe.FullName -Algorithm SHA256
            return
        }
        $root = (Resolve-Path -LiteralPath '../../..').Path
        $shell = New-Object -ComObject WScript.Shell
        foreach ($name in @('Wayfinder Preview', 'Wayfinder')) {
            $shortcut = $shell.CreateShortcut((Join-Path $root "$name.lnk"))
            $shortcut.TargetPath = $exe.FullName
            $shortcut.Arguments = ''
            $shortcut.WorkingDirectory = $exe.DirectoryName
            $shortcut.IconLocation = "$($exe.FullName),0"
            $shortcut.Description = 'Open the Wayfinder desktop'
            $shortcut.Save()
        }
        if ($Verify) {
            foreach ($name in @('Wayfinder Preview', 'Wayfinder')) {
                $target = $shell.CreateShortcut((Join-Path $root "$name.lnk")).TargetPath
                if ($target -ne $exe.FullName) { throw "Launcher verification failed for $name." }
            }
            Get-FileHash -LiteralPath $exe.FullName -Algorithm SHA256
        }
        $exe.FullName
    } finally {
        Pop-Location
    }
} finally {
    foreach ($key in $savedEnv.Keys) {
        [Environment]::SetEnvironmentVariable($key, $savedEnv[$key], 'Process')
    }
}
