#![windows_subsystem = "windows"]
//! Bar-Wechsler: kleines Fenster mit den Namen der Bars. Klick wechselt, Hineinziehen baut ein. „Bar-Wechsler.exe mcp“ ist der Anschluss für KIs.
mod api;
mod einbetten;
mod fenster;
mod kern;
mod ki;
fn main() {
    let start = kern::bereite();
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        return ki::mcp();
    }
    let api = api::starte(); // auch wenn oben etwas klemmte
    fenster::zeige(start.and(api).err());
}
