"""Das Werkzeug „bild“ muss die neue Bar zeigen, auch wenn die Bar-Szene gerade nicht zu sehen ist.
  python werkzeug/unsichtbar.py --kopie --sek 150 -- python test/bildtest.py <bar-wechsler.dll> <ergebnisordner>"""
from obsbasis import *
import obsbasis as b_
p,o=startObs();b_.o=o;warte(lambda:lebt(),15)
for n in("Zocken","Alt"):o("CreateScene",sceneName=n)
for n,d in(("Spiel","spiel.png"),("Figur","avatar.png")):o("CreateInput",sceneName="Alt",inputName=n,inputKind="image_source",inputSettings={"file":str(D/d)})
time.sleep(2);r=api("obs_einrichten",{"szene":"Bar","avatar":"Figur","bildschirm":"Spiel","hochkant":True});print(r.get("fehler") or r.get("problem") or "eingerichtet");time.sleep(1.5);api("schalter",{"zufall":False,"aufzug":True})
B=["glueckauf","pott-eck","tokio","halloween","grubenschaenke","weihnacht"];hol=lambda h:Image.open(io.BytesIO(api("bild",{"hochkant":h}))).convert("RGB").resize((160,90) if not h else (90,160));soll={}
o("SetCurrentProgramScene",sceneName="Zocken");time.sleep(1);l=[];falsch=[] # zuerst unsichtbar und jede Bar zum ersten Mal, das dauert am längsten
for w in(3,0):
    for b in B:
        api("wechseln",{"bar":b});time.sleep(w)
        for h in(False,True):t=time.time();l.append((w,b,h,hol(h),time.time()-t))
o("SetCurrentProgramScene",sceneName="Bar");time.sleep(1)
for b in B:api("wechseln",{"bar":b});time.sleep(5);soll[b]={h:hol(h) for h in(False,True)}
for w,b,h,i,t in l:
    d={x:anders(soll[x][h],i) for x in B};g=min(d,key=d.get)
    if g!=b:falsch.append((w,b,"hoch" if h else "quer",f"zeigt {g}",round(d[b],1),f"{t:.1f} s"))
ok(not falsch,f"bild zeigt immer die neue Bar, auch ohne sichtbare Bar-Szene: {len(falsch)} von {4*len(B)} falsch {falsch[:8]}")
t=zu(p,o);time.sleep(1);shutil.rmtree(D.parent,ignore_errors=True);sys.exit(bool(b_.schlecht))
