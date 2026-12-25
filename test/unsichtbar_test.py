"""Prüft werkzeug/unsichtbar.py, ohne dass je etwas zu sehen ist: python unsichtbar_test.py
Das einzige Fenster, das hier auf den Bildschirm kommt, ist durchsichtig, 1 x 1 Punkt groß und ohne Eintrag in der Taskleiste. Daran muss die Notbremse greifen."""
import ctypes as C,pathlib,subprocess,sys,time
U=pathlib.Path(__file__).resolve().parents[1]/"werkzeug/unsichtbar.py";sys.path.insert(0,str(U.parent));sys.stdout.reconfigure(encoding="utf-8");schlecht=0
def ok(g,t):
    global schlecht;schlecht+=not g;print("ok    " if g else "FEHLER",t,flush=True)
def lauf(code,*v):
    t0=time.time();r=subprocess.run([sys.executable,str(U),*v,"--",sys.executable,"-c",code],capture_output=True,text=True,encoding="utf-8");return r.returncode,r.stdout+r.stderr,time.time()-t0
NORMAL="""
import tkinter,ctypes,time
f=tkinter.Tk();f.title('PRUEFFENSTER');f.update();print('sichtbar dort:',bool(ctypes.windll.user32.IsWindowVisible(f.winfo_id())));time.sleep(2)"""
BREMSE="""
import ctypes as C,time
u=C.windll.user32;u.OpenDesktopW.restype=C.c_void_p;d=u.OpenDesktopW('Default',0,False,0x10000000);print('auf den Bildschirm:',u.SetThreadDesktop(C.c_void_p(d)),flush=True)
u.CreateWindowExW.restype=C.c_void_p;h=u.CreateWindowExW(0x80000|0x80|0x20|0x08000000,'Static','x',0x80000000,-30000,-30000,1,1,None,None,None,None);u.SetLayeredWindowAttributes(C.c_void_p(h),0,0,2);u.ShowWindow(C.c_void_p(h),4)
time.sleep(6);print('ueberlebt')"""
u=C.windll.user32
p=subprocess.Popen([sys.executable,str(U),"--",sys.executable,"-c",NORMAL],stdout=subprocess.PIPE,text=True,encoding="utf-8");da=0
while p.poll() is None:da+=bool(u.FindWindowW(None,"PRUEFFENSTER"));time.sleep(.005)
a=p.stdout.read();ok("sichtbar dort: True" in a and not da and p.returncode==0,f"Fenster geht unsichtbar auf, auf dem Bildschirm {da} mal gesehen, Ende {p.returncode}")
c,a,s=lauf(BREMSE);ok(c==99 and "NOTBREMSE" in a and "ueberlebt" not in a and s<4,f"Notbremse: Ende {c} nach {s:.1f} s, {a.strip()[:160]}")
c,a,s=lauf("import time;time.sleep(30)","--sek","1");ok(c==98 and s<4,f"Zeitgrenze: Ende {c} nach {s:.1f} s")
c,a,s=lauf("import subprocess,sys;print(subprocess.Popen([sys.executable,'-c','import time;time.sleep(60)']).pid)");kind=int(a.split()[0]);time.sleep(.3);ok(str(kind) not in subprocess.run(["tasklist","/FI",f"PID eq {kind}"],capture_output=True,text=True,errors="replace").stdout,"Kinder werden mit beendet")
c,a,s=lauf("import sys;print('ä');sys.exit(7)");ok(c==7 and "ä" in a,f"Ausgabe und Ende {c} kommen durch")
import unsichtbar;ok(unsichtbar.ZU.exists() and not unsichtbar.KOPIE.exists(),"OBS-Kopie ist gesperrt")
sys.exit(bool(schlecht))
