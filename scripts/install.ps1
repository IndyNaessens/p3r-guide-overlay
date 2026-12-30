& {
    $ErrorActionPreference = 'Stop'
    $steamPath = (Get-ItemProperty HKCU:\Software\Valve\Steam).SteamPath

    foreach ($line in Get-Content -LiteralPath "$steamPath\steamapps\libraryfolders.vdf" -Encoding UTF8) {
        if ($line -match '^\s*"path"\s+"([^"]+)"') {
            $libraryPath = $Matches[1].Replace('\\', '\')
            $gamePath = "$libraryPath\steamapps\common\P3R\P3R\Binaries\Win64"
            if (Test-Path -LiteralPath "$gamePath\P3R.exe") { break }
        }
    }
    if (!(Test-Path -LiteralPath "$gamePath\P3R.exe")) { throw 'P3R not found in Steam.' }

    $downloadPath = "$env:TEMP\P3RGuide.zip"
    Invoke-WebRequest -UseBasicParsing 'https://github.com/IndyNaessens/p3r-guide-overlay/releases/latest/download/P3RGuide.zip' -OutFile $downloadPath
    Expand-Archive -LiteralPath $downloadPath -DestinationPath $gamePath -Force
    Remove-Item -LiteralPath $downloadPath
    Write-Host 'P3R Guide installed.'
}
