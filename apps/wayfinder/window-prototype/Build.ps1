$ErrorActionPreference = 'Stop'

$framework = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319'
$compiler = Join-Path $framework 'csc.exe'
$outputDirectory = Join-Path $PSScriptRoot 'bin'
$executable = Join-Path $outputDirectory 'Wayfinder.exe'
$projectRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../../..')).Path

New-Item -Path $outputDirectory -ItemType Directory -Force | Out-Null
$references = @(
    'System.Xaml.dll'
    'WPF\PresentationCore.dll'
    'WPF\PresentationFramework.dll'
    'WPF\WindowsBase.dll'
) | ForEach-Object { '/reference:' + (Join-Path $framework $_) }

& $compiler /nologo /target:winexe "/out:$executable" $references (Join-Path $PSScriptRoot 'WayfinderWindow.cs')
if ($LASTEXITCODE -ne 0) {
    throw "Wayfinder compilation failed (exit code $LASTEXITCODE)."
}

$shell = New-Object -ComObject WScript.Shell
$shortcut = $shell.CreateShortcut((Join-Path $projectRoot 'Wayfinder.lnk'))
$shortcut.TargetPath = $executable
$shortcut.WorkingDirectory = $outputDirectory
$shortcut.Description = 'Open Wayfinder'
$shortcut.Save()

Write-Output $executable
