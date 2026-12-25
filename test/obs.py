"""Spricht zum Testen mit einem OBS über obs-websocket (Passwort wird nur gelesen, nie gezeigt). Das Plugin selbst braucht das nicht.
  python obs.py lage [Konfigurationsordner]"""
import base64,hashlib,json,os,sys,uuid
import websocket
class Obs:
    def __init__(s,ordner=os.path.expandvars(r"%APPDATA%\obs-studio")):
        c=json.load(open(os.path.join(ordner,"plugin_config","obs-websocket","config.json"),encoding="utf-8-sig"));pw=c["server_password"];port=c["server_port"]
        s.w=websocket.create_connection(f"ws://127.0.0.1:{port}",timeout=20);a=json.loads(s.w.recv())["d"]["authentication"];h=lambda t:base64.b64encode(hashlib.sha256(t.encode()).digest()).decode()
        s.w.send(json.dumps({"op":1,"d":{"rpcVersion":1,"eventSubscriptions":0,"authentication":h(h(pw+a["salt"])+a["challenge"])}}));assert json.loads(s.w.recv())["op"]==2
    def __call__(s,art,**d):
        i=uuid.uuid4().hex;s.w.send(json.dumps({"op":6,"d":{"requestType":art,"requestId":i,"requestData":d}}))
        while True:
            a=json.loads(s.w.recv())
            if a["op"]==7 and a["d"]["requestId"]==i:
                if not a["d"]["requestStatus"]["result"]:raise RuntimeError(f'{art}: {a["d"]["requestStatus"].get("comment")}')
                return a["d"].get("responseData") or {}
def lage(o):
    v={"stream":o("GetStreamStatus")["outputActive"],"aufnahme":o("GetRecordStatus")["outputActive"]}
    for n,f in(("vcam","GetVirtualCamStatus"),("puffer","GetReplayBufferStatus")):
        try:v[n]=o(f)["outputActive"]
        except RuntimeError:v[n]=False
    c=o("GetSceneCollectionList");v|={"sammlung":c["currentSceneCollectionName"],"sammlungen":c["sceneCollections"],"szene":o("GetCurrentProgramScene")["currentProgramSceneName"],"profil":o("GetProfileList")["currentProfileName"]};return v
if __name__=="__main__":print(json.dumps(lage(Obs(*sys.argv[2:3])),ensure_ascii=False))
