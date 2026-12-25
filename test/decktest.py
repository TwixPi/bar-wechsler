"""Spielt die Stream-Deck-Software und prüft das Plugin ohne echtes Gerät. Aufruf: python test/decktest.py"""
import asyncio,json,os,pathlib,shutil,sys,tempfile,time,urllib.parse
import websockets
W=pathlib.Path(__file__).resolve().parents[1];D=pathlib.Path(tempfile.mkdtemp());sys.path.insert(0,str(W/"test"));import muster;muster.lege(D);(D/"an.json").write_text('{"bar":"comic","backup":"anker","um":0,"nr":3}');bilder={};schlecht=0;sys.stdout.reconfigure(encoding="utf-8")
def ok(g,t):
    global schlecht;schlecht+=not g;print("ok    " if g else "FEHLER",t,flush=True)
async def haupt():
    da=asyncio.Event();leitung=[]
    async def rein(ws):
        leitung.append(ws)
        async for n in ws:
            n=json.loads(n)
            if n["event"]=="registerPlugin":da.set()
            if n["event"]=="setImage":bilder[n["context"]]=urllib.parse.unquote(n["payload"]["image"])
    async with websockets.serve(rein,"127.0.0.1",0) as s:
        port=s.sockets[0].getsockname()[1]
        p=await asyncio.create_subprocess_exec("node",str(W/"streamdeck/dev.twixpi.barwechsler.sdPlugin/bin/plugin.js"),"-port",str(port),"-pluginUUID","x","-registerEvent","registerPlugin","-info","{}",env={**os.environ,"BARWECHSLER":str(D)},creationflags=0x08000000)
        await asyncio.wait_for(da.wait(),10);ws=leitung[0]
        async def los(e,c,i=0):await ws.send(json.dumps({"event":e,"context":c,"device":"g","payload":{"coordinates":{"row":i//3,"column":i%3}}}))
        for i in range(6):await los("willAppear",f"t{i}",i)
        await asyncio.sleep(.5);an=[k for k,b in bilder.items() if "#ffaa3c" in b];ok(an==["t2"] and "Comic-" in bilder["t2"] and ">Anker-Bar" in bilder["t0"],f"sechs Tasten füllen sich, markiert: {an}")
        await los("keyDown","t3");await asyncio.sleep(.4);a=json.loads((D/"an.json").read_text());ok(a["bar"]=="dorf" and a["nr"]==4 and a["backup"]=="anker" and "#ffaa3c" in bilder["t3"] and "#ffaa3c" not in bilder["t2"],f"Druck wechselt, ohne Dienst: {a}")
        for i in(3,4,5):await los("willDisappear",f"t{i}",i)
        await asyncio.sleep(.3);ok("weiter 1/3" in bilder["t2"].replace("</text>",""),"drei Tasten: die letzte blättert");await los("keyDown","t2");await asyncio.sleep(.3);ok("Comic-" in bilder["t0"],"geblättert")
        shutil.rmtree(D/"bars"/"anker");await asyncio.sleep(.8);ok("weiter 2/2" in bilder["t2"],"neue und entfernte Bars erscheinen von selbst")
        await ws.close();ok(await asyncio.wait_for(p.wait(),5)==0,"endet mit der Stream-Deck-Software")
asyncio.run(haupt());shutil.rmtree(D,ignore_errors=True);sys.exit(bool(schlecht))
