$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$folder = "translate-en_tr-1_5"
$files = @("Ekran Oku.exe", "LICENSE", "README.md", "THIRD-PARTY.txt", "assets/ekran-oku.png",
    "$folder/model/model.bin", "$folder/model/shared_vocabulary.txt", "$folder/sentencepiece.model",
    "$folder/metadata.json", "$folder/README.md")
foreach ($file in $files) {
    if (!(Test-Path -LiteralPath $file -PathType Leaf)) { throw "Eksik dosya - $file" }
}
$compiler = "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
if (!(Test-Path $compiler)) { $compiler = (Get-Command ISCC.exe).Source }
New-Item -ItemType Directory -Force release | Out-Null
$portable = 'release/Ekran-Oku-Portable-x64.zip'
tar.exe -a -cf $portable @files
if ($LASTEXITCODE) { throw 'ZIP oluşturulamadı.' }
& $compiler /Qp setup.iss
if ($LASTEXITCODE) { throw 'Kurulum programı oluşturulamadı.' }
Get-FileHash -Algorithm SHA256 -LiteralPath $portable,'release/Ekran-Oku-Setup-x64.exe' |
    ForEach-Object { "$($_.Hash.ToLowerInvariant())  $([IO.Path]::GetFileName($_.Path))" } |
    Set-Content -Encoding ascii release/SHA256SUMS.txt
