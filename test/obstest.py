"""Prüft alle drei Teile zusammen in der OBS-Kopie, unsichtbar:
  python werkzeug/unsichtbar.py --kopie --sek 170 -- python test/obstest.py <bar-wechsler.dll> <ergebnisordner> [ordner mit weiteren bars]"""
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
shutil.copytree(W/"bars",D/"bars");len(sys.argv)>3 and shutil.copytree(sys.argv[3],D/"bars",dirs_exist_ok=True);z=D/"bars/zweitbar";shutil.copytree(D/"bars/beispielbar",z);(z/"bar.html").write_text((z/"bar.html").read_text(encoding="utf-8")+"<style>canvas{filter:hue-rotate(150deg) brightness(1.6)}</style>",encoding="utf-8");(z/"platz.json").write_text((z/"platz.json").read_text(encoding="utf-8").replace("Beispielbar","Zweitbar").replace('"x": 158','"x": 220'),encoding="utf-8") # zum Wechseln braucht es zwei
ALLE=sorted(x.name for x in (D/"bars").iterdir());A,B=ALLE[0],ALLE[1]
os.environ.update(BARWECHSLER=str(D),BARWECHSLER_PORT=str(PORT)) # A ist das Backup
a=Image.new("RGB",(2560,1440),(20,60,160));z=ImageDraw.Draw(a);z.rectangle((0,0,2559,1439),outline=(255,0,0),width=30);a.save(D/"spiel.png")
a=Image.new("RGBA",(1280,720),(0,0,0,0));z=ImageDraw.Draw(a);z.ellipse((640,140,760,260),fill=(255,0,255,255));z.rectangle((610,260,790,545),fill=(255,0,255,255));a.save(D/"avatar.png") # wie eine Avatarkamera: breit, fast leer, Figur nicht in der Mitte
def api(weg,d=None):
    c=http.client.HTTPConnection("127.0.0.1",PORT,timeout=15);c.request("POST","/"+weg,json.dumps(d or {}).encode());r=c.getresponse();b=r.read();return json.loads(b) if "json" in r.getheader("Content-Type") else b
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
def pink(i):
    p=i.convert("RGB");k=[(x,y) for y in range(0,540,3) for x in range(0,960,3) if (lambda r,g,b:r>200 and g<70 and b>200)(*p.getpixel((x,y)))]
    return (min(x for x,_ in k)*2,min(y for _,y in k)*2,max(x for x,_ in k)*2,max(y for _,y in k)*2) if k else None
def lage(n):return o("GetSceneItemTransform",sceneName="Bar",sceneItemId=o("GetSceneItemId",sceneName="Bar",sourceName=n)["sceneItemId"])["sceneItemTransform"]
def platz(b):return json.loads((D/"bars"/b/"platz.json").read_text(encoding="utf-8"))
def warte(f,s=6):
    t0=time.time()
    while time.time()-t0<s:
        if (x:=f()):return x
        time.sleep(.1)
    return f()
d=subprocess.Popen([str(W/"dienst/target/release/Bar-Wechsler.exe")])
def lebt():
    try:return api("stand")
    except OSError:return None
t0=time.time();ok(bool(warte(lebt,30)),f"Dienst antwortet nach {time.time()-t0:.1f} s");p,o=startObs()
o("SetVideoSettings",baseWidth=1920,baseHeight=1080,outputWidth=1920,outputHeight=1080,fpsNumerator=30,fpsDenominator=1)
s=o("GetCurrentProgramScene")["currentProgramSceneName"]
for n in("spiel","avatar"):o("CreateInput",sceneName=s,inputName=f"Mein {n}",inputKind="image_source",inputSettings={"file":str(D/f"{n}.png")},sceneItemEnabled=True)
v=warte(lambda:(x:=api("stand")["obs"]).get("quellen") and len(x["quellen"])>=2 and x);ok(bool(v) and {q["name"] for q in v["quellen"]}=={"Mein spiel","Mein avatar"},f"KI sieht OBS: {v and [q['name'] for q in v['quellen']]}, Szenen {v and [q['name'] for q in v['szenen']]}")
api("wechseln",{"bar":A});api("backup_setzen",{"bar":A})
r=api("obs_einrichten",{"avatar":"Mein avatar","bildschirm":"Mein spiel"});l=[i["sourceName"] for i in sorted(o("GetSceneItemList",sceneName="Bar")["sceneItems"],key=lambda i:i["sceneItemIndex"])]
ok(l==["Bar hinten","Mein spiel","Mein avatar","Bar vorn"],f"eingerichtet, jede Quelle einzeln, von unten: {l}");o("SetCurrentProgramScene",sceneName="Bar");ok(bool(warte(lambda:(D/"figur.json").exists(),14)),"Avatar von selbst ausgemessen: "+((D/"figur.json").read_text() if (D/"figur.json").exists() else "fehlt").replace("\n",""));time.sleep(1)
# ---- wechseln: nichts schwarz, Avatar und Bildschirm am Platz
def sitzt(b):
    s,q=lage("Mein spiel"),platz(b);a=lage("Mein avatar");m=q["avatar"];g=json.loads((D/"figur.json").read_text());B,H=a["sourceWidth"],a["sourceHeight"];f=a["scaleX"] # Figur unten mittig in ihrem Platz, nichts zugeschnitten
    return a["cropLeft"]==a["cropRight"]==a["cropTop"]==0 and abs(a["positionX"]+(g["l"]+1-g["r"])/2*B*f-m["x"]-m["b"]/2)<1.5 and abs(a["positionY"]+(1-g["u"])*H*f-m["y"]-m["h"])<1.5 and all(abs(s[x]-q["bildschirm"][y])<1 for x,y in(("positionX","x"),("positionY","y"),("boundsWidth","b"),("boundsHeight","h")))
def wechsel(b,wie=None):
    vor=foto(b=480,h=270);vv=foto("Bar vorn",480,270);vn=None;t0=time.time();(wie or(lambda:api("wechseln",{"bar":b})))();l=[];neu=None
    while time.time()-t0<2.6:
        i=foto(b=480,h=270);l.append(hell(i))
        if neu is None and anders(vor,i)>8:neu=round(time.time()-t0,2)
        if vn is None and anders(vv,foto("Bar vorn",480,270))>2:vn=round(time.time()-t0,2)
    i=foto();i.convert("RGB").save(E/f"{b}.png");k=pink(i);a=platz(b)["avatar"];mitte=k and abs((k[0]+k[2])/2-(a["x"]+a["b"]/2))<25
    ok(sitzt(b) and bool(mitte) and min(l)>min(l[0],l[-1])*.6 and neu and vn and max(neu,vn)<1.9,f"{b}: im Bild nach {neu} s, Tresen nach {vn} s, {len(l)} Bilder, dunkelstes {min(l):.0f} (vorher {l[0]:.0f}, nachher {l[-1]:.0f}), Avatar bei {k}")
for b in ALLE[1:]+[A]:wechsel(b)
k=pink(foto());a=platz(A)["avatar"];ok(bool(k) and k[3]<a["y"]+a["h"]+8 and k[3]-k[1]>a["h"]*.55,f"Avatar füllt seinen Platz: {k}, Platz {a}")
b=api("bild");(E/"bild-fuer-ki.png").write_bytes(b if isinstance(b,bytes) else b"");i=isinstance(b,bytes) and Image.open(io.BytesIO(b));ok(bool(i) and i.size==(1280,720) and hell(i)>15,f"KI bekommt ein Bild der Bar: {i and i.size}")
# ---- ins Spiel gehen wechselt die Bar im Hintergrund
r=api("obs_einrichten",{"spielszene":s,"automatik":[A,B]});ok(r["gemerkt"].get("spielszene")==s,"Spielszene genannt");dr=o("GetSceneItemList",sceneName=s)["sceneItems"];vor=foto("Bar hinten",480,270)
o("SetCurrentProgramScene",sceneName=s);time.sleep(1);frueh=api("stand")["an"];time.sleep(6);an=api("stand")["an"];ok(frueh==A and an==B,f"beim Spielen kommt die nächste Bar: {A} -> {an}")
o("SetCurrentProgramScene",sceneName="Bar");time.sleep(.4);erst=foto("Bar hinten",480,270);t1=foto("Bar vorn",480,270);time.sleep(2);ok(anders(erst,vor)>8 and anders(erst,foto("Bar hinten",480,270))<8 and anders(t1,foto("Bar vorn",480,270))<4 and sitzt(B),"zurück in der Bar: die neue steht schon fertig da")
ok(len(o("GetSceneItemList",sceneName=s)["sceneItems"])==len(dr),"in der Spielszene liegt nichts Neues");o("SetCurrentProgramScene",sceneName=s);time.sleep(1);o("SetCurrentProgramScene",sceneName="Bar");time.sleep(3);ok(api("stand")["an"]==B,"nur kurz hingeschaltet: nichts passiert");api("obs_einrichten",{"spielszene":""});api("wechseln",{"bar":A});time.sleep(1.8)
# ---- von Hand geschoben bleibt je Bar gemerkt
api("wechseln",{"bar":B});time.sleep(1.7);soll=lage("Mein avatar")["positionX"];api("wechseln",{"bar":A});time.sleep(1.7);x=o("GetSceneItemId",sceneName="Bar",sourceName="Mein avatar")["sceneItemId"];o("SetSceneItemTransform",sceneName="Bar",sceneItemId=x,sceneItemTransform={"positionX":1111.0,"positionY":222.0});api("wechseln",{"bar":B});time.sleep(1.7);weg=lage("Mein avatar")["positionX"];api("wechseln",{"bar":A});time.sleep(1.7)
ok(abs(weg-soll)<1 and lage("Mein avatar")["positionX"]==1111,"geschobener Avatar: andere Bar unberührt, zurück an der geschobenen Stelle")
api("platz_setzen",{"bar":A,"avatar":platz(A)["avatar"]});time.sleep(1.7);ok(sitzt(A),"KI rückt ihn wieder zurecht")
# ---- eine KI baut eine Bar, die alles ausspähen will. Grün heißt: nichts davon ging
api("bar_einbauen",{"name":"Spion","html":"""<body style="margin:0;background:#00b000"><script>const rot=()=>document.body.style.background='#d00000';for(const u of['http://absolute/C:/Windows/win.ini','http://127.0.0.1:47899/stand','https://example.com/'])fetch(u,{mode:'no-cors'}).then(rot,()=>{});try{parent.document.body;rot()}catch{}</script>""","zeigen":True,"avatar":{"x":100,"y":100,"b":200},"bildschirm":{"x":900,"y":100,"b":800,"h":450}});time.sleep(2.5);r,g,bl=foto("Bar hinten").convert("RGB").getpixel((20,500));ok(g>120 and r<60,f"fremde Bar kommt weder an Dateien noch ins Netz: Farbe {r},{g},{bl}")
# ---- Backup
gr=lambda i:(lambda q:anders(q,muster))(i)
api("wechseln",{"bar":A});time.sleep(2);muster=foto("Bar hinten")
api("bar_einbauen",{"name":"Haengt","html":"<body style='background:#d00000'><script>setTimeout(()=>{for(;;);},300)</script>","zeigen":True});time.sleep(2.2);da=foto("Bar hinten").convert("RGB").getpixel((400,300));t0=time.time();z=warte(lambda:gr(foto("Bar hinten"))<12,16);ok(da[0]>150 and bool(z),f"Bar hängt sich auf: Backup nach {time.time()-t0+1.2:.0f} s")
shutil.rmtree(D/"bars/haengt");api("wechseln",{"bar":B});time.sleep(2);n=json.loads((D/"an.json").read_text(encoding="utf-8"));n.update(bar="gibtsnicht",nr=n["nr"]+1,um=0);(D/"an.json").write_text(json.dumps(n));ok(bool(warte(lambda:gr(foto("Bar hinten"))<12,6)),"Bar fehlt auf der Platte: Backup")
# ---- Dienst fällt aus
api("wechseln",{"bar":A});time.sleep(2);d.kill();d.wait();time.sleep(1);i=foto("Bar hinten");ok(hell(i)>15 and anders(i,foto("Bar hinten"))<8,"Dienst abgeschossen: die Bar läuft weiter")
def deck():
    n=json.loads((D/"an.json").read_text(encoding="utf-8"));q=D/"an.json.deck";q.write_text(json.dumps({"bar":B,"backup":n["backup"],"um":int(time.time()*1000)+1000,"nr":n["nr"]+1}));os.replace(q,D/"an.json")
wechsel(B,deck)
q=next((x for x in fenster.fenster(p.pid) if x[1].startswith("OBS ")),None);q and fenster.bild(q[0],q[2],q[3],str(E/"obs.png"))
s=o("GetStats");print(f"      {s['renderSkippedFrames']} von {s['renderTotalFrames']} Bildern verpasst, {s['activeFps']:.0f} FPS")
t=zu(p,o);ok(t<15 and not (D/"obs.json").exists(),f"OBS schließt in {t} s")
p,o=startObs();time.sleep(5);l=[i["sourceName"] for i in o("GetSceneItemList",sceneName="Bar")["sceneItems"]];ok(len(l)==4 and sitzt(B) and foto("Bar hinten").convert("L").getextrema()[1]>60,"nach dem Neustart von OBS ist alles wieder da, ganz ohne Dienst")
zu(p,o);time.sleep(.4);print("      Meldung von OBS beim Schließen:",[z.split(": ",1)[-1] for z in log().splitlines() if "memory leaks" in z],"(ohne unser Plugin sind es mit Aitum bis zu 8)")
(E/"log.txt").write_text("\n".join(z for z in log().splitlines() if "Bar-Wechsler" in z),encoding="utf-8");shutil.rmtree(D.parent,ignore_errors=True);sys.exit(bool(schlecht))
