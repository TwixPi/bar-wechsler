"""Einbau wie bei einem fremden Nutzer: vorhandene Szene importieren, alles einrichten, Alerts, Vertikal, Kamera, Ausbau.
  python werkzeug/unsichtbar.py --kopie --sek 170 -- python test/obstest.py <bar-wechsler.dll> <ergebnisordner> [ordner mit weiteren bars]"""
from obsbasis import *
import obsbasis as b_,numpy as np
# ---- Der Nutzer hat schon etwas: eine Bar-Szene aus Hintergrund, Spiel, Avatar, Tresen davor und Alerts, dazu eine Spielszene mit denselben Alerts
h=Image.new("RGB",(1920,1080),(90,50,30));z=ImageDraw.Draw(h)
for x in range(0,1920,120):z.rectangle((x,0,x+50,1080),fill=(60+x//16,40,90))
h.save(D/"hinten.png");v=Image.new("RGBA",(1920,1080),(0,0,0,0));z=ImageDraw.Draw(v);z.rectangle((0,640,700,1080),fill=(120,80,20,255));z.ellipse((420,560,520,660),fill=(20,160,60,255));v.save(D/"tresen.png")
(D/"alarm.html").write_text("""<body style="margin:0"><div id=a style="position:absolute;left:700px;top:60px;width:500px;height:260px;background:#ff0;display:none"></div><script>let n=null;window.G=0;setInterval(async()=>{try{const k=await(await fetch('alarm.txt',{cache:'no-store'})).text();if(n!==null&&k!==n){a.style.display='block';setTimeout(()=>a.style.display='none',3000)}n=k}catch{}},100)</script>""");(D/"alarm.txt").write_text("0")
p,o=startObs();b_.o=o;o("SetVideoSettings",baseWidth=1920,baseHeight=1080,outputWidth=1920,outputHeight=1080,fpsNumerator=30,fpsDenominator=1)
ok(bool(warte(lambda:lebt(),15)),"OBS geht auf und das Plugin startet den Dienst von selbst")
o("CreateScene",sceneName="Meine Bar");o("CreateScene",sceneName="Zocken")
def neu(sz,n,art,e,**t):
    i=o("CreateInput",sceneName=sz,inputName=n,inputKind=art,inputSettings=e)["sceneItemId"]
    if t:o("SetSceneItemTransform",sceneName=sz,sceneItemId=i,sceneItemTransform=t)
neu("Meine Bar","Alter Hintergrund","image_source",{"file":str(D/"hinten.png")});neu("Meine Bar","Capture Card","image_source",{"file":str(D/"spiel.png")},positionX=800,positionY=200,scaleX=.4,scaleY=.4)
neu("Meine Bar","VTuber","image_source",{"file":str(D/"avatar.png")},positionX=-300,positionY=150,scaleX=.9,scaleY=.9);neu("Meine Bar","Alter Tresen","image_source",{"file":str(D/"tresen.png")})
neu("Meine Bar","StreamElements","browser_source",{"is_local_file":True,"local_file":str(D/"alarm.html"),"width":1920,"height":1080,"shutdown":True,"restart_when_active":True});o("CreateSceneItem",sceneName="Zocken",sourceName="Capture Card");o("CreateSceneItem",sceneName="Zocken",sourceName="StreamElements")
o("SetCurrentProgramScene",sceneName="Meine Bar");time.sleep(4);alt=foto("Meine Bar");alt.convert("RGB").save(E/"seine-bar.png")
s=api("stand");q={x["name"]:x for x in s["obs"]["quellen"]};ok({"VTuber","Capture Card","StreamElements"}<=set(q) and s["obs"]["hochkant_szenen"] and s["obs"]["dienst"],f"KI sieht alles: Hochkant {[x['name'] for x in s['obs']['hochkant_szenen']]}, OBS {s['obs']['obs']}")
r=api("obs_einrichten",{"avatar":"VTuber","bildschirm":"Capture Card","alerts":["StreamElements"],"hochkant":True,"kamera":True,"chat":""})
ok("fehler" not in r and not r["problem"] and r["sicherung"]["gesichert"]>0,f"eingerichtet, vorher gesichert: {r['sicherung'] and r['sicherung']['gesichert']} Sammlungen, Problem {r['problem']}")
l=lambda **w:[i["sourceName"] for i in o("GetSceneItemList",**w)["sceneItems"]];V=next(c["canvasUuid"] for c in o("GetCanvasList")["canvases"] if "ertical" in c["canvasName"])
ok(l(sceneName="Bar")==["Notbild","Bar hinten","Capture Card","VTuber","Bar vorn","StreamElements","Aufzugtor"],f"quer von unten: {l(sceneName='Bar')}")
hoch=lambda n="Bar hochkant":o("GetSceneItemList",sceneName=n,canvasUuid=V)["sceneItems"];ok([i["sourceName"] for i in hoch()]==["Notbild hochkant","Hochkant hinten","Capture Card","VTuber","Hochkant vorn","StreamElements","Aufzugtor hochkant"],f"hochkant von unten: {[i['sourceName'] for i in hoch()]}")
t=next(i["sceneItemTransform"] for i in hoch() if i["sourceName"]=="StreamElements");ok(t["positionX"]>=0 and 0<t["width"]<=1080 or t["boundsWidth"]==1080,f"Alert passt hochkant ganz ins Bild: {t['width']:.0f} breit, Rahmen {t['boundsWidth']:.0f}")
ok("Bar-Kamera" in [s["sceneName"] for s in o("GetSceneList")["scenes"]] and l(sceneName="Meine Bar")==["Alter Hintergrund","Capture Card","VTuber","Alter Tresen","StreamElements"],"Kamera-Szene da, seine eigene Szene unberührt")
e=o("GetInputSettings",inputName="StreamElements")["inputSettings"];ok(not e["shutdown"] and not e["restart_when_active"],"Alert lädt nicht mehr bei jedem Szenenwechsel neu")
# ---- Seine alte Bar wird eine Bar und das Backup
r=api("szene_importieren",{"name":"Meine alte Bar","szene":"Meine Bar"});ok(r.get("backup")=="meine-alte-bar",f"importiert, ist jetzt das Backup: {r.get('fehler') or r['hinweis']}")
api("wechseln",{"bar":"meine-alte-bar"});o("SetCurrentProgramScene",sceneName="Bar");time.sleep(4.5);j=foto("Bar");j.convert("RGB").save(E/"importiert.png");ok(anders(alt,j)<3,f"sieht aus wie vorher, Unterschied {anders(alt,j):.1f} von 255")
ok(bool(warte(lambda:(D/"notbild.bmp").exists(),14)),"Notbild liegt da");n=Image.open(D/"notbild.bmp") if (D/"notbild.bmp").exists() else None;ok(bool(n) and n.size==(1920,1080) and hell(n)>15,"Notbild zeigt die Backup-Bar");t=n.convert("RGB").getpixel((100,900));ok(abs(t[0]-120)<14 and abs(t[1]-80)<14 and t[2]<50,f"auch mit dem Tresen davor {t}")
for h_ in(False,True):
    api("wechseln",{"bar":"pott-eck"});b=Image.open(io.BytesIO(api("bild",{"hochkant":h_}))).convert("L");a_=np.asarray(b);dunkel=(a_<4).mean();b.save(E/f"bild-{h_}.png");ok(dunkel<.45,f"Bild für die KI {'hochkant' if h_ else 'quer'}: ganze Bar, schwarz {dunkel*100:.0f} %")
N=np.asarray(Image.open(D/"notbild-hoch.bmp").convert("L"));ok((N<4).mean()<.5,"Notbild hochkant ist gefüllt")
api("wechseln",{"bar":"meine-alte-bar"});time.sleep(2.5)
r=api("pruefen");ok(r["fertig"],"pruefen: "+" | ".join(x["art"]+": "+x["text"][:95] for x in r["punkte"]))
# ---- Alerts: genau einmal, auch über einen Szenenwechsel, und an ihrem Platz
def gelb(i):
    a=np.asarray(i.convert("RGB")).astype(int);y,x=np.where((a[...,0]>220)&(a[...,1]>220)&(a[...,2]<60));return (int(x.min())*2,int(y.min())*2,int(x.max())*2,int(y.max())*2) if len(x)>30 else None
def alarm():(D/"alarm.txt").write_text(str(time.time()))
alarm();time.sleep(1);k=gelb(foto("Bar"));ok(bool(k) and abs(k[0]-700)<9 and abs(k[1]-60)<9,f"Alert steht in der Bar genau, wo er ihn kennt: {k}")
import threading;threading.Timer(4,alarm).start();r=api("alert_ausmessen",{"name":"StreamElements"});ok("ausgemessen" in r,f"Alert ausgemessen: {r.get('ausgemessen') or r.get('fehler')}")
A=[x["id"] for x in api("stand")["bars"] if x["alerts"] and x["id"]!="meine-alte-bar"];
if A:
    w=platz(A[0])["alerts"];api("wechseln",{"bar":A[0]});time.sleep(3.4);alarm();time.sleep(1);k=gelb(foto("Bar"));ok(bool(k) and k[0]>=w["x"]-6 and k[1]>=w["y"]-6 and k[2]<=w["x"]+w["b"]+6 and k[3]<=w["y"]+w["h"]+6 and k[2]-k[0]>w["b"]*.4,f"{A[0]}: Alert am Platz der Bar {k} in {w}");time.sleep(2.6)
o("SetCurrentProgramScene",sceneName="Zocken");time.sleep(1);alarm();mal=0;war=False;t0=time.time()
while time.time()-t0<9:
    if time.time()-t0>1.4 and o("GetCurrentProgramScene")["currentProgramSceneName"]=="Zocken":o("SetCurrentProgramScene",sceneName="Bar")
    x=bool(gelb(foto("StreamElements")));mal+=x and not war;war=x
ok(mal==1,f"mitten im Alert vom Spiel in die Bar: gezeigt {mal} mal")
# ---- Kamera
for n,w in enumerate(("normal","hochkant","beides")):api("kamera_ansicht",{"ansicht":w});time.sleep(1.1);foto("Bar-Kamera").convert("RGB").save(E/f"kamera-{w}.png")
x={i["sourceName"]:i["sceneItemTransform"]["positionX"] for i in o("GetSceneItemList",sceneName="Bar-Kamera")["sceneItems"]};ok(abs(x["Bar"]-36)<1 and abs(x["Bar hochkant"]-1317)<1,"Kamera zeigt beides nebeneinander")
r=o("GetSourceScreenshot",sourceName="Bar hochkant",canvasUuid=V,imageFormat="png",imageWidth=540,imageHeight=960);Image.open(io.BytesIO(base64.b64decode(r["imageData"].split(",",1)[1]))).convert("RGB").save(E/"hochkant.png")
x=next(x for x in fenster.fenster(p.pid) if x[1].startswith("OBS "));fenster.bild(x[0],x[2],x[3],str(E/"obs.png"))
# ---- Wieder heraus
r=api("obs_ausbauen");sz=[s["sceneName"] for s in o("GetSceneList")["scenes"]];ok(r.get("entfernt") and "Bar" not in sz and "Bar-Kamera" not in sz and [s["sceneName"] for s in o("GetSceneList",canvasUuid=V)["scenes"]]==["Vertikale Szene"] and not hoch("Vertikale Szene"),f"ausgebaut: {r.get('fehler') or sz}, hochkant {[s['sceneName'] for s in o('GetSceneList',canvasUuid=V)['scenes']]}")
o("SetCurrentProgramScene",sceneName="Meine Bar");time.sleep(1.5);e=o("GetInputSettings",inputName="StreamElements")["inputSettings"];ok(anders(alt,foto("Meine Bar"))<2 and e["shutdown"] and e["restart_when_active"] and not [i for i in o("GetInputList")["inputs"] if i["inputName"].startswith(("Bar","Hochkant","Aufzug","Notbild"))],"danach ist alles wie vorher, auch die Einstellungen des Alerts")
t=zu(p,o);ok(t<15,f"OBS schließt in {t} s");time.sleep(1.5);ok(not lebt(),"mit OBS endet auch der Dienst")
(E/"log.txt").write_text("\n".join(z for z in log().splitlines() if "Bar-Wechsler" in z or "Error: Bar" in z),encoding="utf-8");shutil.rmtree(D.parent,ignore_errors=True);sys.exit(bool(b_.schlecht))
