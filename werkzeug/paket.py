"""Packt alles in ein ZIP: python werkzeug/paket.py <bar-wechsler.dll>"""
import os,pathlib,re,shutil,subprocess,sys,tempfile,zipfile
W=pathlib.Path(__file__).resolve().parents[1];v=re.search(r'version = "(.+?)"',(W/"dienst/Cargo.toml").read_text(encoding="utf-8"))[1];Z=W/"fertig"/f"Bar-Wechsler-{v}"
if Z.exists():shutil.rmtree(Z)
Z.mkdir(parents=True);shutil.copy(sys.argv[1],Z/"bar-wechsler.dll");shutil.copytree(W/"bars",Z/"bars")
for q in("dienst/target/release/Bar-Wechsler.exe","LIESMICH.md","LICENSE","werkzeug/Einrichten.ps1","werkzeug/Einrichten.cmd"):shutil.copy(W/q,Z)
shutil.copy(W/"plugin/LICENSE",Z/"LICENSE-Plugin");shutil.copy(W/"PROMPT.md",Z)
with tempfile.TemporaryDirectory() as t: # die Seiten für OBS schreibt der Dienst selbst, mit „mcp“ geht dabei kein Fenster auf
    subprocess.run([str(Z/"Bar-Wechsler.exe"),"mcp"],input=b"",env={**os.environ,"BARWECHSLER":t},check=True)
    for n in("bar.html","bar-vorn.html"):shutil.copy(pathlib.Path(t)/n,Z)
def zippe(z,o,wurzel):
    with zipfile.ZipFile(z,"w",zipfile.ZIP_DEFLATED,compresslevel=9) as f:
        for p in sorted(o.rglob("*")):
            if p.is_file():f.write(p,p.relative_to(wurzel).as_posix())
S=W/"streamdeck/dev.twixpi.barwechsler.sdPlugin";zippe(Z/"Bar-Wechsler.streamDeckPlugin",S,S.parent);z=W/"fertig"/f"Bar-Wechsler-{v}.zip";zippe(z,Z,Z.parent);print(z,f"{z.stat().st_size/1e6:.1f} MB")
