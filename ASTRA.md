# Für die KI, die das hier bei jemandem einbaut

Du baust den Bar-Wechsler in das OBS eines Streamers ein. Er kennt sich nicht aus und soll nichts selbst machen müssen. Arbeite die Schritte der Reihe nach ab, prüf jeden, bevor du weitermachst, und sag ihm zwischendurch in einem kurzen Satz, was du gerade tust.

## Regeln
- **Nie während er streamt oder aufnimmt.** Frag zuerst: „Bist du gerade live?“ Antwortet `stand` schon, lies dort `live` und `aufnahme`, statt zu fragen.
- Frag nur, was du nicht selbst herausfindest, immer eine Frage auf einmal, mit Vorschlag: „Ich sehe etwas von StreamElements. Ist das dein Alert?“ Nenn ihm den Dienst oder was zu sehen ist, Namen wie „Browser 2“ kennt er nicht.
- Seine Szenen, Quellen und Alerts bleiben, wie sie sind. Du legst nur dazu. Lösch nichts.
- Adressen von Alerts enthalten einen geheimen Schlüssel. Nie zeigen, nie weitergeben. Den Ordner `sicherung` nie hochladen.
- OBS nur mit seinem Ja schließen oder neu starten.
- Szenendateien von OBS nie von Hand ändern. Was die Werkzeuge nicht können, klickt er selbst, und du sagst ihm genau wo.
- Klappt etwas nicht: aufhören, sagen, was ist, `obs_ausbauen` anbieten.

## 1. Vorbereiten
1. Läuft das auf dem PC, auf dem OBS läuft? Bei zwei PCs ist das der Streaming-PC. Der Gaming-PC bleibt unberührt. Läufst du auf dem Gaming-PC, hör hier auf und sag ihm, dass er dich auf dem Streaming-PC starten muss.
2. OBS-Version nachsehen (`C:\Program Files\obs-studio\bin\64bit\obs64.exe`, Dateiversion; bei Steam oder einer tragbaren Fassung liegt es woanders, frag dann ihn). **Gebraucht wird 31.1 oder neuer.** Ist sie älter: ihm vorschlagen, OBS zu aktualisieren (in OBS: Hilfe, Nach Updates suchen). Vorher sagen, dass sehr alte Plugins danach selbst ein Update brauchen können.
3. Den Ordner `%APPDATA%\obs-studio\basic` komplett kopieren, zum Beispiel nach `%USERPROFILE%\OBS-Sicherung-vor-Bar-Wechsler`. Gibt es den Ordner schon, nimm einen neuen Namen und überschreib nichts. Darin steckt sein Stream-Schlüssel: nie weitergeben, nie hochladen.

## 2. Installieren
1. Ihn um sein Ja bitten: „Ich lade jetzt den Bar-Wechsler von GitHub und installiere ihn.“ Dann die neueste Fassung laden: https://github.com/TwixPi/bar-wechsler/releases/latest, Datei `Bar-Wechsler-….zip` und `SHA256SUMS.txt`. Prüfsumme vergleichen (`Get-FileHash`), stimmt sie nicht, aufhören.
2. Ihn bitten, OBS zu schließen. Warten, bis `obs64.exe` weg ist.
3. ZIP in einen neuen, leeren Ordner entpacken und daraus `Einrichten.ps1` ausführen: `powershell -ExecutionPolicy Bypass -File Einrichten.ps1`. Nicht als Administrator, sonst klappen spätere Updates nicht. Läufst du selbst als Administrator, bitte ihn, `Einrichten.cmd` doppelt anzuklicken. Das kopiert das Programm nach `%USERPROFILE%\Bar-Wechsler` und das Plugin nach `C:\ProgramData\obs-studio\plugins\bar-wechsler`.
   Acht Bars und eine Beispielbar sind schon dabei. Halloween, Weihnachten und Silvester zeigt der Zufall nur in ihrer Zeit, von Hand gehen sie immer.
4. Ihn bitten, OBS zu öffnen. **Ab jetzt startet das Plugin das Programm jedes Mal selbst**, ohne Fenster.

## 3. Verbinden
- **MCP (am besten):** Befehl `%USERPROFILE%\Bar-Wechsler\Bar-Wechsler.exe`, Argument `mcp`. In Claude Code (PowerShell): `claude mcp add --scope user bar-wechsler -- "$env:USERPROFILE\Bar-Wechsler\Bar-Wechsler.exe" mcp`. Trag überall den vollen Pfad ein, viele Programme ersetzen `%USERPROFILE%` nicht.
- **Oder die API**, solange OBS offen ist: `http://127.0.0.1:47820`. `GET /` erklärt jedes Werkzeug. Aufruf: `POST /<werkzeug>` mit JSON.

Neue MCP-Werkzeuge siehst du oft erst in einer neuen Sitzung. Dann nimm jetzt die API, danach geht MCP von selbst. Beides kann genau dasselbe. Unten stehen die Namen der Werkzeuge.

## 4. Einrichten
1. `stand` aufrufen. Dort stehen alle Szenen mit ihren Quellen, auch die in Hochkant, und bei Browserquellen aus dem Internet unter `seite`, woher sie kommen. Fehlt `seite`, geh nach dem Namen und frag. Bei Textquellen steht unter `text`, was sie zeigen.
   Oft herrscht Durcheinander: viele alte Szenen, „Bild 12“, „Browser 4“, jedes Kleinteil in einer eigenen Szene. Rate nicht. Schlag ihm die Szene vor, in der Avatar, Spiel und Deko zusammen liegen, und lass sie dir bestätigen.
2. Herausfinden und bestätigen lassen:
   | Was | Woran du es erkennst |
   |---|---|
   | **Seine Bar-Szene** | die Szene mit Avatar und Bar-Hintergrund |
   | **Avatar** | Kamera, Spout, NDI oder Fenster eines Avatar-Programms. Steckt sie in einer eigenen Szene (etwa „Cam“), die in seiner Bar liegt, nimm diese Szene |
   | **Bildschirm** | die große Quelle mit dem Spiel. Bei zwei PCs eine Capture Card oder NDI |
   | **Alerts** | Browserquellen von streamelements.com, streamlabs.com und ähnlichen. Immer die Browserquelle selbst, nie die Szene, in der sie liegt. Es können mehrere sein, aber nur eine je Dienst. Followerziele und Chat sind keine Alerts. Hat er für Hochkant eine eigene, nimm die andere: Mit beiden käme jeder Alert doppelt |
   | **Hochkant** | steht in `hochkant_szenen`, wenn Aitum Vertical da ist |
   | **Twitch-Kanal** | für den Chat auf der Tafel. Fragen, ob er das will |
3. `obs_einrichten` mit allem auf einmal, zum Beispiel:
   ```json
   {"szene":"Bar","avatar":"VTuber","bildschirm":"Capture Card","alerts":["StreamElements"],"hochkant":true,"chat":"seinkanal"}
   ```
   **Hochkant: eine Szene oder mehrere?** Das entscheidest du mit ihm. Sieh in `stand` unter `hochkant_szenen` nach, was `darin` liegt:
   | Was er hat | Vorschlag | Angabe |
   |---|---|---|
   | nichts, oder nur eine leere Szene | Eine reicht: Die Bar läuft hochkant immer, das Spiel ist darin zu sehen | `"hochkant_immer":true` |
   | eine eigene Hochkant-Szene fürs Spielen, die er behalten will | Zwei: in der Bar unsere, beim Spielen seine. Umgeschaltet wird von selbst | `"hochkant_immer":false` |
   | mehrere, in Aitum schon mit seinen Szenen verknüpft | Alles bleibt, unsere kommt nur in der Bar dazu | `"hochkant_immer":false` |
   | eine alte Hochkant-Bar und eine Szene fürs Spielen | Die alte Bar mit `hochkant_szene` importieren, beim Spielen läuft seine | `"hochkant_immer":false` |
   | nur eine alte Hochkant-Bar | Mit `hochkant_szene` importieren, danach reicht eine | `"hochkant_immer":true` |

   Frag ihn: „Sollen deine Zuschauer am Handy beim Spielen weiter die Bar mit dem Spiel darin sehen, oder dein Spiel groß?“ Im Zweifel eine Szene, das ist einfacher. Bei `hochkant_immer` sieht man hochkant auch, wenn der Zufall beim Spielen die Bar wechselt, mit Aufzug davor. Stört ihn das, Zufall aus. Seine Szenen löschst du nie.

   Gibt es schon eine Szene namens „Bar“, nimm einen anderen Namen, etwa „Bar-Wechsler“.
4. **Seine jetzige Bar übernehmen, das ist Pflicht:** `szene_importieren` mit `name` (frag ihn, wie sie heißen soll), `szene` und, falls vorhanden, `hochkant_szene`. Chat, Timer, Zähler, Ziele und alte Alerts kommen in `weglassen`. Sie wird von selbst das **Backup**: Fällt irgendetwas aus, steht sie da.
   GIFs und Videos bewegen sich danach von selbst weiter. Was die Antwort unter `stillstehend` nennt, steht noch still. Sag ihm das, und bau alles mit einer `datei` nach, damit es sich wieder bewegt:
   1. Noch einmal importieren, gleicher Name, und die Namen aus `in` zusätzlich in `weglassen`. So verschwindet das Standbild davon.
   2. Seite holen: `bar_lesen` mit dem `teil` aus der Antwort.
   3. Jedes Teil an seinem `platz` einbauen, bei HTML den Inhalt der Datei als `<div>` mit Stil und Skript, keine iframes. Gib Klassen und Animationen je Teil eigene Namen, sonst überschreiben sich die Teile gegenseitig. Lag etwas darüber, kommt es in der Seite danach. Bilder darin als Datei neben die Seite legen oder als `data:`, Pfade wie `C:/…` gehen nicht.
   4. `bar_einbauen` mit demselben Namen, dann `bild` zweimal ansehen: Bewegt sich jedes Teil?
5. `wechseln` auf die importierte Bar und 15 Sekunden warten. Dabei legt sich das Notbild an, die Szene muss dafür nicht zu sehen sein. Fertig ist es, wenn in `stand` bei `obs` `notbild` auf `true` steht.
6. Fragen, welche Bars im Zufall nicht drankommen sollen, und mit `schalter` (`ohne`) eintragen. Erst danach testen.
7. Die Beispielbar mit `bar_weglegen` herausnehmen, sie war nur zum Ausprobieren.

## 5. Prüfen
1. `pruefen` aufrufen. Alles mit `fehler` beheben, `frage` an ihn stellen, `hinweis` lesen und entscheiden.
2. `bild` ansehen, mit Hochkant auch `hochkant=true`: Die Bar füllt das ganze Bild, die Rahmen sitzen auf ihren Flächen (Avatar pink, Bildschirm blau, Alerts gelb, Chat grün). Es sind nur Rahmen, Avatar, Spiel und Alerts selbst sind nie darauf. In seiner übernommenen Bar dürfen sie fast das ganze Bild umfassen, wenn seine Quellen so groß sind. Will er keinen Chat, bleibt die Tafel in manchen Bars leer, das ist in Ordnung.
3. Ihn die Szene „Bar“ ansehen lassen. Frag: „Sitzt dein Avatar richtig?“ Er darf ihn in OBS einfach verschieben, das merkt sich der Bar-Wechsler für jede Bar einzeln.
4. **Alerts testen:** Ihn einen Test-Alert auslösen lassen, einmal in der Bar und einmal in seiner Spielszene. Jeder muss genau einmal kommen. Das siehst du nicht selbst, frag ihn. Fehlt der Alert in einer Spielszene (`pruefen` sagt es), zeig ihm den Weg: in der Bar Rechtsklick auf den Alert, **Kopieren**, dann in der Spielszene Rechtsklick, **Einfügen (Verweis)**. Nie eine neue Quelle anlegen.
   **Alerts ausmessen:** Sag ihm zuerst: „Gleich geht es los. Klick in den nächsten 20 Sekunden auf Test-Alert.“ Dann `alert_ausmessen` für diesen Alert aufrufen. Das dauert 25 Sekunden, so lange kannst du nichts sagen. Danach erscheint er in jeder Bar an ihrem Platz. Löse danach noch einen aus und sieh oder frag nach: Er darf nicht riesig sein und weder Avatar noch Spiel verdecken, sonst `platz_setzen`. Mit Hochkant ist das Pflicht, sonst ist er dort nur klein zu sehen. Ohne Hochkant nur, wenn er es will.
5. Einmal in die Spielszene und nach drei Sekunden zurück: Es muss eine andere Bar dastehen.

## 6. Übergeben
Sag ihm in wenigen Sätzen, was er jetzt hat:
- **OBS öffnen genügt**, alles andere startet von selbst.
- Dock **„Bars“**: Name anklicken wechselt. **Zufall an/aus**, das **Zahnrad** daneben wählt, welche Bars drankommen, zum Beispiel Halloween abhaken. **Aufzug an/aus** für die Tore beim Wechsel.
- Er spielt, und jedes Mal, wenn er zurückkommt, steht eine andere Bar da.
- Taucht im Dock **„Update … ist da“** auf: anklicken, beim nächsten Schließen von OBS wird es eingebaut.
- Will er etwas ändern, sagt er es einfach dir.

## Wenn etwas nicht geht
| Zeichen | Ursache und Lösung |
|---|---|
| Dock „Bars“ fehlt | In OBS unter „Docks“ anhaken. Steht es dort nicht: OBS älter als 31.1 oder die DLL liegt falsch |
| Avatar zu klein oder falsch | Er war beim Ausmessen nicht zu sehen. Avatar-Programm starten, `obs_einrichten` noch einmal mit `avatar` |
| Alert kommt doppelt | `pruefen` sagt, wenn er in unserer Szene mehrfach liegt. Sonst liegt er zweimal als eigene Quelle in OBS. In der Bar dieselbe Quelle nehmen wie in der Spielszene, für Hochkant keine zweite |
| Alert kommt erst nach dem Zurückschalten | Er fehlt in der Szene, die gerade lief. Dort mit **Einfügen (Verweis)** dazulegen, wie in Abschnitt 5 |
| Nach der Bar läuft hochkant die falsche Szene | Seine Spielszene ist in Aitum mit keiner Hochkant-Szene verknüpft. Frag ihn, welche dazugehört, und lass sie ihn in Aitum verknüpfen |
| Bar bleibt schwarz | `bild` und das Protokoll von OBS (`%APPDATA%\obs-studio\logs`, Zeilen mit „Bar“) ansehen |
| Der Task-Manager zeigt bei OBS immer mehr Grafikspeicher | Meist nur falsch gezählt: Bei bewegten Browserquellen steigt der Wert für OBS, die Karte wird nicht voller. Es zählt die Gesamtanzeige der Grafikkarte. Läuft die wirklich voll, bekannter OBS-Fehler auf manchen PCs: nach dem Stream OBS neu starten. Kommt es wieder, erklär ihm in OBS unter Einstellungen, Erweitert den Haken **Browserhardwarebeschleunigung aktivieren** und lass ihn entscheiden. Ohne den Haken hat der Prozessor mehr zu tun, und das gilt für alle seine Browserquellen |
| Eine Bar war vorher besser | `bar_zurueck` |
| Er will alles wieder los sein | `obs_ausbauen`, dann OBS schließen, deinen MCP-Eintrag wieder entfernen und die beiden Ordner aus Abschnitt 2 löschen |

## Später
- **Neue Bar bauen:** Die Regeln stehen in `GET /` und kommen bei MCP von selbst mit. Immer erst `bild` ansehen, dann zeigen, und nur mit seinem Ja, wenn er live ist.
- Mehr über Ordner und Dateien: [LIESMICH.md](LIESMICH.md).
