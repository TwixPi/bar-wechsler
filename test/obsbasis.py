"""Gemeinsames für die Prüfungen in der OBS-Kopie, unsichtbar. Aufruf der Tests:
  python werkzeug/unsichtbar.py --kopie --sek 170 -- python test/<test>.py <bar-wechsler.dll> <ergebnisordner> [ordner mit weiteren bars]"""
import base64,ctypes,http.client,io,json,os,pathlib,secrets,shutil,subprocess,sys,tempfile,time
if os.environ.get("UNSICHTBAR")!="1":sys.exit("Nur über werkzeug/unsichtbar.py, sonst geht hier ein Fenster auf.")
from PIL import Image,ImageChops,ImageDraw,ImageStat
W=pathlib.Path(__file__).resolve().parents[1];sys.path.insert(0,str(W/"test"));import fenster,obs
DLL,E=pathlib.Path(sys.argv[1]),pathlib.Path(sys.argv[2]);E.mkdir(parents=True,exist_ok=True)
O=pathlib.Path(os.environ.get("PROBE") or W/"probe")/"obs";K=O/"config/obs-studio";D=pathlib.Path(tempfile.mkdtemp())/"Jörg Müßig";PORT=47899;schlecht=0
def ok(g,t):
    global schlecht;schlecht+=not g;print("ok    " if g else "FEHLER",t,flush=True);return g
# ---- frische Kopie
for o in(K/"plugin_config",K/"basic"):shutil.rmtree(o,ignore_errors=True)
(K/"plugin_config/obs-websocket").mkdir(parents=True);(K/"plugin_config/obs-websocket/config.json").write_text(json.dumps({"alerts_enabled":False,"auth_required":True,"first_load":False,"server_enabled":True,"server_password":secrets.token_hex(16),"server_port":4493}))
(K/"global.ini").write_text("[General]\nLastVersion=553648131\nFirstRun=true\nInfoIncrement=999\nLanguage=de-DE\nEnableAutoUpdates=false\n");(K/"user.ini").write_text("[General]\nFirstRun=true\nLanguage=de-DE\nEnableAutoUpdates=false\nConfirmOnExit=false\n")
shutil.copy(DLL,O/"obs-plugins/64bit/bar-wechsler.dll");(O/"portable_mode.txt").touch()
D.mkdir();shutil.copytree(W/"bars",D/"bars");len(sys.argv)>3 and shutil.copytree(sys.argv[3],D/"bars",dirs_exist_ok=True);shutil.copy(os.environ.get("TESTDIENST") or W/"dienst/target/release/Bar-Wechsler.exe",D/"Bar-Wechsler.exe")
os.environ.update(BARWECHSLER=str(D),BARWECHSLER_PORT=str(PORT),BARWECHSLER_OBS=str(K))
subprocess.run([str(D/"Bar-Wechsler.exe"),"mcp"],input=b"",check=True)
a=Image.new("RGB",(2560,1440),(20,60,160));z=ImageDraw.Draw(a);z.rectangle((0,0,2559,1439),outline=(255,0,0),width=30);a.save(D/"spiel.png")
a=Image.new("RGBA",(1280,720),(0,0,0,0));z=ImageDraw.Draw(a);z.ellipse((640,140,760,260),fill=(255,0,255,255));z.rectangle((610,260,790,545),fill=(255,0,255,255));a.save(D/"avatar.png") # wie eine Avatarkamera: breit, fast leer, Figur nicht in der Mitte
def api(weg,d=None):
    c=http.client.HTTPConnection("127.0.0.1",PORT,timeout=60);c.request("POST","/"+weg,json.dumps(d or {}).encode());r=c.getresponse();b=r.read();return json.loads(b) if "json" in r.getheader("Content-Type") else b
def startObs():
    p=subprocess.Popen([str(O/"bin/64bit/obs64.exe"),"--portable","--multi","--disable-updater","--disable-missing-files-check"],cwd=O/"bin/64bit",stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL);t0=time.time()
    while time.time()-t0<30:
        o=None
        try:o=obs.Obs(str(K));o("GetSceneList");return p,o
        except Exception:o and o.w.close();time.sleep(.2) # offen gelassen hielte sie OBS später beim Schließen fest
    sys.exit("OBS antwortet nicht")
def zu(p,o):
    o.w.close();t0=time.time()
    for h,t,*_ in fenster.fenster(p.pid,True):
        if t.startswith("OBS "):fenster.u.PostMessageW(fenster.W.HWND(h),0x10,0,0)
    try:p.wait(20)
    except subprocess.TimeoutExpired:p.kill();return 99
    return round(time.time()-t0,1)
def log():return max((K/"logs").glob("*.txt"),key=lambda f:f.stat().st_mtime).read_text(encoding="utf-8",errors="replace")
def foto(q="Bar",b=960,h=540):return Image.open(io.BytesIO(base64.b64decode(o("GetSourceScreenshot",sourceName=q,imageFormat="png",imageWidth=b,imageHeight=h)["imageData"].split(",",1)[1])))
hell=lambda i:ImageStat.Stat(i.convert("L")).mean[0]
anders=lambda a,b:ImageStat.Stat(ImageChops.difference(a.convert("RGB"),b.convert("RGB")).convert("L")).mean[0]
def lage(n):return o("GetSceneItemTransform",sceneName="Bar",sceneItemId=o("GetSceneItemId",sceneName="Bar",sourceName=n)["sceneItemId"])["sceneItemTransform"]
def platz(b):return json.loads((D/"bars"/b/"platz.json").read_text(encoding="utf-8"))
def warte(f,s=6):
    t0=time.time()
    while time.time()-t0<s:
        if (x:=f()):return x
        time.sleep(.1)
    return f()
def lebt():
    try:return api("stand")
    except OSError:return None
import numpy as np
def pruefbild(hoch): # nur für den Test: quer und hochkant nebeneinander in einer Szene, so zeigt ein einziges Bild beides im selben Moment
    V=next(c["canvasUuid"] for c in o("GetCanvasList")["canvases"] if "ertical" in c["canvasName"]);o("CreateScene",sceneName="Prüfbild");u=next(s["sceneUuid"] for s in o("GetSceneList",canvasUuid=V)["scenes"] if s["sceneName"]==hoch)
    for a,x,y,b,h in(({"sourceName":"Bar"},36,190,1245,700),({"sourceUuid":u},1317,36,567,1008)):o("SetSceneItemTransform",sceneName="Prüfbild",sceneItemId=o("CreateSceneItem",sceneName="Prüfbild",**a)["sceneItemId"],sceneItemTransform={"positionX":x,"positionY":y,"boundsType":"OBS_BOUNDS_SCALE_INNER","boundsWidth":b,"boundsHeight":h})
def roh():return o("GetSourceScreenshot",sourceName="Prüfbild",imageFormat="jpg",imageWidth=640,imageHeight=360,imageCompressionQuality=85)["imageData"]
def farben(t):
    a=np.asarray(Image.open(io.BytesIO(base64.b64decode(t.split(",",1)[1]))).convert("RGB")).astype(int);r,g,b=a[...,0],a[...,1],a[...,2];m=((r>200)&(g<80)&(b>200))|((r<60)&(g>40)&(g<90)&(b>120));k=int(a.shape[1]*.68);return int(m[:,:k].sum()),int(m[:,k:].sum())
def fahre(bar):
    api("wechseln",{"bar":bar});um=json.loads((D/"an.json").read_text())["um"];l=[]
    while time.time()*1000<um+2300:t=time.time()*1000;x=roh();l.append(((t+time.time()*1000)/2-um,x))
    l=[(t,farben(x)) for t,x in l];z=[max(f) for t,f in l if -40<t<700];return max(z),len(l),l[-1][1]
o=None
