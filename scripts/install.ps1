& {
    $ErrorActionPreference = 'Stop'
    $steam = (Get-ItemProperty HKCU:\Software\Valve\Steam).SteamPath
    foreach ($line in Get-Content "$steam\steamapps\libraryfolders.vdf" -Encoding UTF8) {
        if ($line -match '^\s*"path"\s+"([^"]+)"') {
            $library = $Matches[1].Replace('\\', '\')
            $game = "$library\steamapps\common\P3R\P3R\Binaries\Win64"
            if (Test-Path -LiteralPath "$game\P3R.exe") { break }
        }
    }
    if (!(Test-Path -LiteralPath "$game\P3R.exe")) { throw 'P3R not found in Steam.' }

    $zip = "$env:TEMP\P3RGuide.zip"
    Invoke-WebRequest -UseBasicParsing 'https://github.com/IndyNaessens/p3r-guide-overlay/releases/latest/download/P3RGuide.zip' -OutFile $zip
    Expand-Archive -LiteralPath $zip -DestinationPath $game -Force
    Remove-Item -LiteralPath $zip
    Write-Host 'P3R Guide installed.'
}
