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
/// Wer liest, ändert und wieder schreibt, hält so lange diese Sperre. Sie gilt für API, Fenster und jeden MCP-Anschluss zusammen
struct Sperre(windows::Win32::Foundation::HANDLE);
impl Sperre {
    fn neu() -> Erg<Self> {
        use windows::Win32::{Foundation::*, System::Threading::*};
        let name = windows::core::HSTRING::from(format!("BarWechslerSchreiben{}", ordner().to_string_lossy().to_lowercase().replace(['\\', '/', ':'], "_")));
        unsafe {
            let h = CreateMutexW(None, false, &name).map_err(f("Sperre"))?;
            let w = WaitForSingleObject(h, 10000);
            if w != WAIT_OBJECT_0 && w != WAIT_ABANDONED {
                let _ = CloseHandle(h);
                return Err("Gerade schreibt etwas anderes. Noch einmal versuchen.".into());
            }
            Ok(Self(h))
        }
    }
}
impl Drop for Sperre {
    fn drop(&mut self) {
        unsafe {
            let _ = windows::Win32::System::Threading::ReleaseMutex(self.0);
            let _ = windows::Win32::Foundation::CloseHandle(self.0);
        }
    }
}
/// Erst daneben schreiben, dann umbenennen: Niemand sieht je eine halbe Datei
pub fn schreibe(p: &Path, b: &[u8]) -> Erg<()> {
    static ZAEHLER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let neu = p.with_extension(format!("neu{}-{}", std::process::id(), ZAEHLER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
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
    Some(lies_json(&ordner().join("an.json"))).filter(Value::is_object).unwrap_or_else(|| json!({}))
}
/// Nur die genaue Kennung oder der genaue Name. Für alles, was etwas wegnimmt oder ersetzt
fn genau(wer: &str) -> Option<String> {
    let (l, w) = (liste(), wer.trim().to_lowercase());
    l.iter().find(|(i, _)| *i == w).or_else(|| l.iter().find(|(_, n)| n.to_lowercase() == w)).map(|x| x.0.clone())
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
    setze_in(bar, backup, None)
}
fn setze_in(bar: &str, backup: Option<&str>, eilig: Option<u64>) -> Erg<()> {
    let _sperre = Sperre::neu()?;
    let a = an();
    let b = backup.or(a["backup"].as_str()).filter(|b| self::bar(b).join("bar.html").is_file()).unwrap_or(bar);
    let vorlauf = eilig.unwrap_or(if schalter()["aufzug"] == true { 1800 } else { 1000 }); // auf einem ausgelasteten PC braucht das Tor bis zu 1,6 s, bis es zu ist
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
/// Neu gebaut: Sie bekommt eine neue Chance
fn wieder_gut(id: &str) {
    let q = ordner().join("ausgefallen.json");
    let mut d = lies_json(&q);
    if d.as_object_mut().is_some_and(|o| o.remove(id).is_some()) {
        let _ = schreibe_json(&q, &d);
    }
}
pub fn backup(wer: &str) -> Erg<Value> {
    let _sperre = Sperre::neu()?;
    let id = finde(wer)?;
    let mut a = an();
    if !a["bar"].is_string() || !a["nr"].is_u64() {
        setze(&id, Some(&id))?;
        return Ok(json!({"backup": id}));
    }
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
    let (a, mut o) = (an(), obs());
    if let Some(o) = o.as_object_mut() {
        o.remove("szenen_ordner");
    }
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
    // Dort liegen Schlüssel von Alerts und Stream. Eine Bar kommt nie von da
    let echt = p.canonicalize().map_err(f("Datei"))?;
    for o in [ordner().join("sicherung"), PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("obs-studio"), obs_ordner()] {
        if let Ok(o) = o.canonicalize() {
            if echt.starts_with(&o) || o.starts_with(&echt) {
                return Err("In diesem Ordner liegen geheime Schlüssel von OBS. Die Bar in einen eigenen Ordner legen.".into());
            }
        }
    }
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
/// Falsche Angaben nicht still übergehen
fn plaetze_pruefen(v: &Value) -> Erg<()> {
    for (o, wo) in [(v, ""), (&v["hoch"], "hoch.")] {
        for k in ["avatar", "bildschirm", "alerts", "chat", "hoch"] {
            if !o[k].is_null() && !o[k].is_object() {
                return Err(format!("„{wo}{k}“ muss so aussehen: {{\"x\":100,\"y\":200,\"b\":300,\"h\":400}}."));
            }
        }
    }
    Ok(())
}
/// Was der Nutzer in OBS verschoben hat, bleibt. Nur wofür es jetzt neue Angaben gibt, das gilt neu
fn neu_statt_gemerkt(id: &str, angaben: &Value) -> Erg<()> {
    for (datei, a) in [("gemerkt.json", angaben), ("hoch-gemerkt.json", &angaben["hoch"])] {
        let q = bar(id).join(datei);
        let mut g = lies_json(&q);
        let Some(o) = g.as_object_mut() else { continue };
        let vorher = o.len();
        o.retain(|k, _| !a[k.split(':').next().unwrap_or("")].is_object());
        if o.len() != vorher {
            schreibe_json(&q, &g)?;
        }
    }
    Ok(())
}
const TEILE: [&str; 4] = ["bar", "vorn", "hoch", "hoch-vorn"];
fn bilder() -> regex::Regex {
    regex::Regex::new(r"(data:[\w/+.-]+;base64,)([A-Za-z0-9+/=]{40,})").unwrap()
}
/// Name eines Bildes nach seinem Inhalt. So passt er auch noch, wenn davor eins weggefallen ist
fn bildname(b: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(b.as_bytes()).iter().take(6).map(|b| format!("{b:02x}")).collect()
}
/// Eine Seite der Bar. Bilder stehen darin als BILD_<bar>_<inhalt>, mit_bildern() setzt sie wieder ein
pub fn lesen(wer: &str, teil: &str, mit_bildern: bool) -> Erg<String> {
    let id = finde(wer)?;
    if !TEILE.contains(&teil) {
        return Err(format!("„teil“ ist eins von {}.", TEILE.join(", ")));
    }
    let h = fs::read_to_string(bar(&id).join(format!("{teil}.html"))).map_err(|_| {
        let da: Vec<_> = TEILE.iter().filter(|n| bar(&id).join(format!("{n}.html")).is_file()).copied().collect();
        format!("Diese Bar hat kein „{teil}“. Da sind: {}", da.join(", "))
    })?;
    Ok(if mit_bildern { h } else { bilder().replace_all(&h, |c: &regex::Captures| format!("{}BILD_{id}_{}", &c[1], bildname(&c[2]))).into_owned() })
}
/// Setzt die echten Bilder für die Platzhalter aus lesen() ein, auch aus einer anderen Bar oder einer früheren Fassung
pub fn mit_bildern(html: &str) -> Erg<String> {
    let platzhalter = regex::Regex::new(r"base64,BILD_([a-z0-9-]+)_([0-9a-f]{12})").unwrap();
    let mut fehler = None;
    let mut vorrat: std::collections::HashMap<String, std::collections::HashMap<String, String>> = Default::default();
    let neu = platzhalter
        .replace_all(html, |c: &regex::Captures| {
            let da = vorrat.entry(c[1].to_string()).or_insert_with_key(|id| {
                let mut m = std::collections::HashMap::new();
                for o in fassungen(id).into_iter().chain([bar(id)]) {
                    for t in TEILE {
                        let h = fs::read_to_string(o.join(format!("{t}.html"))).unwrap_or_default();
                        m.extend(bilder().captures_iter(&h).map(|b| (bildname(&b[2]), b[2].to_string())));
                    }
                }
                m
            });
            match da.get(&c[2]) {
                Some(b) => format!("base64,{b}"),
                None => {
                    fehler = Some(format!("Das Bild „{}“ gibt es nicht. bar_lesen noch einmal aufrufen und die Namen von dort genau so stehen lassen.", &c[0][7..]));
                    String::new()
                }
            }
        })
        .into_owned();
    if let Some(e) = fehler {
        return Err(e);
    }
    if neu.contains("base64,…") || neu.contains("base64,BILD") || neu.contains("base64,...") {
        return Err("Darin sind gekürzte Bilder. Die Platzhalter BILD_… aus bar_lesen genau so stehen lassen, dann kommen die echten Bilder wieder hinein.".into());
    }
    Ok(neu)
}
/// Die Bar, wie sie jetzt ist, aufheben. Die letzten zehn Fassungen bleiben
fn aufheben(id: &str) -> Erg<()> {
    let wo = ordner().join("alt").join(id);
    let ziel = wo.join(jetzt().to_string());
    fs::create_dir_all(&ziel).map_err(f("Alte Fassung aufheben"))?;
    for d in fs::read_dir(bar(id)).map_err(f("Alte Fassung aufheben"))?.flatten().filter(|d| d.path().is_file()) {
        fs::copy(d.path(), ziel.join(d.file_name())).map_err(f("Alte Fassung aufheben"))?;
    }
    for x in fassungen(id).iter().rev().skip(10) {
        let _ = fs::remove_dir_all(x);
    }
    Ok(())
}
fn fassungen(id: &str) -> Vec<PathBuf> {
    let mut l: Vec<_> = fs::read_dir(ordner().join("alt").join(id)).into_iter().flatten().flatten().map(|d| d.path()).filter(|p| p.join("bar.html").is_file()).collect();
    l.sort();
    l
}
/// Macht die letzte Änderung an einer Bar rückgängig. Noch einmal aufgerufen, kommt die Änderung wieder
pub fn zurueck(wer: &str) -> Erg<Value> {
    let _sperre = Sperre::neu()?;
    let id = genau(wer).ok_or_else(|| finde(wer).map_or_else(|e| e, |i| format!("Meinst du „{i}“? Dann genau so angeben.")))?;
    let alt = fassungen(&id).pop().ok_or("Von dieser Bar ist keine frühere Fassung da.")?;
    aufheben(&id)?;
    for n in TEILE.iter().map(|t| format!("{t}.html")).chain(["platz.json".into(), "gemerkt.json".into(), "hoch-gemerkt.json".into()]) {
        match fs::read(alt.join(&n)) {
            Ok(b) => schreibe(&bar(&id).join(&n), &b)?,
            Err(_) => drop(fs::remove_file(bar(&id).join(&n))),
        }
    }
    let _ = fs::remove_dir_all(alt);
    wieder_gut(&id);
    if an()["bar"] == id.as_str() {
        setze(&id, None)?;
    }
    Ok(json!({"id": id, "hinweis": "Die vorige Fassung ist wieder da. Noch einmal aufrufen macht auch das rückgängig."}))
}
/// Gibt zurück, was in der Bar nicht gehen wird, damit eine KI es gleich beheben kann
/// nur_seiten: Es kamen einzelne Seiten, kein ganzes Paket. Was nicht dabei ist, bleibt, wie es war
pub fn einbauen(name: &str, d: &Dateien, platz: &Value, zeigen: bool, nur_seiten: bool) -> Erg<Value> {
    plaetze_pruefen(platz)?;
    let _sperre = Sperre::neu()?;
    // Gibt es die Bar schon, unter diesem Namen oder dieser Kennung, wird sie ersetzt. Zwei verschiedene Namen teilen sich nie eine Kennung
    let gab_es = genau(name);
    let id = match &gab_es {
        Some(i) => i.clone(),
        None => {
            let k = kennung(name);
            if k.is_empty() {
                return Err("Der Name braucht mindestens einen Buchstaben oder eine Zahl.".into());
            }
            (1..).map(|n| if n == 1 { k.clone() } else { format!("{}-{n}", k.chars().take(36).collect::<String>()) }).find(|k| !bar(k).exists()).unwrap()
        }
    };
    let mut seiten: Vec<_> = d.iter().map(|x| &x.0).filter(|n| endung(n) == "html").collect();
    seiten.sort_by_key(|n| (n.matches('/').count(), !n.ends_with("bar.html") && !n.ends_with("index.html"), n.len()));
    let start = seiten.first().ok_or("Darin ist keine HTML-Datei.")?.to_string();
    let wurzel = start.rsplit_once('/').map_or(String::new(), |x| format!("{}/", x.0));
    let (html, mut hinweise) = crate::einbetten::einbetten(d, &start)?;
    let neben = |n: &str| d.iter().find(|x| x.0 == format!("{wurzel}{n}")).map(|x| crate::einbetten::einbetten(d, &x.0).map(|x| x.0)).transpose();
    let vorn = neben("vorn.html")?;
    let hoch = neben("hoch.html")?.zip(neben("hoch-vorn.html")?);
    let alt = lies_json(&bar(&id).join("platz.json"));
    let dabei = ["platz.json", "plaetze.json"].iter().find_map(|n| d.iter().find(|x| x.0 == format!("{wurzel}{n}"))).and_then(|x| serde_json::from_slice::<Value>(&x.1).ok()).unwrap_or(Value::Null);
    let mut p = json!({"name": if name.trim() == id { alt["name"].as_str().unwrap_or(name.trim()) } else { name.trim() }});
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
    let ziel = bar(&id);
    let vorn_bleibt = nur_seiten && vorn.is_none() && !platz["vorn"].is_string() && alt["vorn"] == true && ziel.join("vorn.html").is_file();
    if vorn.is_some() || vorn_bleibt {
        p["vorn"] = json!(true);
    }
    if vorn_bleibt {
        hinweise.push("Der Tresen vor dem Avatar (vorn) ist noch der alte. Hat er sich mitgeändert: bar_lesen mit teil=vorn, ändern und als „vorn“ mitgeben. „vorn“ leer lassen (\"\") nimmt ihn weg.".into());
    }
    if hoch.is_none() && p["hoch"].is_object() {
        hinweise.push("Hochkant zeigt noch die alte Fassung. Soll sie sich mitändern: bar_lesen mit teil=hoch und teil=hoch-vorn, ändern und als „hoch_html“ und „hoch_vorn_html“ mitgeben.".into());
    }
    let neu = gab_es.is_none();
    if !neu {
        aufheben(&id)?;
    }
    fs::create_dir_all(&ziel).map_err(f("Ordner"))?;
    schreibe_json(&ziel.join("platz.json"), &p)?;
    match vorn {
        Some(v) => schreibe(&ziel.join("vorn.html"), v.as_bytes())?,
        None if vorn_bleibt => {}
        None => drop(fs::remove_file(ziel.join("vorn.html"))),
    }
    if let Some((h, v)) = hoch {
        schreibe(&ziel.join("hoch.html"), h.as_bytes())?;
        schreibe(&ziel.join("hoch-vorn.html"), v.as_bytes())?;
    }
    neu_statt_gemerkt(&id, platz)?;
    if !nur_seiten && dabei.is_object() {
        neu_statt_gemerkt(&id, &dabei)?;
    }
    schreibe(&ziel.join("bar.html"), html.as_bytes())?;
    wieder_gut(&id);
    if zeigen || an()["bar"] == id.as_str() {
        setze(&id, None)?;
    }
    Ok(json!({"id": id, "neu": neu, "an": an()["bar"] == id.as_str(), "hinweise": hinweise, "rueckgaengig": if neu { Value::Null } else { json!("bar_zurueck") }}))
}
pub fn platz(wer: &str, neu: &Value) -> Erg<Value> {
    plaetze_pruefen(neu)?;
    let _sperre = Sperre::neu()?;
    let id = finde(wer)?;
    let q = bar(&id).join("platz.json");
    let mut p = lies_json(&q);
    if !p.is_object() && q.exists() {
        return Err("platz.json dieser Bar ist beschädigt. bar_zurueck holt die vorige Fassung, sonst die Datei reparieren.".into());
    }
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
        if neu[k].as_str().is_some_and(|t| k != "name" || !t.trim().is_empty()) {
            p[k] = neu[k].clone();
        }
    }
    schreibe_json(&q, &p)?;
    neu_statt_gemerkt(&id, neu)?;
    if an()["bar"] == id.as_str() {
        setze(&id, None)?;
    }
    Ok(json!({"id": id, "avatar": p["avatar"], "bildschirm": p["bildschirm"], "alerts": p["alerts"], "chat": p["chat"], "hoch": p["hoch"]}))
}
/// Legt die Bar nach „weg“, gelöscht wird nichts
pub fn weg(wer: &str) -> Erg<Value> {
    let _sperre = Sperre::neu()?;
    let id = genau(wer).ok_or_else(|| finde(wer).map_or_else(|e| e, |i| format!("„{wer}“ gibt es nicht. Meinst du „{i}“? Dann genau so angeben.")))?;
    if an()["bar"] == id.as_str() || an()["backup"] == id.as_str() {
        return Err("Die Bar läuft gerade oder ist das Backup. Erst eine andere nehmen.".into());
    }
    let ziel = ordner().join("weg");
    fs::create_dir_all(&ziel).map_err(f("Ordner"))?;
    let ziel = ziel.join(format!("{id}-{}", jetzt()));
    fs::rename(bar(&id), &ziel).map_err(f("Weglegen"))?;
    Ok(json!({"weg": id, "liegt_in": ziel}))
}
/// Nichts sammelt sich an: Was älter als zehn Tage ist, kommt weg. Läuft beim Start und einmal am Tag.
/// Es bleiben immer die erste Sicherung (OBS vor dem Einbau) und die neueste. Weggelegte Bars löscht nur der Nutzer
pub fn aufraeumen() {
    const TAGE: u64 = 10 * 86_400_000;
    let (o, jetzt) = (ordner(), jetzt());
    let inhalt = |p: PathBuf| -> Vec<PathBuf> { fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).collect() };
    let zeit = |p: &Path| p.file_name().and_then(|n| n.to_str()).and_then(|n| n.parse::<u64>().ok()); // die Ordner heißen nach ihrer Uhrzeit
    let gross = |p: &Path| fs::read_dir(p).into_iter().flatten().flatten().filter_map(|e| e.metadata().ok()).map(|m| m.len()).sum::<u64>();
    let mut s: Vec<_> = inhalt(o.join("sicherung")).into_iter().filter_map(|p| Some((zeit(&p)?, p))).collect();
    s.sort();
    let n = s.len();
    for (i, (t, p)) in s.into_iter().enumerate() {
        if i > 0 && i + 1 < n && (jetzt.saturating_sub(t) > TAGE || i + 5 < n) {
            let _ = fs::remove_dir_all(p);
        }
    }
    let mut a: Vec<_> = inhalt(o.join("alt")).into_iter().flat_map(&inhalt).filter_map(|p| Some((zeit(&p)?, p))).collect();
    a.sort_by(|x, y| y.cmp(x)); // neueste zuerst, zusammen höchstens 200 MB
    let mut summe = 0;
    for (t, p) in a {
        summe += gross(&p);
        if jetzt.saturating_sub(t) > TAGE || summe > 200 << 20 {
            let _ = fs::remove_dir_all(&p);
        }
        let _ = p.parent().map(fs::remove_dir); // geht nur, wenn er leer ist
    }
    // Ausfälle von früher zählen nicht mehr: Vielleicht war nur der PC überlastet, die Bar darf wieder in den Zufall
    if let Ok(_sperre) = Sperre::neu() {
        let q = o.join("ausgefallen.json");
        let mut d = lies_json(&q);
        if let Some(l) = d.as_object_mut() {
            let n = l.len();
            l.retain(|_, x| jetzt.saturating_sub(x["zuletzt"].as_u64().unwrap_or(0)) < TAGE);
            if l.len() < n {
                let _ = schreibe_json(&q, &d);
            }
        }
    }
    // Reste abgebrochener Schreibvorgänge und beiseitegelegte Dateien
    for p in inhalt(o.clone()).into_iter().chain(inhalt(o.join("bars")).into_iter().flat_map(&inhalt)).filter(|p| p.is_file()) {
        let n = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        let alt = p.metadata().and_then(|m| m.modified()).ok().and_then(|m| m.elapsed().ok()).map_or(0, |d| d.as_millis() as u64);
        let rest = n.ends_with(".plugin") || n.ends_with(".roh") || n.ends_with(".tmp") || n.rsplit('.').next().is_some_and(|e| e.starts_with("neu") && e.len() > 3);
        if rest && alt > 3_600_000 || (n.starts_with("vorher-") || n.ends_with("-beschaedigt.json")) && alt > TAGE {
            let _ = fs::remove_file(p);
        }
    }
}
// ---------- Schalter und Befehle
pub fn schalter() -> Value {
    let v = lies_json(&ordner().join("schalter.json"));
    let ohne: Vec<Value> = v["ohne"].as_array().into_iter().flatten().map(|x| x["bar"].clone()).collect();
    json!({"aufzug": v["tor"].as_bool().unwrap_or(true), "zufall": v["zufall"].as_bool().unwrap_or(true), "ohne": ohne, "updates": v["updates"].as_bool().unwrap_or(true)})
}
pub fn schalte(v: &Value) -> Erg<Value> {
    if let Some(k) = ["aufzug", "zufall", "updates"].into_iter().find(|k| !v[k].is_null() && !v[k].is_boolean()) {
        return Err(format!("„{k}“ ist true oder false."));
    }
    if !v["ohne"].is_null() && !v["ohne"].as_array().is_some_and(|l| l.iter().all(Value::is_string)) {
        return Err("„ohne“ ist eine Liste von Bars, zum Beispiel [\"halloween\"]. Leere Liste: alle dürfen drankommen.".into());
    }
    let _sperre = Sperre::neu()?;
    let q = ordner().join("schalter.json");
    let mut s = lies_json(&q);
    if !s.is_object() && q.exists() {
        let _ = fs::copy(&q, ordner().join("schalter-beschaedigt.json"));
    }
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
pub fn alert_messen(name: &str) -> Erg<Value> {
    if !obs()["quellen"].as_array().into_iter().flatten().any(|q| q["name"] == name) {
        return Err(alert_ist_szene(name).unwrap_or_else(|| format!("Die Quelle „{name}“ gibt es in OBS nicht.")));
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
    // Je Ebene ein Standbild, darüber die GIFs und Videos an ihrer Stelle. Alles kommt als Datei neben die Seite
    let bauen = |i: &Value, vorn: bool, vor: &str, d: &mut Dateien| -> Erg<Vec<u8>> {
        let mut h = String::from("<!doctype html><style>html,body{margin:0;overflow:hidden;background:transparent}img,video{position:absolute;left:0;top:0;max-width:none;transform-origin:0 0}</style>");
        for e in i["ebenen"].as_array().into_iter().flatten().filter(|e| (e["vorn"] == true) == vorn) {
            if let Some(b) = e["bild"].as_str() {
                let n = format!("{vor}{}.png", d.len());
                h += &format!("<img src=\"{n}\" alt=\"\">");
                d.push((n, roh_als_png(b)?));
            }
            for x in e["teile"].as_array().into_iter().flatten() {
                let (datei, stil) = (x["datei"].as_str().unwrap_or(""), x["stil"].as_str().unwrap_or(""));
                let n = format!("{vor}{}.{}", d.len(), endung(datei));
                let b = fs::read(datei).map_err(f(&format!("„{datei}“")))?;
                h += &if endung(datei) == "gif" { format!("<img src=\"{n}\" alt=\"\" style=\"{stil}\">") } else { format!("<video src=\"{n}\" autoplay loop muted style=\"{stil}\"></video>") };
                d.push((n, b));
            }
        }
        Ok(h.into_bytes())
    };
    let q = lies_szene(&t("szene"), false)?;
    let mut d: Dateien = vec![];
    let h_ = bauen(&q, false, "hinten", &mut d)?;
    d.push(("bar.html".into(), h_));
    if q["vorn"] == true {
        let h_ = bauen(&q, true, "vorn", &mut d)?;
        d.push(("vorn.html".into(), h_));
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
        for (vorn, n) in [(false, "hoch.html"), (true, "hoch-vorn.html")] {
            let h_ = bauen(&h, vorn, if vorn { "hochvorn" } else { "hochhinten" }, &mut d)?;
            d.push((n.into(), h_));
        }
        p["hoch"] = kasten(&h, h["leinwand"].as_f64().unwrap_or(1080.) / 1080.);
        if let Some(alt) = genau(&name).map(|i| lies_json(&bar(&i).join("platz.json"))) {
            for (k, v) in alt["hoch"].as_object().into_iter().flatten().filter(|(_, v)| v.is_object()) {
                if !p["hoch"][k].is_object() {
                    p["hoch"][k] = v.clone(); // noch einmal importiert: Was dafür schon gesetzt war, bleibt
                }
            }
        }
    }
    let r = einbauen(&name, &d, &p, false, false)?;
    let id = r["id"].as_str().unwrap().to_string();
    // Genau die Plätze, Größen und Zuschnitte aus seiner Szene
    schreibe_json(&bar(&id).join("gemerkt.json"), &q["lagen"])?;
    if h.is_object() {
        schreibe_json(&bar(&id).join("hoch-gemerkt.json"), &h["lagen"])?;
    }
    if v["backup"].as_bool().unwrap_or(true) {
        backup(&id)?;
    }
    let still: Vec<&Value> = [&q, &h].into_iter().flat_map(|i| i["still"].as_array().into_iter().flatten()).collect();
    let selbst: usize = [&q, &h].into_iter().flat_map(|i| i["ebenen"].as_array().into_iter().flatten()).map(|e| e["teile"].as_array().map_or(0, |t| t.len())).sum();
    let mut enthalten: Vec<&str> = [&q, &h].into_iter().flat_map(|i| i["enthalten"].as_array().into_iter().flatten()).filter_map(|x| x["name"].as_str()).collect();
    enthalten.dedup();
    let mut hinweis = format!("{selbst} GIFs und Videos bewegen sich wie bei ihm.");
    if !still.is_empty() {
        hinweis += " Die Teile unter „stillstehend“ bewegen sich bei ihm vielleicht auch, hier sind sie nur ein Standbild. Mit „datei“: Datei lesen, bar_lesen (ohne_bilder), das Teil an seinem „platz“ in die Seite „teil“ bauen, mit bar_einbauen unter demselben Namen einsetzen. Das alte Standbild davon verschwindet, wenn du vorher mit „weglassen“ und dem Namen aus „in“ noch einmal importierst. Ohne „datei“: Den Nutzer fragen, ob es fehlt.";
    }
    if !enthalten.is_empty() {
        hinweis += &format!(" Nicht mit auf dem Bild, weil Avatar, Bildschirm oder Alert darin stecken: {}. War dort noch etwas anderes, fehlt es jetzt.", enthalten.join(", "));
    }
    Ok(json!({"bar": r, "backup": an()["backup"], "bewegt": selbst, "stillstehend": still, "hinweis": hinweis}))
}

// ---------- OBS einrichten, prüfen, wieder herausnehmen
fn obs_ordner() -> PathBuf {
    // Das Plugin weiß es genau, auch bei einem tragbaren OBS
    if let Some(p) = obs()["szenen_ordner"].as_str().filter(|p| Path::new(p).is_dir()) {
        return p.into();
    }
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
fn szenen_in_obs() -> Vec<(String, Vec<String>)> {
    let o = obs();
    ["szenen", "hochkant_szenen"].iter().flat_map(|k| o[*k].as_array().cloned().unwrap_or_default()).map(|s| (s["name"].as_str().unwrap_or("").to_string(), s["darin"].as_array().into_iter().flatten().filter_map(|x| x["name"].as_str()).map(String::from).collect())).collect()
}
/// Ein Alert muss die Browserquelle selbst sein. Mit einer ganzen Szene ließe er sich nicht ausmessen, und alte Alerts darin kämen mit
fn alert_ist_szene(name: &str) -> Option<String> {
    let (o, l) = (obs(), szenen_in_obs());
    if !l.iter().any(|s| s.0 == name) || o["quellen"].as_array().into_iter().flatten().any(|q| q["name"] == name) {
        return None;
    }
    let darin: Vec<String> = o["quellen"].as_array().into_iter().flatten().filter(|q| q["art"] == "browser_source" && steckt(&l, name, q["name"].as_str().unwrap_or(""), 0)).map(|q| format!("„{}“{}", q["name"].as_str().unwrap_or(""), q["seite"].as_str().map_or(String::new(), |s| format!(" von {s}")))).collect();
    Some(format!("„{name}“ ist eine Szene. Gebraucht wird die Alert-Quelle selbst. Darin {}", if darin.is_empty() { "steckt keine Browserquelle.".into() } else { format!("stecken: {}. Nimm die, die er wirklich benutzt.", darin.join(", ")) }))
}
pub fn einrichten(v: &Value) -> Erg<Value> {
    nicht_live()?;
    let q = ordner().join("einrichtung.json");
    let mut e = lies_json(&q);
    for x in v["alerts"].as_array().into_iter().flatten().filter_map(|x| x.as_str()) {
        if let Some(rat) = alert_ist_szene(x) {
            return Err(rat);
        }
    }
    let sicherung = if ordner().join("vorher.json").exists() { Value::Null } else { sichern()? };
    if !e.is_object() || e["weg"] == true {
        e = json!({"szene": "Bar", "avatar": "", "bildschirm": "", "alerts": [], "hochkant": "", "chat": ""});
    }
    if let Some(ja) = v["hochkant"].as_bool() {
        e["hochkant"] = json!(if ja { "Bar hochkant" } else { "" });
    }
    // Hat er für Hochkant sonst nichts, bleibt unsere Szene immer an. Sonst sähen die Zuschauer beim Spielen ein leeres Bild
    let eigene = |e: &Value| obs()["hochkant_szenen"].as_array().into_iter().flatten().any(|s| s["name"] != e["hochkant"] && s["darin"].as_array().is_some_and(|d| !d.is_empty()));
    if let Some(ja) = v["hochkant_immer"].as_bool() {
        e["hochkant_immer"] = json!(ja);
    } else if !e["hochkant_immer"].is_boolean() {
        e["hochkant_immer"] = json!(!eigene(&e));
    }
    let (hier, dort) = (obs()["sammlung"].as_str().unwrap_or("").to_string(), e["sammlung"].as_str().unwrap_or("").to_string());
    if !dort.is_empty() && dort != hier && !sammlung_da(&dort) {
        let _ = fs::rename(ordner().join("vorher.json"), ordner().join(format!("vorher-{}.json", jetzt()))); // die Sammlung ist weg, dort ist nichts mehr zurückzubauen
    }
    if !dort.is_empty() && dort != hier && ordner().join("vorher.json").exists() {
        return Err(format!("Eingerichtet ist die Szenensammlung „{dort}“, offen ist „{hier}“. Erst in OBS dorthin wechseln, oder dort obs_ausbauen."));
    }
    e["sammlung"] = json!(hier);
    let rollen = |e: &Value| -> Vec<String> { [&e["avatar"], &e["bildschirm"]].into_iter().chain(e["alerts"].as_array().into_iter().flatten().map(|x| &x["name"])).filter_map(|x| x.as_str()).filter(|x| !x.is_empty()).map(String::from).collect() };
    let vorher: Vec<String> = rollen(&e).into_iter().chain(e["nicht_mehr"].as_array().into_iter().flatten().filter_map(|x| x["name"].as_str()).map(String::from)).collect();
    for k in ["szene", "avatar", "bildschirm", "hochkant"] {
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
    let jetzt_: Vec<String> = rollen(&e);
    let mut weg: Vec<String> = vorher.into_iter().filter(|x| !jetzt_.contains(x)).collect();
    weg.sort();
    weg.dedup();
    e["nicht_mehr"] = weg.iter().map(|x| json!({"name": x})).collect(); // nimmt das Plugin aus unseren Szenen, bei ihm bleibt alles liegen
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
        sag("fehler", "OBS ist zu oder das Plugin fehlt. Liegt bar-wechsler.dll in C:\\ProgramData\\obs-studio\\plugins\\bar-wechsler\\bin\\64bit? Das OBS muss 30.2 oder neuer sein. Ein tragbares OBS lädt nur Plugins aus seinem eigenen Ordner.".into());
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
    // Kommt ein Alert auf zwei Wegen in unsere Szene, ist er doppelt zu sehen und zu hören
    let alle_szenen = szenen_in_obs();
    for unsere in [&szene, &text(&e["hochkant"])] {
        let Some(s) = alle_szenen.iter().find(|s| !unsere.is_empty() && s.0 == *unsere) else { continue };
        for a in e["alerts"].as_array().into_iter().flatten().filter_map(|x| x["name"].as_str()) {
            let wege: Vec<&str> = s.1.iter().filter(|x| *x == a || steckt(&alle_szenen, x, a, 0)).map(|x| x.as_str()).collect();
            if wege.len() > 1 {
                sag("fehler", format!("Der Alert „{a}“ liegt in „{unsere}“ mehrfach, er kommt doppelt: {}. Nur die Quelle selbst darf dort liegen, das andere soll er in OBS aus dieser Szene nehmen.", wege.join(", ")));
            }
        }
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
        let ohne: Vec<&str> = szenen.iter().filter(|s| !s.1.is_empty() && !steckt(&szenen, &s.0, a, 0)).map(|s| s.0.as_str()).collect();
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
        let schon = quellen.iter().any(|x| alerts.iter().any(|a| x["name"] == a.as_str()) && !s.is_empty() && text(&x["seite"]).to_lowercase() == s); // vom selben Dienst ist schon einer da
        if !schon && !alerts.contains(&n) && ["streamelements", "streamlabs", "tipeee", "soundalerts", "sound-alerts", "botrix", "own3d", "kofi", "ko-fi", "blerp", "pally", "tangia"].iter().any(|x| s.contains(x)) {
            sag("frage", format!("„{n}“ kommt von {s}. Sind das Alerts, die auch in der Bar zu sehen sein sollen?"));
        }
        if n.starts_with("Regie ") && q["art"] == "browser_source" {
            sag("frage", format!("„{n}“ stammt von der alten Online-Regie. Soll sie weg? Beide zusammen zeigen alles doppelt."));
        }
    }
    let hoch: Vec<String> = o["hochkant_szenen"].as_array().into_iter().flatten().map(|x| text(&x["name"])).collect();
    if text(&e["hochkant"]).is_empty() && !hoch.is_empty() && !szene.is_empty() {
        sag("frage", format!("Es gibt eine Leinwand für Hochkant mit den Szenen {}. Soll die Bar dort auch laufen? Dann hochkant=true, sie bekommt eine eigene Szene.", hoch.join(", ")));
    }
    if !text(&e["hochkant"]).is_empty() {
        let andere: Vec<_> = hoch.iter().filter(|h| **h != text(&e["hochkant"])).map(|h| format!("„{h}“")).collect();
        sag("hinweis", if e["hochkant_immer"] == true {
            format!("Hochkant läuft immer „{}“, auch beim Spielen{}.", text(&e["hochkant"]), if andere.is_empty() { String::new() } else { format!(". Daneben gibt es noch {}, die laufen dann nie. Soll beim Spielen eine davon laufen: obs_einrichten mit hochkant_immer=false", andere.join(", ")) })
        } else {
            format!("Hochkant läuft in der Bar „{}“, sonst die Szene, die vorher lief ({}). Soll immer nur die Bar laufen: obs_einrichten mit hochkant_immer=true.", text(&e["hochkant"]), andere.join(", "))
        });
    }
    for (b, x) in lies_json(&ordner().join("ausgefallen.json")).as_object().into_iter().flatten() {
        sag("hinweis", format!("Die Bar „{b}“ ist {} mal ausgefallen, das Backup sprang ein.{} bar_lesen und den Fehler suchen, oder bar_zurueck.", x["mal"], if x["mal"].as_u64() > Some(1) { " Der Zufall lässt sie jetzt weg." } else { "" }));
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
