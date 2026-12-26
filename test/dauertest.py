"""Ein langer Abend im Zeitraffer: ständig wechseln, Aufzug, Szenen, Bars ändern. Baut sich RAM, Grafikspeicher oder sonst etwas auf?
  python werkzeug/unsichtbar.py --kopie --sek 1000 -- python test/dauertest.py <bar-wechsler.dll> <ergebnisordner> [sekunden]"""
import sys;SEK=int(sys.argv.pop(3)) if len(sys.argv)>3 else 780
from obsbasis import *
import obsbasis as b_,threading
p,o=startObs();b_.o=o;o("SetVideoSettings",baseWidth=1920,baseHeight=1080,outputWidth=1920,outputHeight=1080,fpsNumerator=60,fpsDenominator=1);warte(lambda:lebt(),15);o("CreateScene",sceneName="Zocken")
for n in("spiel","avatar"):o("CreateInput",sceneName="Zocken",inputName=f"Mein {n}",inputKind="image_source",inputSettings={"file":str(D/f"{n}.png")})
time.sleep(3.2);r=api("obs_einrichten",{"avatar":"Mein avatar","bildschirm":"Mein spiel","hochkant":True});ok(not r.get("problem") and "fehler" not in r,"eingerichtet");o("SetCurrentProgramScene",sceneName="Bar")
PS="$w=(Get-CimInstance Win32_Process -Filter \\\"Name='obs64.exe' or Name='obs-browser-page.exe' or Name='Bar-Wechsler.exe'\\\"|?{$_.ExecutablePath -like '*probe*' -or $_.ProcessId -eq %d -or $_.CommandLine -like '*dienst %d *'});$g=@{};foreach($c in (Get-Counter '\\GPU Process Memory(*)\\Dedicated Usage' -EA SilentlyContinue).CounterSamples){if($c.InstanceName -match 'pid_(\\d+)_'){$g[[int]$Matches[1]]+=$c.CookedValue}};'karte {0}' -f [long]((Get-Counter '\\GPU Adapter Memory(*)\\Dedicated Usage' -EA SilentlyContinue).CounterSamples|Measure-Object CookedValue -Sum).Sum;foreach($x in $w){'{0} {1} {2} {3} {4}' -f $x.Name,$x.PrivatePageCount,$x.HandleCount,$x.ThreadCount,[long]$g[[int]$x.ProcessId]}"%(p.pid,p.pid)
def miss():
    t=subprocess.run(["powershell","-NoProfile","-Command",PS.replace('\\"','"')],capture_output=True,text=True,creationflags=0x08000000).stdout;r={"obs":[0]*4,"seiten":[0]*4,"dienst":[0]*4,"karte":[0]} # Grafikspeicher nur für die ganze Karte: Je Programm zählt Windows bei Browserquellen falsch, der Wert steigt endlos
    for z in t.splitlines():
        z=z.split()
        if z[:1]==["karte"]:r["karte"][0]=int(z[1])/2**20
        if len(z)==5:
            k={"obs64.exe":"obs","obs-browser-page.exe":"seiten","Bar-Wechsler.exe":"dienst"}[z[0]]
            for i,v in enumerate(z[1:]):r[k][i]+=int(v)/(2**20 if i in(0,3) else 1)
    r["platte"]=sum(f.stat().st_size for f in D.rglob("*") if f.is_file())/2**20;return r
ALLE=[x["id"] for x in api("stand")["bars"]];wert=[];t0=time.time();n=0;fehler=0;naechste=0;a=o("GetStats")
def zeige(w):print("      %4.0f s  %4d Wechsel | OBS %4.0f MB, %d Handles, %d Fäden | Seiten %4.0f MB | Karte %4.0f MB | Dienst %3.0f MB, %d Handles | Ordner %3.0f MB"%(w[0],w[1],w[2]["obs"][0],w[2]["obs"][1],w[2]["obs"][2],w[2]["seiten"][0],w[2]["karte"][0],w[2]["dienst"][0],w[2]["dienst"][1],w[2]["platte"]),flush=True)
while time.time()-t0<SEK:
    if time.time()-t0>=naechste:wert.append((time.time()-t0,n,miss()));zeige(wert[-1]);naechste+=60
    n+=1;r=api("wechseln",{"bar":ALLE[n%len(ALLE)]});fehler+="fehler" in r
    if n%7==0:o("SetCurrentProgramScene",sceneName="Zocken");time.sleep(.5);o("SetCurrentProgramScene",sceneName="Bar")
    if n%9==0:api("bild",{"hochkant":n%2==0})
    if n%11==0:fehler+="fehler" in api("bar_einbauen",{"name":"beispielbar","html":f"<body style='background:#205020'><p>Runde {n}</p>"})
    time.sleep(1.9)
z=o("GetStats");api("wechseln",{"bar":"tokio"});time.sleep(25);wert.append((time.time()-t0,n,miss()));zeige(wert[-1]);print("      danach in Ruhe");warm=[w for w in wert if w[0]>=170] or wert;k=len(warm)//3 or 1;m=lambda l,a,i:sum(w[2][a][i] for w in l)/len(l)
def zuwachs(a,i):return m(warm[-k:],a,i)-m(warm[:k],a,i)
def pruefe(t,a,i,grenze,e="MB"):v=zuwachs(a,i);ok(v<grenze,f"{t}: {v:+.0f} {e} vom ersten bis zum letzten Drittel, erlaubt {grenze}")
pruefe("RAM von OBS","obs",0,60);pruefe("RAM der Seiten","seiten",0,120);pruefe("RAM des Dienstes","dienst",0,8);pruefe("Grafikspeicher der ganzen Karte, mit allem, was sonst läuft","karte",0,300);pruefe("Handles von OBS","obs",1,120,"");pruefe("Handles des Dienstes","dienst",1,20,"");pruefe("Fäden von OBS","obs",2,12,"")
ok(wert[-1][2]["platte"]-wert[0][2]["platte"]<60,f"Ordner wächst nicht: {wert[0][2]['platte']:.0f} -> {wert[-1][2]['platte']:.0f} MB");v=z["renderSkippedFrames"]-a["renderSkippedFrames"];g=z["renderTotalFrames"]-a["renderTotalFrames"];ok(v<g*.01 and not fehler,f"{n} Wechsel, {fehler} Fehler, {v} von {g} Bildern verpasst");t=zu(p,o);ok(t<15,f"OBS schließt in {t} s");time.sleep(1);shutil.rmtree(D.parent,ignore_errors=True);sys.exit(bool(b_.schlecht))
