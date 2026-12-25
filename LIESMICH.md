# Bar-Wechsler

Tauscht in OBS die Bar hinter dir. Ein kleines Fenster mit Namen, ein Klick, fertig. Läuft komplett auf deinem PC, ohne Internet.

![Beispielbar in OBS: Pink steht für den Avatar, Blau für den Bildschirm](doku/bild.png)

| Teil | Ordner | macht |
|---|---|---|
| Dienst | `dienst/` | das Fenster, die API und der Anschluss für KIs (eine EXE) |
| OBS-Plugin | `plugin/` | legt die Quellen an, stellt Avatar und Bildschirm je Bar an ihren Platz |
| Stream Deck | `streamdeck/` | eine Taste je Bar |

Alle drei treffen sich nur im Ordner `Bar-Wechsler` in deinem Benutzerordner. Fällt eins aus, laufen die anderen weiter.

## Am einfachsten: eine KI macht alles
Den Text aus [PROMPT.md](PROMPT.md) bei deiner KI einfügen. Sie richtet es ein, baut dir Bars und wechselt sie.

## Selbst einrichten
1. `Bar-Wechsler-….zip` unter [Releases](https://github.com/TwixPi/bar-wechsler/releases) laden, OBS schließen, entpacken, `Einrichten.cmd` doppelklicken. Windows warnt, weil das Programm nicht signiert ist: „Weitere Informationen“, „Trotzdem ausführen“.
2. OBS öffnen und `Bar-Wechsler.exe` starten. Avatar und Bildschirm sagst du ihm über die KI, oder du schreibst `einrichtung.json`: `{"szene":"Bar","avatar":"Name in OBS","bildschirm":"Name in OBS","spielszene":"Name in OBS","nr":1}`
3. Stream Deck: `Bar-Wechsler.streamDeckPlugin` doppelklicken, die Aktion „Bar“ auf so viele Tasten ziehen, wie du Bars hast.

## Benutzen
- **Wechseln:** Namen anklicken, Taste drücken oder die KI bitten.
- **Von selbst:** Nenn deiner KI deine Spielszene. Jedes Mal, wenn du ins Spiel gehst, kommt im Hintergrund die nächste Bar dran, und du kommst in eine neue zurück. In der Spielszene selbst ist nichts zu sehen.
- **Neue Bar:** Datei (HTML, ZIP, Bild, Video) oder Ordner ins Fenster ziehen. Oder die KI bauen lassen.
- **Platz:** Avatar oder Bildschirm in OBS verschieben. Das wird für diese Bar von selbst gemerkt.
- **Backup:** Hängt eine Bar oder fehlt sie, springt nach wenigen Sekunden die Backup-Bar ein.

## KI anschließen
MCP, ohne Port und ohne Schlüssel. Claude Code:
```
claude mcp add --scope user bar-wechsler -- "%USERPROFILE%\Bar-Wechsler\Bar-Wechsler.exe" mcp
```
Andere: Befehl `Bar-Wechsler.exe`, Argument `mcp`. Die Anleitung zum Bauen von Bars bekommt die KI beim Verbinden von selbst.

Ohne MCP: `http://127.0.0.1:47820`, solange das Fenster offen ist. `GET /` erklärt alles. Webseiten und andere Geräte kommen nicht heran.

## Der Ordner
```
an.json            welche Bar läuft, welche das Backup ist. Wer wechseln will, schreibt hier: bar, backup, um (Uhrzeit in ms, jetzt + 1000), nr (+1)
einrichtung.json   OBS-Szene, Name der Avatar- und der Bildschirmquelle, auf Wunsch spielszene und automatik
bars/<id>/         bar.html, platz.json, auf Wunsch vorn.html, dazu gemerkt.json (vom Plugin: was du verschoben hast)
bar.html, bar-vorn.html   die zwei Browserquellen in OBS
figur.json         wo in der Avatarkamera die Figur steckt, einmal ausgemessen. Löschen misst neu
obs.json           schreibt das Plugin alle 3 s, solange OBS offen ist
weg/               weggelegte Bars, gelöscht wird nichts
```
Fremde Bars laufen eingesperrt: kein Netz, keine Dateien von deinem PC.

## Nachsehen
Der ganze Code liegt hier. Das Programm und das OBS-Plugin im Download baut GitHub selbst daraus, niemand lädt sie von Hand hoch. Prüfen:
```
gh attestation verify Bar-Wechsler-1.0.1.zip --repo TwixPi/bar-wechsler
```

## Loswerden
Fenster und OBS schließen, dann diese Ordner löschen: `%USERPROFILE%\Bar-Wechsler`, `C:\ProgramData\obs-studio\plugins\bar-wechsler`. In OBS die Quellen „Bar hinten“ und „Bar vorn“ entfernen.

## Lizenz
Code und Wechsler: `LICENSE` (frei nutzbar, wenn du TwixPi öffentlich nennst). Das OBS-Plugin steht unter GPL-2.0-or-later.
