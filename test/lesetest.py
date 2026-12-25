"""Viele schreiben und lesen zugleich: Keine Einstellung darf verloren gehen und nie darf eine Datei leer erscheinen. Aufruf: python test/lesetest.py"""
import json,os,pathlib,shutil,subprocess,sys,tempfile,threading,time
sys.stdout.reconfigure(encoding="utf-8");W=pathlib.Path(__file__).resolve().parents[1];D=pathlib.Path(tempfile.mkdtemp());sys.path.insert(0,str(W/"test"));import muster;muster.lege(D);env={**os.environ,"BARWECHSLER":str(D)}
class K:
    def __init__(s):s.p=subprocess.Popen([str(W/"dienst/target/release/Bar-Wechsler.exe"),"mcp"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,encoding="utf-8",env=env)
    def __call__(s,n,**a):s.p.stdin.write(json.dumps({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":n,"arguments":a}})+"\n");s.p.stdin.flush();return json.loads(json.loads(s.p.stdout.readline())["result"]["content"][0]["text"])
K()("schalter",ohne=["eis","berg"]);weg=[];aus=threading.Event();q=D/"obs.json"
def plugin(): # tauscht obs.json so aus wie das Plugin
    while not aus.is_set():
        n=D/"obs.json.plugin";n.write_text(json.dumps({"offen":True,"zeit":int(time.time()*1000),"quellen":[{"name":"x"*50}]*200}))
        try:os.replace(n,q)
        except PermissionError:pass
def leser():
    k=K()
    for _ in range(250):
        s=k("stand")
        if s["obs"]["offen"] is not True or s["schalter"]["ohne"]!=["eis","berg"]:weg.append(s["obs"].get("offen"))
def schreiber(z):
    k=K()
    for i in range(120):k("schalter",aufzug=bool(i%2))
plugin_=threading.Thread(target=plugin,daemon=True);plugin_.start()
while not q.exists():time.sleep(.01)
l=[threading.Thread(target=leser) for _ in range(3)]+[threading.Thread(target=schreiber,args=(0,))];[t.start() for t in l];[t.join() for t in l];aus.set()
print("ok    " if not weg else "FEHLER",f"750 mal gelesen, während geschrieben wurde: {len(weg)} mal etwas verloren");sys.exit(bool(weg))
