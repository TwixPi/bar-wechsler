"""Seine Bar besteht aus lauter Kleinteilen, jedes in einer eigenen Szene: Bewegtes bewegt sich weiter, nichts liegt falsch übereinander, Avatar und Alerts stecken tiefer. Dazu: Alert gewechselt.
  python werkzeug/unsichtbar.py --kopie --sek 120 -- python test/importtest.py <bar-wechsler.dll> <ergebnisordner>"""
from obsbasis import *
import obsbasis as b_
Z=D.parent/"Bilder";Z.mkdir()
def flaeche(n,b,h,f):Image.new("RGBA",(b,h),f).save(Z/n);return {"file":str(Z/n)}
def gif(n,f): # ein Feld, das jede 0,3 s seine Hälfte wechselt
    l=[]
    for k in(0,1):i=Image.new("RGBA",(100,60),(0,0,0,0));ImageDraw.Draw(i).rectangle((k*50,0,k*50+49,59),fill=f);l.append(i)
    l[0].save(Z/n,save_all=True,append_images=l[1:],duration=300,loop=0,disposal=2);return {"file":str(Z/n)}
(Z/"teil.html").write_text("<body style='margin:0;background:#0ff'>");(Z/"alarm.html").write_text("<body style='margin:0'><div style='position:absolute;left:760px;top:100px;width:400px;height:200px;background:#ff0'></div>")
p,o=startObs();b_.o=o;o("SetVideoSettings",baseWidth=1920,baseHeight=1080,outputWidth=1920,outputHeight=1080,fpsNumerator=30,fpsDenominator=1);warte(lambda:lebt(),15);V=next(c["canvasUuid"] for c in o("GetCanvasList")["canvases"] if "ertical" in c["canvasName"]);VK={"canvasUuid":V}
def neu(sz,n,art,e,t=None,**k):
    i=o("CreateInput",sceneName=sz,inputName=n,inputKind=art,inputSettings=e,**k)["sceneItemId"];t and o("SetSceneItemTransform",sceneName=sz,sceneItemId=i,sceneItemTransform=t,**k);time.sleep(.05)
def dazu(sz,n,t=None,**k):
    u=next((x["inputUuid"] for x in o("GetInputList")["inputs"] if x["inputName"]==n),None) or next(x["sceneUuid"] for x in o("GetSceneList")["scenes"] if x["sceneName"]==n)
    i=o("CreateSceneItem",sceneName=sz,sourceUuid=u,**k)["sceneItemId"];t and o("SetSceneItemTransform",sceneName=sz,sceneItemId=i,sceneItemTransform=t,**k);time.sleep(.05)
for n in("Kerze","Schild","Glas","Html","Cam","Alles für Alerts","Kneipe","Zocken","Nur drin"):o("CreateScene",sceneName=n)
browser={"is_local_file":True,"local_file":str(Z/"alarm.html"),"width":1920,"height":1080}
neu("Kerze","Bild 1","image_source",gif("a.gif",(255,0,0,255)),{"positionX":100,"positionY":100});neu("Schild","Bild 2","image_source",gif("b.gif",(0,200,0,255)),{"positionX":500,"positionY":300,"scaleX":2.0,"scaleY":2.0,"rotation":90.0,"cropBottom":20})
neu("Glas","Bild 3","image_source",flaeche("glas.png",60,60,(255,255,255,255)),{"positionX":100,"positionY":100});neu("Html","Browser 9","browser_source",{**browser,"local_file":str(Z/"teil.html"),"width":120,"height":80},{"positionX":1000,"positionY":50})
neu("Cam","VTuber","image_source",{"file":str(D/"avatar.png")});neu("Alles für Alerts","Alarm","browser_source",browser);neu("Alles für Alerts","Alarm alt","browser_source",{**browser,"width":300,"height":200})
neu("Kneipe","Wand","image_source",flaeche("wand.png",1920,1080,(60,40,20,255)));[dazu("Kneipe",n) for n in("Kerze","Schild","Glas","Html")];neu("Kneipe","Elgato","image_source",{"file":str(D/"spiel.png")},{"positionX":860,"positionY":400,"scaleX":.35,"scaleY":.35});dazu("Kneipe","Cam",{"positionX":-300,"positionY":300});neu("Kneipe","Tresen","image_source",flaeche("tresen.png",800,200,(120,80,20,255)),{"positionX":0,"positionY":880});neu("Kneipe","Uhr","text_gdiplus_v3",{"text":"Tode: 47","color":0xffffffff},{"positionX":1500,"positionY":900});dazu("Kneipe","Alles für Alerts")
dazu("Nur drin","Kneipe");dazu("Zocken","Elgato");dazu("Zocken","Alles für Alerts");VS="Vertikale Szene";neu(VS,"Hochwand","image_source",flaeche("hoch.png",1080,1920,(20,60,40,255)),**VK);dazu(VS,"VTuber",{"positionX":-100,"positionY":300},**VK);dazu(VS,"Elgato",{"positionX":90,"positionY":1000,"scaleX":.35,"scaleY":.35},**VK)
o("SetCurrentProgramScene",sceneName="Kneipe");time.sleep(3.5)
seins=lambda:[(s,[(x["sourceName"],x["sceneItemEnabled"],[round(x["sceneItemTransform"][z],2) for z in("positionX","positionY","scaleX","scaleY","rotation","cropBottom")]) for x in o("GetSceneItemList",sceneName=s)["sceneItems"]]) for s in("Kerze","Schild","Glas","Html","Cam","Alles für Alerts","Kneipe","Zocken","Nur drin")];vorher=seins()
ok(next(q for q in api("stand")["obs"]["quellen"] if q["name"]=="Uhr").get("text")=="Tode: 47","stand zeigt, was in Textquellen steht")
# ---- Alerts
r=api("obs_einrichten",{"szene":"Tresen-Szene","avatar":"Cam","bildschirm":"Elgato","alerts":["Alles für Alerts"],"hochkant":True});ok("ist eine Szene" in r.get("fehler","") and "„Alarm“" in r["fehler"] and "Alarm alt" in r["fehler"],f"ganze Szene als Alert wird abgelehnt, mit Vorschlag: {r.get('fehler')}")
r=api("obs_einrichten",{"szene":"Tresen-Szene","avatar":"Cam","bildschirm":"Elgato","alerts":["Alarm alt"],"hochkant":True,"hochkant_immer":False});namen=lambda s,**k:[x["sourceName"] for x in o("GetSceneItemList",sceneName=s,**k)["sceneItems"]]
da="Alarm alt" in namen("Tresen-Szene") and "Alarm alt" in namen("Bar hochkant",**VK);r=api("obs_einrichten",{"alerts":["Alarm"]});time.sleep(.5);q,h=namen("Tresen-Szene"),namen("Bar hochkant",**VK);ok(da and not r.get("problem") and "Alarm" in q and "Alarm" in h and "Alarm alt" not in q+h,f"Alert gewechselt, der alte ist aus beiden Szenen heraus: {q} {h}")
i=o("CreateSceneItem",sceneName="Tresen-Szene",sourceName="Alles für Alerts")["sceneItemId"];time.sleep(3.5);f=[x["text"] for x in api("pruefen")["punkte"] if x["art"]=="fehler"];ok(any("doppelt" in x for x in f),f"pruefen merkt, wenn der Alert zweimal in der Szene liegt: {f}");o("RemoveSceneItem",sceneName="Tresen-Szene",sceneItemId=i)
# ---- Import
r=api("szene_importieren",{"name":"Falsch","szene":"Nur drin"});ok("„Kneipe“" in r.get("fehler",""),f"liegt nur eine andere Szene darin, wird die genannt: {r.get('fehler')}")
r=api("szene_importieren",{"name":"Alte Kneipe","szene":"Kneipe","hochkant_szene":VS,"weglassen":["Uhr"]});st=r.get("stillstehend") or [];ok(r.get("bewegt")==2,f"zwei GIFs bewegen sich von selbst: {r.get('bewegt')} {r.get('fehler') or ''}")
ok(len(st)==1 and st[0]["datei"].endswith("teil.html") and st[0]["in"]=="Html" and st[0]["teil"]=="bar" and [round(st[0]["platz"][k]) for k in "xybh"]==[1000,50,120,80],f"das HTML-Teil wird mit Datei und Platz genannt: {st}")
api("schalter",{"aufzug":False});api("wechseln",{"bar":"alte-kneipe"});o("SetCurrentProgramScene",sceneName="Tresen-Szene");time.sleep(4)
bilder=[foto("Bar hinten",1920,1080).convert("RGB") for _ in range(12) if not time.sleep(.13)];bilder[0].save(E/"import-tief.png");s=lambda x,y:{b.getpixel((x,y)) for b in bilder};nah=lambda f,g:all(abs(a-c)<14 for a,c in zip(f,g));hat=lambda x,y,f:any(nah(c,f) for c in s(x,y));W_,R_,G_=(60,40,20),(255,0,0),(0,200,0)
ok(hat(175,130,R_) and hat(175,130,W_),f"GIF aus einer Szene in der Szene bewegt sich: {s(175,130)}")
ok(all(nah(c,(255,255,255)) for c in s(110,130)|s(155,130)),f"das Glas darüber verdeckt das GIF weiter: {s(110,130)} {s(155,130)}")
o("SetCurrentProgramScene",sceneName="Kneipe");time.sleep(1);soll=[foto("Kneipe",1920,1080).convert("RGB") for _ in range(12) if not time.sleep(.13)];o("SetCurrentProgramScene",sceneName="Tresen-Szene");time.sleep(1);gruen=lambda b:Image.fromarray(((np.abs(np.asarray(b).astype(int)-G_).max(2)<30)*255).astype("uint8")).getbbox()
def kasten(l):a=[x for x in map(gruen,l) if x];return a and (min(x[0] for x in a),min(x[1] for x in a),max(x[2] for x in a),max(x[3] for x in a))
ok(kasten(soll) and kasten(soll)==kasten(bilder),f"gedreht, vergrößert und beschnitten liegt das GIF genau gleich: bei ihm {kasten(soll)}, in der Bar {kasten(bilder)}")
A=np.asarray(bilder[0]).astype(int);pink=int(((A[...,0]>200)&(A[...,1]<80)&(A[...,2]>200)).sum());hq=Image.open(io.BytesIO(base64.b64decode(o("GetSourceScreenshot",sourceName="Hochkant hinten",imageFormat="png",imageWidth=540,imageHeight=960)["imageData"].split(",",1)[1]))).convert("RGB");A=np.asarray(hq).astype(int);ph=int(((A[...,0]>200)&(A[...,1]<80)&(A[...,2]>200)).sum());ok(pink==0 and ph==0,f"Avatar nicht eingebrannt, auch wenn hochkant nur sein Inhalt liegt: {pink}, {ph}")
pl=platz("alte-kneipe");ok(pl.get("vorn") and pl["hoch"].get("avatar") and pl.get("avatar"),f"Tresen ist vorn, Avatar hat quer und hochkant einen Platz: {pl.get('avatar')} {pl.get('hoch')}")
api("platz_setzen",{"bar":"alte-kneipe","hoch":{"alerts":{"x":240,"y":1330,"b":600,"h":285}}});api("szene_importieren",{"name":"Alte Kneipe","szene":"Kneipe","hochkant_szene":VS,"weglassen":["Uhr"]});ok(platz("alte-kneipe")["hoch"].get("alerts",{}).get("x")==240,"noch einmal importiert, der gesetzte Platz bleibt")
# ---- Der Alert ist ausgemessen, sein Platz ist aber das ganze Bild
r=api("alert_ausmessen",{"name":"Alles für Alerts"});ok("ist eine Szene" in r.get("fehler",""),f"Ausmessen einer Szene erklärt, was gemeint ist: {r.get('fehler')}")
(D/"ausschnitt.json").write_text(json.dumps({"Alarm":{"l":.37,"o":.07,"r":.37,"u":.7}}));(D/"bars/alte-kneipe/gemerkt.json").unlink(missing_ok=True);api("platz_setzen",{"bar":"alte-kneipe","alerts":{"x":0,"y":0,"b":1920,"h":1080}});time.sleep(3.5)
A=np.asarray(foto("Tresen-Szene",1920,1080).convert("RGB")).astype(int);g=int(((A[...,0]>230)&(A[...,1]>230)&(A[...,2]<60)).sum());ok(70000<g<90000,f"Alert so groß wie bei ihm, nicht riesig: {g/80000:.2f} mal")
ok(seins()==vorher,"seine Szenen sind unverändert");t=zu(p,o);ok(t<15,f"OBS schließt in {t} s");time.sleep(1);shutil.rmtree(D.parent,ignore_errors=True);sys.exit(bool(b_.schlecht))
