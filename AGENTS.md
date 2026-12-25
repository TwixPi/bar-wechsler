# Für KIs, die an diesem Code arbeiten

- Klein halten. Drei Teile, eine Aufgabe: Bars wechseln und einbauen. Nichts dazu, was niemand verlangt hat. Kein Internet, kein Konto, kein Schlüssel.
- **Nie ein Fenster auf dem PC des Nutzers öffnen.** Alles mit Fenster oder OBS nur so: `python werkzeug/unsichtbar.py --kopie --sek 110 -- python test/obstest.py <dll> <ordner>`. Den Starter nicht umgehen.
- Prüfen: `python werkzeug/unsichtbar.py --sek 60 -- python test/diensttest.py`, `python test/decktest.py`, dann der OBS-Test. Danach die Bilder im Ergebnisordner ansehen, nicht nur „ok“ lesen.
- Das Plugin baut GitHub bei jedem Hochladen. Erst auf den Zweig `bau`, auf `main` nur, was grün ist.
- Was eine KI beim Benutzen wissen muss, steht in `dienst/src/anleitung.md`. Werkzeuge stehen einmal in `dienst/src/ki.rs` und gelten für MCP und API.
- Fallen: In OBS dauert ein `fetch` auf eine fehlende Datei 2,6 s. Hängt eine Bar, hängt der Browserprozess aller Bars, erst müssen alle Rahmen weg.
