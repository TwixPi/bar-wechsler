# Bar-Wechsler

Wechselt in OBS die Bar hinter dir, quer und hochkant. Du machst OBS auf, alles andere läuft von selbst. Eingerichtet und bedient wird es am einfachsten von deiner KI.

![Beispielbar in OBS: Pink steht für den Avatar, Blau für den Bildschirm](doku/bild.png)

## Einbauen
**Gib deiner KI den Text aus [PROMPT.md](PROMPT.md).** Sie macht den Rest und fragt nur, was sie nicht selbst sieht. Was sie dafür wissen muss, steht in [ASTRA.md](ASTRA.md).

Gebraucht wird OBS 30.2 oder neuer auf Windows. Für Hochkant OBS 31.1 oder neuer und das Plugin Aitum Vertical.

**Erst probieren, dann entscheiden:** Eingerichtet wird in einer Kopie deiner Szenensammlung. Dein Original bleibt, wie es ist, und du kannst jederzeit dahin zurück: in OBS oben auf „Szenensammlung“ und die alte anklicken.

## Was es kann
- **Dock „Bars“ in OBS:** Name anklicken, Bar wechselt. Avatar, Bildschirm, Alerts und Chat springen an ihren Platz.
- **Zufall an/aus:** Jedes Mal, wenn du aus dem Spiel zurückkommst, steht eine andere Bar da. Jede kommt einmal dran, bevor sich eine wiederholt. Das Zahnrad daneben wählt aus, welche drankommen dürfen.
- **Aufzug an/aus:** Beim Wechsel fahren Tore zu, dahinter wird umgebaut.
- **Saison:** Halloween, Weihnachten und Silvester zeigt der Zufall nur in ihrer Zeit. Von Hand gehen sie immer.
- **Deine jetzige Bar** wird übernommen und ist das Backup.
- **Deine Alerts** bleiben deine: dieselbe Quelle, derselbe Ton. Kein Alert kommt doppelt.
- **Verschieben:** Einfach in OBS ziehen. Das wird für jede Bar einzeln gemerkt.
- **Neue Bars:** Datei (HTML, ZIP, Bild, Video) ins Fenster „Bars“ ziehen oder deine KI bauen lassen.

## Wenn etwas ausfällt
1. Stürzt das Programm ab, läuft die Bar in OBS weiter, und das Plugin startet es neu.
2. Lädt eine Bar nicht oder hängt sie, springt nach wenigen Sekunden die Backup-Bar ein, mit Avatar und Spiel am richtigen Platz. Passiert das einer Bar zweimal, lässt der Zufall sie weg.
3. Fallen die Browserquellen von OBS ganz aus, steht darunter das Notbild, ein gewöhnliches Bild der Backup-Bar.

## Updates
Einmal am Tag fragt das Programm bei GitHub nach einer neuen Fassung. Gibt es eine, zeigt das Dock „Update … ist da“. Geladen wird erst nach deinem Klick und deinem Ja, eingebaut erst, wenn du OBS schließt. Bars, Plätze und Einstellungen bleiben. Abschalten: deiner KI sagen „keine Update-Hinweise mehr“.

## Was ins Internet geht
Die Frage nach Updates und, wenn du ihn willst, der Twitch-Chat auf der Tafel (nur lesend, ohne Anmeldung) mit seinen Emotes von Twitch, 7TV und BetterTTV. Sonst nichts. Bars laufen eingesperrt: Sie kommen nicht an Dateien und können nichts ins Netz schicken. Ganz dicht ist kein Browser, darum Bars nur von Leuten nehmen, denen du traust. Die API lauscht nur auf diesem PC, Webseiten und andere Geräte kommen nicht heran.

## Für KIs
MCP: `Bar-Wechsler.exe mcp`. API: `http://127.0.0.1:47820`, solange OBS oder das Fenster offen ist, `GET /` erklärt alles. Beide können dasselbe.

## Der Ordner
`%USERPROFILE%\Bar-Wechsler`. Alle Teile treffen sich nur hier.
```
an.json            welche Bar läuft, welche das Backup ist. Wer wechseln will, schreibt hier: bar, backup, um (Uhrzeit in ms, jetzt + 1800), nr (+1)
schalter.json      Aufzug (tor), Zufall, Updates, dazu die Bars, die der Zufall auslässt (ohne)
einrichtung.json   Szenen und Quellen in OBS
bars/<id>/         bar.html, platz.json, auf Wunsch vorn.html, hoch.html und hoch-vorn.html. gemerkt.json und hoch-gemerkt.json: was du verschoben hast
figur.json, ausschnitt.json   ausgemessen: wo in der Avatarkamera die Figur und wo in der Alert-Quelle der Alert steckt
vorher.json        wie es vor dem Einbau war, für den Ausbau
sicherung/         Kopien deiner Szenensammlungen: die erste von vor dem Einbau, die neueste und was jünger als zehn Tage ist. Darin stehen geheime Schlüssel deiner Alerts, nie weitergeben
weg/               weggelegte Bars, gelöscht wird nichts
alt/               frühere Fassungen geänderter Bars, höchstens zehn je Bar, zehn Tage und 200 MB
*.html             die Browserquellen in OBS
```

## Nachsehen
Der ganze Code liegt hier. Programm und Plugin im Download baut GitHub selbst daraus. Prüfen: `gh attestation verify Bar-Wechsler-….zip --repo TwixPi/bar-wechsler`. Windows warnt beim ersten Start, weil das Programm nicht signiert ist.

## Loswerden
Deiner KI sagen „nimm den Bar-Wechsler wieder raus“. Danach OBS schließen und `%USERPROFILE%\Bar-Wechsler` und `C:\ProgramData\obs-studio\plugins\bar-wechsler` löschen.

## Lizenz
Code und Wechsler: [LICENSE](LICENSE), frei nutzbar, wenn du TwixPi öffentlich nennst. Das OBS-Plugin: GPL-2.0-or-later. Schrift auf dem Schild: Barlow Condensed, SIL OFL 1.1 (`dienst/seiten/schmal-LIZENZ.txt`). Fremde Pakete im Programm: `dienst/FREMDE-LIZENZEN.txt`.

Ein eigenes Projekt, nicht von OBS, Twitch, Aitum, StreamElements oder Streamlabs. Die Namen gehören ihren Inhabern und stehen hier nur, damit klar ist, womit es zusammenarbeitet.
