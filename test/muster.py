"""Fünf kleine Bars zum Testen, damit die Tests nicht an den mitgelieferten hängen"""
import json,pathlib
def lege(d):
    for i,(id,n,f) in enumerate((("anker","Anker-Bar","#803010"),("berg","Berghütte","#206080"),("comic","Comic-Bar","#807010"),("dorf","Dorfkrug","#307030"),("eis","Eisbar","#5070a0"))):
        o=pathlib.Path(d)/"bars"/id;o.mkdir(parents=True);(o/"bar.html").write_text(f"<!doctype html><body style='margin:0;background:{f}'><p>Muster {n}</p>"+"<!-- Füllung -->"*80,encoding="utf-8")
        (o/"platz.json").write_text(json.dumps({"name":n,"avatar":{"x":100+i*50,"y":300,"b":200,"h":320},"bildschirm":{"x":600,"y":200+i*20,"b":960,"h":540}},ensure_ascii=False),encoding="utf-8")
