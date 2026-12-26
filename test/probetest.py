"""Erst in einer Kopie probieren: Der Nutzer dupliziert seine Szenensammlung, nur in der Kopie wird eingerichtet. Sein Original muss gleich bleiben.
  python werkzeug/unsichtbar.py --kopie --sek 170 -- python test/probetest.py <bar-wechsler.dll> <ergebnisordner>"""
from obsbasis import *
import obsbasis as b_
(D/"alarm.html").write_text("<body>");p,o=startObs();b_.o=o;warte(lambda:lebt(),15);VS="Vertikale Szene"
def finde():
    try:return next((c["canvasUuid"] for c in o("GetCanvasList")["canvases"] if "ertical" in c["canvasName"]),None)
    except Exception:return None # älteres OBS
V=warte(finde,8)
def neu(sz,n,art=None,e=None,t=None,**k):
    if art:i=o("CreateInput",sceneName=sz,inputName=n,inputKind=art,inputSettings=e,**k)["sceneItemId"]
    else:i=o("CreateSceneItem",sceneName=sz,sourceUuid=next(x["inputUuid"] for x in o("GetInputList")["inputs"] if x["inputName"]==n),**k)["sceneItemId"]
    if t:o("SetSceneItemTransform",sceneName=sz,sceneItemId=i,sceneItemTransform=t,**k)
    time.sleep(.3)
for n in("Zocken","Meine Bar"):o("CreateScene",sceneName=n)
neu("Meine Bar","Capture Card","image_source",{"file":str(D/"spiel.png")},{"positionX":700,"positionY":150,"scaleX":.4,"scaleY":.4});neu("Meine Bar","VTuber","image_source",{"file":str(D/"avatar.png")},{"positionX":-300,"positionY":150})
neu("Meine Bar","Mein Alert","browser_source",{"is_local_file":True,"local_file":str(D/"alarm.html"),"width":800,"height":600,"shutdown":True,"restart_when_active":True});neu("Zocken","Capture Card");neu("Zocken","Mein Alert")
if V:neu(VS,"Capture Card",t={"positionX":90,"positionY":700,"scaleX":.35,"scaleY":.35},canvasUuid=V);neu(VS,"VTuber",t={"positionX":-100,"positionY":100},canvasUuid=V)
o("SetCurrentProgramScene",sceneName="Zocken");time.sleep(1)
def seins():
    v=finde();r=[sorted(s["sceneName"] for s in o("GetSceneList")["scenes"]),sorted(s["sceneName"] for s in o("GetSceneList",canvasUuid=v)["scenes"]) if v else None,sorted((i["inputName"],json.dumps(o("GetInputSettings",inputName=i["inputName"])["inputSettings"],sort_keys=True)) for i in o("GetInputList")["inputs"] if "wasapi" not in i["inputKind"])]
    for sz,k in(("Meine Bar",{}),("Zocken",{}),(VS,{"canvasUuid":v})):
        try:r.append([(sz,x["sourceName"],x["sceneItemEnabled"],[round(x["sceneItemTransform"][z],2) for z in("positionX","positionY","scaleX","scaleY","cropLeft","cropTop","rotation")]) for x in o("GetSceneItemList",sceneName=sz,**k)["sceneItems"]] if v or not k else None)
        except Exception as e:r.append((sz,"fehlt"))
    return r
vorher=seins();alt=o("GetSceneCollectionList")["currentSceneCollectionName"];zu(p,o)
# ---- Duplizieren wie OBS: gespeicherte Datei kopieren, nur der Name ist anders
S=K/"basic/scenes";q=next(f for f in S.glob("*.json") if json.loads(f.read_text(encoding="utf-8"))["name"]==alt);d=json.loads(q.read_text(encoding="utf-8"));d["name"]="Probe";(S/"Probe.json").write_text(json.dumps(d),encoding="utf-8")
def kern(f): # was OBS beim Speichern selbst ändert, zählt nicht
    d=json.loads(f.read_text(encoding="utf-8"));return {"quellen":{s["name"]:(s["id"],s["settings"],[(x["name"],x["pos"],x["scale"],x["visible"]) for x in s["settings"].get("items",[])] if s["id"]=="scene" else 0) for s in d["sources"]},"ordnung":[x["name"] for x in d["scene_order"]]}
def ohneids(k):return json.dumps(k,sort_keys=True)
datei=kern(q);p,o=startObs();b_.o=o;warte(lambda:lebt(),15);time.sleep(2);ok(seins()==vorher,"Original nach dem Neustart wie vorher")
o("SetCurrentSceneCollection",sceneCollectionName="Probe");time.sleep(5);k=seins();ok(o("GetSceneCollectionList")["currentSceneCollectionName"]=="Probe" and k[0]==vorher[0] and k[2:5]==vorher[2:5],"die Kopie ist offen und hat alles, quer")
V and ok(k[1]==vorher[1] and k[5]==vorher[5],f"Hochkant ist in der Kopie auch dabei: {k[1]} {k[5]}")
# ---- Einrichten nur in der Kopie
r=api("obs_einrichten",{"szene":"Bar","avatar":"VTuber","bildschirm":"Capture Card","alerts":["Mein Alert"],"hochkant":bool(V)});i=api("szene_importieren",{"name":"Alte Bar","szene":"Meine Bar",**({"hochkant_szene":VS} if V else {}),"weglassen":["Mein Alert"]});api("wechseln",{"bar":"alte-bar"});o("SetCurrentProgramScene",sceneName="Bar");time.sleep(5);foto().save(E/"kopie.png")
f=[x["text"] for x in api("pruefen")["punkte"] if x["art"]=="fehler"];ok("fehler" not in r and not r.get("problem") and "fehler" not in i and not f,f"in der Kopie eingerichtet und importiert {r.get('fehler') or r.get('problem') or ''} {i.get('fehler') or ''} {f or ''}")
for b in("beispielbar","alte-bar","beispielbar"):api("wechseln",{"bar":b});time.sleep(3.3)
hell(foto())>5 or ok(False,"Bar ist schwarz")
# ---- Zurück zum Original
o("SetCurrentSceneCollection",sceneCollectionName=alt);time.sleep(5);n=seins();ok(n==vorher,f"zurück im Original: alles wie vorher {[(a,b) for a,b in zip(vorher,n) if a!=b][:2] or ''}")
neu_=set();namen=lambda:{i["inputName"] for i in o("GetInputList")["inputs"]};da=namen();nb=(D/"notbild.json").read_bytes() if (D/"notbild.json").exists() else b""
def schau(s):
    t0=time.time()
    while time.time()-t0<s:neu_.update(namen()-da);time.sleep(.04)
api("wechseln",{"bar":"beispielbar"});schau(4);api("wechseln",{"bar":"alte-bar"});schau(13) # so lange, dass sonst das Notbild an der Reihe wäre
try:b=api("bild")
except Exception:b=None
schau(1);ok(not neu_ and isinstance(b,dict) and "fehler" in b,f"im Original entsteht nie eine Quelle von uns, auch nicht kurz: {neu_ or ''} {b if isinstance(b,dict) else 'Bild geliefert'}");ok(((D/"notbild.json").read_bytes() if (D/"notbild.json").exists() else b"")==nb,"und das Notbild bleibt, wie es war")
r=api("obs_einrichten",{"szene":"Bar"});ok(seins()==vorher and "Probe" in r.get("fehler",""),f"im Original tut der Bar-Wechsler nichts: {r.get('fehler')}")
o("SetCurrentProgramScene",sceneName="Meine Bar");time.sleep(1.5);o("SetCurrentProgramScene",sceneName="Zocken");time.sleep(1);zu(p,o);k=kern(q);ok(ohneids(k)==ohneids(datei),f"auch die gespeicherte Datei des Originals ist gleich {[x for x in datei['quellen'] if ohneids(datei['quellen'][x])!=ohneids(k['quellen'].get(x))] or ''}")
# ---- Behalten: Die Kopie ist einfach die, mit der er weitermacht
p,o=startObs();b_.o=o;warte(lambda:lebt(),15);time.sleep(2);o("SetCurrentSceneCollection",sceneCollectionName="Probe");time.sleep(5);o("SetCurrentProgramScene",sceneName="Bar");time.sleep(1.5);api("wechseln",{"bar":"alte-bar"});time.sleep(3.5);f=[x["text"] for x in api("pruefen")["punkte"] if x["art"]=="fehler"];ok(not f and api("stand")["an"]=="alte-bar" if "an" in api("stand") else not f,f"Kopie nach dem Neustart: läuft weiter {f or ''}")
t=zu(p,o);ok(t<15,f"OBS schließt in {t} s");time.sleep(1);shutil.rmtree(D.parent,ignore_errors=True);sys.exit(bool(b_.schlecht))
