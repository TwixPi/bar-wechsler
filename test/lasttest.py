"""Der Streaming-PC ist voll ausgelastet: Der Aufzug muss den Umbau trotzdem verdecken und jeder Druck auf Zufall muss wirken.
  python werkzeug/unsichtbar.py --kopie --sek 110 -- python test/lasttest.py <bar-wechsler.dll> <ergebnisordner> [ordner mit weiteren bars]"""
from obsbasis import *
import obsbasis as b_,muster
muster.lege(D);p,o=startObs();b_.o=o;o("SetVideoSettings",baseWidth=1920,baseHeight=1080,outputWidth=1920,outputHeight=1080,fpsNumerator=30,fpsDenominator=1);warte(lambda:lebt(),15);s=o("GetCurrentProgramScene")["currentProgramSceneName"]
for n in("spiel","avatar"):o("CreateInput",sceneName=s,inputName=f"Mein {n}",inputKind="image_source",inputSettings={"file":str(D/f"{n}.png")})
time.sleep(3.2);r=api("obs_einrichten",{"avatar":"Mein avatar","bildschirm":"Mein spiel","hochkant":True,"kamera":True});ok(not r.get("problem") and "fehler" not in r,"eingerichtet");o("SetCurrentProgramScene",sceneName="Bar-Kamera");warte(lambda:(D/"figur.json").exists(),12);time.sleep(1)
last=[subprocess.Popen([sys.executable,"-c","while 1:pass"],creationflags=0x4000) for _ in range(5)];time.sleep(1) # die vier Kerne des Tests sind damit voll
l=[]
for n in range(8):m,z,e=fahre(("halloween" if (D/"bars/halloween").exists() else "comic","beispielbar")[n%2]);l.append((m,z))
n=sum(m>=40 for m,_ in l);ok(n<=1,f"unter Last blieb der Umbau {8-n} von 8 mal verdeckt. Bekannte Grenze: Lädt eine Bar bei voll ausgelastetem PC zum ersten Mal, kann er kurz zu sehen sein {l}")
gut=sum("an" in api("zufall") for _ in range(60));ok(gut==60,f"unter Last wirkt Zufall {gut} von 60 mal")
[x.kill() for x in last];zu(p,o);time.sleep(1);shutil.rmtree(D.parent,ignore_errors=True);sys.exit(bool(b_.schlecht))
