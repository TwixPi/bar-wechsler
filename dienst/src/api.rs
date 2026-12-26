//! API nur für diesen PC: http://127.0.0.1:47820. GET / erklärt alles, POST /<werkzeug> mit JSON tut es.
//! Webseiten kommen nicht heran: Browser schicken Origin oder Sec-Fetch-Site mit, beides wird abgelehnt, ebenso ein fremder Host (DNS-Rebinding).
use crate::ki::{self, Antwort};
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    time::Duration,
};
pub fn port() -> u16 {
    std::env::var("BARWECHSLER_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(47820)
}
pub fn starte() -> Result<(), String> {
    let l = match TcpListener::bind(("127.0.0.1", port())) {
        Ok(l) => l,
        Err(_) if schon_da() => return Ok(()), // OBS hat den Dienst schon gestartet
        Err(e) => return Err(format!("Port {}: {e}", port())),
    };
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            std::thread::spawn(move || drop(bediene(s)));
        }
    });
    Ok(())
}
fn schon_da() -> bool {
    let Ok(mut s) = TcpStream::connect(("127.0.0.1", port())) else { return false };
    let _ = s.set_read_timeout(Some(Duration::from_secs(3)));
    let mut t = String::new();
    let _ = write!(s, "GET / HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n\r\n", port()).and_then(|_| s.read_to_string(&mut t));
    t.contains("Bar-Wechsler")
}
fn sende(s: &mut TcpStream, code: &str, typ: &str, b: &[u8]) -> std::io::Result<()> {
    write!(s, "HTTP/1.1 {code}\r\nContent-Type: {typ}\r\nContent-Length: {}\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n\r\n", b.len())?;
    s.write_all(b)
}
fn bediene(mut s: TcpStream) -> std::io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(20)))?;
    let (mut b, mut p) = (vec![], [0u8; 16384]);
    let kopf = loop {
        if let Some(i) = b.windows(4).position(|w| w == b"\r\n\r\n") {
            break i;
        }
        let n = s.read(&mut p)?;
        if n == 0 || b.len() > 65536 {
            return Ok(());
        }
        b.extend_from_slice(&p[..n]);
    };
    let k = String::from_utf8_lossy(&b[..kopf]).into_owned();
    let feld = |n: &str| k.lines().skip(1).find_map(|z| z.split_once(':').filter(|x| x.0.eq_ignore_ascii_case(n)).map(|x| x.1.trim().to_string()));
    let json_typ = "application/json; charset=utf-8";
    let fehler = |t: &str| json!({"fehler": t}).to_string().into_bytes();
    let wirt = feld("host").unwrap_or_default();
    let laenge = feld("content-length").and_then(|x| x.parse::<usize>().ok()).unwrap_or(0);
    if laenge > 280 << 20 {
        return sende(&mut s, "413 Too Large", json_typ, &fehler("Zu groß."));
    }
    if feld("expect").is_some() {
        s.write_all(b"HTTP/1.1 100 Continue\r\n\r\n")?;
    }
    let verboten = feld("origin").is_some() || feld("sec-fetch-site").is_some_and(|x| x != "none") || ![format!("127.0.0.1:{}", port()), format!("localhost:{}", port())].contains(&wirt);
    let mut rumpf = b.split_off(kopf + 4);
    while rumpf.len() < if verboten { laenge.min(1 << 20) } else { laenge } {
        let n = s.read(&mut p)?;
        if n == 0 {
            return Ok(());
        }
        rumpf.extend_from_slice(&p[..n]);
    }
    if verboten {
        return sende(&mut s, "403 Forbidden", json_typ, &fehler("Webseiten dürfen das nicht."));
    }
    let mut z = k.lines().next().unwrap_or("").split(' ');
    let (art, weg) = (z.next().unwrap_or(""), z.next().unwrap_or("").trim_matches('/').to_string());
    if weg.is_empty() {
        let t = format!("{}\nAPI: POST http://127.0.0.1:{}/<werkzeug> mit JSON, Antwort JSON (bild: PNG, bar_lesen: HTML). GET geht für stand, pruefen und bild, aber nur ohne Angaben: Hochkant mit POST.\nMCP: Bar-Wechsler.exe mcp\n\n{}", ki::ANLEITUNG, port(), serde_json::to_string_pretty(&ki::werkzeuge()).unwrap());
        return sende(&mut s, "200 OK", "text/plain; charset=utf-8", t.as_bytes());
    }
    if art != "POST" && !(art == "GET" && ["stand", "bild", "pruefen"].contains(&weg.as_str())) {
        return sende(&mut s, "405 Method Not Allowed", json_typ, &fehler("Bitte POST."));
    }
    let v = match serde_json::from_slice::<Value>(if rumpf.is_empty() { b"{}" } else { &rumpf }) {
        Ok(v) if v.is_object() => v,
        _ => return sende(&mut s, "400 Bad Request", json_typ, &fehler("Das ist kein JSON-Objekt.")),
    };
    match ki::tu(&weg, &v) {
        Ok(Antwort::Daten(d)) => sende(&mut s, "200 OK", json_typ, d.to_string().as_bytes()),
        Ok(Antwort::Text(t)) => sende(&mut s, "200 OK", "text/plain; charset=utf-8", t.as_bytes()),
        Ok(Antwort::Bild(b)) => sende(&mut s, "200 OK", "image/png", &b),
        Err(f) => sende(&mut s, "400 Bad Request", json_typ, &fehler(&f)),
    }
}
