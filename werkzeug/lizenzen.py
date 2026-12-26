"""Sammelt die Lizenztexte aller fremden Pakete, die im Programm stecken: python werkzeug/lizenzen.py [pruefen]
Schreibt dienst/FREMDE-LIZENZEN.txt. „pruefen“ sagt nur, ob ein Paket darin fehlt."""
import json,pathlib,re,subprocess,sys
W=pathlib.Path(__file__).resolve().parents[1];Z=W/"dienst/FREMDE-LIZENZEN.txt";ziel="x86_64-pc-windows-msvc";sys.stdout.reconfigure(encoding="utf-8")
def cargo(*a):return subprocess.run(["cargo",*a],cwd=W/"dienst",capture_output=True,text=True,encoding="utf-8",check=True).stdout
drin={tuple(z.split()[:2]) for z in cargo("tree","--locked","-e","normal","--target",ziel,"--prefix","none","-f","{p}").splitlines() if z and not z.startswith("bar-wechsler ")}
if "pruefen" in sys.argv:
    t=Z.read_text(encoding="utf-8");f=[f"{n} {v}" for n,v in sorted(drin) if f"\n{n} {v} | " not in t];print("Es fehlen, erst lizenzen.py laufen lassen: "+", ".join(f) if f else f"ok     {len(drin)} fremde Pakete, alle mit Lizenztext");sys.exit(bool(f))
P=[p for p in json.loads(cargo("metadata","--locked","--format-version","1","--filter-platform",ziel))["packages"] if (p["name"],"v"+p["version"]) in drin];texte={};ohne=[];liste=[]
for p in sorted(P,key=lambda p:(p["name"],p["version"])):
    o=pathlib.Path(p["manifest_path"]).parent;d=[x for x in sorted(o.iterdir()) if x.is_file() and re.match(r"(licen[cs]e|copying|copyright|notice|unlicense)",x.name,re.I)];n=f'{p["name"]} v{p["version"]}'
    liste.append(f'{n} | {p.get("license") or "siehe Text"} | {p.get("repository") or ""}')
    if not d:ohne.append((n,p.get("license"),", ".join(p.get("authors") or [])))
    for x in d:texte.setdefault(x.read_text(encoding="utf-8",errors="replace").replace("\r\n","\n").strip(),[]).append(n)
sys_=pathlib.Path(subprocess.run(["rustc","--print","sysroot"],capture_output=True,text=True).stdout.strip());std=[x for x in (sys_/"share/doc/rust").glob("*") if x.name in("COPYRIGHT","LICENSE-MIT","LICENSE-APACHE","COPYRIGHT-library.html")] if (sys_/"share/doc/rust").exists() else []
for x in std:
    if x.suffix!=".html":texte.setdefault(x.read_text(encoding="utf-8",errors="replace").replace("\r\n","\n").strip(),[]).append("Rust-Standardbibliothek")
L="="*80
Z.write_text(f"""Fremde Bausteine in Bar-Wechsler.exe

Das Programm enthält die folgenden freien Pakete. Sie gehören ihren Urhebern, hier stehen ihre Lizenzen.
Das OBS-Plugin (bar-wechsler.dll) steht unter GPL-2.0-or-later, sein Quellcode und der des Programms liegen
in https://github.com/TwixPi/bar-wechsler. OBS, Qt und Aitum Vertical sind nicht enthalten.

{chr(10).join(liste)}
Rust-Standardbibliothek | MIT OR Apache-2.0, hier genutzt unter Apache-2.0 (Text unten) | https://github.com/rust-lang/rust, The Rust Project Contributors
"""+"".join(f"\n{L}\n{', '.join(dict.fromkeys(n))}\n{L}\n{t}\n" for t,n in texte.items()),encoding="utf-8",newline="\n")
print(f"{len(P)} Pakete, {len(texte)} verschiedene Texte, {Z.stat().st_size//1000} KB. Ohne eigenen Text: {ohne}. Standardbibliothek: {[x.name for x in std]}")
