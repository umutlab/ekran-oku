$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$env:CARGO_TARGET_DIR = 'dist-build'
$env:CMAKE_BUILD_PARALLEL_LEVEL = '6'
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (Test-Path $vswhere) {
    $vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    $tools = "$vs\Common7\IDE\CommonExtensions\Microsoft\CMake"
    $env:PATH = "$tools\Ninja;$tools\CMake\bin;$env:PATH"
}
$env:RUSTFLAGS = "-C target-feature=+crt-static --remap-path-prefix=$HOME=build"
cargo build --release --locked
if ($LASTEXITCODE) { throw "Derleme tamamlanamadı." }
# C++ __FILE__ literals are outside rustc's path remapping. Preserve byte offsets.
$encoding = [Text.Encoding]::Latin1
$binary = $encoding.GetString([IO.File]::ReadAllBytes("$PSScriptRoot\dist-build\release\ekran-oku.exe"))
$prefix = $encoding.GetString([Text.Encoding]::UTF8.GetBytes("$HOME\.cargo\registry\src\"))
$binary = $binary.Replace($prefix, ('build\'.PadRight($prefix.Length - 1,'_') + '\'))
$path = "$PSScriptRoot\dist-build\"
$wide = [Text.Encoding]::Unicode
$binary = $binary.Replace($encoding.GetString($wide.GetBytes($path)), $encoding.GetString($wide.GetBytes('build'.PadRight($path.Length - 1,'_') + '\')))
[IO.File]::WriteAllBytes("$PSScriptRoot\Ekran Oku.exe", $encoding.GetBytes($binary))



