"""Alle fremden Lizenzen müssen vollständig sein und im Paket landen."""
import pathlib,subprocess,sys
W=pathlib.Path(__file__).resolve().parents[1];sys.stdout.reconfigure(encoding="utf-8")
r=subprocess.run([sys.executable,str(W/"werkzeug/lizenzen.py"),"pruefen"],capture_output=True,text=True,encoding="utf-8");print(r.stdout.strip() or r.stderr[-800:]);schlecht=r.returncode
p=(W/"werkzeug/paket.py").read_text(encoding="utf-8");e=(W/"werkzeug/Einrichten.ps1").read_text(encoding="utf-8-sig");u=(W/"dienst/src/dauer.rs").read_text(encoding="utf-8")
for n in("LICENSE","LICENSE-Plugin","LICENSE-Schrift.txt","LICENSE-Fremde-Pakete.txt"):g=all(f'{n}"' in x for x in(p,e,u));schlecht+=not g;print("ok    " if g else "FEHLER",n,"kommt ins Paket, beim Einrichten und beim Update zum Nutzer")
for q in(W/"plugin/src").iterdir():
    if not q.read_text(encoding="utf-8").startswith("// SPDX-License-Identifier: GPL-2.0-or-later"):schlecht+=1;print("FEHLER",q.name,"ohne GPL-Hinweis")
sys.exit(bool(schlecht))
