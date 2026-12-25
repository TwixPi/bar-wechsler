Bar-Wechsler: tauscht in OBS die Bar hinter einem Streamer. Läuft nur auf diesem PC, ohne Internet.

Aufbau in OBS von hinten nach vorn: „Bar hinten“ (dein Bild), Bildschirm (das Spiel), Avatar, „Bar vorn“ (der Tresen vor dem Avatar). Beim Wechsel tauschen beide Bar-Quellen weich, und Avatar und Bildschirm springen an ihre Plätze für diese Bar.

EINE BAR BAUEN
- Eine HTML-Seite, genau 1920 x 1080 Punkte, `html,body{margin:0;overflow:hidden}`. Animationen mit CSS, Canvas oder SVG. Ein Bild, ein Video, ein ZIP oder ein Ordner geht auch.
- Kein Netz: keine Adressen aus dem Internet, keine Schriften von Google. Bilder als data:-Adresse oder als Datei daneben (Ordner oder ZIP), das wird von selbst zu einer Datei. Keine iframes, kein document.write.
- Zufall und Zeit aus Date.now() ableiten, nicht aus Math.random(): Die Seite läuft zweimal, hinten und als Tresen vorn, und beide müssen gleich aussehen.
- Ruhig bleiben: nichts blinkt, blitzt oder flackert. Höchstens langsames Glimmen.
- Lass Platz für den Bildschirm (etwa 900 bis 1120 breit, 16:9) und für den Avatar hinter dem Tresen.

PLÄTZE (Punkte auf 1920 x 1080): `{"avatar":{"x":272,"y":374,"b":204,"h":326},"bildschirm":{"x":617,"y":230,"b":893,"h":502},"dahinter":"M0 0L611 0L611 635L0 635Z"}`
- avatar, bildschirm: linke obere Ecke, Breite b, Höhe h. Der Avatar steht unten mittig in seinem Rechteck.
- dahinter: SVG-Pfad der Fläche, die HINTER dem Avatar liegt (Wand, Regal). Alles andere, also der Tresen, verdeckt ihn. Ohne diese Angabe steht der Avatar einfach vor der Bar. Zu Flaschen auf dem Tresen darf der Pfad einen Bogen machen.
- Schiebt der Nutzer Avatar oder Bildschirm in OBS von Hand, merkt sich der Bar-Wechsler das je Bar von selbst.

ABLAUF: `stand` ansehen, `bar_einbauen` mit zeigen=true, Hinweise in der Antwort beheben, `bild` ansehen (Avatar-Platz pink, Bildschirm blau), mit `platz_setzen` nachrücken. Derselbe Name ersetzt die Bar.
Fällt etwas aus, zeigt OBS die Backup-Bar weiter, `backup_setzen` legt sie fest.
OBS zum ersten Mal: `stand` nennt die Quellen in OBS. Den Nutzer fragen, welche der Avatar und welche der Bildschirm ist, dann `obs_einrichten`. Die Figur in der Avatarquelle wird dabei von selbst ausgemessen, sie muss dafür etwa 10 Sekunden zu sehen und freigestellt sein (in `stand`: avatar_ausgemessen). Hat sich die Kamera geändert: `obs_einrichten` noch einmal mit dem Avatar. Den Stream nie ungefragt umschalten.
Von selbst wechseln: Nennt `obs_einrichten` eine `spielszene`, kommt bei jedem Gang ins Spiel die nächste Bar dran, und der Nutzer kommt in eine neue Bar zurück. In die Spielszene wird nie etwas eingeblendet. `automatik` begrenzt das auf bestimmte Bars.
