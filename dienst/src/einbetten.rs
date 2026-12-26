//! Macht aus einer Seite mit Dateien daneben eine einzige HTML-Datei. OBS darf für Szenen nichts nachladen, weder vom PC noch aus dem Netz.
use crate::kern::endung;
use base64::{Engine, engine::general_purpose::STANDARD};
use regex::{Captures, Regex};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};
type Dateien = [(String, Vec<u8>)];
static VERWEIS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)(\s(?:src|poster)\s*=\s*|<link\b[^>]{0,300}?\shref\s*=\s*|<image\b[^>]{0,300}?\shref\s*=\s*)(?:"([^"<>]*)"|'([^'<>]*)'|([^\s"'<>=`]+))"#).unwrap());
static STIL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)url\(\s*(?:"([^"]*)"|'([^']*)'|([^"')\s]*))\s*\)|@import\s+(?:"([^"]*)"|'([^']*)')"#).unwrap());
static SKRIPT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<script\b[^>]*>(.*?)</script\s*>").unwrap());
static MODUL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\b(?:import|from)\s*\(?\s*["'][./]"#).unwrap());

pub fn typ(n: &str) -> &'static str {
    match endung(n).as_str() {
        "html" => "text/html",
        "css" => "text/css",
        "js" | "mjs" => "text/javascript",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "webm" => "video/webm",
        "mp4" => "video/mp4",
        "mp3" => "audio/mpeg",
        "m4a" => "audio/mp4",
        "ogg" => "audio/ogg",
        "wav" => "audio/wav",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        _ => "text/plain",
    }
}
fn daten(n: &str, b: &[u8]) -> String {
    format!("data:{};base64,{}", typ(n), STANDARD.encode(b))
}
pub fn prozent(s: &str) -> Option<String> {
    let (b, mut o, mut i) = (s.as_bytes(), vec![], 0);
    while i < b.len() {
        if b[i] == b'%' {
            o.push(u8::from_str_radix(s.get(i + 1..i + 3)?, 16).ok()?);
            i += 3;
        } else {
            o.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(o).ok()
}
struct Bau<'a> {
    d: &'a Dateien,
    /// Fest eingesetzt, braucht zur Laufzeit niemand mehr zu suchen
    drin: BTreeSet<String>,
    hinweise: BTreeSet<String>,
    summe: usize, // so viel ist schon eingebettet. Dieselbe Datei hundertmal verwiesen, zählt hundertmal
}
/// Größer lädt es in OBS nicht mehr flüssig
const HOECHSTENS: usize = 80 << 20;
/// Was eine Seite brauchen kann. Alles andere im Ordner bleibt draußen, dort könnte Privates liegen
const BRAUCHBAR: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "avif", "svg", "bmp", "ico", "mp4", "webm", "mov", "ogv", "ogg", "mp3", "wav", "m4a", "aac", "flac", "opus", "woff", "woff2", "ttf", "otf", "css", "js", "mjs", "json", "wasm", "glb", "gltf", "bin", "riv"];
impl Bau<'_> {
    /// Adresse → Datei im Paket. None, wenn sie nicht ersetzt wird
    fn finde(&mut self, in_: &str, u: &str) -> Option<usize> {
        let u = u.trim().replace("&amp;", "&");
        let klein = u.to_lowercase();
        if u.is_empty() || u.starts_with('#') || ["data:", "blob:", "about:", "javascript:"].iter().any(|p| klein.starts_with(p)) || u.contains("${") {
            return None;
        }
        if klein.starts_with("//") || klein.contains("://") {
            self.hinweise.insert(format!("{in_} lädt etwas aus dem Internet, das geht nicht: {}", kurz(&u)));
            return None;
        }
        let p = prozent(u.split(['?', '#']).next()?)?;
        let mut t: Vec<&str> = in_.split('/').collect();
        t.pop();
        for x in p.split('/') {
            match x {
                "" | "." => {}
                ".." => drop(t.pop()),
                _ => t.push(x),
            }
        }
        let z = t.join("/");
        let i = self.d.iter().position(|(n, _)| *n == z);
        if i.is_none() {
            self.hinweise.insert(format!("{in_} sucht „{}“, die Datei fehlt. Groß- und Kleinschreibung zählt.", kurz(&u)));
        }
        i
    }
    fn einsetzen(&mut self, in_: &str, u: &str, tiefe: u8) -> Option<String> {
        let i = self.finde(in_, u)?;
        let (n, b) = &self.d[i];
        self.summe += b.len() * 4 / 3 + 64;
        if self.summe > HOECHSTENS {
            return None;
        }
        self.drin.insert(n.clone());
        if endung(n) == "css" && tiefe < 4 {
            return Some(daten(n, self.stil(n, &String::from_utf8_lossy(b), tiefe + 1).as_bytes()));
        }
        Some(daten(n, b))
    }
    fn stil(&mut self, in_: &str, t: &str, tiefe: u8) -> String {
        STIL.replace_all(t, |m: &Captures| {
            let import = m.get(4).or(m.get(5));
            let u = import.or(m.get(1)).or(m.get(2)).or(m.get(3)).map_or("", |x| x.as_str());
            match self.einsetzen(in_, u, tiefe) {
                Some(d) if import.is_some() => format!("@import \"{d}\""),
                // Ohne Anführungszeichen, sie könnten ein style="…" beenden. Base64 braucht keine
                Some(d) => format!("url({d})"),
                None => m[0].to_string(),
            }
        })
        .into_owned()
    }
}
fn kurz(s: &str) -> String {
    s.chars().take(100).collect()
}
/// Ergebnis: die eine Seite und was darin nicht gehen wird
pub fn einbetten(d: &Dateien, start: &str) -> Result<(String, Vec<String>), String> {
    let mut b = Bau { d, drin: BTreeSet::new(), hinweise: BTreeSet::new(), summe: 0 };
    let roh = d.iter().find(|(n, _)| n == start).map(|(_, b)| String::from_utf8_lossy(b).into_owned()).unwrap_or_default();
    let t = roh.trim_start_matches('\u{feff}').trim_start();
    // Nur außerhalb der Skripte ersetzen: Darin wäre src='…' Programmtext, darum kümmert sich das Skript unten
    let (mut o, mut code, mut i) = (String::new(), String::new(), 0);
    let teil = |b: &mut Bau, s: &str| {
        let s = VERWEIS.replace_all(s, |m: &Captures| {
            let u = m.get(2).or(m.get(3)).or(m.get(4)).map_or("", |x| x.as_str());
            b.einsetzen(start, u, 0).map_or_else(|| m[0].to_string(), |d| format!("{}\"{d}\"", &m[1]))
        });
        b.stil(start, &s, 0)
    };
    for m in SKRIPT.captures_iter(t) {
        let innen = m.get(1).unwrap();
        o += &teil(&mut b, &t[i..innen.start()]);
        o += innen.as_str();
        code += innen.as_str();
        i = innen.end();
    }
    o += &teil(&mut b, &t[i..]);
    for (n, x) in d.iter().filter(|(n, _)| ["js", "mjs"].contains(&endung(n).as_str())) {
        if b.drin.contains(n) {
            code += &String::from_utf8_lossy(x);
        }
    }
    if MODUL.is_match(&code) {
        b.hinweise.insert("Ein Skript holt ein anderes per „import“. Das geht nicht, pack alles in eine Datei.".into());
    }
    // Was Skripte erst beim Laufen ansprechen, etwa n + '.webp'
    let wurzel = start.rsplit_once('/').map_or(String::new(), |x| format!("{}/", x.0));
    let rest: BTreeMap<&str, String> = d
        .iter()
        .filter(|(n, _)| {
            let stamm = n.rsplit('/').next().unwrap_or(n).split('.').next().unwrap_or("");
            !code.is_empty() && endung(n) != "html" && n != "plaetze.json" && n != "platz.json" && !n.starts_with("vorschau") && BRAUCHBAR.contains(&endung(n).as_str()) && (endung(n) != "json" || code.contains(stamm)) && (!b.drin.contains(n) || (typ(n).starts_with("image") && code.contains(stamm)))
        })
        .filter_map(|(n, x)| Some((n.strip_prefix(&wurzel)?, daten(n, x))))
        .collect();
    let fremd: Vec<_> = d.iter().map(|x| x.0.as_str()).filter(|n| endung(n) != "html" && !BRAUCHBAR.contains(&endung(n).as_str())).take(5).collect();
    if !fremd.is_empty() {
        b.hinweise.insert(format!("Nicht mitgenommen, eine Seite kann damit nichts anfangen: {}", fremd.join(", ")));
    }
    if b.summe + rest.values().map(String::len).sum::<usize>() > HOECHSTENS {
        return Err("Mit allen Bildern wäre die Seite über 80 MB groß, das ruckelt im Stream. Bilder verkleinern (WebP, höchstens 1920 breit) und jedes nur einmal einbinden.".into());
    }
    let kopf = if rest.is_empty() { String::new() } else { format!("<script>{}</script>", include_str!("nachladen.js").trim().replace("{{DATEIEN}}", &serde_json::to_string(&rest).unwrap().replace('<', "\\u003c"))) };
    let kopf = format!("<!doctype html>{kopf}");
    let o = if o.get(..9).is_some_and(|k| k.eq_ignore_ascii_case("<!doctype")) { o[o.find('>').map_or(0, |i| i + 1)..].to_string() } else { o };
    Ok((kopf + &o, b.hinweise.into_iter().collect()))
}
