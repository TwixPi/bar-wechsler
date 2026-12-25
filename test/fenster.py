"""Fenster eines OBS nach Prozesskennung: liste, bild <datei> [Titelteil], zu. Fotografiert nur dieses Fenster, nie den Bildschirm.
  python fenster.py <pid> liste | bild x.png [Titel] | zu"""
import ctypes as C,sys
from ctypes import wintypes as W
u=C.windll.user32;g=C.windll.gdi32;u.SetProcessDPIAware()
def fenster(pid,versteckte=False):
    l=[]
    @C.WINFUNCTYPE(C.c_bool,W.HWND,W.LPARAM)
    def f(h,_):
        p=W.DWORD();u.GetWindowThreadProcessId(h,C.byref(p))
        if p.value==pid and (versteckte or u.IsWindowVisible(h)):
            t=C.create_unicode_buffer(300);u.GetWindowTextW(h,t,300);r=W.RECT();u.GetWindowRect(h,C.byref(r));l.append((h,t.value,r.right-r.left,r.bottom-r.top))
        return True
    u.EnumWindows(f,0);return l
def bild(h,b,hh,datei):
    from PIL import Image
    u.GetWindowDC.restype=W.HDC;g.CreateCompatibleDC.restype=W.HDC;g.CreateCompatibleBitmap.restype=W.HBITMAP
    g.CreateCompatibleDC.argtypes=[W.HDC];g.CreateCompatibleBitmap.argtypes=[W.HDC,C.c_int,C.c_int];g.SelectObject.argtypes=[W.HDC,W.HGDIOBJ];u.PrintWindow.argtypes=[W.HWND,W.HDC,C.c_uint];g.GetDIBits.argtypes=[W.HDC,W.HBITMAP,C.c_uint,C.c_uint,C.c_void_p,C.c_void_p,C.c_uint]
    d=u.GetWindowDC(W.HWND(h));m=g.CreateCompatibleDC(d);bm=g.CreateCompatibleBitmap(d,b,hh);g.SelectObject(m,bm);u.PrintWindow(h,m,2)
    k=(C.c_uint32*10)(40,b,(-hh)&0xffffffff,1|(32<<16),0,0,0,0,0,0);p=C.create_string_buffer(b*hh*4);g.GetDIBits(m,bm,0,hh,p,k,0)
    Image.frombuffer("RGB",(b,hh),p.raw,"raw","BGRX",0,1).save(datei)
if __name__=="__main__":
    pid=int(sys.argv[1]);l=fenster(pid)
    if sys.argv[2]=="liste":
        for x in l:print(*x)
    elif sys.argv[2]=="zu":
        for h,t,*_ in [x for x in l if x[1].startswith("OBS ") or "alles" in sys.argv]:print("schließe",t);u.PostMessageW(W.HWND(h),0x10,0,0)
    elif sys.argv[2]=="klick": # klick x y [Titel]: Mausklick direkt an das Fenster geschickt, der echte Mauszeiger bleibt, wo er ist
        x,y=int(sys.argv[3]),int(sys.argv[4]);t=sys.argv[5] if len(sys.argv)>5 else "OBS";h=next(h for h,n,*_ in l if t in n);r=W.RECT();u.GetWindowRect(h,C.byref(r));p=W.POINT(r.left+x,r.top+y);u.ScreenToClient(h,C.byref(p))
        for m,w in((0x200,0),(0x201,1),(0x202,0)):u.PostMessageW(W.HWND(h),m,w,(p.y<<16)|(p.x&0xffff))
    else:
        t=sys.argv[4] if len(sys.argv)>4 else "OBS";x=next(x for x in l if t in x[1]);bild(x[0],x[2],x[3],sys.argv[3]);print(x)
