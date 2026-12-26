//! Was eine KI tun kann. Einmal beschrieben, zweimal angeboten: als MCP (Bar-Wechsler.exe mcp) und als API auf diesem PC.
use crate::kern::{self, Erg};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use std::io::{BufRead, Write};
pub const ANLEITUNG: &str = include_str!("anleitung.md");
pub enum Antwort {
    Daten(Value),
    Text(String),
    Bild(Vec<u8>),
}
fn felder(pflicht: &[&str], v: Value) -> Value {
    json!({"type": "object", "properties": v, "required": pflicht, "additionalProperties": false})
}
pub fn werkzeuge() -> Value {
    let bar = json!({"type": "string", "description": "Kennung oder Name der Bar, etwa halloween"});
    let r = json!({"type": "object", "description": "Punkte auf 1920 x 1080: x, y, b (Breite), h (Höhe)"});
    let pfad = json!({"type": "string", "description": "SVG-Pfad"});
    let hoch = json!({"type": "object", "description": "Plätze für die Hochkant-Fassung auf 1080 x 1920: avatar, bildschirm, alerts", "properties": {"avatar": r, "bildschirm": r, "alerts": r}});
    let saison = json!({"type": ["object", "boolean"], "description": "Wann der Zufall diese Bar zeigt: {\"von\": \"10-15\", \"bis\": \"11-02\"} (Monat-Tag). false: immer"});
    let lesend = json!({"readOnlyHint": true});
    json!([
        {"name": "stand", "description": "Welche Bars es gibt, welche läuft, Schalter, und welche Szenen und Quellen OBS hat.", "inputSchema": felder(&[], json!({})), "annotations": lesend},
        {"name": "pruefen", "description": "Geht die ganze Einrichtung durch. Nennt Fehler, Hinweise und Fragen, die nur der Nutzer beantworten kann.", "inputSchema": felder(&[], json!({})), "annotations": lesend},
        {"name": "obs_einrichten", "description": "Baut alles in OBS ein oder ändert es. Nur angegebene Felder ändern sich. Sichert beim ersten Mal alle Szenensammlungen. Geht nicht, während gestreamt oder aufgenommen wird. Es legt eigene Szenen an. In Szenen des Nutzers kommt nie etwas hinein.", "inputSchema": felder(&[], json!({
            "szene": {"type": "string", "description": "Name der neuen Szene für die Bar. Ab Werk „Bar“. Hat er schon eine mit diesem Namen, einen anderen nehmen"},
            "avatar": {"type": "string", "description": "Name der Quelle mit dem Avatar"},
            "bildschirm": {"type": "string", "description": "Name der Quelle mit Spiel oder Bildschirm"},
            "alerts": {"type": "array", "items": {"type": "string"}, "description": "Namen der vorhandenen Alert-Quellen selbst, nie eine Szene, in der sie liegen. Die Liste ersetzt die bisherige, was fehlt, kommt aus unseren Szenen heraus. Sie bleiben, was sie sind, und stehen erst einmal genau dort, wo der Nutzer sie hat"},
            "hochkant": {"type": ["boolean", "string"], "description": "true: eigene Hochkant-Szene „Bar hochkant“ anlegen, seine bleiben unberührt. In der Bar schaltet Aitum von selbst darauf, danach zurück. Statt true geht ein eigener Name. false: kein Hochkant"},
            "hochkant_immer": {"type": "boolean", "description": "true: Hochkant läuft immer die Bar, auch beim Spielen. false: beim Spielen läuft wieder seine eigene Hochkant-Szene. Ohne Angabe: true, wenn er keine eigene mit Inhalt hat"},
            "chat": {"type": "string", "description": "Twitch-Kanal, dessen Chat auf der Tafel steht. Leer: kein Chat"}}))},
        {"name": "szene_importieren", "description": "Macht aus einer Szene, die der Nutzer schon hat, eine Bar: Alles hinter dem Avatar wird das hintere Bild, alles davor das vordere, Avatar, Bildschirm und Alerts behalten genau ihren Platz. GIFs und Videos (WebM, MP4) bewegen sich weiter, auch aus Szenen in der Szene. Was stehen bleibt, etwa HTML-Teile, nennt die Antwort mit Datei und Platz. Seine Szene bleibt unverändert. Wird von selbst das Backup.", "inputSchema": felder(&["name", "szene"], json!({"name": {"type": "string", "description": "Wie die Bar heißen soll"}, "szene": {"type": "string"}, "hochkant_szene": {"type": "string", "description": "Seine Hochkant-Szene dazu, falls er eine hat"}, "avatar": {"type": "string", "description": "Name in OBS, falls noch nicht eingerichtet"}, "bildschirm": {"type": "string"}, "alerts": {"type": "array", "items": {"type": "string"}}, "weglassen": {"type": "array", "items": {"type": "string"}, "description": "Weitere Quellen, die nicht mit aufs Bild sollen, etwa Chat, Timer, Zähler"}, "backup": {"type": "boolean", "description": "ab Werk an"}}))},
        {"name": "alert_ausmessen", "description": "Sieht 25 Sekunden zu, wo in der Alert-Quelle etwas erscheint. Erst dieses Werkzeug starten, dann löst der Nutzer einen Test-Alert aus. Danach steht der Alert in jeder Bar an ihrem Platz für Alerts.", "inputSchema": felder(&["name"], json!({"name": {"type": "string"}}))},
        {"name": "obs_ausbauen", "description": "Nimmt alles wieder aus OBS heraus und stellt Avatar, Bildschirm und Alerts zurück. Nur auf Wunsch des Nutzers.", "inputSchema": felder(&[], json!({}))},
        {"name": "wechseln", "description": "Zeigt eine andere Bar. Das ist sofort im Stream zu sehen.", "inputSchema": felder(&["bar"], json!({"bar": bar}))},
        {"name": "zufall", "description": "Zeigt sofort eine zufällige andere Bar. Jede kommt einmal dran, bevor sich eine wiederholt.", "inputSchema": felder(&[], json!({}))},
        {"name": "schalter", "description": "Aufzugtor, Zufall und Update-Hinweise ein- oder ausschalten. Zufall: Verlässt der Nutzer die Bar, kommt im Hintergrund eine andere dran.", "inputSchema": felder(&[], json!({"aufzug": {"type": "boolean"}, "zufall": {"type": "boolean"}, "updates": {"type": "boolean"}, "ohne": {"type": "array", "items": {"type": "string"}, "description": "Bars, die der Zufall auslässt"}}))},
        {"name": "bar_einbauen", "description": "Baut eine Bar ein oder ersetzt sie (gleicher Name oder gleiche id). Genau eins von html oder pfad angeben. Die Antwort nennt, was darin nicht gehen wird. Die alte Fassung wird aufgehoben: bar_zurueck. Was der Nutzer in OBS verschoben hat, bleibt, außer du gibst dafür neue Plätze an.", "inputSchema": felder(&["name"], json!({"name": {"type": "string"}, "html": {"type": "string", "description": "Die ganze Seite. Bilder aus bar_lesen als Platzhalter BILD_… stehen lassen, die echten kommen von selbst wieder hinein"}, "vorn": {"type": "string", "description": "Nur, was vor dem Avatar liegt, sonst durchsichtig. Ohne Angabe bleibt der vorhandene Tresen, leer nimmt ihn weg"}, "hoch_html": {"type": "string", "description": "Hochkant-Seite, nur zusammen mit hoch_vorn_html"}, "hoch_vorn_html": {"type": "string"}, "pfad": {"type": "string", "description": "Datei (HTML, ZIP, Bild, Video) oder Ordner auf diesem PC. Darin auf Wunsch platz.json, vorn.html, hoch.html mit hoch-vorn.html"}, "avatar": r, "bildschirm": r, "alerts": r, "chat": r, "hoch": hoch, "saison": saison, "dahinter": pfad, "davor": pfad, "zeigen": {"type": "boolean", "description": "Danach gleich zeigen"}}))},
        {"name": "bar_lesen", "description": "Der HTML-Code einer Bar, um sie zu ändern oder als Vorlage. Bilder stehen darin als Platzhalter BILD_…. So stehen lassen, bar_einbauen setzt sie wieder ein.", "inputSchema": felder(&["bar"], json!({"bar": bar, "teil": {"type": "string", "enum": ["bar", "vorn", "hoch", "hoch-vorn"], "description": "bar (ab Werk), vorn: der Tresen vor dem Avatar, hoch und hoch-vorn: Hochkant"}, "ohne_bilder": {"type": "boolean", "description": "ab Werk an. Aus: mit den vollen Bildern, oft über 1 MB"}})), "annotations": lesend},
        {"name": "bar_zurueck", "description": "Macht die letzte Änderung an einer Bar rückgängig. Zehn Fassungen werden aufgehoben.", "inputSchema": felder(&["bar"], json!({"bar": bar}))},
        {"name": "platz_setzen", "description": "Rückt Avatar, Bildschirm, Alerts, Chat oder die Fläche hinter dem Avatar für eine Bar zurecht.", "inputSchema": felder(&["bar"], json!({"bar": bar, "avatar": r, "bildschirm": r, "alerts": r, "chat": r, "hoch": hoch, "saison": saison, "dahinter": pfad, "davor": pfad, "name": {"type": "string"}}))},
        {"name": "bild", "description": "Bild der Bar, wie OBS sie gerade zeigt, samt Tresen davor. Rahmen zeigen nur die Plätze: Avatar pink, Bildschirm blau, Alerts gelb, Chat grün. Avatar, Spiel und Alerts selbst sind nie darauf. Richtig ist es, wenn die Bar das ganze Bild füllt und die Rahmen auf ihren Flächen sitzen. Hinter dem Bildschirm darf es schwarz sein.", "inputSchema": felder(&[], json!({"hochkant": {"type": "boolean"}})), "annotations": lesend},
        {"name": "backup_setzen", "description": "Diese Bar springt ein, wenn eine andere nicht lädt oder hängt.", "inputSchema": felder(&["bar"], json!({"bar": bar}))},
        {"name": "bar_weglegen", "description": "Nimmt eine Bar aus der Liste. Sie bleibt im Ordner „weg“ erhalten.", "inputSchema": felder(&["bar"], json!({"bar": bar}))}
    ])
}
pub fn tu(was: &str, v: &Value) -> Erg<Antwort> {
    let t = |k: &str| v[k].as_str().filter(|x| !x.is_empty()).ok_or_else(|| if v[k].is_null() || v[k] == "" { format!("Es fehlt „{k}“.") } else { format!("„{k}“ muss ein Text sein.") });
    Ok(Antwort::Daten(match was {
        "stand" => kern::stand(),
        "wechseln" => kern::wechsle(t("bar")?)?,
        "bar_einbauen" => {
            let teile: Vec<_> = [("vorn", "vorn.html"), ("hoch_html", "hoch.html"), ("hoch_vorn_html", "hoch-vorn.html")].into_iter().filter_map(|(k, n)| v[k].as_str().filter(|h| !h.trim().is_empty()).map(|h| (n, h))).collect();
            let (mut d, seiten) = match (v["html"].as_str(), v["pfad"].as_str()) {
                (Some(h), None) => (kern::aus_bytes(kern::mit_bildern(h)?.as_bytes())?, true),
                (None, Some(p)) if teile.is_empty() => (kern::von_platte(std::path::Path::new(p))?.0, false),
                (None, None) if !teile.is_empty() || v["vorn"].is_string() => (kern::aus_bytes(kern::lesen(t("name")?, "bar", true)?.as_bytes())?, true), // nur ein Teil einer vorhandenen Bar
                _ => return Err("Genau eins von „html“ oder „pfad“ angeben.".into()),
            };
            for (n, h) in teile {
                d.push((n.into(), kern::mit_bildern(h)?.into_bytes()));
            }
            kern::einbauen(t("name")?, &d, v, v["zeigen"].as_bool().unwrap_or(false), seiten)?
        }
        "bar_lesen" => return Ok(Antwort::Text(kern::lesen(t("bar")?, v["teil"].as_str().unwrap_or("bar"), !v["ohne_bilder"].as_bool().unwrap_or(true))?)),
        "bar_zurueck" => kern::zurueck(t("bar")?)?,
        "platz_setzen" => kern::platz(t("bar")?, v)?,
        "bild" => return kern::bild(v["hochkant"].as_bool().unwrap_or(false)).map(Antwort::Bild),
        "backup_setzen" => kern::backup(t("bar")?)?,
        "bar_weglegen" => kern::weg(t("bar")?)?,
        "obs_einrichten" => kern::einrichten(v)?,
        "obs_ausbauen" => kern::ausbauen()?,
        "pruefen" => kern::pruefen(),
        "szene_importieren" => kern::importieren(v)?,
        "alert_ausmessen" => kern::alert_messen(t("name")?)?,
        "zufall" => kern::zufall()?,
        "schalter" => kern::schalte(v)?,
        _ => return Err(format!("„{was}“ gibt es nicht.")),
    }))
}
/// MCP über Ein- und Ausgabe: kein Port, kein Schlüssel. Geht auch, wenn das Fenster zu ist
pub fn mcp() {
    let mut aus = std::io::stdout().lock();
    for z in std::io::stdin().lock().lines().map_while(Result::ok) {
        let Ok(q) = serde_json::from_str::<Value>(&z) else { continue };
        let Some(id) = q.get("id").filter(|i| !i.is_null()) else { continue };
        let p = &q["params"];
        let e = match q["method"].as_str().unwrap_or("") {
            "initialize" => Ok(json!({"protocolVersion": p["protocolVersion"].as_str().unwrap_or("2025-06-18"), "capabilities": {"tools": {}}, "serverInfo": {"name": "bar-wechsler", "version": env!("CARGO_PKG_VERSION")}, "instructions": ANLEITUNG})),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({"tools": werkzeuge()})),
            "tools/call" => Ok(match tu(p["name"].as_str().unwrap_or(""), &p["arguments"]) {
                Ok(Antwort::Daten(d)) => json!({"content": [{"type": "text", "text": serde_json::to_string_pretty(&d).unwrap()}]}),
                Ok(Antwort::Text(t)) => json!({"content": [{"type": "text", "text": t}]}),
                Ok(Antwort::Bild(b)) => json!({"content": [{"type": "image", "mimeType": "image/png", "data": STANDARD.encode(b)}]}),
                Err(f) => json!({"isError": true, "content": [{"type": "text", "text": f}]}),
            }),
            m => Err(json!({"code": -32601, "message": format!("Unbekannt: {m}")})),
        };
        let mut a = json!({"jsonrpc": "2.0", "id": id});
        match e {
            Ok(r) => a["result"] = r,
            Err(f) => a["error"] = f,
        }
        if writeln!(aus, "{a}").and_then(|_| aus.flush()).is_err() {
            return;
        }
    }
}
