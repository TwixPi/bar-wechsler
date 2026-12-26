"""Der Alltag: wechseln, Zufall, Aufzug, Abstürze, Neustart, Update.
  python werkzeug/unsichtbar.py --kopie --sek 260 -- python test/betriebstest.py <bar-wechsler.dll> <ergebnisordner> [ordner mit weiteren bars]"""
from obsbasis import *
import obsbasis as b_,hashlib,http.server,threading,zipfile
import numpy as np
# ---- Fünf Bars, damit der Zufall etwas zu tun hat
sys.path.insert(0,str(W/"test"));import muster;muster.lege(D);ALLE=sorted(x.name for x in (D/"bars").iterdir());(D/"schalter.json").write_text('{"tor":true,"zufall":true,"ohne":[]}')
# ---- Ein nachgebautes GitHub mit einer neueren Fassung
G=D.parent/"github";G.mkdir();neu=G/"Bar-Wechsler-9.9.9";(neu/"bars/ganz-neu").mkdir(parents=True);(neu/"bars/ganz-neu/bar.html").write_text("<p>neu");(neu/"bars/ganz-neu/platz.json").write_text('{"name":"Ganz neu"}')
shutil.copy(D/"Bar-Wechsler.exe",neu);(neu/"bar-wechsler.dll").write_bytes(DLL.read_bytes()+b"NEU");(neu/"LIESMICH.md").write_text("neu")
with zipfile.ZipFile(G/"Bar-Wechsler-9.9.9.zip","w") as f:
    for x in neu.rglob("*"):
        if x.is_file():f.write(x,x.relative_to(G).as_posix())
    f.writestr("Bar-Wechsler-9.9.9/../../boese.txt","x")
summe=hashlib.sha256((G/"Bar-Wechsler-9.9.9.zip").read_bytes()).hexdigest();(G/"SHA256SUMS.txt").write_text("0"*64+"  Bar-Wechsler-9.9.9.zip\n")
besuch=[]
class H(http.server.SimpleHTTPRequestHandler):
    def __init__(s,*a,**k):super().__init__(*a,directory=str(G),**k)
    def log_message(s,*a):pass
    def do_GET(s):besuch.append(s.path);super().do_GET()
S=http.server.ThreadingHTTPServer(("127.0.0.1",0),H);threading.Thread(target=S.serve_forever,daemon=True).start();u=f"http://127.0.0.1:{S.server_port}/"
(G/"latest").write_text(json.dumps({"tag_name":"v9.9.9","body":"Mehr Bars","assets":[{"name":n,"browser_download_url":u+n} for n in("Bar-Wechsler-9.9.9.zip","SHA256SUMS.txt")]}));os.environ["BARWECHSLER_UPDATES"]=u+"latest"
p,o=startObs();b_.o=o;o("SetVideoSettings",baseWidth=1920,baseHeight=1080,outputWidth=1920,outputHeight=1080,fpsNumerator=30,fpsDenominator=1);warte(lambda:lebt(),15)
s=o("GetCurrentProgramScene")["currentProgramSceneName"]
for n in("spiel","avatar"):o("CreateInput",sceneName=s,inputName=f"Mein {n}",inputKind="image_source",inputSettings={"file":str(D/f"{n}.png")},sceneItemEnabled=True)
time.sleep(3.2);api("backup_setzen",{"bar":"beispielbar"});r=api("obs_einrichten",{"avatar":"Mein avatar","bildschirm":"Mein spiel","hochkant":"Vertikale Szene"});ok(not r.get("problem") and "fehler" not in r,"eingerichtet");o("SetCurrentProgramScene",sceneName="Bar")
ok(bool(warte(lambda:(D/"figur.json").exists(),16)),"Avatar ausgemessen");time.sleep(1)
# ---- Aufzug: vom Umbau ist nichts zu sehen
pruefbild("Vertikale Szene");o("SetCurrentProgramScene",sceneName="Prüfbild");time.sleep(1.5)
for b in("halloween" if (D/"bars/halloween").exists() else "comic","beispielbar"):m,n,e=fahre(b);ok(m<40 and n>40 and min(e)>0,f"Aufzug an, {b}: beim Umbau sichtbar {m} Punkte, {n} Bilder, danach {e}")
api("schalter",{"aufzug":False});time.sleep(1);m,n,e=fahre("eis");ok(m>400,"Aufzug aus: Bar wechselt ohne Tore");api("schalter",{"aufzug":True})
# ---- Plätze quer und hochkant
V=next(c["canvasUuid"] for c in o("GetCanvasList")["canvases"] if "ertical" in c["canvasName"]);t={i["sourceName"]:i["sceneItemTransform"] for i in o("GetSceneItemList",sceneName="Vertikale Szene",canvasUuid=V)["sceneItems"]}["Mein spiel"];w=platz("eis")["bildschirm"];ok(abs(t["positionX"]-w["x"]*.5625)<1 and abs(t["positionY"]-w["y"]*.5625-656)<1,"Bar ohne Hochkant-Fassung: liegt verkleinert in der Mitte, Bildschirm passt")
# ---- Zufall: jede einmal, bevor sich eine wiederholt, Abgehaktes nie
SAISON=[x for x in ALLE if "saison" in platz(x)];RAUS=["dorf","berg",*SAISON];api("schalter",{"ohne":RAUS});o("SetCurrentProgramScene",sceneName="Bar");time.sleep(1);start=api("stand")["an"];r=[api("zufall") for _ in range(len(ALLE)-len(RAUS)-(start not in RAUS))];print("     ",[x for x in r if "fehler" in x] or "");l=[x.get("an") for x in r];ok(len(set(l))==len(l) and not {*RAUS,start}&set(l),f"Zufall ohne Dorfkrug und Berghütte: {l}")
heute=time.strftime("%m-%d");andere="02-29" if heute!="02-29" else "03-01";api("schalter",{"ohne":[x for x in ALLE if x not in("anker","comic","eis")]});api("platz_setzen",{"bar":"comic","saison":{"von":andere,"bis":andere}});api("platz_setzen",{"bar":"eis","saison":{"von":heute,"bis":heute}});l=[api("zufall").get("an") for _ in range(4)];ok("comic" not in l and {"anker","eis"}>=set(l),f"außerhalb der Saison kommt eine Bar nicht dran: {l}");api("platz_setzen",{"bar":"comic","saison":False});api("schalter",{"ohne":RAUS})
def weg_und_zurueck(wo=s,sek=4):
    vor=api("stand")["an"];o("SetCurrentProgramScene",sceneName=wo);time.sleep(sek);n=api("stand")["an"];o("SetCurrentProgramScene",sceneName="Bar");time.sleep(1);return vor,n
v,n=weg_und_zurueck();ok(v!=n,f"Zufall an: ins Spiel und zurück, {v} -> {n}");v,n=weg_und_zurueck(sek=1.2);ok(v==n,"nur kurz weg: nichts passiert");api("schalter",{"zufall":False});v,n=weg_und_zurueck();ok(v==n,"Zufall aus: es bleibt dieselbe Bar");v,n=weg_und_zurueck("Prüfbild");ok(v==n,"eine Szene, in der die Bar steckt, zählt als Bar");api("schalter",{"zufall":True})
ok(len([i for i in o("GetSceneItemList",sceneName=s)["sceneItems"]])==2,"in die Spielszene kam nichts")
# ---- Dienst fällt aus
pid=lambda:subprocess.run(["powershell","-NoProfile","-Command",f"(Get-CimInstance Win32_Process -Filter \"Name='Bar-Wechsler.exe'\" | ? CommandLine -like '*dienst {p.pid} *').ProcessId"],capture_output=True,text=True).stdout.split()
a=pid();subprocess.run(["taskkill","/F","/PID",a[0]],capture_output=True);api_=lebt;vor=foto("Bar hinten");n=foto("Bar hinten");ok(hell(n)>5 and anders(vor,n)<12,f"Dienst abgeschossen: die Bar steht weiter da, Unterschied {anders(vor,n):.1f}");ok(bool(warte(lambda:lebt() and pid() and pid()!=a,14)),"das Plugin startet ihn von selbst neu")
# ---- Backup
api("backup_setzen",{"bar":"beispielbar"});api("wechseln",{"bar":"beispielbar"});time.sleep(3);must=foto("Bar hinten");api("wechseln",{"bar":"glueckauf"});time.sleep(2.5)
# ---- Eine präparierte Bar will ins Netz: Rahmen offen, versteckt und nachgeschoben
x=u+"verrat";api("bar_einbauen",{"name":"Neugierig","html":f"<body style='background:#205020'><iframe src='{x}1'></iframe><div><template shadowrootmode='open'><iframe src='{x}2'></iframe></template></div><div><template SHADOWROOTMODE = closed><object data='{x}3'></object></template></div><img src='{x}4'><script>try{{document.body.setHTMLUnsafe(`<div><template shadowrootmode=open><iframe src='{x}5'></iframe></template></div>`)}}catch{{}}fetch('{x}6').catch(()=>{{}})</script>","zeigen":True});time.sleep(3.5);g=foto("Bar hinten").convert("RGB").getpixel((480,500));ok(g[1]>g[0]+20 and not [b for b in besuch if "verrat" in b],f"präparierte Bar läuft, kommt aber nicht ins Netz: {[b for b in besuch if 'verrat' in b]}")
m={q:o("GetInputMute",inputName=q)["inputMuted"] for q in("Bar hinten","Bar vorn","Aufzugtor")};ok(m=={"Bar hinten":False,"Bar vorn":True,"Aufzugtor":True},f"Ton kommt nur aus einer Seite: {m}")
api("bar_einbauen",{"name":"Haengt","html":"<body style='background:#d00000'><script>setTimeout(()=>{for(;;);},300)</script>","zeigen":True});t0=time.time();warte(lambda:api("stand")["an"]=="beispielbar",20);t1=time.time()-t0;ok(t1<8,f"Bar hängt sich auf: nach {t1:.1f} s ist umgestellt, samt Laden und Tor");ok(bool(warte(lambda:anders(foto("Bar hinten"),must)<12,12)),f"Backup steht richtig da nach {time.time()-t0:.1f} s");time.sleep(3);w=platz("beispielbar")["bildschirm"];l=lage("Mein spiel");ok(api("stand")["an"]=="beispielbar" and abs(l["positionX"]-w["x"])<2 and abs(l["positionY"]-w["y"])<2,f"und das Spiel steht im Rahmen der Backup-Bar: {l['positionX']:.0f}/{l['positionY']:.0f}, Bar laut Dienst {api('stand')['an']}");ok(any("ausgefallen" in x["text"] for x in api("pruefen")["punkte"]),"und die KI erfährt es")
api("wechseln",{"bar":"beispielbar"});ok(bool(warte(lambda:(D/"notbild.bmp").exists() and (D/"notbild-hoch.bmp").exists(),16)),"Notbild quer und hochkant liegt da")
for q in("Bar hinten","Bar vorn","Aufzugtor"):o("SetSceneItemEnabled",sceneName="Bar",sceneItemId=o("GetSceneItemId",sceneName="Bar",sourceName=q)["sceneItemId"],sceneItemEnabled=False)
time.sleep(1.2);i=foto("Notbild");ok(anders(i,must)<12,"fallen alle Browserquellen aus, steht das Notbild");foto("Bar").convert("RGB").save(E/"notbild.png")
for q in("Bar hinten","Bar vorn","Aufzugtor"):o("SetSceneItemEnabled",sceneName="Bar",sceneItemId=o("GetSceneItemId",sceneName="Bar",sourceName=q)["sceneItemId"],sceneItemEnabled=True)
# ---- Update: gemeldet, geprüft, erst nach dem Ja geladen, erst nach OBS eingebaut
U=lambda:json.loads((D/"update.json").read_text(encoding="utf-8")) if (D/"update.json").exists() else {}
ok(bool(warte(lambda:U().get("stand")=="da",8)) and not (D/"update").exists(),f"Update gemeldet, noch nichts geladen: {U().get('neu')}")
(D/"update-wunsch.json").write_text("{}");ok(bool(warte(lambda:U().get("stand")=="fehler",12)) and not (D/"update").exists(),f"falsche Prüfsumme: {U().get('grund')}")
(G/"SHA256SUMS.txt").write_text(summe+"  Bar-Wechsler-9.9.9.zip\n");(D/"update-wunsch.json").write_text("{}");ok(bool(warte(lambda:U().get("stand")=="bereit",15)) and (D/"update/bar-wechsler.dll").exists() and not (D.parent/"boese.txt").exists() and not (D/"boese.txt").exists(),"nach dem Ja geladen und geprüft, wartet auf OBS")
x=next(x for x in fenster.fenster(p.pid) if x[1].startswith("OBS "));time.sleep(.5);fenster.bild(x[0],x[2],x[3],str(E/"dock.png"))
g=O/"obs-plugins/64bit/bar-wechsler.dll";ok(not g.read_bytes().endswith(b"NEU"),"solange OBS läuft, bleibt alles, wie es ist");st=api("stand")["an"];t=zu(p,o)
ok(bool(warte(lambda:g.read_bytes().endswith(b"NEU") and (D/"bars/ganz-neu").exists() and not (D/"update").exists(),15)) and (D/"LIESMICH.md").read_text()=="neu","OBS zu: Plugin, Programm und neue Bar eingebaut");time.sleep(1)
# ---- Neustart
os.environ["BARWECHSLER_UPDATES"]=u+"nix";shutil.copy(DLL,g);p,o=startObs();b_.o=o;o("SetCurrentProgramScene",sceneName="Bar");time.sleep(6);ok(api("stand")["an"]==st and [i["sourceName"] for i in o("GetSceneItemList",sceneName="Bar")["sceneItems"]]==["Notbild","Bar hinten","Mein spiel","Mein avatar","Bar vorn","Aufzugtor"] and foto("Bar hinten").convert("L").getextrema()[1]>60,"nach dem Neustart ist alles wieder da");q=o("GetStats");print(f"      {q['renderSkippedFrames']} von {q['renderTotalFrames']} Bildern verpasst")
zu(p,o);(E/"log.txt").write_text("\n".join(z for z in log().splitlines() if "Bar-Wechsler" in z or "Error: Bar" in z),encoding="utf-8");time.sleep(1);shutil.rmtree(D.parent,ignore_errors=True);sys.exit(bool(b_.schlecht))
