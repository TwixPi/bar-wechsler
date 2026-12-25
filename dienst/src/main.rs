#![windows_subsystem = "windows"]
//! Bar-Wechsler: kleines Fenster mit den Namen der Bars. Klick wechselt, Hineinziehen baut ein. „Bar-Wechsler.exe mcp“ ist der Anschluss für KIs.
mod api;
mod dauer;
mod einbetten;
mod fenster;
mod kern;
mod ki;
fn main() {
    let start = kern::bereite();
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        return ki::mcp();
    }
    if std::env::args().nth(1).as_deref() == Some("dienst") {
        let a: Vec<String> = std::env::args().collect();
        return dauer::laufe(a.get(2).and_then(|x| x.parse().ok()).unwrap_or(0), a.get(3).map(Into::into).unwrap_or_default());
    }
    let api = api::starte(); // auch wenn oben etwas klemmte
    fenster::zeige(start.and(api).err());
}
