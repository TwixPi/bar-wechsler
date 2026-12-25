// SPDX-License-Identifier: GPL-2.0-or-later
// Eigene Szene für die virtuelle Kamera: quer, hochkant oder beides, unabhängig von der laufenden Szene.
// Beide Ansichten liegen dort nebeneinander und gleiten an ihren Platz, was gerade nicht dran ist, wartet neben dem Bild. So lädt nichts neu
#include "grund.hpp"
#include <mutex>

struct Platz {
	float x, y, b, h;
};
static const Platz PLATZ[3][2] = {{{0, 0, 1920, 1080}, {1960, 36, 567, 1008}}, {{-1285, 190, 1245, 700}, {656, 0, 608, 1080}}, {{36, 190, 1245, 700}, {1317, 36, 567, 1008}}};
static const float DAUER = 0.55f, RAND = 6;
static struct {
	std::mutex m;
	OBSSceneItem teil[2], rahmen[2], grund[2]; // quer, hochkant
	Platz von[2], jetzt[2];
	int ziel = -1;
	float f = 1; // Leinwand des Nutzers durch 1920
	float zeit = 1e9f;
} fahrt;

static void setze(obs_sceneitem_t *t, Platz p, float rand, obs_bounds_type art)
{
	if (!t)
		return;
	p = {p.x * fahrt.f, p.y * fahrt.f, p.b * fahrt.f, p.h * fahrt.f};
	obs_transform_info i;
	obs_sceneitem_get_info2(t, &i);
	vec2_set(&i.pos, p.x - rand, p.y - rand);
	vec2_set(&i.bounds, p.b + 2 * rand, p.h + 2 * rand);
	i.rot = 0;
	i.alignment = OBS_ALIGN_LEFT | OBS_ALIGN_TOP;
	i.bounds_alignment = OBS_ALIGN_CENTER;
	i.bounds_type = art;
	obs_sceneitem_set_info2(t, &i);
}
static void stelleAnsicht() // fahrt.m ist gesperrt
{
	for (int w = 0; w < 2; w++) {
		setze(fahrt.teil[w], fahrt.jetzt[w], 0, OBS_BOUNDS_SCALE_INNER);
		setze(fahrt.rahmen[w], fahrt.jetzt[w], RAND, OBS_BOUNDS_STRETCH);
		setze(fahrt.grund[w], fahrt.jetzt[w], 0, OBS_BOUNDS_STRETCH);
	}
}
void gleite(void *, float sek) // vor jedem Bild, darum so flüssig wie OBS selbst
{
	std::lock_guard<std::mutex> sperre(fahrt.m);
	if (fahrt.ziel < 0 || fahrt.zeit > DAUER)
		return;
	fahrt.zeit += std::min(sek, 0.05f);
	const float u = std::min(1.f, fahrt.zeit / DAUER), k = u < 0.5f ? 4 * u * u * u : 1 - std::pow(2 - 2 * u, 3.f) / 2;
	for (int w = 0; w < 2; w++) {
		const Platz &a = fahrt.von[w], &b = PLATZ[fahrt.ziel][w];
		fahrt.jetzt[w] = {a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k, a.b + (b.b - a.b) * k, a.h + (b.h - a.h) * k};
	}
	stelleAnsicht();
}
int ansicht() { return fahrt.ziel; }
void zeigeAnsicht(int i)
{
	{
		std::lock_guard<std::mutex> sperre(fahrt.m);
		if (fahrt.ziel < 0 || i < 0 || i > 2)
			return;
		if (i != fahrt.ziel) { // auch mitten in der Bewegung: von dort weiter, wo es gerade ist
			fahrt.von[0] = fahrt.jetzt[0], fahrt.von[1] = fahrt.jetzt[1];
			fahrt.ziel = i;
			fahrt.zeit = 0;
		}
	}
	OBSDataAutoRelease d = obs_data_create();
	obs_data_set_int(d, "ansicht", i);
	schreibe(d, "kamera.json");
}
void loeseKamera()
{
	std::lock_guard<std::mutex> sperre(fahrt.m);
	fahrt.ziel = -1;
	for (int w = 0; w < 2; w++)
		fahrt.teil[w] = nullptr, fahrt.rahmen[w] = nullptr, fahrt.grund[w] = nullptr;
}
static OBSSceneItem flaeche(obs_scene_t *s, const char *name, long long farbe)
{
	if (obs_sceneitem_t *t = obs_scene_find_source(s, name))
		return t;
	OBSDataAutoRelease e = obs_data_create();
	obs_data_set_int(e, "color", farbe);
	obs_data_set_int(e, "width", 1920);
	obs_data_set_int(e, "height", 1080);
	OBSSourceAutoRelease q = obs_get_source_by_name(name);
	if (!q)
		q = obs_source_create("color_source_v3", name, e, nullptr);
	return q ? obs_scene_add(s, q) : nullptr;
}
static OBSSceneItem darin(obs_scene_t *s, obs_source_t *q)
{
	if (!q)
		return nullptr;
	obs_sceneitem_t *t = obs_scene_find_source(s, obs_source_get_name(q));
	return t ? t : obs_scene_add(s, q);
}
void baueKamera(obs_data_t *e) // braucht beide Fassungen, sonst gibt es nichts umzuschalten
{
	loeseKamera();
	const std::string name = text(e, "kamera");
	OBSScene quer = name.empty() ? nullptr : buehne(QUER, e), hoch = name.empty() ? nullptr : buehne(HOCH, e);
	if (!quer || !hoch)
		return;
	OBSSourceAutoRelease sq = obs_get_source_by_name(name.c_str());
	OBSSceneAutoRelease neu;
	if (!sq)
		neu = obs_scene_create(name.c_str());
	obs_scene_t *s = sq ? obs_scene_from_source(sq) : neu.Get();
	int drin = 0;
	if (s)
		obs_scene_enum_items(
			s, [](obs_scene_t *, obs_sceneitem_t *, void *p) { return ++*(int *)p > 0; }, &drin);
	if (!s || (drin && !obs_scene_find_source(s, "Bar-Kamera Farbe"))) { // gehört dem Nutzer
		if (problem.find(name) == std::string::npos)
			problem += "„" + name + "“ gibt es schon und gehört dem Nutzer. Nimm für die Kamera einen neuen Namen. ";
		return;
	}
	OBSSourceAutoRelease hg = seitenQuelle("kamera.html");
	const long long dunkel = 0xff171212, orange = 0xff3caaff;
	OBSSceneItem l[8] = {flaeche(s, "Bar-Kamera Farbe", dunkel),
			     darin(s, hg),
			     flaeche(s, "Bar-Kamera Rahmen quer", orange),
			     flaeche(s, "Bar-Kamera Grund quer", dunkel), // sonst scheint der Rahmen durch, wenn der Bildschirm mal nichts liefert
			     darin(s, obs_scene_get_source(quer)),
			     flaeche(s, "Bar-Kamera Rahmen hochkant", orange),
			     flaeche(s, "Bar-Kamera Grund hochkant", dunkel),
			     darin(s, obs_scene_get_source(hoch))};
	for (int i = 0; i < 8; i++) {
		if (!l[i])
			return;
		obs_sceneitem_set_order_position(l[i], i);
		obs_sceneitem_set_visible(l[i], true);
		obs_sceneitem_set_locked(l[i], true);
	}
	OBSDataAutoRelease d = lies("kamera.json");
	const int an = d ? std::clamp((int)obs_data_get_int(d, "ansicht"), 0, 2) : 2;
	std::lock_guard<std::mutex> sperre(fahrt.m);
	fahrt.teil[0] = l[4], fahrt.teil[1] = l[7], fahrt.rahmen[0] = l[2], fahrt.rahmen[1] = l[5], fahrt.grund[0] = l[3], fahrt.grund[1] = l[6];
	fahrt.jetzt[0] = fahrt.von[0] = PLATZ[an][0], fahrt.jetzt[1] = fahrt.von[1] = PLATZ[an][1];
	obs_video_info v{};
	fahrt.f = obs_get_video_info(&v) && v.base_width ? v.base_width / 1920.f : 1;
	for (int i : {0, 1}) // Farbe und Hintergrund füllen das ganze Bild
		setze(l[i], {0, 0, 1920, 1080}, 0, OBS_BOUNDS_STRETCH);
	fahrt.zeit = 1e9f;
	fahrt.ziel = an;
	stelleAnsicht();
}
