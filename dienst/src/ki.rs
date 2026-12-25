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
    json!([
        {"name": "stand", "description": "Welche Bars es gibt, welche läuft, was das Backup ist und welche Szenen und Quellen OBS hat.", "inputSchema": felder(&[], json!({})), "annotations": {"readOnlyHint": true}},
        {"name": "wechseln", "description": "Zeigt eine andere Bar. Das ist sofort im Stream zu sehen.", "inputSchema": felder(&["bar"], json!({"bar": bar}))},
        {"name": "bar_einbauen", "description": "Baut eine Bar ein oder ersetzt sie. Genau eins von html oder pfad angeben. Die Antwort nennt, was darin nicht gehen wird.", "inputSchema": felder(&["name"], json!({"name": {"type": "string"}, "html": {"type": "string", "description": "Die ganze Seite"}, "pfad": {"type": "string", "description": "Datei (HTML, ZIP, Bild, Video) oder Ordner auf diesem PC"}, "avatar": r, "bildschirm": r, "dahinter": pfad, "davor": pfad, "zeigen": {"type": "boolean", "description": "Danach gleich zeigen"}}))},
        {"name": "bar_lesen", "description": "Der HTML-Code einer Bar, um sie zu ändern oder als Vorlage. Kann über 1 MB groß sein.", "inputSchema": felder(&["bar"], json!({"bar": bar, "ohne_bilder": {"type": "boolean", "description": "Eingebettete Bilder durch … ersetzen (ab Werk an)"}})), "annotations": {"readOnlyHint": true}},
        {"name": "platz_setzen", "description": "Rückt Avatar, Bildschirm oder die Fläche hinter dem Avatar für eine Bar zurecht.", "inputSchema": felder(&["bar"], json!({"bar": bar, "avatar": r, "bildschirm": r, "dahinter": pfad, "davor": pfad, "name": {"type": "string"}}))},
        {"name": "bild", "description": "Bild der Bar, wie OBS sie gerade zeigt. Avatar-Platz pink, Bildschirm blau eingezeichnet. Nie mit Inhalten vom Bildschirm des Nutzers.", "inputSchema": felder(&[], json!({})), "annotations": {"readOnlyHint": true}},
        {"name": "backup_setzen", "description": "Diese Bar springt ein, wenn eine andere nicht lädt oder hängt.", "inputSchema": felder(&["bar"], json!({"bar": bar}))},
        {"name": "bar_weglegen", "description": "Nimmt eine Bar aus der Liste. Sie bleibt im Ordner „weg“ erhalten.", "inputSchema": felder(&["bar"], json!({"bar": bar}))},
        {"name": "obs_einrichten", "description": "Sagt dem OBS-Plugin, in welche Szene die Bar gehört und wie die Quellen von Avatar und Bildschirm heißen (Namen aus stand). Die Szene wird bei Bedarf angelegt, vorhandene Quellen werden dazugelegt.", "inputSchema": felder(&[], json!({"szene": {"type": "string", "description": "ab Werk „Bar“"}, "avatar": {"type": "string"}, "bildschirm": {"type": "string"}, "spielszene": {"type": "string", "description": "OBS-Szene, in der gespielt wird. Jedes Mal, wenn sie ins Bild kommt, wechselt im Hintergrund die Bar. In diese Szene wird nichts gelegt. Leer schaltet das aus"}, "automatik": {"type": "array", "items": {"type": "string"}, "description": "Nur diese Bars kommen dabei der Reihe nach dran. Leer: alle"}}))}
    ])
}
fn kuerze(t: &str) -> String {
    let r = regex::Regex::new(r"(data:[\w/+.-]+;base64,)[A-Za-z0-9+/=]{40,}").unwrap();
    r.replace_all(t, "$1…").into_owned()
}
pub fn tu(was: &str, v: &Value) -> Erg<Antwort> {
    let t = |k: &str| v[k].as_str().filter(|x| !x.is_empty()).ok_or_else(|| format!("Es fehlt „{k}“."));
    Ok(Antwort::Daten(match was {
        "stand" => kern::stand(),
        "wechseln" => kern::wechsle(t("bar")?)?,
        "bar_einbauen" => {
            let d = match (v["html"].as_str(), v["pfad"].as_str()) {
                (Some(h), None) => kern::aus_bytes(h.as_bytes())?,
                (None, Some(p)) => kern::von_platte(std::path::Path::new(p))?.0,
                _ => return Err("Genau eins von „html“ oder „pfad“ angeben.".into()),
            };
            kern::einbauen(t("name")?, &d, v, v["zeigen"].as_bool().unwrap_or(false))?
        }
        "bar_lesen" => {
            let h = kern::lesen(t("bar")?)?;
            return Ok(Antwort::Text(if v["ohne_bilder"].as_bool().unwrap_or(true) { kuerze(&h) } else { h }));
        }
        "platz_setzen" => kern::platz(t("bar")?, v)?,
        "bild" => return kern::bild().map(Antwort::Bild),
        "backup_setzen" => kern::backup(t("bar")?)?,
        "bar_weglegen" => kern::weg(t("bar")?)?,
        "obs_einrichten" => kern::einrichten(v)?,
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
