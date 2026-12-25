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
    fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok()).unwrap_or(Value::Null)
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
/// Beim Start: Ordner anlegen und die Seiten für OBS hinlegen
pub fn bereite() -> Erg<()> {
    let o = ordner();
    fs::create_dir_all(o.join("bars")).map_err(f("Ordner"))?;
    let kopf = include_str!("kopf.html").trim().replace('\\', "\\\\").replace('`', "\\`").replace("${", "\\${").replace("</script", "<\\/script");
    let seite = include_str!("buehne.html").replace("{{KOPF}}", &kopf);
    for n in ["bar.html", "bar-vorn.html"] {
        if fs::read_to_string(o.join(n)).ok().as_deref() != Some(&seite) {
            schreibe(&o.join(n), seite.as_bytes())?;
        }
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
    // „um“: In diesem Moment wechseln die Seiten in OBS und das Plugin stellt Avatar und Bildschirm um. So viel Zeit bleibt zum Laden
    schreibe_json(&ordner().join("an.json"), &json!({"bar": bar, "backup": b, "um": jetzt() + 1000, "nr": a["nr"].as_u64().unwrap_or(0) + 1}))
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
        l.push(json!({"id": id, "name": n, "avatar": p["avatar"], "bildschirm": p["bildschirm"]}));
    }
    json!({"an": a["bar"], "backup": a["backup"], "bars": l, "obs": if obs_offen() { o } else { json!({"offen": false}) }, "eingerichtet": lies_json(&ordner().join("einrichtung.json")), "ordner": ordner()})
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
        _ => Err(format!("{was} braucht x, y, b (Breite) und h (Höhe) in Punkten auf 1920 x 1080.")),
    }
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
    let alt = lies_json(&bar(&id).join("platz.json"));
    let dabei = ["platz.json", "plaetze.json"].iter().find_map(|n| d.iter().find(|x| x.0 == format!("{wurzel}{n}"))).and_then(|x| serde_json::from_slice::<Value>(&x.1).ok()).unwrap_or(Value::Null);
    let mut p = json!({"name": name.trim()});
    for k in ["avatar", "bildschirm"] {
        match [&platz[k], &dabei[k], &alt[k]].into_iter().find(|v| v.is_object()) {
            Some(v) => p[k] = rechteck(v, k)?,
            None => hinweise.push(format!("Kein Platz für „{k}“ angegeben. Beim Wechsel bleibt die Quelle, wo sie ist.")),
        }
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
    if platz.is_object() {
        let _ = fs::remove_file(ziel.join("gemerkt.json")); // neue Angaben gelten vor dem, was in OBS zuletzt verschoben wurde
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
    for k in ["avatar", "bildschirm"] {
        if neu[k].is_object() {
            p[k] = rechteck(&neu[k], k)?;
        }
    }
    for k in ["dahinter", "davor", "name"] {
        if neu[k].is_string() {
            p[k] = neu[k].clone();
        }
    }
    schreibe_json(&q, &p)?;
    let _ = fs::remove_file(bar(&id).join("gemerkt.json"));
    if an()["bar"] == id.as_str() {
        setze(&id, None)?;
    }
    Ok(json!({"id": id, "avatar": p["avatar"], "bildschirm": p["bildschirm"]}))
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
/// Welche OBS-Szene und welche Quellen gemeint sind. Den Rest macht das Plugin
pub fn einrichten(v: &Value) -> Erg<Value> {
    let q = ordner().join("einrichtung.json");
    let mut e = lies_json(&q);
    if !e.is_object() {
        e = json!({"szene": "Bar", "avatar": "", "bildschirm": ""});
    }
    for k in ["szene", "avatar", "bildschirm"] {
        if let Some(t) = v[k].as_str() {
            e[k] = json!(t);
        }
    }
    if let Some(t) = v["spielszene"].as_str() {
        e["spielszene"] = json!(t);
    }
    if let Some(l) = v["automatik"].as_array() {
        // als Liste von Objekten, etwas anderes liest OBS nicht
        let l: Erg<Vec<Value>> = l.iter().map(|b| Ok(json!({"bar": finde(b.as_str().unwrap_or(""))?}))).collect();
        e["automatik"] = json!(l?);
    }
    if v["avatar"].is_string() {
        let _ = fs::remove_file(ordner().join("figur.json")); // das Plugin misst die Figur neu aus
    }
    e["nr"] = json!(jetzt());
    schreibe_json(&q, &e)?;
    if !obs_offen() {
        return Ok(json!({"gemerkt": e, "hinweis": "OBS ist zu oder das Plugin fehlt. Es passiert beim nächsten Start von OBS."}));
    }
    std::thread::sleep(Duration::from_millis(1500));
    Ok(json!({"gemerkt": e, "obs": obs()}))
}
/// Was OBS gerade zeigt, nur die Bar selbst: kein Avatar, kein Bildschirm, also nie etwas Privates. Die Plätze sind eingezeichnet
pub fn bild() -> Erg<Vec<u8>> {
    if !obs_offen() {
        return Err("OBS ist zu oder das Plugin fehlt, darum gibt es kein Bild.".into());
    }
    let (o, roh) = (ordner(), ordner().join("bild.roh"));
    std::thread::sleep(Duration::from_millis((an()["um"].as_u64().unwrap_or(0) + 700).saturating_sub(jetzt()).min(3000)));
    let _ = fs::remove_file(&roh);
    fs::write(o.join("bild.wunsch"), "").map_err(f("Bild"))?;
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
    let m = w as f64 / 1920.;
    for (k, farbe) in [("avatar", [255, 80, 200, 255]), ("bildschirm", [80, 220, 255, 255])] {
        let z = |n: &str| (l[k][n].as_f64().unwrap_or(0.) * m) as i64;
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
    let mut aus = vec![];
    let mut e = png::Encoder::new(&mut aus, w, h);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().and_then(|mut s| s.write_image_data(&p)).map_err(f("Bild"))?;
    Ok(aus)
}
