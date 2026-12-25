"""Update-Einbau, auch mittendrin abgeschossen, ganz ohne OBS und ohne Fenster. Die vier Teile laufen gleichzeitig. Aufruf: python test/updatetest.py <bar-wechsler.dll>
Statt OBS läuft ein schlafender Prozess. Endet er, baut der Dienst das Update ein"""
import hashlib,os,pathlib,random,shutil,subprocess,sys,tempfile,time
sys.stdout.reconfigure(encoding="utf-8",line_buffering=True);TEILE=("glatt","abbruch","ki","rest")
if len(sys.argv)<3:
    l=[subprocess.Popen([sys.executable,"-u",__file__,sys.argv[1],t]) for t in TEILE];sys.exit(any([p.wait() for p in l]))
W=pathlib.Path(__file__).resolve().parents[1];EXE,DLL,TEIL=W/"dienst/target/release/Bar-Wechsler.exe",pathlib.Path(sys.argv[1]).resolve(),sys.argv[2];N=0x08000000;schlecht=0;port=47860+200*TEILE.index(TEIL)
T=pathlib.Path(tempfile.mkdtemp());h=lambda p:hashlib.sha256(p.read_bytes()).hexdigest() if p.exists() else "fehlt"
def ok(g,t):
    global schlecht;schlecht+=not g;print("ok    " if g else "FEHLER",t)
def neues(o,z):(o/"update/bars/zwei").mkdir(parents=True);(o/"update/Bar-Wechsler.exe").write_bytes(EXE.read_bytes()+z);(o/"update/bar-wechsler.dll").write_bytes(DLL.read_bytes()+z);(o/"update/bars/zwei/bar.html").write_text("<p>zwei");(o/"update/bars/zwei/platz.json").write_text("{}")
def lege():
    o=T/"o";shutil.rmtree(o,ignore_errors=True);(o/"bars/eins").mkdir(parents=True);(o/"bars/eins/bar.html").write_text("<p>");(o/"bars/eins/platz.json").write_text("{}");shutil.copy(EXE,o);(o/"plugin").mkdir();shutil.copy(DLL,o/"plugin/bar-wechsler.dll");neues(o,b"NEU");return o
def runde(o,abschuss=None):
    global port;port+=1;exe=o/"Bar-Wechsler.exe";exe=exe if exe.exists() else o/"Bar-Wechsler.alt.exe" # wie dienst.cpp
    if not exe.exists():return "kein Programm mehr da"
    obs=subprocess.Popen([sys.executable,"-c","import time;time.sleep(60)"],creationflags=N);d=subprocess.Popen([str(exe),"dienst",str(obs.pid),str(o/"plugin/bar-wechsler.dll")],env={**os.environ,"BARWECHSLER":str(o),"BARWECHSLER_PORT":str(port),"BARWECHSLER_UPDATES":"http://127.0.0.1:1/x"},creationflags=N);time.sleep(.35);obs.kill();obs.wait()
    try:d.wait(abschuss if abschuss is not None else 25)
    except subprocess.TimeoutExpired:
        d.kill();d.wait()
        if abschuss is None:return "hängt"
def ganz(o,z=b"NEU"):return h(o/"Bar-Wechsler.exe")==hashlib.sha256(EXE.read_bytes()+z).hexdigest() and h(o/"plugin/bar-wechsler.dll")==hashlib.sha256(DLL.read_bytes()+z).hexdigest() and (o/"bars/zwei/bar.html").exists() and not (o/"update").exists()
o=lege()
if TEIL=="glatt":r=runde(o);rest=[x.name for x in [*o.iterdir(),*(o/"plugin").iterdir()] if "update-" in x.name or ".neu" in x.name];ok(not r and ganz(o) and not rest,f"Update eingebaut, nichts bleibt liegen {r or ''}{rest or ''}")
if TEIL=="abbruch":
    t0=time.time();n=0;l=[]
    while time.time()-t0<40:
        o=lege();w=random.uniform(0,.12);runde(o,w);r=runde(o) if (o/"update").exists() or not (o/"Bar-Wechsler.exe").exists() else None;n+=1
        if r or not ganz(o):l.append((round(w,3),r,sorted(x.name for x in o.iterdir())))
    ok(not l,f"{n} mal mitten im Einbau abgeschossen, beim nächsten Schließen immer heil {l[:2] or ''}")
if TEIL=="ki":
    k=subprocess.Popen([str(o/"Bar-Wechsler.exe"),"mcp"],stdin=subprocess.PIPE,stdout=subprocess.DEVNULL,env={**os.environ,"BARWECHSLER":str(o),"BARWECHSLER_PORT":str(port+150)},creationflags=N);time.sleep(.5);runde(o);a=ganz(o);shutil.rmtree(o/"bars/zwei");neues(o,b"NOCHMAL");runde(o);b=ganz(o,b"NOCHMAL");ok(a and b,f"die KI bleibt über zwei Updates verbunden: {a} {b}")
    k.stdin.close();k.wait(5);runde(o);ok(not list(o.glob("Bar-Wechsler.alt-*")),"danach sind die alten Programme aufgeräumt")
if TEIL=="rest":
    runde(o);(o/"update/bars").mkdir(parents=True);t0=time.time();runde(o);ok(not (o/"update").exists() and time.time()-t0<5,f"halber Rest eines Updates wird verworfen, {time.time()-t0:.1f} s")
shutil.rmtree(T,ignore_errors=True);sys.exit(bool(schlecht))
