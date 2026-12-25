"""Startet einen Befehl samt allem, was er öffnet, auf einem eigenen Windows-Desktop. Auf dem Bildschirm des Nutzers erscheint nichts, auch nicht kurz.
  python unsichtbar.py [--sek 300] [--kopie] -- python test/diensttest.py
  --kopie   gibt die gesperrte OBS-Kopie nur für diesen Lauf frei (Ordner probe/obs mit bin, core, data und obs-plugins, oder Umgebungswert PROBE)
  --sek     danach wird alles beendet (ab Werk 300, höchstens 1800)
Endet der Befehl, wird alles beendet, was er gestartet hat. Was länger laufen soll, gehört also in EINEN Lauf.
Notbremse: Zeigt ein Prozess daraus doch ein Fenster auf dem Bildschirm oder startet er das installierte OBS, wird sofort alles beendet (Ende 99).
Es läuft immer nur ein Lauf, mit niedriger Priorität und auf vier von zwölf Kernen."""
import ctypes as C,os,pathlib,subprocess,sys,time
from ctypes import wintypes as W
u=C.WinDLL("user32",use_last_error=True);k=C.WinDLL("kernel32",use_last_error=True)
KOPIE=pathlib.Path(os.environ.get("PROBE") or pathlib.Path(__file__).resolve().parents[1]/"probe")/"obs/bin/64bit/obs64.exe"
ZU=KOPIE.with_name("obs64.exe.gesperrt");VERBOTEN=os.path.expandvars(r"%ProgramFiles%\obs-studio").lower()
class SI(C.Structure):_fields_=[("cb",W.DWORD),("r",W.LPWSTR),("desk",W.LPWSTR),("t",W.LPWSTR),*[(n,W.DWORD) for n in("x","y","xs","ys","xc","yc","fa","fl")],("sw",W.WORD),("c2",W.WORD),("r2",C.c_void_p),("i",W.HANDLE),("o",W.HANDLE),("e",W.HANDLE)]
class PI(C.Structure):_fields_=[("p",W.HANDLE),("t",W.HANDLE),("pid",W.DWORD),("tid",W.DWORD)]
class BL(C.Structure):_fields_=[("a",C.c_int64),("b",C.c_int64),("fl",W.DWORD),("mi",C.c_size_t),("ma",C.c_size_t),("n",W.DWORD),("aff",C.c_size_t),("prio",W.DWORD),("sch",W.DWORD)]
class EL(C.Structure):_fields_=[("b",BL),("io",C.c_uint64*6),("m",C.c_size_t*4)]
def sig(f,erg,*a):f.restype=erg;f.argtypes=a
sig(u.CreateDesktopW,W.HANDLE,W.LPCWSTR,W.LPCWSTR,C.c_void_p,W.DWORD,W.DWORD,C.c_void_p);sig(u.OpenDesktopW,W.HANDLE,W.LPCWSTR,W.DWORD,W.BOOL,W.DWORD)
RUF=C.WINFUNCTYPE(W.BOOL,W.HWND,W.LPARAM);sig(u.EnumDesktopWindows,W.BOOL,W.HANDLE,RUF,W.LPARAM)
sig(k.CreateJobObjectW,W.HANDLE,C.c_void_p,W.LPCWSTR);sig(k.SetInformationJobObject,W.BOOL,W.HANDLE,C.c_int,C.c_void_p,W.DWORD);sig(k.QueryInformationJobObject,W.BOOL,W.HANDLE,C.c_int,C.c_void_p,W.DWORD,C.c_void_p)
sig(k.AssignProcessToJobObject,W.BOOL,W.HANDLE,W.HANDLE);sig(k.TerminateJobObject,W.BOOL,W.HANDLE,W.UINT);sig(k.ResumeThread,W.DWORD,W.HANDLE);sig(k.WaitForSingleObject,W.DWORD,W.HANDLE,W.DWORD)
sig(k.GetExitCodeProcess,W.BOOL,W.HANDLE,C.POINTER(W.DWORD));sig(k.OpenProcess,W.HANDLE,W.DWORD,W.BOOL,W.DWORD);sig(k.CloseHandle,W.BOOL,W.HANDLE);sig(k.QueryFullProcessImageNameW,W.BOOL,W.HANDLE,W.DWORD,W.LPWSTR,C.POINTER(W.DWORD))
sig(k.GetStdHandle,W.HANDLE,W.DWORD);sig(k.SetHandleInformation,W.BOOL,W.HANDLE,W.DWORD,W.DWORD);sig(k.CreateMutexW,W.HANDLE,C.c_void_p,W.BOOL,W.LPCWSTR)
sig(k.CreateProcessW,W.BOOL,W.LPCWSTR,W.LPWSTR,C.c_void_p,C.c_void_p,W.BOOL,W.DWORD,C.c_void_p,W.LPCWSTR,C.POINTER(SI),C.POINTER(PI))
def pruefe(x,was):
    if not x:raise SystemExit(f"{was}: {C.WinError(C.get_last_error())}")
    return x
def prozesse(job):
    b=(C.c_size_t*513)();k.QueryInformationJobObject(job,3,b,C.sizeof(b),None);n=(C.c_uint32*2).from_buffer(b)[1];return {b[1+i] for i in range(min(n,512))}
def pfad(pid):
    h=k.OpenProcess(0x1000,False,pid)
    if not h:return ""
    n=W.DWORD(1000);t=C.create_unicode_buffer(1000);k.QueryFullProcessImageNameW(h,0,t,C.byref(n));k.CloseHandle(h);return t.value
def sichtbare(schirm,pids):
    l=[]
    @RUF
    def f(h,_):
        p=W.DWORD();u.GetWindowThreadProcessId(W.HWND(h),C.byref(p))
        if p.value in pids and u.IsWindowVisible(W.HWND(h)):
            t=C.create_unicode_buffer(200);u.GetWindowTextW(W.HWND(h),t,200);l.append((p.value,t.value))
        return True
    u.EnumDesktopWindows(schirm,f,0);return l
def lauf(befehl,sek,kopie):
    m=pruefe(k.CreateMutexW(None,False,"Bar-Wechsler-Unsichtbar"),"Sperre")
    if k.WaitForSingleObject(m,0) not in(0,0x80):raise SystemExit("Es läuft schon ein unsichtbarer Test. Erst wenn der fertig ist.")
    schirm=pruefe(u.OpenDesktopW("Default",0,False,0x41),"Bildschirm");name=f"Unsichtbar-{os.getpid()}";desk=pruefe(u.CreateDesktopW(name,None,None,0,0x10000000,None),"Unsichtbarer Desktop")
    job=pruefe(k.CreateJobObjectW(None,None),"Gruppe");e=EL();e.b.fl=0x2000|0x20|0x10|0x400;e.b.prio=0x4000;e.b.aff=0xF if (os.cpu_count() or 1)>=8 else (1<<(os.cpu_count() or 1))-1
    pruefe(k.SetInformationJobObject(job,9,C.byref(e),C.sizeof(e)),"Grenzen")
    os.environ.update(UNSICHTBAR="1",FENSTER_ERLAUBT="1",PYTHONIOENCODING="utf-8")
    si=SI();si.cb=C.sizeof(si);si.desk=f"WinSta0\\{name}";si.fl=0x100;si.i,si.o,si.e=(k.GetStdHandle(W.DWORD(-n&0xffffffff)) for n in(10,11,12))
    for h in(si.i,si.o,si.e):
        if h:k.SetHandleInformation(h,1,1)
    pi=PI();ende=None
    try:
        if kopie and ZU.exists():ZU.rename(KOPIE)
        pruefe(k.CreateProcessW(None,C.create_unicode_buffer(subprocess.list2cmdline(befehl)),None,None,True,0x4|0x08000000,None,None,C.byref(si),C.byref(pi)),"Start")
        if not k.AssignProcessToJobObject(job,pi.p):k.TerminateProcess(pi.p,1);raise SystemExit("Der Befehl ließ sich nicht einsperren, nichts gestartet.")
        k.ResumeThread(pi.t);t0=time.time();gesehen=set()
        while k.WaitForSingleObject(pi.p,20)==0x102:
            pids=prozesse(job);s=sichtbare(schirm,pids);echt=[p for p in map(pfad,pids-gesehen) if p.lower().startswith(VERBOTEN)];gesehen|=pids
            if s or echt:ende=99;print("NOTBREMSE:",*(f"Fenster auf dem Bildschirm: {s}" if s else f"installiertes OBS: {echt}",),flush=True)
            elif time.time()-t0>sek:ende=98;print(f"Nach {sek} s beendet",flush=True)
            if ende:break
        if ende is None:c=W.DWORD();k.GetExitCodeProcess(pi.p,C.byref(c));ende=c.value
    finally:
        k.TerminateJobObject(job,1)
        for _ in range(100):
            if not prozesse(job):break
            time.sleep(.05)
        for _ in range(40): # immer wieder sperren, auch nach einem Fehler
            if not KOPIE.exists():break
            try:KOPIE.replace(ZU)
            except OSError:time.sleep(.1)
        else:print("ACHTUNG: Die OBS-Kopie ist nicht wieder gesperrt",flush=True)
    return ende
if __name__=="__main__":
    a=sys.argv[1:]
    if "--" not in a:sys.exit(__doc__)
    i=a.index("--");v,befehl=a[:i],a[i+1:];sek=min(int(v[v.index("--sek")+1]),1800) if "--sek" in v else 300
    sys.stdout.reconfigure(encoding="utf-8");sys.exit(lauf(befehl,sek,"--kopie" in v))
