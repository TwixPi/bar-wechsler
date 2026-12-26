# Für KIs, die an diesem Code arbeiten

- Klein halten. Drei Teile, eine Aufgabe: Bars wechseln und einbauen. Nichts dazu, was niemand verlangt hat. Kein Internet, kein Konto, kein Schlüssel.
- **Nie ein Fenster auf dem PC des Nutzers öffnen.** Alles mit Fenster oder OBS nur so: `python werkzeug/unsichtbar.py --kopie --sek 110 -- python test/obstest.py <dll> <ordner>`. Den Starter nicht umgehen.
- Prüfen: `python werkzeug/unsichtbar.py --sek 60 -- python test/diensttest.py`, `python test/lesetest.py`, `python test/werkzeugtest.py`, `python test/sperrtest.py`, `python test/updatetest.py <dll>`, dann in der OBS-Kopie `obstest.py`, `betriebstest.py`, `fremdtest.py`, `namenstest.py` und `lasttest.py`. Danach die Bilder im Ergebnisordner ansehen, nicht nur „ok“ lesen.
- **Auf `main` steht nur die veröffentlichte Version.** Gearbeitet wird im Zweig `bau`, das Plugin baut GitHub bei jedem Hochladen. `NEU.md` sagt in wenigen Sätzen, was für den Streamer neu ist. Der Text steht im Update-Hinweis.
- Eine Marke `v…` ergibt eine Vorabversion, die niemand als Update bekommt. Erst nach der Freigabe kommt sie auf `main` und zu den Nutzern. Versionsnummern nie zweimal verwenden.
- Was eine KI beim Benutzen wissen muss, steht in `dienst/src/anleitung.md`. Werkzeuge stehen einmal in `dienst/src/ki.rs` und gelten für MCP und API.
- Fallen: In OBS dauert ein `fetch` auf eine fehlende Datei 2,6 s. Hängt eine Bar, hängt der Browserprozess aller Bars, erst müssen alle Rahmen weg.
