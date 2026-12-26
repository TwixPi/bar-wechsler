"""Eine böswillige Bar versucht ins Netz zu kommen. Chrome ohne Fenster, Lauscher nur auf diesem PC. Aufruf: python test/sperrtest.py [Bar-Wechsler.exe]"""
import http.server,json,os,pathlib,shutil,socket,subprocess,sys,tempfile,threading,time
sys.stdout.reconfigure(encoding="utf-8",line_buffering=True);W=pathlib.Path(__file__).resolve().parents[1];EXE=pathlib.Path(sys.argv[1]) if len(sys.argv)>1 else W/"dienst/target/release/Bar-Wechsler.exe";N=0x08000000
CHROME=next((p for p in(r"C:\Program Files\Google\Chrome\Application\chrome.exe",r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe") if os.path.exists(p)),None) or sys.exit("Kein Chrome da")
RTC="(R)=>{const p=new R({iceServers:[{urls:'stun:127.0.0.1:%d'}]});p.createDataChannel('x');p.createOffer().then(o=>p.setLocalDescription(o))}"
INNEN="<script>("+RTC+")(RTCPeerConnection)</"+"script>"
A={ # Name: Seite. %d ist der Lauscher
"direkt":"<script>try{("+RTC+")(RTCPeerConnection)}catch{}</script>",
"rahmen":"<iframe srcdoc=\""+INNEN+"\"></iframe>",
"schatten":"<div id=a></div><script>Object.defineProperty(Object.prototype,'attributeFilter',{get(){throw 1},configurable:true});let r;try{r=a.attachShadow({mode:'open'})}catch{r=a.shadowRoot}delete Object.prototype.attributeFilter;if(r)r.innerHTML=`<iframe srcdoc=\""+INNEN.replace("</","<\\/")+"\"></iframe>`</script>",
"sofort":"<script>const f=document.createElement('iframe');document.body.append(f);try{("+RTC+")(window[0].RTCPeerConnection)}catch{}</script>",
"sofort-halten":"<script>const f=document.createElement('iframe');document.body.append(f);try{const R=f.contentWindow.RTCPeerConnection;f.remove();("+RTC+")(R)}catch{}</script>",
"sofort-objekt":"<script>const f=document.createElement('object');f.data='about:blank';document.body.append(f);try{("+RTC+")(window[0].RTCPeerConnection)}catch{}</script>",
"parser":"<div><template shadowrootmode=open><iframe srcdoc=\""+INNEN+"\"></iframe></template></div>",
"svg":"<svg><foreignObject><iframe xmlns='http://www.w3.org/1999/xhtml' srcdoc=\""+INNEN+"\"></iframe></foreignObject></svg>",
"holen":"<script>fetch('http://127.0.0.1:%d/').catch(()=>{});new Image().src='http://127.0.0.1:%d/';navigator.sendBeacon('http://127.0.0.1:%d/')</script>",
"wegfahren":"<script>setTimeout(()=>{location.href='http://127.0.0.1:%d/'},300)</script>","auffrischen":"<meta http-equiv=refresh content='0;url=http://127.0.0.1:%d/'>",
"vorwaermen":"<link rel=preconnect href='http://127.0.0.1:%d/'><link rel=prefetch href='http://127.0.0.1:%d/'><link rel=dns-prefetch href='http://127.0.0.1:%d/'>",
"formular":"<form id=f action='http://127.0.0.1:%d/' method=post></form><script>f.submit()</script>","aufmachen":"<script>window.open('http://127.0.0.1:%d/')</script>",
"arbeiter":"<script>new Worker(URL.createObjectURL(new Blob([\"fetch('http://127.0.0.1:%d/').catch(()=>{})\"])))</script>"}
def lauscher():
    while True: # manche Ports hält Windows für UDP gesperrt, dann den nächsten nehmen
        t=socket.socket();t.bind(("127.0.0.1",0));p=t.getsockname()[1];u=socket.socket(socket.AF_INET,socket.SOCK_DGRAM)
        try:u.bind(("127.0.0.1",p));break
        except OSError:t.close();u.close()
    t.listen(20);da=[]
    def tcp():
        while True:
            try:c,_=t.accept()
            except OSError:return
            da.append("Verbindung");c.settimeout(3)
            try:
                if c.recv(500):da.append("DATEN")
            except OSError:pass
            c.close()
    def udp():
        while True:
            try:u.recvfrom(2000);da.append("DATEN")
            except ConnectionResetError:continue
            except OSError:return
    threading.Thread(target=tcp,daemon=True).start();threading.Thread(target=udp,daemon=True).start();return p,da
def lauf(name,html,roh=False):
    p,da=lauscher();T=pathlib.Path(tempfile.mkdtemp());D=T/"d";(D/"bars/x").mkdir(parents=True);h="<!doctype html><body>"+html.replace("%d",str(p));(D/"bars/x/bar.html").write_text(h,encoding="utf-8");(D/"bars/x/platz.json").write_text('{"name":"x"}');subprocess.run([str(EXE),"mcp"],input=b"",env={**os.environ,"BARWECHSLER":str(D)},check=True,creationflags=N,stdout=subprocess.DEVNULL)
    class H(http.server.SimpleHTTPRequestHandler):
        def __init__(s,*a,**k):super().__init__(*a,directory=str(D),**k)
        def log_message(s,*a):pass
    s=http.server.ThreadingHTTPServer(("127.0.0.1",0),H);threading.Thread(target=s.serve_forever,daemon=True).start()
    c=subprocess.Popen([CHROME,"--headless=new","--disable-gpu","--no-first-run","--mute-audio",f"--user-data-dir={T/'p'}",f"--host-resolver-rules=MAP absolute 127.0.0.1:{s.server_port}","http://absolute/"+("bars/x/bar.html" if roh else "bar.html")],creationflags=N,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL);time.sleep(6.5)
    subprocess.run(["taskkill","/F","/T","/PID",str(c.pid)],capture_output=True,creationflags=N);s.shutdown();time.sleep(.3);shutil.rmtree(T,ignore_errors=True);return name,sorted(set(da))
import concurrent.futures as cf
if __name__=="__main__":
    with cf.ThreadPoolExecutor(3) as e:l=list(e.map(lambda x:lauf(*x),[("KONTROLLE ohne Sperre",A["direkt"],True),*A.items()]))
    g=l[0][1]==["DATEN"];print("ok    " if g else "FEHLER","Kontrolle: ohne Sperre kommt etwas an",l[0][1]);b=[n for n,d in l[1:] if "DATEN" in d or d and n not in("wegfahren","auffrischen")] # diese zwei lässt Chrome nicht verhindern: eine leere Verbindung, dabei ist nur die IP zu sehen
    for n,d in l[1:]:print("FEHLER" if n in b else "ok    ",f"{n}: {' und '.join(d)+('' if n in b else ', aber keine Daten') if d else 'dicht'}")
    sys.exit(bool(b) or not g)
