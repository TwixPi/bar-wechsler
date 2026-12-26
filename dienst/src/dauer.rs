//! Läuft ohne Fenster, solange OBS offen ist: API und Updates. Das Plugin startet es mit OBS zusammen.
//! Updates: einmal am Tag wird bei GitHub nach der neuesten Fassung gefragt, mehr geht nicht ins Internet. Geladen wird erst, wenn der Nutzer im Dock zustimmt,
//! geprüft gegen die Prüfsumme aus derselben Veröffentlichung, eingebaut erst, wenn OBS zu ist.
use crate::kern::{self, Erg};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::Urlmon::URLDownloadToFileW, Threading::*},
    },
    core::*,
};
const HIER: &str = env!("CARGO_PKG_VERSION");
fn quelle() -> String {
    std::env::var("BARWECHSLER_UPDATES").unwrap_or_else(|_| "https://api.github.com/repos/TwixPi/bar-wechsler/releases/latest".into())
}
fn nummer(v: &str) -> Option<(u32, u32, u32)> {
    let mut t = v.trim_start_matches('v').split('.').map(|x| x.parse().ok());
    Some((t.next()??, t.next()??, t.next()??))
}
fn hole(url: &str, ziel: &Path) -> Erg<Vec<u8>> {
    if !url.starts_with("https://") && !(url.starts_with("http://127.0.0.1:") && std::env::var_os("BARWECHSLER_UPDATES").is_some()) {
        return Err("Nur über https.".into());
    }
    let _ = fs::remove_file(ziel);
    // Die Zeit am Ende verhindert eine alte Antwort aus dem Zwischenspeicher von Windows
    let u = HSTRING::from(format!("{url}{}t={}", if url.contains('?') { '&' } else { '?' }, kern::jetzt()));
    unsafe { URLDownloadToFileW(None, &u, &HSTRING::from(ziel), 0, None) }.map_err(|e| format!("Laden: {e}"))?;
    fs::read(ziel).map_err(|e| format!("Laden: {e}"))
}
fn melde(v: Value) {
    let _ = kern::schreibe(&kern::ordner().join("update.json"), v.to_string().as_bytes());
}
fn schau_nach() -> Erg<()> {
    let o = kern::ordner();
    let v: Value = serde_json::from_slice(&hole(&quelle(), &o.join("update.tmp"))?).map_err(|e| e.to_string())?;
    let _ = fs::remove_file(o.join("update.tmp"));
    let neu = v["tag_name"].as_str().unwrap_or("").trim_start_matches('v').to_string();
    if nummer(&neu).is_some_and(|n| Some(n) > nummer(HIER)) {
        let datei = |p: &dyn Fn(&str) -> bool| v["assets"].as_array().into_iter().flatten().find(|a| a["name"].as_str().is_some_and(p)).and_then(|a| a["browser_download_url"].as_str()).unwrap_or("").to_string();
        let zip = datei(&|n| n.starts_with("Bar-Wechsler-") && n.ends_with(".zip"));
        if !zip.is_empty() {
            melde(json!({"stand": "da", "neu": neu, "text": v["body"].as_str().unwrap_or(""), "zip": zip, "summe": datei(&|n| n == "SHA256SUMS.txt")}));
        }
    } else {
        let _ = fs::remove_file(o.join("update.json"));
    }
    Ok(())
}
fn lade(u: &Value) -> Erg<()> {
    let o = kern::ordner();
    let t = |k: &str| u[k].as_str().unwrap_or("").to_string();
    let zip = hole(&t("zip"), &o.join("update.tmp"))?;
    let summen = String::from_utf8_lossy(&hole(&t("summe"), &o.join("update-summe.tmp"))?).into_owned();
    for n in ["update.tmp", "update-summe.tmp"] {
        let _ = fs::remove_file(o.join(n));
    }
    let ist: String = Sha256::digest(&zip).iter().map(|b| format!("{b:02x}")).collect();
    let name = t("zip").rsplit('/').next().unwrap_or("").to_string();
    if !summen.lines().any(|z| z.split_whitespace().collect::<Vec<_>>() == [ist.as_str(), name.as_str()]) {
        return Err("Die Prüfsumme stimmt nicht, nichts eingebaut.".into());
    }
    let (ziel, ganz) = (o.join("update-halb"), o.join("update")); // erst fertig ausgepackt heißt es „update“
    let _ = fs::remove_dir_all(&ziel);
    let _ = fs::remove_dir_all(&ganz);
    let mut z = zip::ZipArchive::new(Cursor::new(zip)).map_err(|e| e.to_string())?;
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|e| e.to_string())?;
        let n = e.name().map_err(|e| e.to_string())?.replace('\\', "/");
        let Some((_, n)) = n.split_once('/').map(|(a, b)| (a.to_string(), b.to_string())) else { continue }; // der Ordner Bar-Wechsler-x.y.z
        if e.is_dir() || n.is_empty() || n.contains(':') || n.split('/').any(|t| t == "..") {
            continue;
        }
        let p = ziel.join(n);
        fs::create_dir_all(p.parent().unwrap()).map_err(|e| e.to_string())?;
        let mut b = vec![];
        e.read_to_end(&mut b).map_err(|e| e.to_string())?;
        fs::write(p, b).map_err(|e| e.to_string())?;
    }
    if !ziel.join("Bar-Wechsler.exe").is_file() || !ziel.join("bar-wechsler.dll").is_file() {
        let _ = fs::remove_dir_all(&ziel);
        return Err("Im Paket fehlt etwas.".into());
    }
    fs::rename(&ziel, &ganz).map_err(|e| e.to_string())
}
/// Erst daneben ganz auf die Platte, dann umbenennen: Geht der PC gerade aus, liegt die alte oder die neue Datei da, nie eine halbe
fn tausche(von: &Path, nach: &Path) -> std::io::Result<()> {
    let neben = nach.with_extension("neu");
    fs::copy(von, &neben)?;
    fs::OpenOptions::new().write(true).open(&neben)?.sync_all()?;
    fs::rename(&neben, nach)
}
/// Erst umbenennen, dann löschen: Ein halb gelöschter Ordner sähe sonst aus wie ein fertiges Update
fn verwirf(o: &Path) {
    let weg = o.join("update-weg");
    let _ = fs::remove_dir_all(&weg);
    let _ = fs::rename(o.join("update"), &weg);
    let _ = fs::remove_dir_all(&weg);
}
/// OBS ist zu: Plugin und Programm tauschen, neue Bars dazu. Vorhandene Bars und Einstellungen bleiben
fn einbauen(dll: &Path) -> Erg<()> {
    let (o, neu) = (kern::ordner(), kern::ordner().join("update"));
    if !neu.join("Bar-Wechsler.exe").is_file() || !neu.join("bar-wechsler.dll").is_file() {
        verwirf(&o); // Rest von einem Abbruch. Bliebe er liegen, käme nie wieder ein Update
        return Err("Das geladene Update war unvollständig und ist verworfen.".into());
    }
    let f = |e: std::io::Error| e.to_string();
    let mut e = Ok(());
    for _ in 0..40 {
        e = tausche(&neu.join("bar-wechsler.dll"), dll); // OBS gibt die Datei manchmal erst nach einem Moment frei
        if e.is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    e.map_err(f)?;
    let (exe, alt) = (o.join("Bar-Wechsler.exe"), o.join("Bar-Wechsler.alt.exe"));
    let bereit = o.join("Bar-Wechsler.neu.exe");
    tausche(&neu.join("Bar-Wechsler.exe"), &bereit).map_err(f)?;
    if exe.exists() {
        if fs::remove_file(&alt).is_err() && alt.exists() {
            let _ = fs::rename(&alt, o.join(format!("Bar-Wechsler.alt-{}.exe", kern::jetzt()))); // läuft noch als MCP-Anschluss einer KI. Löschen geht dann nicht, umbenennen schon
        }
        fs::rename(&exe, &alt).map_err(f)?; // sich selbst überschreiben geht nicht, umbenennen schon. Fehlt die Datei genau jetzt, startet das Plugin die alte
    }
    if let Err(x) = fs::rename(&bereit, &exe) {
        let _ = fs::rename(&alt, &exe);
        return Err(x.to_string());
    }
    for n in ["LIESMICH.md", "ASTRA.md", "LICENSE", "LICENSE-Plugin", "LICENSE-Schrift.txt", "LICENSE-Fremde-Pakete.txt"] {
        let _ = fs::copy(neu.join(n), o.join(n));
    }
    for b in fs::read_dir(neu.join("bars")).into_iter().flatten().flatten() {
        let n = b.file_name().to_string_lossy().into_owned();
        let weg = fs::read_dir(o.join("weg")).into_iter().flatten().flatten().any(|w| w.file_name().to_string_lossy().rsplit_once('-').is_some_and(|x| x.0 == n)); // hat er sie weggelegt, kommt sie nicht wieder
        if !weg && !o.join("bars").join(&n).exists() {
            let z = o.join("bars").join(format!(".{n}"));
            fs::create_dir_all(&z).map_err(f)?;
            for d in fs::read_dir(b.path()).into_iter().flatten().flatten() {
                fs::copy(d.path(), z.join(d.file_name())).map_err(f)?;
            }
            fs::rename(z, o.join("bars").join(&n)).map_err(f)?;
        }
    }
    verwirf(&o);
    let _ = fs::remove_file(o.join("update.json"));
    // Die neue Fassung legt ihre Seiten hin, bevor OBS sie das nächste Mal lädt
    let _ = std::process::Command::new(&exe).arg("mcp").stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).status();
    Ok(())
}
pub fn laufe(obs: u32, dll: PathBuf) {
    let name = HSTRING::from(format!("BarWechslerDienst{}", crate::api::port()));
    let _sperre = unsafe { CreateMutexW(None, true, &name) };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return;
    }
    let o = kern::ordner();
    for d in fs::read_dir(&o).into_iter().flatten().flatten() {
        let n = d.file_name().to_string_lossy().into_owned();
        if n.starts_with("Bar-Wechsler.alt") && n.ends_with(".exe") {
            let _ = fs::remove_file(d.path()); // was noch läuft, bleibt bis zum nächsten Mal
        }
    }
    for n in ["update-weg", "update-halb"] {
        let _ = fs::remove_dir_all(o.join(n));
    }
    kern::aufraeumen();
    let mut besen = Instant::now();
    let _ = crate::api::starte(); // ist das Fenster offen, hat es die API schon
    let Ok(h) = (unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, obs) }) else { return };
    let (mut naechster, wunsch) = (Instant::now() + Duration::from_secs(if std::env::var_os("BARWECHSLER_UPDATES").is_some() { 2 } else { 25 }), o.join("update-wunsch.json"));
    let _ = fs::remove_file(&wunsch);
    while unsafe { WaitForSingleObject(h, 1000) } == WAIT_TIMEOUT {
        if besen.elapsed().as_secs() > 86400 {
            besen = Instant::now();
            kern::aufraeumen();
        }
        let bereit = o.join("update").is_dir();
        if !bereit && Instant::now() > naechster && kern::updates() {
            naechster = Instant::now() + Duration::from_secs(86400);
            let _ = schau_nach(); // kein Internet: morgen wieder
        }
        if wunsch.is_file() {
            let u: Value = fs::read(o.join("update.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
            let mut n = u.clone();
            n["stand"] = json!("laedt");
            melde(n);
            let mut n = u.clone();
            match lade(&u) {
                Ok(()) => n["stand"] = json!("bereit"),
                Err(e) => {
                    n["stand"] = json!("fehler");
                    n["grund"] = json!(e);
                }
            }
            melde(n);
            let _ = fs::remove_file(&wunsch);
        }
    }
    let _ = unsafe { CloseHandle(h) };
    if o.join("update").is_dir() && !dll.as_os_str().is_empty() {
        if let Err(e) = einbauen(&dll) {
            melde(json!({"stand": "fehler", "neu": "", "grund": e}));
        }
    }
}
