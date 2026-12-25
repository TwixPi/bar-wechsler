"""Prüft Fenster, API und KI-Anschluss in einem eigenen Ordner. Aufruf: python werkzeug/unsichtbar.py --sek 60 -- python test/diensttest.py [bild.png]"""
import base64,ctypes,http.client,io,json,os,pathlib,shutil,subprocess,sys,tempfile,time,zipfile
if os.environ.get("UNSICHTBAR")!="1":sys.exit("Nur über werkzeug/unsichtbar.py, sonst geht hier ein Fenster auf.")
W=pathlib.Path(__file__).resolve().parents[1];EXE=W/"dienst/target/release/Bar-Wechsler.exe";D=pathlib.Path(tempfile.mkdtemp())/"Jörg Müßig";PORT=47899;schlecht=0
D.mkdir();sys.path.insert(0,str(W/"test"));import muster;muster.lege(D);os.environ.update(BARWECHSLER=str(D),BARWECHSLER_PORT=str(PORT))
def ok(g,t):
    global schlecht;schlecht+=not g;print("ok    " if g else "FEHLER",t,flush=True)
def api(weg,d=None,kopf={},art="POST"):
    c=http.client.HTTPConnection("127.0.0.1",PORT,timeout=10);c.request(art,"/"+weg,None if d is None else json.dumps(d).encode(),kopf);r=c.getresponse();b=r.read()
    return r.status,(json.loads(b) if "json" in r.getheader("Content-Type","") else b)
def an():return json.loads((D/"an.json").read_text(encoding="utf-8"))
p=subprocess.Popen([str(EXE)]);t0=time.time()
while time.time()-t0<8:
    try:s=api("stand",art="GET");break
    except OSError:time.sleep(.05)
ok(s[0]==200 and len(s[1]["bars"])==5,f"Start in {time.time()-t0:.2f} s, Bars: {[b['name'] for b in s[1]['bars']]}")
ok(s[1]["obs"]=={"offen":False} and all((D/n).exists() for n in("bar.html","bar-vorn.html","hoch.html","hoch-vorn.html","tor.html","tor-hoch.html","chat.html","kamera.html","schalter.json")),"OBS zu wird erkannt, Seiten für OBS liegen da")
r=api("wechseln",{"bar":"Comic-Bar"});ok(r[0]==200 and an()["bar"]=="comic","wechseln nach Name")
r=api("wechseln",{"bar":"huette"});ok(an()["bar"]=="berg","wechseln nach Teil des Namens")
r=api("wechseln",{"bar":"gibtsnicht"});ok(r[0]==400 and "comic" in r[1]["fehler"],f"unbekannt: {r[1]}")
r=api("backup_setzen",{"bar":"eis"});n=an();ok(n["backup"]=="eis" and n["bar"]=="berg","Backup gesetzt, die laufende Bar bleibt")
for k,w in({"Origin":"https://boese.example"},"fremde Seite"),({"Origin":"null"},"lokale Datei im Browser"),({"Sec-Fetch-Site":"cross-site"},"Bild- oder Formulartrick"),({"Host":"boese.example"},"umgebogener Name"):
    v=an();r=api("wechseln",{"bar":"dorf"},k);ok(r[0]==403 and an()==v,f"abgewiesen: {w}")
r=api("bar_einbauen",{"name":"Käse Bar!","html":"<!doctype html><img src='https://x.example/a.png'><b>x</b>","avatar":{"x":10,"y":20,"b":100},"zeigen":True});ok(r[1].get("id")=="kaese-bar" and an()["bar"]=="kaese-bar" and any("Internet" in h for h in r[1]["hinweise"]) and any("bildschirm" in h for h in r[1]["hinweise"]),f"einbauen mit Hinweisen: {r[1]}")
nr=an()["nr"];api("platz_setzen",{"bar":"kaese-bar","bildschirm":{"x":1,"y":2,"b":300,"h":200}});q=json.loads((D/"bars/kaese-bar/platz.json").read_text(encoding="utf-8"));ok(q["bildschirm"]["b"]==300 and q["avatar"]["h"]==160 and an()["nr"]>nr,"Platz setzen wirkt sofort")
z=io.BytesIO()
with zipfile.ZipFile(z,"w") as f:f.writestr("meine/index.html","<body style=\"background:url(b.png)\"></body>");f.writestr("meine/b.png",base64.b64decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=="));f.writestr("../boese.txt","x")
(D/"z.zip").write_bytes(z.getvalue());r=api("bar_einbauen",{"name":"zip","pfad":str(D/"z.zip")});h=(D/"bars/zip/bar.html").read_text(encoding="utf-8");ok(r[0]==200 and "data:image/png;base64" in h and not (D/"bars/boese.txt").exists(),"ZIP wird zu einer Datei, Ausbruch aus dem Ordner geht nicht")
r=api("bar_weglegen",{"bar":"kaese-bar"});ok(r[0]==400,"die laufende Bar lässt sich nicht weglegen");api("wechseln",{"bar":"comic"});r=api("bar_weglegen",{"bar":"kaese-bar"});ok(r[0]==200 and not (D/"bars/kaese-bar").exists() and any((D/"weg").iterdir()),"weglegen löscht nichts")
r=api("schalter",{"aufzug":False,"ohne":["Eisbar","berg"]});ok(r[1]=={"aufzug":False,"zufall":True,"ohne":["eis","berg"],"updates":True},f"Schalter: {r[1]}");r=api("schalter",{"ohne":["gibtsnicht"]});ok(r[0]==400,"unbekannte Bar im Zufall wird abgelehnt")
for w,d in("obs_einrichten",{"avatar":"x"}),("obs_ausbauen",{}),("zufall",{}),("kamera_ansicht",{"ansicht":"beides"}),("alert_ausmessen",{"name":"x"}):r=api(w,d);ok(r[0]==400,f"{w} ohne OBS: {r[1]['fehler'][:70]}")
r=api("pruefen",art="GET");ok(r[1]["fertig"] is False and "OBS ist zu" in r[1]["punkte"][0]["text"],"pruefen sagt, dass OBS zu ist")
(D/"obs.json").write_text(json.dumps({"zeit":int(time.time()*1000),"live":True}));r=api("obs_einrichten",{"avatar":"x"});ok(r[0]==400 and "streamt" in r[1]["fehler"],"während eines Streams wird nichts eingebaut");(D/"obs.json").unlink()
h=D/"mithoch";h.mkdir();(h/"index.html").write_text("<p>quer");(h/"hoch.html").write_text("<p>hoch");(h/"hoch-vorn.html").write_text("<p>vorn");r=api("bar_einbauen",{"name":"Mit Hoch","pfad":str(h),"avatar":{"x":1,"y":2,"b":100},"bildschirm":{"x":1,"y":2,"b":300,"h":200}});ok(r[0]==400 and "1080 x 1920" in r[1]["fehler"],"Hochkant ohne Plätze: klare Antwort")
r=api("bar_einbauen",{"name":"Mit Hoch","pfad":str(h),"avatar":{"x":1,"y":2,"b":100},"bildschirm":{"x":1,"y":2,"b":300,"h":200},"alerts":{"x":5,"y":5,"b":600,"h":300},"hoch":{"avatar":{"x":9,"y":9,"b":90},"bildschirm":{"x":40,"y":700,"b":1000,"h":562}}});q=json.loads((D/"bars/mit-hoch/platz.json").read_text(encoding="utf-8"));ok(q["hoch"]["avatar"]["h"]==144 and q["alerts"]["b"]==600 and (D/"bars/mit-hoch/hoch-vorn.html").exists(),"Bar mit Hochkant-Fassung und Platz für Alerts")
api("bar_einbauen",{"name":"Mit Hoch","html":"<p>neu quer"});q=json.loads((D/"bars/mit-hoch/platz.json").read_text(encoding="utf-8"));ok(q["hoch"]["bildschirm"]["b"]==1000 and q["avatar"]["b"]==100,"nur quer ersetzt: Hochkant und Plätze bleiben");api("platz_setzen",{"bar":"mit-hoch","saison":{"von":"10-15","bis":"11-02"}});q=json.loads((D/"bars/mit-hoch/platz.json").read_text(encoding="utf-8"))["saison"];r=api("platz_setzen",{"bar":"mit-hoch","saison":{"von":"Oktober","bis":"11-02"}});api("platz_setzen",{"bar":"mit-hoch","saison":False});ok(q["von"]=="10-15" and r[0]==400 and "saison" not in json.loads((D/"bars/mit-hoch/platz.json").read_text(encoding="utf-8")),"Saison setzen, Unsinn ablehnen, wieder wegnehmen");api("bar_weglegen",{"bar":"mit-hoch"})
r=api("bild",art="GET");ok(r[0]==400 and "OBS ist zu" in r[1]["fehler"],"Bild ohne OBS: klare Antwort")
r=api("",art="GET");ok(r[0]==200 and "EINE BAR BAUEN" in r[1].decode(),"GET / erklärt alles")
# Fenster: nur dieses eine, auf dem unsichtbaren Desktop
sys.path.insert(0,str(W/"test"));import fenster
u=ctypes.windll.user32;x=next(x for x in fenster.fenster(p.pid) if x[1]=="Bars");time.sleep(.6)
if len(sys.argv)>1:fenster.bild(x[0],x[2],x[3],sys.argv[1])
i=[b["id"] for b in api("stand",art="GET")[1]["bars"]];f=u.GetDpiForWindow(x[0])/96;ziel=i[2];u.SendMessageW(x[0],0x202,0,int((2*40+20)*f)<<16|30);ok(an()["bar"]==ziel,f"Klick auf die dritte Zeile zeigt {ziel}")
q=subprocess.Popen([str(EXE)]);ok(q.wait(5)==0 and p.poll() is None,"zweiter Start macht kein zweites Fenster auf")
speicher=subprocess.run(["powershell","-NoProfile","-Command",f"$p=Get-Process -Id {p.pid};[int]($p.WorkingSet64/1MB);$c=$p.CPU;sleep 3;$p.Refresh();$p.CPU-$c"],capture_output=True,text=True).stdout.split();print("      Fenster braucht",speicher[0],"MB, CPU in 3 s:",speicher[1],"s")
u.PostMessageW(x[0],0x10,0,0);ok(p.wait(5)==0,"Schließen beendet den Dienst")
# KI-Anschluss, ohne dass das Fenster läuft
m=subprocess.Popen([str(EXE),"mcp"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,encoding="utf-8")
def ruf(methode,**k):
    m.stdin.write(json.dumps({"jsonrpc":"2.0","id":1,"method":methode,"params":k})+"\n");m.stdin.flush();return json.loads(m.stdout.readline())["result"]
r=ruf("initialize",protocolVersion="2025-06-18");ok("1920 x 1080" in r["instructions"] and r["serverInfo"]["name"]=="bar-wechsler","KI bekommt die Anleitung beim Verbinden")
m.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n');r=ruf("tools/list");ok(len(r["tools"])==16,f"Werkzeuge: {[t['name'] for t in r['tools']]}")
r=ruf("tools/call",name="wechseln",arguments={"bar":"dorf"});ok(an()["bar"]=="dorf","KI wechselt, auch wenn das Fenster zu ist")
r=ruf("tools/call",name="bar_lesen",arguments={"bar":"comic"});ok(1000<len(r["content"][0]["text"])<60000,f"Bar lesen ohne Bilder: {len(r['content'][0]['text'])} Zeichen")
r=ruf("tools/call",name="wechseln",arguments={});ok(r.get("isError") and "bar" in r["content"][0]["text"],"fehlende Angabe wird erklärt")
m.stdin.close();ok(m.wait(5)==0,"KI-Anschluss endet sauber");shutil.rmtree(D.parent,ignore_errors=True);sys.exit(bool(schlecht))
