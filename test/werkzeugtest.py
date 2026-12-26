"""Eine KI ändert Bars: Bilder, Tresen und Verschobenes dürfen dabei nie verloren gehen. Ohne OBS und ohne Fenster. Aufruf: python test/werkzeugtest.py [Bar-Wechsler.exe]"""
import concurrent.futures as cf,http.client,json,os,pathlib,re,shutil,subprocess,sys,tempfile,time
sys.stdout.reconfigure(encoding="utf-8",line_buffering=True);W=pathlib.Path(__file__).resolve().parents[1];EXE=pathlib.Path(sys.argv[1]) if len(sys.argv)>1 else W/"dienst/target/release/Bar-Wechsler.exe";D=pathlib.Path(tempfile.mkdtemp())/"Jörg Müßig";shutil.copytree(W/"bars",D/"bars");PORT=47931;N=0x08000000;schlecht=0
def ok(g,t):
    global schlecht;schlecht+=not g;print("ok    " if g else "FEHLER",t)
obs=subprocess.Popen([sys.executable,"-c","import time;time.sleep(120)"],creationflags=N);d=subprocess.Popen([str(EXE),"dienst",str(obs.pid),""],env={**os.environ,"BARWECHSLER":str(D),"BARWECHSLER_PORT":str(PORT),"BARWECHSLER_UPDATES":"http://127.0.0.1:1/x"},creationflags=N)
def api(w,**a):
    c=http.client.HTTPConnection("127.0.0.1",PORT,timeout=30);c.request("POST","/"+w,json.dumps(a).encode());r=c.getresponse();b=r.read();return json.loads(b) if "json" in (r.getheader("Content-Type") or "") else b.decode("utf-8","replace")
import atexit;atexit.register(lambda:(obs.kill(),d.kill()))
for _ in range(50):
    try:api("stand");break
    except OSError:time.sleep(.1)
def html(x):return x if isinstance(x,str) else x.get("html") or x.get("text") or json.dumps(x)
datei=lambda b,n="bar.html":(D/"bars"/b/n).read_text(encoding="utf-8") if (D/"bars"/b/n).exists() else None
bilder=lambda t:re.findall(r"base64,([A-Za-z0-9+/=]{40,})",t or "");gem=lambda b,v=None:(D/"bars"/b/"gemerkt.json").write_text(json.dumps(v)) if v else json.loads((D/"bars"/b/"gemerkt.json").read_text()) if (D/"bars"/b/"gemerkt.json").exists() else {}
# ---- Lesen, ändern, zurückschreiben
alt=datei("pott-eck");h=html(api("bar_lesen",bar="pott-eck"));ok(len(h)<120000 and len(bilder(alt))>=2,f"gelesen ohne Bilder: {len(h)} statt {len(alt)} Zeichen")
gem("pott-eck",{"avatar":{"x":7,"sx":1},"bildschirm":{"x":8,"sx":1},"alerts:Mein Alert":{"x":9,"sx":1}});r=api("bar_einbauen",name="pott-eck",html=h.replace("</body>","<!--waermer--></body>") if "</body>" in h else h+"<!--waermer-->");neu=datei("pott-eck");ok(bilder(neu)==bilder(alt) and "waermer" in neu,f"geändert und zurück: alle {len(bilder(alt))} Bilder sind noch da")
ok(set(gem("pott-eck"))=={"avatar","bildschirm","alerts:Mein Alert"},f"Verschobenes bleibt beim Ersetzen: {sorted(gem('pott-eck'))}")
r=api("bar_einbauen",name="pott-eck",html=re.sub(r"BILD_[a-z0-9_-]+","…",h));ok("fehler" in r and datei("pott-eck")==neu,f"gekürzte Bilder werden abgelehnt: {r.get('fehler','')[:70]}")
r=api("bar_zurueck",bar="pott-eck");ok(datei("pott-eck")==alt,f"rückgängig: genau die alte Fassung {r.get('fehler','')}");r=api("bar_zurueck",bar="pott-eck");ok(datei("pott-eck")==neu,"noch einmal: die Änderung ist wieder da")
r=api("bar_einbauen",name="Pott im Schnee",html=h);ok(bilder(datei(r.get("id","x")))==bilder(alt),"als Vorlage für eine neue Bar: Bilder kommen mit")
# ---- Tresen und Hochkant
v,ho=datei("silvester","vorn.html"),datei("silvester","hoch.html");r=api("bar_einbauen",name="silvester",html=html(api("bar_lesen",bar="silvester")));ok(datei("silvester","vorn.html")==v and datei("silvester","hoch.html")==ho and json.loads(datei("silvester","platz.json")).get("vorn") is True,"Tresen und Hochkant bleiben beim Ersetzen");ok(any("vorn" in x for x in r.get("hinweise",[])),"und die KI erfährt, dass sie noch die alten sind")
t=html(api("bar_lesen",bar="silvester",teil="vorn"));r=api("bar_einbauen",name="silvester",vorn=t+"<!--neu-->");x=datei("silvester","vorn.html") or "";ok("neu-->" in x and bilder(x)==bilder(v),f"nur den Tresen ändern {r.get('fehler','')}");api("bar_einbauen",name="silvester",html=html(api("bar_lesen",bar="silvester")),vorn="");ok(datei("silvester","vorn.html") is None,"Tresen auf Wunsch weg")
# ---- Plätze: nur das Angegebene gilt neu
r=api("platz_setzen",bar="pott-eck",avatar={"x":100,"y":200,"b":200,"h":300});ok(set(gem("pott-eck"))=={"bildschirm","alerts:Mein Alert"},f"Avatar neu gesetzt, der Rest bleibt verschoben: {sorted(gem('pott-eck'))}");api("platz_setzen",bar="pott-eck",name="Pott");r=api("platz_setzen",bar="pott-eck",avatar="links");ok("fehler" in r and set(gem("pott-eck"))=={"bildschirm","alerts:Mein Alert"},f"falsche Angabe wird erklärt: {r.get('fehler','')[:60]}")
# ---- Namen
n=len(list((D/"bars").iterdir()));r=api("bar_einbauen",name="Tokio-Bar",html="<p>neu");ok(r.get("id")=="tokio" and len(list((D/"bars").iterdir()))==n,f"„Tokio-Bar“ ersetzt tokio und legt keine zweite an: {r.get('id')}")
a,b=api("bar_einbauen",name="Bar 🎃",html="<p>eins"),api("bar_einbauen",name="Bar 🎄",html="<p>zwei");ok(a["id"]!=b["id"] and "eins" in datei(a["id"]),f"ähnliche Namen überschreiben sich nicht: {a['id']}, {b['id']}")
api("bar_weglegen",bar="silvester");r=api("bar_weglegen",bar="silvester");ok("fehler" in r and (D/"bars/silvester-vorn").exists(),f"zweimal weglegen trifft nicht die nächste: {r.get('fehler','')[:70]}")
# ---- Ordner mit Fremdem, Bomben
import zipfile
G=D.parent/"ordner";G.mkdir();(G/"bar.html").write_text("<img src=a.png><script>const n='a'</script>");(G/"a.png").write_bytes(b"\x89PNG"+os.urandom(200));(G/"schluessel.txt").write_text("sk_GEHEIM");(G/"daten.json").write_text('{"k":"live_GEHEIM"}');r=api("bar_einbauen",name="Ordner",pfad=str(G));t=html(api("bar_lesen",bar="ordner",ohne_bilder=False));import base64;ok("fehler" not in r and all(base64.b64encode(x)[:12].decode() not in t for x in(b"sk_GEHEIM",b'{"k":"live')) and any("schluessel" in x for x in r["hinweise"]),"Fremdes im Ordner kommt nicht in die Bar, und die KI erfährt es")
(D/"sicherung").mkdir(exist_ok=True);(D/"sicherung/bar.html").write_text("<p>");r=[api("bar_einbauen",name="S",pfad=str(D/"sicherung")),api("bar_einbauen",name="S",pfad=str(D))];ok(all("Schlüssel" in x.get("fehler","") for x in r),"aus der Sicherung lässt sich nichts einbauen")
def zipp(n,d):
    with zipfile.ZipFile(D.parent/n,"w",zipfile.ZIP_DEFLATED) as z:[z.writestr(k,v) for k,v in d.items()]
    t0=time.time();r=api("bar_einbauen",name=n,pfad=str(D.parent/n));return "fehler" in r and "80 MB" in r["fehler"] or (D/"bars"/r.get("id","x")/"bar.html").exists() and (D/"bars"/r["id"]/"bar.html").stat().st_size<90e6,time.time()-t0
r=[zipp("b1.zip",{"bar.html":"<img src=a.png>"*300,"a.png":b"\0"*(1<<20)}),zipp("b2.zip",{"bar.html":"<link rel=stylesheet href=a.css>","a.css":"@import 'a.css';"*14})];ok(all(a and b<8 for a,b in r) and d.poll() is None,f"Speicherbomben werden begrenzt: {[round(b,1) for _,b in r]} s")
# ---- Schalter und kaputte Dateien
r=[api("schalter",aufzug="aus"),api("schalter",ohne="halloween"),api("wechseln",bar=3)];ok(all("fehler" in x for x in r),f"unsinnige Schalter werden erklärt: {[x.get('fehler') for x in r]}")
(D/"an.json").write_text("5");r=api("backup_setzen",bar="tokio");ok("fehler" not in r and d.poll() is None,"kaputte an.json bringt nichts zum Absturz")
# ---- Viele auf einmal
def eins(i):return "fehler" in api("platz_setzen",bar="tokio",avatar={"x":100+i,"y":200,"b":200,"h":300})
t0=time.time()
with cf.ThreadPoolExecutor(6) as e:f=sum(e.map(eins,range(300)))
ok(f==0,f"300 Aufrufe gleichzeitig, {f} gescheitert, {time.time()-t0:.1f} s")
P=[subprocess.Popen([str(EXE),"mcp"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,env={**os.environ,"BARWECHSLER":str(D)},creationflags=N,text=True,encoding="utf-8") for _ in range(2)];api("wechseln",bar="halloween");nr=json.loads((D/"an.json").read_text())["nr"]
def ki(p,i):
    p.stdin.write(json.dumps({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"wechseln","arguments":{"bar":i}}})+"\n");p.stdin.flush();return p.stdout.readline()
with cf.ThreadPoolExecutor(2) as e:
    for i in range(40):list(e.map(ki,P,(("tokio","weihnacht"),("glueckauf","halloween"))[i%2]))
x=json.loads((D/"an.json").read_text())["nr"];ok(x==nr+80,f"zwei KIs gleichzeitig, kein Wechsel geht unter: {x-nr} von 80");[(p.stdin.close(),p.wait(5)) for p in P]
obs.kill();d.wait(10);
# ---- Aufräumen beim Start: Altes weg, das Wichtige bleibt
J=int(time.time()*1000);T=86400000
def ordner(p,n):(D/p).mkdir(parents=True,exist_ok=True);(D/p/"bar.html").write_bytes(b"x"*n)
for p in(D/"sicherung").iterdir():shutil.rmtree(p) if p.is_dir() else p.unlink()
for t in(90,40,20,3,1):ordner(f"sicherung/{J-t*T}",10)
for t in(30,11,9,1):ordner(f"alt/uralt/{J-t*T}",10)
for i in range(9):ordner(f"alt/dick{i}/{J-T*19//2-i*1000}",30<<20)
for n,t in(("an.json.plugin",1),("x.neu12-3",1),(f"vorher-{J}.json",20),("vorher-2.json",1)):(D/n).write_text("x");os.utime(D/n,(time.time()-t*86400,)*2)
(D/"ausgefallen.json").write_text(json.dumps({"lange-her":{"mal":2,"zuletzt":J-11*T},"neulich":{"mal":2,"zuletzt":J-T}}))
weg=len(list((D/"weg").iterdir()));obs=subprocess.Popen([sys.executable,"-c","import time;time.sleep(3)"],creationflags=N);d=subprocess.Popen([str(EXE),"dienst",str(obs.pid),""],env={**os.environ,"BARWECHSLER":str(D),"BARWECHSLER_PORT":str(PORT),"BARWECHSLER_UPDATES":"http://127.0.0.1:1/x"},creationflags=N);d.wait(30)
s=sorted(round((J-int(x.name))/T) for x in(D/"sicherung").iterdir());a=sorted(round((J-int(x.name))/T) for x in(D/"alt/uralt").iterdir());dick=sum(f.stat().st_size for f in(D/"alt").rglob("*") if f.is_file())/2**20
ok(s==[1,3,90],f"Sicherungen: erste, neueste und Jüngere bleiben, nach Tagen {s}");ok(a==[1,9],f"alte Fassungen über zehn Tage sind weg: {a}");ok(dick<=200,f"alte Fassungen zusammen {dick:.0f} MB, höchstens 200");ok(not (D/"an.json.plugin").exists() and not (D/"x.neu12-3").exists() and not (D/f"vorher-{J}.json").exists() and (D/"vorher-2.json").exists() and len(list((D/"weg").iterdir()))==weg,"Reste weg, weggelegte Bars bleiben")
ok(list(json.loads((D/"ausgefallen.json").read_text(encoding="utf-8")))==["neulich"],"nach zehn Tagen darf eine ausgefallene Bar wieder in den Zufall")
shutil.rmtree(D.parent,ignore_errors=True);sys.exit(bool(schlecht))
