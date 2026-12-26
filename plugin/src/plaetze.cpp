// SPDX-License-Identifier: GPL-2.0-or-later
// Wo Avatar, Bildschirm und Alerts in jeder Bar stehen, quer und hochkant
#include "grund.hpp"
#include <windows.h>

std::string gestellt[2];
static std::map<std::string, Lage> gesetzt[2]; // was das Plugin zuletzt gestellt hat. Steht es woanders, hat es jemand geschoben
static bool kameraFehlt[2];
static const char *GEMERKT[2] = {"gemerkt.json", "hoch-gemerkt.json"};

bool Lage::gleich(const Lage &a) const
{
	auto n = [](float x, float y) { return std::abs(x - y) < 0.5f; };
	return da == a.da && n(i.pos.x, a.i.pos.x) && n(i.pos.y, a.i.pos.y) && n(i.rot, a.i.rot) && std::abs(i.scale.x - a.i.scale.x) < 0.002f && std::abs(i.scale.y - a.i.scale.y) < 0.002f &&
	       n(i.bounds.x, a.i.bounds.x) && n(i.bounds.y, a.i.bounds.y) && i.bounds_type == a.i.bounds_type && i.alignment == a.i.alignment && i.bounds_alignment == a.i.bounds_alignment &&
	       c.left == a.c.left && c.right == a.c.right && c.top == a.c.top && c.bottom == a.c.bottom;
}
Lage lage(obs_sceneitem_t *t)
{
	Lage l;
	if (t) {
		obs_sceneitem_get_info2(t, &l.i);
		obs_sceneitem_get_crop(t, &l.c);
		l.da = true;
	}
	return l;
}
void lageSetzen(obs_sceneitem_t *t, const Lage &l)
{
	obs_sceneitem_defer_update_begin(t);
	obs_sceneitem_set_info2(t, &l.i);
	obs_sceneitem_set_crop(t, &l.c);
	obs_sceneitem_defer_update_end(t);
}
OBSDataAutoRelease lageAlsDaten(const Lage &l)
{
	OBSDataAutoRelease o = obs_data_create();
	const std::pair<const char *, double> z[] = {{"x", l.i.pos.x}, {"y", l.i.pos.y}, {"dreh", l.i.rot}, {"sx", l.i.scale.x}, {"sy", l.i.scale.y}, {"b", l.i.bounds.x}, {"h", l.i.bounds.y},
						     {"art", (double)l.i.bounds_type}, {"an", (double)l.i.alignment}, {"innen", (double)l.i.bounds_alignment}, {"schnitt", l.i.crop_to_bounds ? 1. : 0.},
						     {"l", (double)l.c.left}, {"r", (double)l.c.right}, {"o", (double)l.c.top}, {"u", (double)l.c.bottom}};
	for (auto &[k, w] : z)
		obs_data_set_double(o, k, w);
	return o;
}
Lage lageAusDaten(obs_data_t *o, Lage l)
{
	auto z = [&](const char *k) { return (float)obs_data_get_double(o, k); };
	vec2_set(&l.i.pos, z("x"), z("y"));
	vec2_set(&l.i.scale, z("sx"), z("sy"));
	vec2_set(&l.i.bounds, z("b"), z("h"));
	l.i.rot = z("dreh");
	l.i.bounds_type = (obs_bounds_type)(int)z("art");
	l.i.alignment = (uint32_t)z("an");
	l.i.bounds_alignment = (uint32_t)z("innen");
	l.i.crop_to_bounds = z("schnitt") != 0;
	l.c = {(int)z("l"), (int)z("o"), (int)z("r"), (int)z("u")};
	return l;
}

// ---------- Welche Szene, welche Quellen
std::vector<Teil> teile(obs_data_t *e)
{
	std::vector<Teil> l;
	for (const char *k : {"bildschirm", "avatar"})
		if (const std::string n = text(e, k); !n.empty())
			l.push_back({k, n, k});
	OBSDataArrayAutoRelease a = e ? obs_data_get_array(e, "alerts") : nullptr;
	for (size_t i = 0; i < obs_data_array_count(a); i++) {
		OBSDataAutoRelease o = obs_data_array_item(a, i);
		if (const std::string n = text(o, "name"); !n.empty())
			l.push_back({"alerts", n, "alerts:" + n});
	}
	return l;
}
// Leinwände gibt es erst in neueren OBS. Darum zur Laufzeit nachgesehen, ältere starten trotzdem
static void jedeHochSzene(void (*tu)(void *, obs_source_t *), void *mit)
{
	typedef void (*Alle)(bool (*)(void *, void *), void *);
	typedef void (*Szenen)(void *, bool (*)(void *, obs_source_t *), void *);
	static const HMODULE m = GetModuleHandleW(L"obs.dll");
	static const Alle alle = (Alle)(void *)GetProcAddress(m, "obs_enum_canvases");
	static const Szenen szenen = (Szenen)(void *)GetProcAddress(m, "obs_canvas_enum_scenes");
	struct Mit {
		void (*tu)(void *, obs_source_t *);
		void *mit;
	} x{tu, mit};
	if (alle && szenen)
		alle(
			[](void *p, void *leinwand) {
				szenen(
					leinwand,
					[](void *p, obs_source_t *q) {
						OBSSourceAutoRelease haupt = obs_get_source_by_name(obs_source_get_name(q));
						if (haupt.Get() != q) // die normalen Szenen gehören nicht dazu
							((Mit *)p)->tu(((Mit *)p)->mit, q);
						return true;
					},
					p);
				return true;
			},
			&x);
}
typedef bool (*Mass)(const void *, obs_video_info *);
static void *hochLeinwand(obs_video_info *v) // die erste, die nicht die normale ist und hochkant steht. Gilt, solange OBS sie nicht löscht, also nur sofort benutzen
{
	typedef void *(*Haupt)();
	typedef void (*Frei)(void *);
	typedef void (*Alle)(bool (*)(void *, void *), void *);
	static const HMODULE m = GetModuleHandleW(L"obs.dll");
	static const Haupt haupt = (Haupt)(void *)GetProcAddress(m, "obs_get_main_canvas");
	static const Frei frei = (Frei)(void *)GetProcAddress(m, "obs_canvas_release");
	static const Alle alle = (Alle)(void *)GetProcAddress(m, "obs_enum_canvases");
	static const Mass mass = (Mass)(void *)GetProcAddress(m, "obs_canvas_get_video_info");
	if (!haupt || !frei || !alle || !mass)
		return nullptr;
	struct Suche {
		void *haupt, *gut;
		obs_video_info v;
	} x{haupt(), nullptr, {}};
	alle(
		[](void *p, void *l) {
			Suche &x = *(Suche *)p;
			if (l != x.haupt && mass(l, &x.v) && x.v.base_height > x.v.base_width)
				x.gut = l;
			return !x.gut;
		},
		&x);
	frei(x.haupt);
	if (v && x.gut)
		*v = x.v;
	return x.gut;
}
void hochMass(float &b, float &h)
{
	obs_video_info v{};
	const bool da = hochLeinwand(&v) && v.base_width;
	b = da ? (float)v.base_width : 1080.f, h = da ? (float)v.base_height : 1920.f;
}
void hochSzeneAnlegen(const std::string &name)
{
	typedef obs_scene_t *(*Neu)(void *, const char *);
	static const Neu neu = (Neu)(void *)GetProcAddress(GetModuleHandleW(L"obs.dll"), "obs_canvas_scene_create");
	if (void *l = hochLeinwand(nullptr); l && neu)
		OBSSceneAutoRelease s = neu(l, name.c_str());
}
std::vector<std::string> hochSzenen()
{
	std::vector<std::string> l;
	jedeHochSzene([](void *p, obs_source_t *q) { ((std::vector<std::string> *)p)->push_back(obs_source_get_name(q)); }, &l);
	return l;
}
OBSScene buehne(int a, obs_data_t *e)
{
	if (a == QUER) {
		OBSSourceAutoRelease q = obs_get_source_by_name(text(e, "szene").c_str());
		return obs_scene_from_source(q);
	}
	struct Suche {
		std::string name;
		OBSScene s;
	} x{text(e, "hochkant"), nullptr};
	if (!x.name.empty())
		jedeHochSzene(
			[](void *p, obs_source_t *q) {
				Suche &x = *(Suche *)p;
				if (!x.s && x.name == obs_source_get_name(q))
					x.s = obs_scene_from_source(q);
			},
			&x);
	return x.s;
}

// ---------- Hat jemand geschoben, gilt das ab jetzt für diese Bar
void merke(int a)
{
	OBSDataAutoRelease e = einrichtung();
	if (!e || !brav(gestellt[a]) || !gibt("bars/" + gestellt[a] + "/bar.html"))
		return;
	OBSScene s = buehne(a, e);
	const std::string datei = "bars/" + gestellt[a] + "/" + GEMERKT[a];
	for (const Teil &t : teile(e)) {
		const Lage l = lage(s ? obs_scene_find_source(s, t.name.c_str()) : nullptr);
		Lage &g = gesetzt[a][t.schluessel];
		if (!l.da || !g.da || l.gleich(g))
			continue;
		g = l;
		OBSDataAutoRelease d = lies(datei);
		if (!d)
			d = obs_data_create();
		OBSDataAutoRelease o = lageAlsDaten(l);
		obs_data_set_obj(d, t.schluessel.c_str(), o);
		schreibe(d, datei);
		sag(LOG_INFO, "%s gemerkt für %s%s", t.name.c_str(), gestellt[a].c_str(), a ? " hochkant" : "");
	}
}

// ---------- Ausmessen. Kameras von Avatar-Programmen sind breit und fast leer: Die Figur soll an den Platz passen, nicht der leere Rand
static float figur[4];   // Rand links, oben, rechts, unten als Anteil
static int figurDa = -1; // -1 unbekannt, 0 wird gesucht, 1 da
static bool randLesen(obs_data_t *d, float r[4])
{
	const char *k[4] = {"l", "o", "r", "u"};
	for (int i = 0; i < 4 && d; i++)
		r[i] = std::clamp((float)obs_data_get_double(d, k[i]), 0.f, 0.95f);
	return d && r[0] + r[2] < 0.97f && r[1] + r[3] < 0.97f;
}
static OBSDataAutoRelease randDaten(const float r[4])
{
	OBSDataAutoRelease d = obs_data_create();
	const char *k[4] = {"l", "o", "r", "u"};
	for (int i = 0; i < 4; i++)
		obs_data_set_double(d, k[i], r[i]);
	return d;
}
static void figurLesen()
{
	OBSDataAutoRelease d = lies("figur.json");
	figurDa = randLesen(d, figur) ? 1 : 0;
}
bool figurFertig() { return figurDa == 1; }
static bool umriss(obs_source_t *q, float r[4], bool streng) // streng: false: nichts zu sehen, oder die Quelle ist (noch) nicht freigestellt
{
	const uint32_t qb = obs_source_get_width(q), qh = obs_source_get_height(q), b = 320, h = 180;
	if (!qb || !qh)
		return false;
	uint32_t l = b, o = h, re = 0, u = 0, voll = 0;
	obs_enter_graphics();
	gs_texrender_t *t = gs_texrender_create(GS_BGRA, GS_ZS_NONE);
	gs_stagesurf_t *s = gs_stagesurface_create(b, h, GS_BGRA);
	if (gs_texrender_begin(t, b, h)) {
		vec4 leer;
		vec4_zero(&leer);
		gs_clear(GS_CLEAR_COLOR, &leer, 0, 0);
		gs_ortho(0, (float)qb, 0, (float)qh, -100, 100);
		gs_blend_state_push();
		gs_blend_function(GS_BLEND_ONE, GS_BLEND_ZERO);
		obs_source_video_render(q);
		gs_blend_state_pop();
		gs_texrender_end(t);
		gs_stage_texture(s, gs_texrender_get_texture(t));
		uint8_t *d;
		uint32_t z;
		if (gs_stagesurface_map(s, &d, &z)) {
			for (uint32_t y = 0; y < h; y++)
				for (uint32_t x = 0; x < b; x++)
					if (d[(size_t)y * z + (size_t)x * 4 + 3] > 110)
						l = std::min(l, x), o = std::min(o, y), re = std::max(re, x + 1), u = std::max(u, y + 1), voll++;
			gs_stagesurface_unmap(s);
		}
	}
	gs_stagesurface_destroy(s);
	gs_texrender_destroy(t);
	obs_leave_graphics();
	if (!voll || (streng && (voll < b * h / 60 || voll > b * h * 7 / 10)))
		return false;
	const float rand = 0.02f;
	r[0] = std::max(0.f, (float)l / b - rand), r[1] = std::max(0.f, (float)o / h - rand), r[2] = std::max(0.f, 1 - (float)re / b - rand), r[3] = 1 - (float)u / h;
	return true;
}
static void sucheFigur() // bis sie dreimal hintereinander zu sehen war
{
	static int mal = 0;
	static float r[4];
	if (figurDa < 0)
		figurLesen();
	if (figurDa)
		return;
	OBSDataAutoRelease e = einrichtung();
	const std::string name = text(e, "avatar");
	OBSSourceAutoRelease q = name.empty() ? nullptr : obs_get_source_by_name(name.c_str());
	float n[4];
	if (!q || !umriss(q, n, true)) {
		mal = 0;
		return;
	}
	for (int i = 0; i < 4; i++)
		r[i] = mal ? std::min(r[i], n[i]) : n[i];
	if (++mal < 3)
		return;
	mal = 0;
	OBSDataAutoRelease d = randDaten(r);
	schreibe(d, "figur.json");
	figurLesen();
	sag(LOG_INFO, "Figur ausgemessen: Rand links %.2f oben %.2f rechts %.2f unten %.2f", figur[0], figur[1], figur[2], figur[3]);
	for (int a : {QUER, HOCH})
		if (!gestellt[a].empty())
			stelle(a, gestellt[a]);
}
// Alerts: 25 Sekunden zusehen, während ein Test-Alert läuft. Danach zeigt jede Bar nur diesen Ausschnitt an ihrem Platz für Alerts
static struct {
	std::string name, stand;
	float r[4];
	bool etwas = false;
	long long bis = 0;
} mess;
void alertMessen(const std::string &name)
{
	mess = {name, "läuft", {}, false, uhr() + 25000};
}
std::string messstand() { return mess.stand; }
static void messen()
{
	if (!mess.bis)
		return;
	OBSSourceAutoRelease q = obs_get_source_by_name(mess.name.c_str());
	float n[4];
	if (q && umriss(q, n, false)) {
		for (int i = 0; i < 4; i++)
			mess.r[i] = mess.etwas ? std::min(mess.r[i], n[i]) : n[i];
		mess.etwas = true;
	}
	if (uhr() < mess.bis)
		return;
	mess.bis = 0;
	if (!mess.etwas) {
		mess.stand = "nichts gesehen";
		return;
	}
	OBSDataAutoRelease alle = lies("ausschnitt.json");
	if (!alle)
		alle = obs_data_create();
	for (float &x : mess.r)
		x = std::max(0.f, x - 0.02f);
	OBSDataAutoRelease d = randDaten(mess.r);
	obs_data_set_obj(alle, mess.name.c_str(), d);
	schreibe(alle, "ausschnitt.json");
	mess.stand = "fertig";
	for (int a : {QUER, HOCH})
		if (!gestellt[a].empty())
			stelle(a, gestellt[a]);
}
void nachsehen()
{
	static int n = 0;
	messen(); // alle 0,3 s
	if (++n % 10)
		return;
	for (int a : {QUER, HOCH})
		if (kameraFehlt[a] && !gestellt[a].empty())
			stelle(a, gestellt[a]);
	sucheFigur();
}
void figurNeu() { figurDa = -1; }
void vergiss()
{
	for (int a : {QUER, HOCH})
		gestellt[a].clear(), gesetzt[a].clear();
	figurDa = -1;
	kameraFehlt[QUER] = kameraFehlt[HOCH] = false;
}

// ---------- Stellen
void stelle(int a, const std::string &bar)
{
	if (bar == gestellt[a]) // hat er gerade eben etwas verschoben, gilt das, statt es zu übergehen
		merke(a);
	kameraFehlt[a] = false;
	OBSDataAutoRelease e = einrichtung(), p = lies("bars/" + bar + "/platz.json"), g = lies("bars/" + bar + "/" + GEMERKT[a]), aus = lies("ausschnitt.json");
	OBSScene s = e ? buehne(a, e) : nullptr;
	if (!s)
		return;
	if (figurDa < 0)
		figurLesen();
	OBSDataAutoRelease ph = p ? obs_data_get_obj(p, "hoch") : nullptr;
	obs_video_info v{};
	obs_get_video_info(&v);
	float hb, hh;
	hochMass(hb, hh);
	const float f = a == HOCH ? hb / 1080 : v.base_width ? v.base_width / 1920.f : 1;
	for (const Teil &w : teile(e)) {
		OBSSceneItem t = obs_scene_find_source(s, w.name.c_str());
		if (!t)
			continue;
		Lage l = lage(t);
		Lage &merk = gesetzt[a][w.schluessel];
		OBSDataAutoRelease og = g ? obs_data_get_obj(g, w.schluessel.c_str()) : nullptr;
		if (og && obs_data_has_user_value(og, "sx")) {
			lageSetzen(t, lageAusDaten(og, l));
			merk = lage(t);
			continue;
		}
		// Hat eine Bar keine eigene Hochkant-Fassung, liegt sie verkleinert in der Mitte, siehe hoch.html
		OBSDataAutoRelease op = a == QUER ? (p ? obs_data_get_obj(p, w.art.c_str()) : nullptr) : ph ? obs_data_get_obj(ph, w.art.c_str()) : p ? obs_data_get_obj(p, w.art.c_str()) : nullptr;
		const bool klein = a == HOCH && !ph;
		auto z = [&](const char *k) { return (float)obs_data_get_double(op, k) * (klein ? 0.5625f * f : f) + (klein && *k == 'y' ? 656 * f : 0); };
		float rand[4] = {};
		OBSDataAutoRelease ra = aus ? obs_data_get_obj(aus, w.name.c_str()) : nullptr;
		if (!op || z("b") <= 0 || (w.art == "alerts" && !randLesen(ra, rand))) { // ein Alert, der nicht ausgemessen ist, bleibt genau so, wie der Nutzer ihn hat
			merk = l;
			continue;
		}
		if (w.art == "alerts" && obs_data_get_double(op, "b") * obs_data_get_double(op, "h") > 1920 * 1080 / 2)
			std::fill(rand, rand + 4, 0.f); // der Platz ist das ganze Bild, so wie sein Overlay: dann auch das ganze Overlay zeigen, nicht den Ausschnitt riesig
		obs_source_t *q = obs_sceneitem_get_source(t);
		const float b = (float)obs_source_get_width(q), h = (float)obs_source_get_height(q);
		if (w.art != "bildschirm" && !(b > 0 && h > 0)) { // beim Start von OBS ist die Kamera noch nicht da: stehen lassen, gleich noch einmal
			kameraFehlt[a] = true;
			merk = {};
			continue;
		}
		vec2_set(&l.i.pos, z("x"), z("y"));
		vec2_set(&l.i.scale, 1, 1);
		vec2_set(&l.i.bounds, z("b"), z("h"));
		l.i.rot = 0;
		l.i.bounds_type = OBS_BOUNDS_SCALE_INNER;
		l.i.alignment = OBS_ALIGN_LEFT | OBS_ALIGN_TOP;
		l.i.bounds_alignment = w.art == "avatar" ? OBS_ALIGN_BOTTOM : OBS_ALIGN_CENTER; // der Avatar steht unten
		l.i.crop_to_bounds = false;
		if (w.art == "alerts")
			l.c = {(int)(rand[0] * b), (int)(rand[1] * h), (int)(rand[2] * b), (int)(rand[3] * h)};
		else if (w.art == "avatar") {
			l.c = {};
			if (figurDa == 1) { // die Figur füllt den Platz, das Bild drumherum bleibt ganz: Zugeschnitten fehlt ihr etwas, sobald sie sich bewegt
				const float fb = (1 - figur[0] - figur[2]) * b, fh = (1 - figur[1] - figur[3]) * h, m = std::min(l.i.bounds.x / fb, l.i.bounds.y / fh);
				vec2_set(&l.i.pos, l.i.pos.x + l.i.bounds.x / 2 - (figur[0] * b + fb / 2) * m, l.i.pos.y + l.i.bounds.y - (figur[1] * h + fh) * m);
				vec2_set(&l.i.scale, m, m);
				l.i.bounds_type = OBS_BOUNDS_NONE;
			}
		}
		lageSetzen(t, l);
		merk = lage(t);
	}
	gestellt[a] = bar;
	// Studio-Modus: Im Stream läuft eine Kopie der Szene. Die Bar darin wechselt mit, also müssen Avatar und Bildschirm es auch
	OBSSourceAutoRelease aus_ = a == QUER ? obs_get_output_source(0) : nullptr;
	OBSSourceAutoRelease laeuft = aus_ && obs_source_get_type(aus_) == OBS_SOURCE_TYPE_TRANSITION ? obs_transition_get_active_source(aus_) : nullptr;
	obs_scene_t *kopie = laeuft ? obs_scene_from_source(laeuft) : nullptr;
	if (kopie && kopie != s.Get() && !strcmp(obs_source_get_name(laeuft), obs_source_get_name(obs_scene_get_source(s))))
		for (const Teil &w : teile(e)) {
			obs_sceneitem_t *von = obs_scene_find_source(s, w.name.c_str()), *nach = obs_scene_find_source(kopie, w.name.c_str());
			if (von && nach)
				lageSetzen(nach, lage(von));
		}
}
