# Kopiert den Bar-Wechsler an seinen Platz. Vorhandene Bars und Einstellungen bleiben.
$ErrorActionPreference = 'Stop'
$hier = $PSScriptRoot; $ziel = Join-Path $env:USERPROFILE 'Bar-Wechsler'
if (Get-Process obs64 -ErrorAction SilentlyContinue) { Write-Host 'Bitte erst OBS schließen, dann noch einmal.'; exit 1 }
if (Get-Process Bar-Wechsler -ErrorAction SilentlyContinue) { Write-Host 'Bitte erst das Fenster „Bars“ schließen, dann noch einmal. Ist keins offen, läuft der MCP-Anschluss deiner KI: den kurz beenden.'; exit 1 }
New-Item -ItemType Directory -Force "$ziel\bars" | Out-Null
Copy-Item "$hier\Bar-Wechsler.exe", "$hier\LIESMICH.md", "$hier\ASTRA.md", "$hier\LICENSE", "$hier\LICENSE-Plugin", "$hier\LICENSE-Schrift.txt", "$hier\LICENSE-Fremde-Pakete.txt" $ziel -Force
Copy-Item "$hier\*.html" $ziel -Force
Get-ChildItem "$hier\bars" -Directory | Where-Object { -not (Test-Path "$ziel\bars\$($_.Name)") } | ForEach-Object { Copy-Item $_.FullName "$ziel\bars" -Recurse }
$plugin = Join-Path $env:ProgramData 'obs-studio\plugins\bar-wechsler\bin\64bit'
New-Item -ItemType Directory -Force $plugin | Out-Null
Copy-Item "$hier\bar-wechsler.dll" $plugin -Force
Write-Host "Fertig. Das Programm liegt in $ziel. Es startet von selbst, sobald OBS offen ist."
