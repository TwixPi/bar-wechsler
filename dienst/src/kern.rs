//! Alles, was der Bar-Wechsler kann. Der Ordner ist die Schnittstelle: Fenster, API, KI, OBS-Plugin und Stream Deck lesen und schreiben dieselben Dateien.
use serde_json::{Value, json};
use std::{
    fs, io::{Cursor, Read},
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
pub type Erg<T> = Result<T, String>;
type Dateien = Vec<(String, Vec<u8>)>;
const GRENZE: u64 = 200 << 20;

pub fn endung(n: &str) -> String {
    n.rsplit('/').next().unwrap_or(n).rsplit_once('.').map_or(String::new(), |x| x.1.to_lowercase())
}
pub fn ordner() -> PathBuf {
    std::env::var_os("BARWECHSLER").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join("Bar-Wechsler"))
}
pub fn jetzt() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}
fn f<E: std::fmt::Display>(was: &str) -> impl Fn(E) -> String + '_ {
    move |e| format!("{was}: {e}")
}
/// Erst daneben schreiben, dann umbenennen: Niemand sieht je eine halbe Datei
pub fn schreibe(p: &Path, b: &[u8]) -> Erg<()> {
    let neu = p.with_extension(format!("neu{}", std::process::id()));
    fs::write(&neu, b).map_err(f("Schreiben"))?;
    let mut e = String::new();
    for _ in 0..20 {
        match fs::rename(&neu, p) {
            Ok(()) => return Ok(()),
            Err(x) => e = x.to_string(), // gerade liest jemand
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    let _ = fs::remove_file(&neu);
    Err(format!("Schreiben: {e}"))
}
fn lies_json(p: &Path) -> Value {
    // Tauscht sie gerade jemand aus, einen Augenblick später noch einmal. Fehlt sie wirklich, gleich zurück
    for _ in 0..12 {
        match fs::read_to_string(p) {
            Ok(t) => {
                if let Ok(v) = serde_json::from_str(t.trim_start_matches('\u{feff}')) {
                    return v;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Value::Null,
            Err(_) => {}
        }
        std::thread::sleep(Duration::from_millis(8));
    }
    Value::Null
}
fn schreibe_json(p: &Path, v: &Value) -> Erg<()> {
    schreibe(p, serde_json::to_string_pretty(v).unwrap().as_bytes())
}
pub fn kennung(name: &str) -> String {
    let mut o = String::new();
    for c in name.to_lowercase().chars() {
        match c {
            'ä' => o += "ae",
            'ö' => o += "oe",
            'ü' => o += "ue",
            'ß' => o += "ss",
            'a'..='z' | '0'..='9' => o.push(c),
            _ if !o.is_empty() && !o.ends_with('-') => o.push('-'),
            _ => {}
        }
    }
    o.chars().take(40).collect::<String>().trim_end_matches('-').to_string()
}
/// Die Seiten, die in OBS als Browserquellen liegen
fn seiten() -> Vec<(&'static str, String)> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let kopf = include_str!("../seiten/kopf.html").trim().replace('\\', "\\\\").replace('`', "\\`").replace("${", "\\${").replace("</script", "<\\/script");
    let buehne = include_str!("../seiten/buehne.html").replace("{{KOPF}}", &kopf);
    let d = |typ: &str, b: &[u8]| format!("data:{typ};base64,{}", STANDARD.encode(b));
    let tor = |hoch: bool, l: &[u8], r: &[u8]| {
        include_str!("../seiten/tor.html")
            .replace("{{SCHRIFT}}", &d("font/woff2", include_bytes!("../seiten/schmal.woff2")))
            .replace("{{TOR}}", include_str!("../seiten/tor.js"))
            .replace("{{HOCH}}", if hoch { "true" } else { "false" })
            .replace("{{L}}", &d("image/webp", l))
            .replace("{{R}}", &d("image/webp", r))
            .replace("{{SCHACHT}}", &d("image/webp", include_bytes!("../seiten/schacht.webp")))
    };
    let mut s: Vec<(&str, String)> = ["bar.html", "bar-vorn.html", "hoch.html", "hoch-vorn.html"].into_iter().map(|n| (n, buehne.clone())).collect();
    s.push(("tor.html", tor(false, include_bytes!("../seiten/tor-breit-l.webp"), include_bytes!("../seiten/tor-breit-r.webp"))));
    s.push(("tor-hoch.html", tor(true, include_bytes!("../seiten/tor-hoch-l.webp"), include_bytes!("../seiten/tor-hoch-r.webp"))));
    s.push(("chat.html", include_str!("../seiten/chat.html").into()));
    s.push(("kamera.html", include_str!("../seiten/kamera.html").into()));
    s
}
/// Beim Start: Ordner anlegen und die Seiten für OBS hinlegen
pub fn bereite() -> Erg<()> {
    let o = ordner();
    fs::create_dir_all(o.join("bars")).map_err(f("Ordner"))?;
    for (n, seite) in seiten() {
        if fs::read_to_string(o.join(n)).ok().as_deref() != Some(&seite) {
            schreibe(&o.join(n), seite.as_bytes())?;
        }
    }
    if !o.join("schalter.json").exists() {
        schreibe_json(&o.join("schalter.json"), &json!({"tor": true, "zufall": true, "ohne": []}))?;
    }
    let l = liste();
    if an()["bar"].as_str().is_none_or(|b| !l.iter().any(|x| x.0 == b)) && !l.is_empty() {
        setze(&l[0].0, None)?;
    }
    Ok(())
}
/// Kennung und Name aller Bars
pub fn liste() -> Vec<(String, String)> {
    let mut l: Vec<_> = fs::read_dir(ordner().join("bars"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("bar.html").is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| !n.starts_with('.'))
        .map(|id| (id.clone(), lies_json(&bar(&id).join("platz.json"))["name"].as_str().unwrap_or(&id).to_string()))
        .collect();
    l.sort_by_key(|x| x.1.to_lowercase());
    l
}
fn bar(id: &str) -> PathBuf {
    ordner().join("bars").join(id)
}
pub fn an() -> Value {
    lies_json(&ordner().join("an.json"))
}
fn finde(wer: &str) -> Erg<String> {
    let (l, k) = (liste(), kennung(wer));
    l.iter()
        .find(|(i, n)| *i == wer || n.to_lowercase() == wer.trim().to_lowercase() || (!k.is_empty() && *i == k))
        .or_else(|| {
            let mut t = l.iter().filter(|(i, n)| !k.is_empty() && (i.contains(&k) || kennung(n).contains(&k)));
            t.next().filter(|_| t.next().is_none())
        })
        .map(|x| x.0.clone())
        .ok_or_else(|| format!("„{wer}“ gibt es nicht. Da sind: {}", l.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(", ")))
}
fn setze(bar: &str, backup: Option<&str>) -> Erg<()> {
    let a = an();
    let b = backup.or(a["backup"].as_str()).filter(|b| self::bar(b).join("bar.html").is_file()).unwrap_or(bar);
    let vorlauf = if schalter()["aufzug"] == true { 1400 } else { 1000 }; // auf einem ausgelasteten PC braucht das Tor bis zu 1,2 s, bis es zu ist
    // „um“: In diesem Moment wechseln die Seiten in OBS und das Plugin stellt Avatar und Bildschirm um. So viel Zeit bleibt zum Laden
    schreibe_json(&ordner().join("an.json"), &json!({"bar": bar, "backup": b, "um": jetzt() + vorlauf, "nr": a["nr"].as_u64().unwrap_or(0) + 1}))
}
pub fn wechsle(wer: &str) -> Erg<Value> {
    let id = finde(wer)?;
    if an()["bar"] != id.as_str() {
        setze(&id, None)?;
    }
    Ok(json!({"an": id, "obs_offen": obs_offen()}))
}
pub fn backup(wer: &str) -> Erg<Value> {
    let id = finde(wer)?;
    let mut a = an();
    a["backup"] = json!(id);
    schreibe_json(&ordner().join("an.json"), &a)?;
    Ok(json!({"backup": id}))
}
fn obs() -> Value {
    lies_json(&ordner().join("obs.json"))
}
pub fn obs_offen() -> bool {
    obs()["zeit"].as_u64().is_some_and(|z| jetzt().saturating_sub(z) < 7000)
}
pub fn stand() -> Value {
    let (a, o) = (an(), obs());
    let mut l = vec![];
    for (id, n) in liste() {
        let p = lies_json(&bar(&id).join("platz.json"));
        l.push(json!({"id": id, "name": n, "avatar": p["avatar"], "bildschirm": p["bildschirm"], "alerts": p["alerts"], "chat": p["chat"], "saison": p["saison"], "eigene_hochkant_fassung": p["hoch"].is_object()}));
    }
    json!({"an": a["bar"], "backup": a["backup"], "bars": l, "obs": if obs_offen() { o } else { json!({"offen": false}) }, "schalter": schalter(), "eingerichtet": lies_json(&ordner().join("einrichtung.json")), "ordner": ordner(), "version": env!("CARGO_PKG_VERSION")})
}

// ---------- Einbauen
fn auspacken(b: &[u8], dateiname: &str) -> Erg<Dateien> {
    if b.starts_with(b"PK\x03\x04") {
        let mut z = zip::ZipArchive::new(Cursor::new(b)).map_err(f("ZIP"))?;
        let (mut d, mut summe) = (vec![], 0);
        if z.len() > 2000 {
            return Err("Das ZIP hat über 2000 Dateien.".into());
        }
        for i in 0..z.len() {
            let mut e = z.by_index(i).map_err(f("ZIP"))?;
            let n = e.name().map_err(f("ZIP"))?.replace('\\', "/");
            if e.is_dir() || n.starts_with("__MACOSX") || n.split('/').any(|t| t == "..") {
                continue;
            }
            let mut v = vec![];
            e.by_ref().take(GRENZE - summe + 1).read_to_end(&mut v).map_err(f("ZIP"))?;
            summe += v.len() as u64;
            if summe > GRENZE {
                return Err("Ausgepackt sind das über 200 MB.".into());
            }
            d.push((n, v));
        }
        return Ok(d);
    }
    let e = endung(&dateiname.replace('\\', "/"));
    let bild = b.starts_with(b"\x89PNG") || b.starts_with(b"\xff\xd8\xff") || b.starts_with(b"GIF8") || (b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP"));
    let film = b.starts_with(b"\x1a\x45\xdf\xa3") || b.get(4..8) == Some(b"ftyp");
    if bild || film {
        let n = format!("bild.{}", if !e.is_empty() { e } else if film { "webm".into() } else { "png".into() });
        let art = if film { format!("<video src=\"{n}\" autoplay loop muted></video>") } else { format!("<img src=\"{n}\" alt=\"\">") };
        let html = format!("<!doctype html><style>html,body{{margin:0;background:#000;overflow:hidden}}img,video{{display:block;width:1920px;height:1080px;object-fit:cover}}</style>{art}");
        return Ok(vec![("index.html".into(), html.into_bytes()), (n, b.to_vec())]);
    }
    match std::str::from_utf8(b) {
        Ok(t) if t.contains('<') => Ok(vec![("index.html".into(), b.to_vec())]),
        _ => Err("Das ist weder HTML noch ZIP, Bild oder Video.".into()),
    }
}
/// Liest eine Datei oder einen Ordner von der Platte
pub fn von_platte(p: &Path) -> Erg<(Dateien, String)> {
    let name = p.file_stem().and_then(|n| n.to_str()).unwrap_or("Bar").to_string();
    if !p.is_dir() {
        if fs::metadata(p).map_err(f("Datei"))?.len() > GRENZE {
            return Err("Die Datei hat über 200 MB.".into());
        }
        return Ok((auspacken(&fs::read(p).map_err(f("Datei"))?, &p.to_string_lossy())?, name));
    }
    let (mut d, mut offen, mut summe) = (vec![], vec![p.to_path_buf()], 0);
    while let Some(o) = offen.pop() {
        for e in fs::read_dir(o).map_err(f("Ordner"))?.flatten() {
            let q = e.path();
            if q.is_dir() {
                offen.push(q);
                continue;
            }
            summe += e.metadata().map_or(0, |m| m.len());
            if summe > GRENZE || d.len() > 2000 {
                return Err("Der Ordner ist zu groß (über 200 MB oder 2000 Dateien).".into());
            }
            d.push((q.strip_prefix(p).unwrap().to_string_lossy().replace('\\', "/"), fs::read(&q).map_err(f("Datei"))?));
        }
    }
    Ok((d, name))
}
pub fn aus_bytes(b: &[u8]) -> Erg<Dateien> {
    auspacken(b, "")
}
fn rechteck(v: &Value, was: &str) -> Erg<Value> {
    let z = |k: &str| v[k].as_f64().filter(|x| x.is_finite() && x.abs() < 8000.);
    match (z("x"), z("y"), z("b"), z("h").or_else(|| (was == "avatar").then(|| z("b").map(|b| b * 1.6))?)) {
        (Some(x), Some(y), Some(b), Some(h)) if b >= 10. && h >= 10. => Ok(json!({"x": x, "y": y, "b": b, "h": h.round()})),
        _ => Err(format!("{was} braucht x, y, b (Breite) und h (Höhe) in Punkten auf 1920 x 1080, hochkant auf 1080 x 1920.")),
    }
}
/// {"von": "10-15", "bis": "11-02"}: Monat und Tag, auch über den Jahreswechsel
fn saison(v: &Value) -> Erg<Value> {
    let gut = |k: &str| v[k].as_str().is_some_and(|x| x.len() == 5 && x.split_once('-').is_some_and(|(m, t)| m.parse().is_ok_and(|m: u32| (1..=12).contains(&m)) && t.parse().is_ok_and(|t: u32| (1..=31).contains(&t))));
    if gut("von") && gut("bis") { Ok(json!({"von": v["von"], "bis": v["bis"]})) } else { Err("„saison“ braucht von und bis als MM-TT, zum Beispiel 10-15 und 11-02.".into()) }
}
fn rechtecke(v: &Value) -> Erg<Value> {
    let mut o = json!({});
    for k in ["avatar", "bildschirm", "alerts"] {
        if v[k].is_object() {
            o[k] = rechteck(&v[k], k)?;
        }
    }
    Ok(o)
}
/// Gibt zurück, was in der Bar nicht gehen wird, damit eine KI es gleich beheben kann
pub fn einbauen(name: &str, d: &Dateien, platz: &Value, zeigen: bool) -> Erg<Value> {
    let id = kennung(name);
    if id.is_empty() {
        return Err("Der Name braucht mindestens einen Buchstaben oder eine Zahl.".into());
    }
    let mut seiten: Vec<_> = d.iter().map(|x| &x.0).filter(|n| endung(n) == "html").collect();
    seiten.sort_by_key(|n| (n.matches('/').count(), !n.ends_with("bar.html") && !n.ends_with("index.html"), n.len()));
    let start = seiten.first().ok_or("Darin ist keine HTML-Datei.")?.to_string();
    let wurzel = start.rsplit_once('/').map_or(String::new(), |x| format!("{}/", x.0));
    let (html, mut hinweise) = crate::einbetten::einbetten(d, &start);
    let vorn = d.iter().find(|x| x.0 == format!("{wurzel}vorn.html")).map(|x| crate::einbetten::einbetten(d, &x.0).0);
    let neben = |n: &str| d.iter().find(|x| x.0 == format!("{wurzel}{n}")).map(|x| crate::einbetten::einbetten(d, &x.0).0);
    let hoch = neben("hoch.html").zip(neben("hoch-vorn.html"));
    let alt = lies_json(&bar(&id).join("platz.json"));
    let dabei = ["platz.json", "plaetze.json"].iter().find_map(|n| d.iter().find(|x| x.0 == format!("{wurzel}{n}"))).and_then(|x| serde_json::from_slice::<Value>(&x.1).ok()).unwrap_or(Value::Null);
    let mut p = json!({"name": name.trim()});
    for k in ["alerts", "chat"] {
        if let Some(v) = [&platz[k], &dabei[k], &alt[k]].into_iter().find(|v| v.is_object()) {
            p[k] = rechteck(v, k)?;
        }
    }
    // Hochkant gilt nur mit eigenen Seiten. Wird nur die quere Seite ersetzt, bleibt die vorhandene
    let hat_hoch = hoch.is_some() || (alt["hoch"].is_object() && bar(&id).join("hoch.html").is_file());
    if let Some(v) = [&platz["hoch"], &dabei["hoch"], &alt["hoch"]].into_iter().find(|v| v.is_object()).filter(|_| hat_hoch) {
        p["hoch"] = rechtecke(v)?;
    } else if hoch.is_some() {
        return Err("Zu hoch.html gehört in platz.json „hoch“ mit avatar und bildschirm (Punkte auf 1080 x 1920).".into());
    }
    for k in ["avatar", "bildschirm"] {
        match [&platz[k], &dabei[k], &alt[k]].into_iter().find(|v| v.is_object()) {
            Some(v) => p[k] = rechteck(v, k)?,
            None => hinweise.push(format!("Kein Platz für „{k}“ angegeben. Beim Wechsel bleibt die Quelle, wo sie ist.")),
        }
    }
    if let Some(v) = [&platz["saison"], &dabei["saison"], &alt["saison"]].into_iter().find(|v| v.is_object()) {
        p["saison"] = saison(v)?;
    }
    for k in ["dahinter", "davor"] {
        if let Some(v) = [&platz[k], &dabei[k], &alt[k]].into_iter().find(|v| v.is_string()) {
            p[k] = v.clone();
        }
    }
    if vorn.is_some() {
        p["vorn"] = json!(true);
    }
    let ziel = bar(&id);
    let neu = !ziel.exists();
    fs::create_dir_all(&ziel).map_err(f("Ordner"))?;
    schreibe_json(&ziel.join("platz.json"), &p)?;
    match vorn {
        Some(v) => schreibe(&ziel.join("vorn.html"), v.as_bytes())?,
        None => drop(fs::remove_file(ziel.join("vorn.html"))),
    }
    if let Some((h, v)) = hoch {
        schreibe(&ziel.join("hoch.html"), h.as_bytes())?;
        schreibe(&ziel.join("hoch-vorn.html"), v.as_bytes())?;
    }
    if platz.is_object() {
        let _ = fs::remove_file(ziel.join("gemerkt.json"));
        let _ = fs::remove_file(ziel.join("hoch-gemerkt.json")); // neue Angaben gelten vor dem, was in OBS zuletzt verschoben wurde
    }
    schreibe(&ziel.join("bar.html"), html.as_bytes())?;
    if zeigen || an()["bar"] == id.as_str() {
        setze(&id, None)?;
    }
    Ok(json!({"id": id, "neu": neu, "an": an()["bar"] == id.as_str(), "hinweise": hinweise}))
}
pub fn platz(wer: &str, neu: &Value) -> Erg<Value> {
    let id = finde(wer)?;
    let q = bar(&id).join("platz.json");
    let mut p = lies_json(&q);
    if !p.is_object() {
        p = json!({"name": id});
    }
    for k in ["avatar", "bildschirm", "alerts", "chat"] {
        if neu[k].is_object() {
            p[k] = rechteck(&neu[k], k)?;
        }
    }
    if neu["saison"].is_object() {
        p["saison"] = saison(&neu["saison"])?;
    } else if neu["saison"] == false {
        p.as_object_mut().unwrap().remove("saison");
    }
    if neu["hoch"].is_object() {
        if !p["hoch"].is_object() {
            return Err("Diese Bar hat keine eigene Hochkant-Fassung. Hochkant liegt sie verkleinert in der Mitte, die Plätze ergeben sich daraus.".into());
        }
        for (k, v) in rechtecke(&neu["hoch"])?.as_object().unwrap() {
            p["hoch"][k] = v.clone();
        }
    }
    for k in ["dahinter", "davor", "name"] {
        if neu[k].is_string() {
            p[k] = neu[k].clone();
        }
    }
    schreibe_json(&q, &p)?;
    for n in ["gemerkt.json", "hoch-gemerkt.json"] {
        let _ = fs::remove_file(bar(&id).join(n));
    }
    if an()["bar"] == id.as_str() {
        setze(&id, None)?;
    }
    Ok(json!({"id": id, "avatar": p["avatar"], "bildschirm": p["bildschirm"], "alerts": p["alerts"], "chat": p["chat"], "hoch": p["hoch"]}))
}
pub fn lesen(wer: &str) -> Erg<String> {
    fs::read_to_string(bar(&finde(wer)?).join("bar.html")).map_err(f("Lesen"))
}
/// Legt die Bar nach „weg“, gelöscht wird nichts
pub fn weg(wer: &str) -> Erg<Value> {
    let id = finde(wer)?;
    if an()["bar"] == id.as_str() || an()["backup"] == id.as_str() {
        return Err("Die Bar läuft gerade oder ist das Backup. Erst eine andere nehmen.".into());
    }
    let ziel = ordner().join("weg");
    fs::create_dir_all(&ziel).map_err(f("Ordner"))?;
    let ziel = ziel.join(format!("{id}-{}", jetzt()));
    fs::rename(bar(&id), &ziel).map_err(f("Weglegen"))?;
    Ok(json!({"weg": id, "liegt_in": ziel}))
}
// ---------- Schalter und Befehle
pub fn schalter() -> Value {
    let v = lies_json(&ordner().join("schalter.json"));
    let ohne: Vec<Value> = v["ohne"].as_array().into_iter().flatten().map(|x| x["bar"].clone()).collect();
    json!({"aufzug": v["tor"].as_bool().unwrap_or(true), "zufall": v["zufall"].as_bool().unwrap_or(true), "ohne": ohne, "updates": v["updates"].as_bool().unwrap_or(true)})
}
pub fn schalte(v: &Value) -> Erg<Value> {
    let q = ordner().join("schalter.json");
    let mut s = lies_json(&q);
    if !s.is_object() {
        s = json!({"tor": true, "zufall": true, "ohne": []});
    }
    for (k, z) in [("aufzug", "tor"), ("zufall", "zufall"), ("updates", "updates")] {
        if let Some(b) = v[k].as_bool() {
            s[z] = json!(b);
        }
    }
    if let Some(l) = v["ohne"].as_array() {
        let l: Erg<Vec<Value>> = l.iter().map(|b| Ok(json!({"bar": finde(b.as_str().unwrap_or(""))?}))).collect();
        s["ohne"] = json!(l?);
    }
    schreibe_json(&q, &s)?;
    Ok(schalter())
}
fn befehl(v: Value) -> Erg<()> {
    if !obs_offen() {
        return Err("Dafür muss OBS mit dem Plugin offen sein.".into());
    }
    let mut v = v;
    v["nr"] = json!(jetzt());
    schreibe_json(&ordner().join("befehl.json"), &v)
}
pub fn zufall() -> Erg<Value> {
    let vor = an()["bar"].clone();
    befehl(json!({"tat": "zufall"}))?;
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(100));
        if an()["bar"] != vor {
            return Ok(json!({"an": an()["bar"]}));
        }
    }
    Err("Es gibt keine andere Bar, die der Zufall nehmen darf.".into())
}
pub fn ansicht(v: &str) -> Erg<Value> {
    let n = ["normal", "hochkant", "beides"].iter().position(|x| *x == v).ok_or("normal, hochkant oder beides.")?;
    if obs()["ansicht"].as_i64().unwrap_or(-1) < 0 {
        return Err("Es gibt keine Kamera-Szene. Dafür in obs_einrichten „hochkant“ und „kamera“ angeben.".into());
    }
    befehl(json!({"tat": "ansicht", "wert": n}))?;
    Ok(json!({"kamera_zeigt": v}))
}
pub fn alert_messen(name: &str) -> Erg<Value> {
    if !obs()["quellen"].as_array().into_iter().flatten().any(|q| q["name"] == name) {
        return Err(format!("Die Quelle „{name}“ gibt es in OBS nicht."));
    }
    befehl(json!({"tat": "alert_messen", "name": name}))?;
    for _ in 0..62 {
        std::thread::sleep(Duration::from_millis(500));
        match obs()["alert_messen"].as_str() {
            Some("fertig") => return Ok(json!({"ausgemessen": name, "hinweis": "Ab jetzt steht der Alert in jeder Bar an ihrem Platz für Alerts (stand: alerts bei jeder Bar). In seiner importierten Bar bleibt er, wo er war."})),
            Some("nichts gesehen") => return Err("In 25 Sekunden war kein Alert zu sehen. Er bleibt, wo der Nutzer ihn hat. Noch einmal versuchen: erst dieses Werkzeug starten, dann den Test-Alert auslösen.".into()),
            _ => {}
        }
    }
    Err("Das Plugin hat nicht geantwortet.".into())
}

pub fn updates() -> bool {
    lies_json(&ordner().join("schalter.json"))["updates"].as_bool().unwrap_or(true)
}

// ---------- Eine vorhandene Szene aus OBS als Bar
fn roh_als_png(n: &str) -> Erg<Vec<u8>> {
    let q = ordner().join(n);
    let mut b = fs::read(&q).map_err(f("Bild aus OBS"))?;
    let _ = fs::remove_file(&q);
    let zahl = |i: usize| b.get(i..i + 4).map_or(0, |x| u32::from_le_bytes(x.try_into().unwrap()));
    let (w, h) = (zahl(0), zahl(4));
    if w == 0 || b.len() != 8 + (w * h * 4) as usize {
        return Err("OBS hat kein Bild geliefert.".into());
    }
    let mut p = b.split_off(8);
    for x in p.chunks_exact_mut(4) {
        x.swap(0, 2);
        if x[3] > 0 && x[3] < 255 {
            for i in 0..3 {
                x[i] = (x[i] as u32 * 255 / x[3] as u32).min(255) as u8;
            }
        }
    }
    png_aus(&p, w, h)
}
fn png_aus(p: &[u8], w: u32, h: u32) -> Erg<Vec<u8>> {
    let mut aus = vec![];
    let mut e = png::Encoder::new(&mut aus, w, h);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().and_then(|mut s| s.write_image_data(p)).map_err(f("Bild"))?;
    Ok(aus)
}
/// Macht aus einer Szene in OBS eine Bar: alles hinter dem Avatar wird das hintere Bild, alles davor das vordere. Avatar, Bildschirm und Alerts bleiben draußen und behalten genau ihren Platz
pub fn importieren(v: &Value) -> Erg<Value> {
    if !obs_offen() {
        return Err("Dafür muss OBS mit dem Plugin offen sein.".into());
    }
    let t = |k: &str| v[k].as_str().unwrap_or("").to_string();
    let (name, e) = (t("name"), lies_json(&ordner().join("einrichtung.json")));
    let oder = |k: &str| if t(k).is_empty() { e[k].as_str().unwrap_or("").to_string() } else { t(k) };
    let liste_von = |k: &str| -> Value { v[k].as_array().into_iter().flatten().map(|x| json!({"name": x})).collect() };
    let alerts = if v["alerts"].is_array() { liste_von("alerts") } else { e["alerts"].clone() };
    let lies_szene = |szene: &str, hoch: bool| -> Erg<Value> {
        let _ = fs::remove_file(ordner().join("import.json"));
        let mut b = json!({"tat": "import", "szene": szene, "hoch": hoch, "avatar": oder("avatar"), "bildschirm": oder("bildschirm"), "ohne": liste_von("weglassen")});
        if alerts.is_array() {
            b["alerts"] = alerts.clone();
        }
        befehl(b)?;
        for _ in 0..60 {
            std::thread::sleep(Duration::from_millis(200));
            let i = lies_json(&ordner().join("import.json"));
            if i.is_object() {
                return i["fehler"].as_str().map_or(Ok(i.clone()), |x| Err(x.to_string()));
            }
        }
        Err("Das Plugin hat nicht geantwortet.".into())
    };
    let q = lies_szene(&t("szene"), false)?;
    let bild = |n: &str| format!("<!doctype html><style>html,body{{margin:0;overflow:hidden;background:transparent}}img{{display:block}}</style><img src=\"{n}\" alt=\"\">").into_bytes();
    let mut d: Dateien = vec![("bar.html".into(), bild("hinten.png")), ("hinten.png".into(), roh_als_png("import-hinten.roh")?)];
    let vorn = roh_als_png("import-vorn.roh")?;
    if q["vorn"] == true {
        d.push(("vorn.html".into(), bild("vorn.png")));
        d.push(("vorn.png".into(), vorn));
    }
    let kasten = |i: &Value, teiler: f64| -> Value {
        let mut o = json!({});
        for (k, r) in i["kasten"].as_object().into_iter().flatten() {
            let art = k.split(':').next().unwrap();
            let z = |n: &str| (r[n].as_f64().unwrap_or(0.) / teiler).round();
            if z("b") >= 10. && z("h") >= 10. && !o[art].is_object() {
                o[art] = json!({"x": z("x"), "y": z("y"), "b": z("b"), "h": z("h")});
            }
        }
        o
    };
    let mut p = kasten(&q, q["leinwand"].as_f64().unwrap_or(1920.) / 1920.);
    let mut h = Value::Null;
    if !t("hochkant_szene").is_empty() {
        h = lies_szene(&t("hochkant_szene"), true)?;
        d.push(("hoch.html".into(), bild("hoch-hinten.png")));
        d.push(("hoch-hinten.png".into(), roh_als_png("import-hinten.roh")?));
        d.push(("hoch-vorn.html".into(), bild("hoch-davor.png")));
        d.push(("hoch-davor.png".into(), roh_als_png("import-vorn.roh")?));
        p["hoch"] = kasten(&h, 1.);
    }
    let r = einbauen(&name, &d, &p, false)?;
    let id = r["id"].as_str().unwrap().to_string();
    // Genau die Plätze, Größen und Zuschnitte aus seiner Szene
    schreibe_json(&bar(&id).join("gemerkt.json"), &q["lagen"])?;
    if h.is_object() {
        schreibe_json(&bar(&id).join("hoch-gemerkt.json"), &h["lagen"])?;
    }
    if v["backup"].as_bool().unwrap_or(true) {
        backup(&id)?;
    }
    let bewegt: Vec<&Value> = q["quellen"].as_array().into_iter().flatten().filter(|x| x["rolle"].is_null() && x["sichtbar"] == true && !["image_source", "color_source", "text_gdiplus"].contains(&x["art"].as_str().unwrap_or(""))).collect();
    Ok(json!({"bar": r, "backup": an()["backup"], "stillstehend": bewegt, "hinweis": if bewegt.is_empty() { "Alles übernommen." } else { "Diese Teile bewegen sich in seiner Szene vielleicht, in der Bar stehen sie still. Liegt eine Datei dabei, lässt sich die Bar mit ihr nachbauen: bar_einbauen mit demselben Namen." }}))
}

// ---------- OBS einrichten, prüfen, wieder herausnehmen
fn obs_ordner() -> PathBuf {
    std::env::var_os("BARWECHSLER_OBS").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("obs-studio")).join("basic").join("scenes")
}
/// Kopiert alle Szenensammlungen von OBS. Darin stecken Adressen von Alerts mit Schlüssel, darum bleibt die Sicherung auf diesem PC
pub fn sichern() -> Erg<Value> {
    let ziel = ordner().join("sicherung").join(jetzt().to_string());
    fs::create_dir_all(&ziel).map_err(f("Sicherung"))?;
    let mut n = 0;
    for e in fs::read_dir(obs_ordner()).map_err(f("Szenen von OBS"))?.flatten() {
        if e.path().extension().is_some_and(|x| x == "json") {
            fs::copy(e.path(), ziel.join(e.file_name())).map_err(f("Sicherung"))?;
            n += 1;
        }
    }
    if n == 0 {
        return Err("Es gab keine Szenensammlung zum Sichern.".into());
    }
    Ok(json!({"gesichert": n, "in": ziel, "achtung": "Darin stehen geheime Schlüssel der Alerts. Nicht weitergeben, nicht hochladen."}))
}
fn nicht_live() -> Erg<()> {
    let o = obs();
    if !obs_offen() {
        return Err("OBS ist zu oder das Plugin fehlt. OBS öffnen, zehn Sekunden warten, noch einmal.".into());
    }
    if o["live"] == true || o["aufnahme"] == true {
        return Err("OBS streamt oder nimmt gerade auf. Das geht erst danach.".into());
    }
    Ok(())
}
/// Gibt es die Szenensammlung in OBS noch? Weiß es das Plugin nicht, gilt sie als da
fn sammlung_da(name: &str) -> bool {
    let o = obs();
    o["sammlungen"].as_array().is_none_or(|l| l.is_empty() || l.iter().any(|x| x["name"] == name))
}
pub fn einrichten(v: &Value) -> Erg<Value> {
    nicht_live()?;
    let q = ordner().join("einrichtung.json");
    let mut e = lies_json(&q);
    let sicherung = if ordner().join("vorher.json").exists() { Value::Null } else { sichern()? };
    if !e.is_object() || e["weg"] == true {
        e = json!({"szene": "Bar", "avatar": "", "bildschirm": "", "alerts": [], "hochkant": "", "chat": "", "kamera": ""});
    }
    if let Some(ja) = v["hochkant"].as_bool() {
        e["hochkant"] = json!(if ja { "Bar hochkant" } else { "" });
    }
    if let Some(ja) = v["kamera"].as_bool() {
        e["kamera"] = json!(if ja { "Bar-Kamera" } else { "" });
    }
    let (hier, dort) = (obs()["sammlung"].as_str().unwrap_or("").to_string(), e["sammlung"].as_str().unwrap_or("").to_string());
    if !dort.is_empty() && dort != hier && !sammlung_da(&dort) {
        let _ = fs::rename(ordner().join("vorher.json"), ordner().join(format!("vorher-{}.json", jetzt()))); // die Sammlung ist weg, dort ist nichts mehr zurückzubauen
    }
    if !dort.is_empty() && dort != hier && ordner().join("vorher.json").exists() {
        return Err(format!("Eingerichtet ist die Szenensammlung „{dort}“, offen ist „{hier}“. Erst in OBS dorthin wechseln, oder dort obs_ausbauen."));
    }
    e["sammlung"] = json!(hier);
    for k in ["szene", "avatar", "bildschirm", "hochkant", "kamera"] {
        if let Some(t) = v[k].as_str() {
            e[k] = json!(t);
        }
    }
    if let Some(t) = v["chat"].as_str() {
        let t = t.trim().trim_start_matches('#').rsplit('/').next().unwrap_or("").to_lowercase();
        if !t.is_empty() && !(3..=25).contains(&t.len()) {
            return Err("„chat“ ist der Name des Twitch-Kanals.".into());
        }
        e["chat"] = json!(t);
    }
    if let Some(l) = v["alerts"].as_array() {
        e["alerts"] = l.iter().filter_map(|x| x.as_str()).map(|x| json!({"name": x})).collect();
    }
    if v["avatar"].is_string() {
        let _ = fs::remove_file(ordner().join("figur.json")); // das Plugin misst die Figur neu aus
    }
    let nr = jetzt();
    e["nr"] = json!(nr);
    schreibe_json(&q, &e)?;
    for _ in 0..80 {
        std::thread::sleep(Duration::from_millis(250));
        if obs()["eingerichtet_nr"] == nr {
            break;
        }
    }
    Ok(json!({"eingerichtet": e, "sicherung": sicherung, "problem": obs()["problem"], "naechstes": "pruefen aufrufen, dann bild"}))
}
pub fn ausbauen() -> Erg<Value> {
    nicht_live()?;
    let q = ordner().join("einrichtung.json");
    let mut e = lies_json(&q);
    if !e.is_object() {
        return Err("In OBS ist nichts eingerichtet.".into());
    }
    if let Some(dort) = e["sammlung"].as_str().filter(|d| !d.is_empty() && obs()["sammlung"] != *d) {
        if !sammlung_da(dort) {
            let _ = fs::rename(ordner().join("vorher.json"), ordner().join(format!("vorher-{}.json", jetzt())));
            fs::remove_file(&q).map_err(f("Löschen"))?;
            return Ok(json!({"entfernt": true, "hinweis": format!("Die Szenensammlung „{dort}“ gibt es in OBS nicht mehr, mit ihr sind auch unsere Szenen weg. In der offenen Sammlung war nichts eingerichtet.")}));
        }
        return Err(format!("Eingerichtet ist die Szenensammlung „{dort}“. Erst in OBS dorthin wechseln."));
    }
    sichern()?;
    e["weg"] = json!(true);
    e["nr"] = json!(jetzt());
    schreibe_json(&q, &e)?;
    for _ in 0..40 {
        std::thread::sleep(Duration::from_millis(250));
        if !q.exists() {
            return Ok(json!({"entfernt": true, "hinweis": "Alle Szenen und Quellen des Bar-Wechslers sind aus OBS heraus, seine eigenen waren nie verändert. Für den Rest: OBS schließen, die Ordner Bar-Wechsler im Benutzerordner und C:\\ProgramData\\obs-studio\\plugins\\bar-wechsler löschen."}));
        }
    }
    Err("Das Plugin hat nicht geantwortet.".into())
}
/// Steckt die Quelle in der Szene, auch über verschachtelte Szenen?
fn steckt(szenen: &[(String, Vec<String>)], szene: &str, quelle: &str, tiefe: u8) -> bool {
    tiefe < 8 && szenen.iter().find(|s| s.0 == szene).is_some_and(|s| s.1.iter().any(|x| x == quelle || steckt(szenen, x, quelle, tiefe + 1)))
}
/// Geht alles durch, was beim Einrichten schiefgehen kann. „fehler“ muss behoben werden, „frage“ gehört an den Nutzer
pub fn pruefen() -> Value {
    let (o, e, mut l) = (obs(), lies_json(&ordner().join("einrichtung.json")), vec![]);
    let mut sag = |art: &str, t: String| l.push(json!({"art": art, "text": t}));
    if !obs_offen() {
        sag("fehler", "OBS ist zu oder das Plugin fehlt. Liegt bar-wechsler.dll in C:\\ProgramData\\obs-studio\\plugins\\bar-wechsler\\bin\\64bit? Das OBS muss 31.1 oder neuer sein.".into());
        return json!({"fertig": false, "punkte": l});
    }
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    if o["plugin"] != env!("CARGO_PKG_VERSION") {
        sag("fehler", format!("Das Plugin hat Version {}, das Programm {}. Beide aus demselben Paket nehmen.", text(&o["plugin"]), env!("CARGO_PKG_VERSION")));
    }
    let quellen: Vec<&Value> = o["quellen"].as_array().into_iter().flatten().collect();
    let szenen: Vec<(String, Vec<String>)> = o["szenen"].as_array().into_iter().flatten().map(|s| (text(&s["name"]), s["darin"].as_array().into_iter().flatten().map(|x| text(&x["name"])).collect())).collect();
    let szene = text(&e["szene"]);
    if szene.is_empty() || e["weg"] == true {
        sag("fehler", "In OBS ist noch nichts eingerichtet: obs_einrichten.".into());
    } else if e["sammlung"].as_str().is_some_and(|s| !s.is_empty() && o["sammlung"] != *s) {
        sag("fehler", format!("Eingerichtet ist die Szenensammlung „{}“, offen ist „{}“. {}", text(&e["sammlung"]), text(&o["sammlung"]), if sammlung_da(&text(&e["sammlung"])) { "In anderen Sammlungen tut der Bar-Wechsler nichts." } else { "Die eingerichtete gibt es nicht mehr: obs_einrichten in der offenen neu aufrufen." }));
    } else if !szenen.iter().any(|s| s.0 == szene) {
        sag("fehler", format!("Die Szene „{szene}“ fehlt in der offenen Szenensammlung „{}“.", text(&o["sammlung"])));
    }
    if let Some(p) = o["problem"].as_str() {
        sag("fehler", p.into());
    }
    for (k, was) in [("avatar", "der Avatar"), ("bildschirm", "der Bildschirm oder das Spiel")] {
        if text(&e[k]).is_empty() && !szene.is_empty() {
            sag("frage", format!("Welche Quelle ist {was}?"));
        }
    }
    if !text(&e["avatar"]).is_empty() && o["avatar_ausgemessen"] != true {
        sag("frage", "Der Avatar ist noch nicht ausgemessen. Er muss etwa zehn Sekunden freigestellt zu sehen sein. Läuft sein Programm?".into());
    }
    let alerts: Vec<String> = e["alerts"].as_array().into_iter().flatten().map(|x| text(&x["name"])).collect();
    let gemessen = lies_json(&ordner().join("ausschnitt.json"));
    for a in &alerts {
        let ohne: Vec<&str> = szenen.iter().filter(|s| !s.1.is_empty() && s.0 != text(&e["kamera"]) && !steckt(&szenen, &s.0, a, 0)).map(|s| s.0.as_str()).collect();
        if !ohne.is_empty() {
            sag("hinweis", format!("Der Alert „{a}“ liegt nicht in: {}. Kommt dort einer, zeigt OBS ihn erst beim Zurückschalten. Spielt er in einer davon, zeig ihm den Klickweg: in der Bar Rechtsklick auf den Alert, Kopieren, dann in der Spielszene Rechtsklick, Einfügen (Verweis). Nie eine neue Quelle anlegen.", ohne.join(", ")));
        }
        if quellen.iter().any(|q| q["name"] == a.as_str() && q["laedt_neu"] == true) {
            sag("fehler", format!("Der Alert „{a}“ lädt bei jedem Szenenwechsel neu. obs_einrichten noch einmal mit ihm aufrufen."));
        }
        if !gemessen[a].is_object() {
            sag("hinweis", format!("Der Alert „{a}“ steht genau dort, wo der Nutzer ihn hat. {} alert_ausmessen, dabei löst der Nutzer einen Test-Alert aus.", if text(&e["hochkant"]).is_empty() { "Soll er in jeder Bar an ihren eigenen Platz:" } else { "Hochkant ist er dadurch nur klein zu sehen, darum jetzt" }));
        }
    }
    for q in &quellen {
        let (n, s) = (text(&q["name"]), text(&q["seite"]).to_lowercase());
        if !alerts.contains(&n) && ["streamelements", "streamlabs", "tipeee", "soundalerts", "sound-alerts", "botrix", "own3d", "kofi", "ko-fi", "blerp", "pally", "tangia"].iter().any(|x| s.contains(x)) {
            sag("frage", format!("„{n}“ kommt von {s}. Sind das Alerts, die auch in der Bar zu sehen sein sollen? Nicht fragen, wenn von demselben Dienst schon einer eingerichtet ist, etwa weil er für Hochkant einen eigenen hat: Mit beiden käme jeder Alert doppelt."));
        }
        if n.starts_with("Regie ") && q["art"] == "browser_source" {
            sag("frage", format!("„{n}“ stammt von der alten Online-Regie. Soll sie weg? Beide zusammen zeigen alles doppelt."));
        }
    }
    let hoch: Vec<String> = o["hochkant_szenen"].as_array().into_iter().flatten().map(|x| text(&x["name"])).collect();
    if text(&e["hochkant"]).is_empty() && !hoch.is_empty() && !szene.is_empty() {
        sag("frage", format!("Es gibt eine Leinwand für Hochkant mit den Szenen {}. Soll die Bar dort auch laufen? Dann hochkant=true, sie bekommt eine eigene Szene.", hoch.join(", ")));
    }
    if o["notbild"] != true && !szene.is_empty() {
        sag("hinweis", "Das Notbild fehlt noch. Die Backup-Bar einmal zehn Sekunden zeigen, dann legt es sich von selbst an.".into());
    }
    if o["dienst"] != true {
        sag("hinweis", "Das Plugin hat das Programm nicht gestartet. Liegt Bar-Wechsler.exe im Ordner Bar-Wechsler?".into());
    }
    let u = lies_json(&ordner().join("update.json"));
    if u["neu"].is_string() {
        sag("hinweis", format!("Version {} ist da ({}).", text(&u["neu"]), text(&u["stand"])));
    }
    let s = schalter();
    let frei = liste().iter().filter(|b| !s["ohne"].as_array().into_iter().flatten().any(|x| *x == b.0.as_str())).count();
    if frei < 2 {
        sag("hinweis", "Für den Zufall gibt es weniger als zwei Bars.".into());
    }
    let fertig = !l.iter().any(|x| x["art"] == "fehler");
    json!({"fertig": fertig, "punkte": l, "live": o["live"], "obs": o["obs"], "sammlung": o["sammlung"], "bild": o["bild"]})
}
/// Was OBS gerade zeigt, nur die Bar selbst: kein Avatar, kein Bildschirm, also nie etwas Privates. Die Plätze sind eingezeichnet
pub fn bild(hoch: bool) -> Erg<Vec<u8>> {
    if hoch && lies_json(&ordner().join("einrichtung.json"))["hochkant"].as_str().unwrap_or("").is_empty() {
        return Err("Hochkant ist nicht eingerichtet.".into());
    }
    if !obs_offen() {
        return Err("OBS ist zu oder das Plugin fehlt, darum gibt es kein Bild.".into());
    }
    let (o, roh) = (ordner(), ordner().join("bild.roh"));
    std::thread::sleep(Duration::from_millis((an()["um"].as_u64().unwrap_or(0) + 700).saturating_sub(jetzt()).min(3000)));
    let _ = fs::remove_file(&roh);
    fs::write(o.join("bild.wunsch"), if hoch { "hoch" } else { "quer" }).map_err(f("Bild"))?;
    let mut b = vec![];
    for _ in 0..60 {
        std::thread::sleep(Duration::from_millis(50));
        b = fs::read(&roh).unwrap_or_default();
        if b.len() > 8 {
            break;
        }
    }
    let _ = fs::remove_file(&roh);
    let zahl = |i: usize| b.get(i..i + 4).map_or(0, |x| u32::from_le_bytes(x.try_into().unwrap()));
    let (w, h) = (zahl(0), zahl(4));
    if w == 0 || b.len() != 8 + (w * h * 4) as usize {
        return Err("OBS hat kein Bild geliefert. Ist die Bar in OBS eingerichtet (obs_einrichten)?".into());
    }
    let mut p = b.split_off(8);
    for x in p.chunks_exact_mut(4) {
        x.swap(0, 2);
        x[3] = 255;
    }
    let l = lies_json(&bar(an()["bar"].as_str().unwrap_or("")).join("platz.json"));
    // Hochkant ohne eigene Fassung liegt die ganze Bar verkleinert in der Mitte
    let klein = hoch && !l["hoch"].is_object();
    let l = if hoch && !klein { l["hoch"].clone() } else { l };
    let (m, runter) = (w as f64 / if hoch { 1080. } else { 1920. } * if klein { 0.5625 } else { 1. }, if klein { 656. * w as f64 / 1080. } else { 0. });
    for (k, farbe) in [("avatar", [255, 80, 200, 255]), ("bildschirm", [80, 220, 255, 255]), ("alerts", [255, 220, 60, 255]), ("chat", [90, 240, 120, 255])] {
        let z = |n: &str| (l[k][n].as_f64().unwrap_or(0.) * m + if n == "y" { runter } else { 0. }) as i64;
        let (x, y, bb, hh) = (z("x"), z("y"), z("b"), z("h"));
        for i in 0..bb.max(hh) {
            for d in 0..3 {
                for (px, py) in [(x + i.min(bb), y + d), (x + i.min(bb), y + hh - d), (x + d, y + i.min(hh)), (x + bb - d, y + i.min(hh))] {
                    if bb > 0 && px >= 0 && py >= 0 && px < w as i64 && py < h as i64 {
                        let s = ((py * w as i64 + px) * 4) as usize;
                        p[s..s + 4].copy_from_slice(&farbe);
                    }
                }
            }
        }
    }
    png_aus(&p, w, h)
}
