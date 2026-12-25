"""Der Nutzer benennt um und löscht: Szenen, Alerts, die ganze Szenensammlung. Nichts darf dabei verloren gehen oder stecken bleiben.
  python werkzeug/unsichtbar.py --kopie --sek 120 -- python test/namenstest.py <bar-wechsler.dll> <ergebnisordner>"""
from obsbasis import *
import obsbasis as b_
(D/"alarm.html").write_text("<body>");p,o=startObs();b_.o=o;o("SetVideoSettings",baseWidth=1920,baseHeight=1080,outputWidth=1920,outputHeight=1080,fpsNumerator=30,fpsDenominator=1);warte(lambda:lebt(),15)
finde=lambda:next(c["canvasUuid"] for c in o("GetCanvasList")["canvases"] if "ertical" in c["canvasName"]);V=finde();ein=lambda:json.loads((D/"einrichtung.json").read_text(encoding="utf-8"));hochsz=lambda:{s["sceneName"] for s in o("GetSceneList",canvasUuid=V)["scenes"]}
o("CreateScene",sceneName="Zocken")
for n,art,e in(("Capture Card","image_source",{"file":str(D/"spiel.png")}),("VTuber","image_source",{"file":str(D/"avatar.png")}),("Mein Alert","browser_source",{"is_local_file":True,"local_file":str(D/"alarm.html"),"width":800,"height":600})):o("CreateInput",sceneName="Zocken",inputName=n,inputKind=art,inputSettings=e)
E_={"szene":"Bar","avatar":"VTuber","bildschirm":"Capture Card","alerts":["Mein Alert"],"hochkant":True};time.sleep(3.3);r=api("obs_einrichten",E_);ok(not r.get("problem") and "fehler" not in r,"eingerichtet");api("bar_einbauen",{"name":"Zwei","html":"<p>zwei"})
# ---- Alert in einer Bar verschoben, dann umbenannt
o("SetCurrentProgramScene",sceneName="Bar");api("wechseln",{"bar":"beispielbar"});time.sleep(2.2);i=o("GetSceneItemId",sceneName="Bar",sourceName="Mein Alert")["sceneItemId"];wo=lambda:round(o("GetSceneItemTransform",sceneName="Bar",sceneItemId=i)["sceneItemTransform"]["positionX"])
def stell(x):o("SetSceneItemTransform",sceneName="Bar",sceneItemId=i,sceneItemTransform={"positionX":x,"positionY":111});time.sleep(3.6)
stell(333);api("wechseln",{"bar":"zwei"});time.sleep(2.2);stell(20);o("SetInputName",inputName="Mein Alert",newInputName="Alert neu");time.sleep(.6);api("wechseln",{"bar":"beispielbar"});time.sleep(2.2);a=wo();api("wechseln",{"bar":"zwei"});time.sleep(2.2);ok((a,wo())==(333,20),f"Alert umbenannt, jede Bar kennt seinen Platz noch: {a} und {wo()}")
# ---- Unsere Hochkant-Szene umbenannt
o("SetSceneName",sceneName="Bar hochkant",canvasUuid=V,newSceneName="Kneipe hoch");ok(bool(warte(lambda:ein()["hochkant"]=="Kneipe hoch",5)),f"Hochkant-Szene umbenannt, wird wiedergefunden: {ein()['hochkant']}")
zu(p,o);p,o=startObs();b_.o=o;time.sleep(4.5);V=finde();ok(hochsz()=={"Vertikale Szene","Kneipe hoch"},f"nach dem Neustart keine zweite: {hochsz()}")
# ---- Die Szenensammlung ist weg
alt=ein()["sammlung"];o("CreateSceneCollection",sceneCollectionName="Neu");time.sleep(4.5);r=api("obs_einrichten",{"szene":"Bar"});ok("wechseln" in r.get("fehler",""),"die alte Sammlung gibt es noch: abgelehnt")
zu(p,o);[f.unlink() for f in (K/"basic/scenes").glob("*.json*") if json.loads(f.read_text(encoding="utf-8")).get("name")==alt];p,o=startObs();b_.o=o;warte(lambda:lebt() and api("stand")["obs"].get("offen"),20);time.sleep(1)
l=o("GetSceneCollectionList")["sceneCollections"];r=api("obs_einrichten",{"szene":"Bar","hochkant":False,"avatar":"","bildschirm":"","alerts":[]});ok(alt not in l and "fehler" not in r and ein()["sammlung"]=="Neu" and "Bar" in [s["sceneName"] for s in o("GetSceneList")["scenes"]],f"Sammlung gelöscht, Einrichten geht in der neuen: {r.get('fehler') or r.get('problem') or l}")
r=api("obs_ausbauen");ok(r.get("entfernt") and "Bar" not in [s["sceneName"] for s in o("GetSceneList")["scenes"]],f"und wieder heraus {r.get('fehler') or ''}");t=zu(p,o);ok(t<15,f"OBS schließt in {t} s");time.sleep(1);shutil.rmtree(D.parent,ignore_errors=True);sys.exit(bool(b_.schlecht))
