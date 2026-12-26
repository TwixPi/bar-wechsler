"""Ein Nutzer, bei dem schon alles voll ist: Seine Szenen quer und hochkant dürfen sich nie ändern, auch nicht nach dem Ausbau.
  python werkzeug/unsichtbar.py --kopie --sek 170 -- python test/fremdtest.py <bar-wechsler.dll> <ergebnisordner> [ordner mit weiteren bars]"""
from obsbasis import *
import obsbasis as b_,ctypes
def muster_(p,b,h,f,rahmen):
    i=Image.new("RGB",(b,h),f);z=ImageDraw.Draw(i)
    for y in range(0,h,160):z.rectangle((0,y,b,y+60),fill=(f[1],40+y%180,f[0]))
    z.rectangle((0,0,b-1,h-1),outline=rahmen,width=24);i.save(p)
muster_(D/"hinten.png",1920,1080,(90,50,30),(255,200,0));muster_(D/"hochhinten.png",1080,1920,(20,110,60),(255,255,0))
i=Image.new("RGBA",(1080,1920),(0,0,0,0));ImageDraw.Draw(i).rectangle((0,1500,1080,1920),fill=(120,80,20,255));i.save(D/"hochtresen.png");(D/"alarm.html").write_text("<body>")
p,o=startObs();b_.o=o;o("SetVideoSettings",baseWidth=1920,baseHeight=1080,outputWidth=1920,outputHeight=1080,fpsNumerator=30,fpsDenominator=1);warte(lambda:lebt(),15)
finde=lambda:next(c["canvasUuid"] for c in o("GetCanvasList")["canvases"] if "ertical" in c["canvasName"]);V=finde();VS="Vertikale Szene"
def neu(sz,n,art=None,e=None,t=None,**k):
    if art:i=o("CreateInput",sceneName=sz,inputName=n,inputKind=art,inputSettings=e,**k)["sceneItemId"]
    else:i=o("CreateSceneItem",sceneName=sz,sourceUuid=next(x["inputUuid"] for x in o("GetInputList")["inputs"] if x["inputName"]==n),**k)["sceneItemId"]
    if t:o("SetSceneItemTransform",sceneName=sz,sceneItemId=i,sceneItemTransform=t,**k)
    time.sleep(.3)
al={"is_local_file":True,"local_file":str(D/"alarm.html"),"width":800,"height":600,"shutdown":True,"restart_when_active":True}
for n in("Zocken","Bar"):o("CreateScene",sceneName=n)
neu("Bar","Hintergrund","image_source",{"file":str(D/"hinten.png")});neu("Bar","Capture Card","image_source",{"file":str(D/"spiel.png")},{"positionX":800,"positionY":200,"scaleX":.4,"scaleY":.4});neu("Bar","VTuber","image_source",{"file":str(D/"avatar.png")},{"positionX":-300,"positionY":150});neu("Bar","Spendenziel","color_source_v3",{"width":200,"height":60})
neu(VS,"Hochkant-Hintergrund","image_source",{"file":str(D/"hochhinten.png")},canvasUuid=V);neu(VS,"Capture Card",t={"positionX":90,"positionY":700,"scaleX":.35,"scaleY":.35},canvasUuid=V);neu(VS,"VTuber",t={"positionX":-100,"positionY":100},canvasUuid=V)
neu(VS,"Hochkant-Tresen","image_source",{"file":str(D/"hochtresen.png")},canvasUuid=V);neu(VS,"Mein Alert","browser_source",al,canvasUuid=V);o("CreateScene",sceneName="Alerts");o("CreateSceneItem",sceneName="Alerts",sourceName="Mein Alert");o("CreateSceneItem",sceneName="Zocken",sourceName="Alerts");o("SetCurrentProgramScene",sceneName="Zocken");time.sleep(3.5)
def seins():
    r=[]
    for sz,k in(("Bar",{}),("Zocken",{}),(VS,{"canvasUuid":V})):
        r+=[(sz,x["sourceName"].replace("Mein Avatar","VTuber"),x["sceneItemEnabled"],[round(x["sceneItemTransform"][z],2) for z in("positionX","positionY","scaleX","scaleY","boundsWidth","boundsHeight","cropLeft","cropTop","rotation")]) for x in o("GetSceneItemList",sceneName=sz,**k)["sceneItems"]]
    return r
def hochbild(n,datei=None):
    i=Image.open(io.BytesIO(base64.b64decode(o("GetSourceScreenshot",sourceName=n,canvasUuid=V,imageFormat="png",imageWidth=540,imageHeight=960)["imageData"].split(",",1)[1]))).convert("RGB");datei and i.save(E/datei);return i
szenen=lambda:{s["sceneName"] for s in o("GetSceneList")["scenes"]};hochsz=lambda:{s["sceneName"] for s in o("GetSceneList",canvasUuid=V)["scenes"]}
vorher=seins();SEINE=szenen();bildvorher=hochbild(VS,"seins-hoch.png");unser=("Bar hinten","Bar vorn","Hochkant hinten","Hochkant vorn","Aufzugtor","Notbild")
# ---- Eine KI nimmt aus Versehen seine vollen Szenen
r=api("obs_einrichten",{"szene":"Bar","avatar":"VTuber","bildschirm":"Capture Card","hochkant":VS});api("wechseln",{"bar":"beispielbar"});time.sleep(3.5)
ok((r.get("problem") or "").count("gehört dem Nutzer")==2 and seins()==vorher,f"seine vollen Szenen werden abgelehnt und nicht angefasst: {r.get('problem')}")
# ---- Richtig: eigene Szenen
r=api("obs_einrichten",{"szene":"Tresen","avatar":"VTuber","bildschirm":"Capture Card","alerts":["Mein Alert"],"hochkant":True});time.sleep(1)
ok(not r.get("problem") and "fehler" not in r and hochsz()=={VS,"Bar hochkant"} and "Tresen" in szenen() and seins()==vorher,f"eigene Szenen quer und hochkant, seine unberührt: {r.get('problem') or r.get('fehler') or ''}{hochsz()}")
x=[x["text"] for x in api("pruefen")["punkte"] if "liegt nicht in" in x["text"]];ok(x and "Zocken" not in x[0].split(".")[0],f"Alert in verschachtelter Szene wird gefunden: {x and x[0].split('.')[0]}")
# ---- Aitum folgt
def jetzt():
    r=o("CallVendorRequest",vendorName="aitum-vertical-canvas",requestType="current_scene",requestData={});return r["responseData"].get("scene")
o("SetCurrentProgramScene",sceneName="Tresen");a=warte(lambda:jetzt()=="Bar hochkant",3);o("SetCurrentProgramScene",sceneName="Zocken");b=warte(lambda:jetzt()==VS,3);ok(a and b,f"Aitum zeigt in der Bar unsere Hochkant-Szene, danach wieder seine: {jetzt()}")
o("SetCurrentProgramScene",sceneName="Zocken");time.sleep(1.5);r=api("obs_einrichten",{"hochkant_immer":True});b=warte(lambda:jetzt()=="Bar hochkant",3);o("SetCurrentProgramScene",sceneName="Alerts");time.sleep(1.5);ok(b and jetzt()=="Bar hochkant","auf Wunsch läuft hochkant immer die Bar, auch beim Spielen");api("obs_einrichten",{"hochkant_immer":False});o("SetCurrentProgramScene",sceneName="Tresen");time.sleep(1);o("SetCurrentProgramScene",sceneName="Zocken");ok(bool(warte(lambda:jetzt()==VS,3)),"und auf Wunsch wieder seine")
# ---- Import hochkant: gleich groß, gleiche Stelle
r=api("szene_importieren",{"name":"Alte Bar","szene":"Bar","hochkant_szene":VS,"weglassen":["Spendenziel"]});api("wechseln",{"bar":"alte-bar"});o("SetCurrentProgramScene",sceneName="Tresen");time.sleep(4.5)
d=anders(bildvorher,hochbild("Bar hochkant","import-hoch.png"));ok(d<3,f"Hochkant importiert sieht aus wie seine Szene, Unterschied {d:.1f} von 255 {r.get('fehler') or ''}")
# ---- Umbenennen in OBS
o("SetInputName",inputName="VTuber",newInputName="Mein Avatar");o("SetSceneName",sceneName="Tresen",newSceneName="Kneipe");time.sleep(.6);e=json.loads((D/"einrichtung.json").read_text(encoding="utf-8"));api("wechseln",{"bar":"beispielbar"});time.sleep(3.2)
i=o("GetSceneItemId",sceneName="Kneipe",sourceName="Mein Avatar")["sceneItemId"];t=o("GetSceneItemTransform",sceneName="Kneipe",sceneItemId=i)["sceneItemTransform"];f=[x for x in api("pruefen")["punkte"] if x["art"]=="fehler"]
ok(e["szene"]=="Kneipe" and e["avatar"]=="Mein Avatar" and abs(t["positionX"]+300)>5 and not f,f"Szene und Avatar umbenannt, läuft weiter {f or ''}")
# ---- Tor: Die Datei ist mitten im Wechsel gesperrt, wie von einem Virenscanner
k=ctypes.WinDLL("kernel32");k.CreateFileW.restype=ctypes.c_void_p;k.CreateFileW.argtypes=[ctypes.c_wchar_p,ctypes.c_uint32,ctypes.c_uint32,ctypes.c_void_p,ctypes.c_uint32,ctypes.c_uint32,ctypes.c_void_p];k.CloseHandle.argtypes=[ctypes.c_void_p]
deckt=lambda:ImageStat.Stat(foto("Aufzugtor",320,180).convert("RGBA").getchannel("A")).mean[0];zuletzt=[]
for n,wann in enumerate((.45,.65,.85,1.05)):
    api("wechseln",{"bar":("alte-bar","beispielbar")[n%2]});time.sleep(wann);h=None
    for _ in range(100):
        h=k.CreateFileW(str(D/"an.json"),0x80000000,0,None,3,0,None)
        if h!=ctypes.c_void_p(-1).value:break
        h=None;time.sleep(.004)
    time.sleep(.1);zu_=deckt();time.sleep(.25);h and k.CloseHandle(h);time.sleep(2.4);zuletzt.append((bool(h),round(zu_),round(deckt())))
ok(all(x[0] and x[2]<3 for x in zuletzt) and max(x[1] for x in zuletzt)>200,f"Datei mitten im Wechsel gesperrt, das Tor geht trotzdem auf (gesperrt, verdeckt dabei, verdeckt danach): {zuletzt}")
# ---- Andere Szenensammlung
alte=o("GetSceneCollectionList")["currentSceneCollectionName"];o("SetCurrentProgramScene",sceneName="Zocken");time.sleep(.5);o("CreateSceneCollection",sceneCollectionName="Andere");time.sleep(5)
r=api("obs_ausbauen");f=[x["text"] for x in api("pruefen")["punkte"] if x["art"]=="fehler"];ok(len(szenen())==1 and not [i for i in o("GetInputList")["inputs"] if i["inputName"].startswith(unser)] and "Szenensammlung" in r.get("fehler","") and any("Szenensammlung" in x for x in f),f"andere Sammlung: nichts angelegt {szenen()}, Ausbau dort abgelehnt")
o("SetCurrentSceneCollection",sceneCollectionName=alte);time.sleep(5);V=finde();ok(seins()==vorher and SEINE|{"Kneipe"}==szenen() and hochsz()=={VS,"Bar hochkant"},f"zurück: alles da {szenen()} {hochsz()}")
# ---- Neustart
zu(p,o);p,o=startObs();b_.o=o;time.sleep(5);V=finde();l=[x["sourceName"] for x in o("GetSceneItemList",sceneName="Bar hochkant",canvasUuid=V)["sceneItems"]];ok(seins()==vorher and SEINE|{"Kneipe"}==szenen() and hochsz()=={VS,"Bar hochkant"} and len(l)==6+1,f"nach dem Neustart: alles da, nichts doppelt {l}")
# ---- Ausbau
o("SetCurrentProgramScene",sceneName="Kneipe");time.sleep(1.5);r=api("obs_ausbauen");time.sleep(1);e=o("GetInputSettings",inputName="Mein Alert")["inputSettings"]
uebrig=[i["inputName"] for i in o("GetInputList")["inputs"] if i["inputName"].startswith(unser)];teile={"entfernt":bool(r.get("entfernt")),"seine Szenen wie vorher":seins()==vorher,"Szenenliste":szenen()==SEINE,"Hochkant-Szenen":hochsz()=={VS},"Aitum zeigt seine":jetzt()==VS,"Alert wie vorher":e["shutdown"] and e["restart_when_active"],"nichts von uns übrig":not uebrig}
ok(all(teile.values()),f"ausgebaut, alles genau wie vorher {[k for k,v in teile.items() if not v] or ''} {uebrig or ''} {r.get('fehler') or ''}")
d=anders(bildvorher,hochbild(VS));ok(d<1,f"seine Hochkant-Szene sieht aus wie am Anfang, Unterschied {d:.1f}");t=zu(p,o);ok(t<15,f"OBS schließt in {t} s")
(E/"log.txt").write_text("\n".join(z for z in log().splitlines() if "Bar-Wechsler" in z or "Error: Bar" in z),encoding="utf-8");time.sleep(1);shutil.rmtree(D.parent,ignore_errors=True);sys.exit(bool(b_.schlecht))
