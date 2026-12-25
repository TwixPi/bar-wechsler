// SPDX-License-Identifier: GPL-2.0-or-later
// Bar-Wechsler für OBS. Liest den Ordner %USERPROFILE%\Bar-Wechsler, öffnet keinen Port und braucht den Dienst nicht.
//   einrichtung.json  legt „Bar hinten“, Bildschirm, Avatar und „Bar vorn“ in die genannte Szene
//   an.json           beim Wechsel kommen Avatar und Bildschirm an ihren Platz für diese Bar
//                     Ist eine Spielszene genannt, kommt bei jedem Wechsel dorthin die nächste Bar dran. In die Spielszene selbst kommt nichts
//   gemerkt.json      je Bar: wohin sie jemand in OBS geschoben hat
//   figur.json        wo in der Avatarquelle die Figur steckt, einmal ausgemessen
//   obs.json          schreibt das Plugin: Szenen und Quellen, alle 3 s als Lebenszeichen
// Die Bar selbst zeichnen zwei Browserquellen (bar.html, bar-vorn.html). Sie wechseln und fallen aufs Backup zurück, ohne dieses Plugin.
#include <obs-module.h>
#include <obs-frontend-api.h>
#include <obs.hpp>
#include <util/dstr.h>
#include <util/platform.h>
#include <util/threading.h>
#include <algorithm>
#include <atomic>
#include <chrono>
#include <cmath>
#include <cstring>
#include <string>
#include <thread>
#include <vector>
OBS_DECLARE_MODULE()
OBS_MODULE_AUTHOR("TwixPi")
#define sag(art, f, ...) blog(art, "[Bar-Wechsler] " f, ##__VA_ARGS__)

static std::string ordner;
static std::atomic<bool> aus{false}, ruht{true}; // ruht: OBS lädt gerade eine Szenensammlung
static std::atomic<long long> anNr{-1}, spielSeit{0}; // spielSeit: seit wann die Spielszene im Bild ist, 0 heißt erledigt oder nicht
static std::thread faden;

static long long uhr()
{
	return std::chrono::duration_cast<std::chrono::milliseconds>(std::chrono::system_clock::now().time_since_epoch()).count();
}
static std::string pfad(const std::string &n) { return ordner + "/" + n; }
static OBSDataAutoRelease lies(const std::string &n)
{
	OBSDataAutoRelease d = os_file_exists(pfad(n).c_str()) ? obs_data_create_from_json_file(pfad(n).c_str()) : nullptr;
	return d;
}
static void schreibe(obs_data_t *d, const std::string &n)
{
	const std::string neu = pfad(n) + ".plugin";
	if (obs_data_save_json(d, neu.c_str()))
		os_rename(neu.c_str(), pfad(n).c_str());
}
static bool brav(const std::string &id) // Kennungen kommen aus einer Datei und werden Teil eines Pfads
{
	return !id.empty() && id.size() <= 40 && id.find_first_not_of("abcdefghijklmnopqrstuvwxyz0123456789-") == std::string::npos;
}

// ---------- Plätze
struct Lage {
	obs_transform_info i{};
	obs_sceneitem_crop c{};
	bool da = false;
	bool gleich(const Lage &a) const
	{
		auto n = [](float x, float y) { return std::abs(x - y) < 0.5f; };
		return da == a.da && n(i.pos.x, a.i.pos.x) && n(i.pos.y, a.i.pos.y) && n(i.rot, a.i.rot) && std::abs(i.scale.x - a.i.scale.x) < 0.002f && std::abs(i.scale.y - a.i.scale.y) < 0.002f &&
		       n(i.bounds.x, a.i.bounds.x) && n(i.bounds.y, a.i.bounds.y) && i.bounds_type == a.i.bounds_type && i.alignment == a.i.alignment && i.bounds_alignment == a.i.bounds_alignment &&
		       c.left == a.c.left && c.right == a.c.right && c.top == a.c.top && c.bottom == a.c.bottom;
	}
};
static const char *TEILE[2] = {"avatar", "bildschirm"};
static Lage gesetzt[2]; // nur im Bedienfaden
static std::string gestellt;
static bool kameraFehlt = false;

static Lage lage(obs_sceneitem_t *t)
{
	Lage l;
	if (t) {
		obs_sceneitem_get_info2(t, &l.i);
		obs_sceneitem_get_crop(t, &l.c);
		l.da = true;
	}
	return l;
}
static OBSScene szene(obs_data_t *e)
{
	OBSSourceAutoRelease q = obs_get_source_by_name(obs_data_get_string(e, "szene"));
	return obs_scene_from_source(q);
}
static OBSSceneItem teil(obs_scene_t *s, obs_data_t *e, int n)
{
	const char *name = obs_data_get_string(e, TEILE[n]);
	return s && *name ? obs_scene_find_source(s, name) : nullptr;
}
static void merke() // hat jemand geschoben, gilt das ab jetzt für diese Bar
{
	OBSDataAutoRelease e = lies("einrichtung.json");
	if (!e || !brav(gestellt) || !os_file_exists(pfad("bars/" + gestellt + "/bar.html").c_str()))
		return;
	OBSScene s = szene(e);
	const std::string datei = "bars/" + gestellt + "/gemerkt.json";
	for (int n = 0; n < 2; n++) {
		const Lage l = lage(teil(s, e, n));
		if (!l.da || !gesetzt[n].da || l.gleich(gesetzt[n]))
			continue;
		gesetzt[n] = l;
		OBSDataAutoRelease d = lies(datei);
		if (!d)
			d = obs_data_create();
		OBSDataAutoRelease o = obs_data_create();
		const std::pair<const char *, double> z[] = {{"x", l.i.pos.x}, {"y", l.i.pos.y}, {"dreh", l.i.rot}, {"sx", l.i.scale.x}, {"sy", l.i.scale.y}, {"b", l.i.bounds.x}, {"h", l.i.bounds.y},
							     {"art", (double)l.i.bounds_type}, {"an", (double)l.i.alignment}, {"innen", (double)l.i.bounds_alignment}, {"schnitt", l.i.crop_to_bounds ? 1. : 0.},
							     {"l", (double)l.c.left}, {"r", (double)l.c.right}, {"o", (double)l.c.top}, {"u", (double)l.c.bottom}};
		for (auto &[k, w] : z)
			obs_data_set_double(o, k, w);
		obs_data_set_obj(d, TEILE[n], o);
		schreibe(d, datei);
		sag(LOG_INFO, "%s gemerkt für %s", TEILE[n], gestellt.c_str());
	}
}
// Kameras von Avatar-Programmen sind breit und fast leer. Damit die Figur an den Platz passt und nicht der leere Rand, wird sie einmal ausgemessen
static float figur[4]; // Rand links, oben, rechts, unten als Anteil
static int figurDa = -1; // -1 unbekannt, 0 wird gesucht, 1 da
static void figurLesen()
{
	OBSDataAutoRelease d = lies("figur.json");
	figurDa = d ? 1 : 0;
	const char *k[4] = {"l", "o", "r", "u"};
	for (int i = 0; i < 4 && d; i++)
		figur[i] = std::clamp((float)obs_data_get_double(d, k[i]), 0.f, 0.45f + (i % 2 ? 0.f : 0.5f));
	if (d && (figur[0] + figur[2] > 0.97f || figur[1] + figur[3] > 0.97f))
		figurDa = 0;
}
static bool umriss(obs_source_t *q, float r[4]) // false: nichts zu sehen, oder die Quelle ist (noch) nicht freigestellt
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
	if (voll < b * h / 60 || voll > b * h * 7 / 10)
		return false;
	const float rand = 0.02f;
	r[0] = std::max(0.f, (float)l / b - rand), r[1] = std::max(0.f, (float)o / h - rand), r[2] = std::max(0.f, 1 - (float)re / b - rand), r[3] = 1 - (float)u / h;
	return true;
}
static void stelle(const std::string &bar);
static void sucheFigur() // alle 3 s, bis sie dreimal hintereinander zu sehen war
{
	static int mal = 0;
	static float r[4];
	if (figurDa < 0)
		figurLesen();
	if (figurDa)
		return;
	OBSDataAutoRelease e = lies("einrichtung.json");
	OBSSourceAutoRelease q = e && *obs_data_get_string(e, "avatar") ? obs_get_source_by_name(obs_data_get_string(e, "avatar")) : nullptr;
	float n[4];
	if (!q || !umriss(q, n)) {
		mal = 0;
		return;
	}
	for (int i = 0; i < 4; i++)
		r[i] = mal ? std::min(r[i], n[i]) : n[i];
	if (++mal < 3)
		return;
	mal = 0;
	OBSDataAutoRelease d = obs_data_create();
	const char *k[4] = {"l", "o", "r", "u"};
	for (int i = 0; i < 4; i++)
		obs_data_set_double(d, k[i], r[i]);
	schreibe(d, "figur.json");
	figurLesen();
	sag(LOG_INFO, "Figur ausgemessen: Rand links %.2f oben %.2f rechts %.2f unten %.2f", figur[0], figur[1], figur[2], figur[3]);
	if (!gestellt.empty())
		stelle(gestellt);
}
static void stelle(const std::string &bar)
{
	kameraFehlt = false;
	OBSDataAutoRelease e = lies("einrichtung.json"), p = lies("bars/" + bar + "/platz.json"), g = lies("bars/" + bar + "/gemerkt.json");
	if (!e)
		return;
	OBSScene s = szene(e);
	if (!s)
		return;
	obs_video_info v{};
	obs_get_video_info(&v);
	const float f = (v.base_width ? v.base_width : 1920) / 1920.f;
	for (int n = 0; n < 2; n++) {
		OBSSceneItem t = teil(s, e, n);
		if (!t)
			continue;
		Lage l = lage(t);
		OBSDataAutoRelease og = g ? obs_data_get_obj(g, TEILE[n]) : nullptr, op = p ? obs_data_get_obj(p, TEILE[n]) : nullptr;
		auto z = [&](obs_data_t *d, const char *k) { return (float)obs_data_get_double(d, k); };
		if (og && obs_data_has_user_value(og, "sx")) {
			vec2_set(&l.i.pos, z(og, "x"), z(og, "y"));
			vec2_set(&l.i.scale, z(og, "sx"), z(og, "sy"));
			vec2_set(&l.i.bounds, z(og, "b"), z(og, "h"));
			l.i.rot = z(og, "dreh");
			l.i.bounds_type = (obs_bounds_type)(int)z(og, "art");
			l.i.alignment = (uint32_t)z(og, "an");
			l.i.bounds_alignment = (uint32_t)z(og, "innen");
			l.i.crop_to_bounds = z(og, "schnitt") != 0;
			l.c = {(int)z(og, "l"), (int)z(og, "o"), (int)z(og, "r"), (int)z(og, "u")};
		} else if (op && obs_data_get_double(op, "b") > 0) {
			vec2_set(&l.i.pos, z(op, "x") * f, z(op, "y") * f);
			vec2_set(&l.i.scale, 1, 1);
			vec2_set(&l.i.bounds, z(op, "b") * f, z(op, "h") * f);
			l.i.rot = 0;
			l.i.bounds_type = OBS_BOUNDS_SCALE_INNER;
			l.i.alignment = OBS_ALIGN_LEFT | OBS_ALIGN_TOP;
			l.i.bounds_alignment = n ? OBS_ALIGN_CENTER : OBS_ALIGN_BOTTOM; // der Avatar steht unten
			l.i.crop_to_bounds = false;
			if (!n) {
				if (figurDa < 0)
					figurLesen();
				obs_source_t *q = obs_sceneitem_get_source(t);
				const float b = (float)obs_source_get_width(q), h = (float)obs_source_get_height(q);
				if (figurDa == 1 && !(b > 0 && h > 0)) { // beim Start von OBS ist die Kamera noch nicht da: stehen lassen, gleich noch einmal
					kameraFehlt = true;
					gesetzt[n] = {};
					continue;
				}
				l.c = {};
				if (figurDa == 1) { // die Figur füllt den Platz, das Bild drumherum bleibt ganz: Zugeschnitten fehlt ihr etwas, sobald sie sich bewegt
					const float fb = (1 - figur[0] - figur[2]) * b, fh = (1 - figur[1] - figur[3]) * h, s = std::min(l.i.bounds.x / fb, l.i.bounds.y / fh);
					vec2_set(&l.i.pos, l.i.pos.x + l.i.bounds.x / 2 - (figur[0] * b + fb / 2) * s, l.i.pos.y + l.i.bounds.y - (figur[1] * h + fh) * s);
					vec2_set(&l.i.scale, s, s);
					l.i.bounds_type = OBS_BOUNDS_NONE;
				}
			}
		} else {
			gesetzt[n] = l;
			continue;
		}
		obs_sceneitem_defer_update_begin(t);
		obs_sceneitem_set_info2(t, &l.i);
		obs_sceneitem_set_crop(t, &l.c);
		obs_sceneitem_defer_update_end(t);
		gesetzt[n] = lage(t);
	}
	gestellt = bar;
}

// ---------- Einrichten
static OBSSourceAutoRelease barQuelle(const char *name, const char *seite)
{
	const std::string datei = pfad(seite);
	struct Suche {
		const std::string *datei;
		obs_source_t *q;
	} su{&datei, nullptr};
	obs_enum_sources( // an der Datei erkannt, so darf die Quelle jeden Namen haben
		[](void *p, obs_source_t *q) {
			Suche &s = *(Suche *)p;
			if (strcmp(obs_source_get_unversioned_id(q), "browser_source"))
				return true;
			OBSDataAutoRelease d = obs_source_get_settings(q);
			std::string l = obs_data_get_string(d, "local_file");
			std::replace(l.begin(), l.end(), '\\', '/');
			if (!astrcmpi(l.c_str(), s.datei->c_str()))
				s.q = obs_source_get_ref(q);
			return !s.q;
		},
		&su);
	if (su.q)
		return su.q;
	OBSDataAutoRelease d = obs_data_create();
	obs_data_set_bool(d, "is_local_file", true);
	obs_data_set_string(d, "local_file", datei.c_str());
	obs_data_set_int(d, "width", 1920);
	obs_data_set_int(d, "height", 1080);
	obs_data_set_string(d, "css", "");
	obs_data_set_bool(d, "shutdown", false);
	obs_data_set_bool(d, "restart_when_active", false);
	obs_data_set_bool(d, "reroute_audio", true);
	std::string frei = name;
	for (int i = 2;; i++) {
		OBSSourceAutoRelease da = obs_get_source_by_name(frei.c_str());
		if (!da)
			break;
		frei = std::string(name) + " " + std::to_string(i);
	}
	return obs_source_create("browser_source", frei.c_str(), d, nullptr);
}
static std::string problem;
static void richteEin()
{
	OBSDataAutoRelease e = lies("einrichtung.json");
	if (!e || !*obs_data_get_string(e, "szene"))
		return;
	problem.clear();
	figurDa = -1; // der Dienst löscht figur.json, wenn die KI einen Avatar nennt
	OBSScene s = szene(e);
	OBSSceneAutoRelease neu;
	if (!s) {
		OBSSourceAutoRelease da = obs_get_source_by_name(obs_data_get_string(e, "szene"));
		if (da) {
			problem = "Es gibt schon eine Quelle mit dem Namen der Szene.";
			return;
		}
		neu = obs_scene_create(obs_data_get_string(e, "szene"));
		s = neu.Get();
	}
	obs_video_info v{};
	obs_get_video_info(&v);
	const char *namen[4] = {"Bar hinten", obs_data_get_string(e, "bildschirm"), obs_data_get_string(e, "avatar"), "Bar vorn"};
	OBSSceneItem t[4];
	bool dazu = false;
	for (int n = 0; n < 4; n++) {
		const bool bar = n == 0 || n == 3;
		if (!*namen[n])
			continue;
		OBSSourceAutoRelease q = bar ? barQuelle(namen[n], n ? "bar-vorn.html" : "bar.html") : OBSSourceAutoRelease(obs_get_source_by_name(namen[n]));
		if (!q) {
			problem += std::string("Die Quelle „") + namen[n] + "“ gibt es in OBS nicht. ";
			continue;
		}
		t[n] = obs_scene_find_source(s, obs_source_get_name(q));
		if (t[n])
			continue;
		t[n] = obs_scene_add(s, q);
		dazu = true;
		if (!t[n]) {
			problem += std::string("„") + namen[n] + "“ ließ sich nicht in die Szene legen. ";
			continue;
		}
		if (bar) {
			obs_transform_info i{};
			obs_sceneitem_get_info2(t[n], &i);
			vec2_set(&i.pos, 0, 0);
			vec2_set(&i.bounds, (float)v.base_width, (float)v.base_height);
			i.alignment = OBS_ALIGN_LEFT | OBS_ALIGN_TOP;
			i.bounds_type = OBS_BOUNDS_STRETCH;
			obs_sceneitem_set_info2(t[n], &i);
			obs_sceneitem_set_locked(t[n], true);
		}
	}
	if (dazu) // von unten nach oben, alles andere bleibt darüber
		for (int n = 0, platz = 0; n < 4; n++)
			if (t[n])
				obs_sceneitem_set_order_position(t[n], platz++);
	if (brav(gestellt) || !gestellt.empty())
		stelle(gestellt);
	sag(LOG_INFO, "Eingerichtet in „%s“. %s", obs_data_get_string(e, "szene"), problem.c_str());
}

// ---------- Was die KI über OBS wissen muss
static void melde()
{
	OBSDataAutoRelease d = obs_data_create();
	OBSDataArrayAutoRelease sz = obs_data_array_create(), qu = obs_data_array_create();
	auto rein = [](void *p, obs_source_t *q) {
		if (obs_source_get_type(q) != OBS_SOURCE_TYPE_INPUT || !(obs_source_get_output_flags(q) & OBS_SOURCE_VIDEO))
			return true;
		OBSDataAutoRelease o = obs_data_create();
		obs_data_set_string(o, "name", obs_source_get_name(q));
		obs_data_set_string(o, "art", obs_source_get_unversioned_id(q));
		obs_data_array_push_back((obs_data_array_t *)p, o);
		return true;
	};
	obs_enum_sources(rein, qu.Get());
	char **namen = obs_frontend_get_scene_names();
	for (char **n = namen; n && *n; n++) {
		OBSDataAutoRelease o = obs_data_create();
		obs_data_set_string(o, "name", *n);
		obs_data_array_push_back(sz, o);
	}
	bfree(namen);
	OBSSourceAutoRelease jetzt = obs_frontend_get_current_scene();
	obs_data_set_bool(d, "offen", true);
	obs_data_set_int(d, "zeit", uhr());
	obs_data_set_string(d, "obs", obs_get_version_string());
	obs_data_set_string(d, "plugin", FASSUNG);
	obs_data_set_string(d, "szene_im_bild", jetzt ? obs_source_get_name(jetzt) : "");
	obs_data_set_bool(d, "avatar_ausgemessen", figurDa == 1);
	obs_data_set_bool(d, "live", obs_frontend_streaming_active());
	obs_data_set_string(d, "gestellt", gestellt.c_str());
	if (!problem.empty())
		obs_data_set_string(d, "problem", problem.c_str());
	obs_data_set_array(d, "szenen", sz);
	obs_data_set_array(d, "quellen", qu);
	schreibe(d, "obs.json");
}
static void bild() // nur „Bar hinten“, nie der Bildschirm oder der Avatar
{
	OBSSourceAutoRelease q = barQuelle("Bar hinten", "bar.html");
	const uint32_t b = 1280, h = 720;
	std::string roh;
	obs_enter_graphics();
	gs_texrender_t *r = gs_texrender_create(GS_BGRA, GS_ZS_NONE);
	gs_stagesurf_t *s = gs_stagesurface_create(b, h, GS_BGRA);
	if (q && gs_texrender_begin(r, b, h)) {
		vec4 leer;
		vec4_zero(&leer);
		gs_clear(GS_CLEAR_COLOR, &leer, 0, 0);
		gs_ortho(0, 1920, 0, 1080, -100, 100);
		gs_blend_state_push();
		gs_blend_function(GS_BLEND_ONE, GS_BLEND_ZERO);
		obs_source_video_render(q);
		gs_blend_state_pop();
		gs_texrender_end(r);
		gs_stage_texture(s, gs_texrender_get_texture(r));
		uint8_t *d;
		uint32_t zeile;
		if (gs_stagesurface_map(s, &d, &zeile)) {
			roh.append((const char *)&b, 4).append((const char *)&h, 4);
			for (uint32_t y = 0; y < h; y++)
				roh.append((const char *)d + (size_t)y * zeile, (size_t)b * 4);
			gs_stagesurface_unmap(s);
		}
	}
	gs_stagesurface_destroy(s);
	gs_texrender_destroy(r);
	obs_leave_graphics();
	const std::string neu = pfad("bild.plugin");
	if (FILE *f = os_fopen(neu.c_str(), "wb")) {
		fwrite(roh.data(), 1, roh.size(), f);
		fclose(f);
		os_rename(neu.c_str(), pfad("bild.roh").c_str());
	}
}

// ---------- Beim Spielen kommt die nächste Bar dran, dann sieht niemand den Umbau
static void naechste()
{
	OBSDataAutoRelease e = lies("einrichtung.json"), a = lies("an.json");
	if (!e || !a)
		return;
	std::vector<std::string> l;
	OBSDataArrayAutoRelease nur = obs_data_get_array(e, "automatik");
	if (const size_t n = obs_data_array_count(nur)) {
		for (size_t i = 0; i < n; i++) {
			OBSDataAutoRelease o = obs_data_array_item(nur, i);
			l.push_back(obs_data_get_string(o, "bar"));
		}
	} else if (os_dir_t *o = os_opendir(pfad("bars").c_str())) {
		while (os_dirent *d = os_readdir(o))
			l.push_back(d->d_name);
		os_closedir(o);
	}
	l.erase(std::remove_if(l.begin(), l.end(), [](const std::string &b) { return !brav(b) || !os_file_exists(pfad("bars/" + b + "/bar.html").c_str()); }), l.end());
	std::sort(l.begin(), l.end());
	const std::string jetzt = obs_data_get_string(a, "bar");
	auto n = std::upper_bound(l.begin(), l.end(), jetzt);
	if (n == l.end())
		n = l.begin();
	if (l.empty() || *n == jetzt)
		return;
	obs_data_set_string(a, "bar", n->c_str());
	obs_data_set_int(a, "um", uhr() + 1000);
	obs_data_set_int(a, "nr", obs_data_get_int(a, "nr") + 1);
	schreibe(a, "an.json");
	sag(LOG_INFO, "Beim Spielen: %s", n->c_str());
}

// ---------- Ein Faden schaut in den Ordner, gearbeitet wird im Bedienfaden von OBS
template<class F> static void imBedienfaden(F f)
{
	obs_queue_task(
		OBS_TASK_UI,
		[](void *p) {
			F *f = (F *)p;
			if (!aus && !ruht)
				(*f)();
			delete f;
		},
		new F(std::move(f)), false);
}
static void schaue()
{
	os_set_thread_name("Bar-Wechsler");
	long long einNr = 0, um = 0, puls = 0, bildUm = 0;
	std::string ziel;
	bool offen = false;
	for (int i = 0; !aus; i++) {
		os_sleep_ms(50);
		if (ruht)
			continue;
		if (OBSDataAutoRelease a = lies("an.json")) {
			const long long nr = obs_data_get_int(a, "nr");
			const std::string bar = obs_data_get_string(a, "bar");
			if (nr != anNr && brav(bar))
				anNr = nr, ziel = bar, um = std::min(uhr() + 3000, obs_data_get_int(a, "um") + 150), offen = true; // mitten in der Blende der Seite
		}
		if (offen && uhr() >= um) {
			offen = false;
			imBedienfaden([ziel] {
				if (ziel != gestellt)
					merke();
				stelle(ziel);
			});
		}
		if (long long s = spielSeit; s && uhr() - s > 2000 && spielSeit.compare_exchange_strong(s, 0)) // erst, wenn die Blende von OBS vorbei ist
			imBedienfaden(naechste);
		if (i % 5 == 0) {
			if (OBSDataAutoRelease e = lies("einrichtung.json"); e && obs_data_get_int(e, "nr") != einNr) {
				einNr = obs_data_get_int(e, "nr");
				imBedienfaden(richteEin);
				puls = 0;
			}
		}
		if (!bildUm && os_file_exists(pfad("bild.wunsch").c_str())) {
			os_unlink(pfad("bild.wunsch").c_str());
			bildUm = uhr() + 500;
			imBedienfaden([] { // eine Quelle, die gerade niemand sieht, zeichnet sonst nichts Neues
				OBSSourceAutoRelease q = barQuelle("Bar hinten", "bar.html");
				if (q)
					obs_source_inc_showing(q);
			});
		}
		if (bildUm && uhr() >= bildUm) {
			bildUm = 0;
			imBedienfaden([] {
				bild();
				OBSSourceAutoRelease q = barQuelle("Bar hinten", "bar.html");
				if (q)
					obs_source_dec_showing(q);
			});
		}
		if (uhr() - puls > 3000) {
			puls = uhr();
			imBedienfaden([] {
				if (!gestellt.empty())
					merke();
				if (kameraFehlt)
					stelle(gestellt);
				sucheFigur();
				melde();
			});
		}
	}
}
static void ereignis(obs_frontend_event e, void *)
{
	if (e == OBS_FRONTEND_EVENT_FINISHED_LOADING || e == OBS_FRONTEND_EVENT_SCENE_COLLECTION_CHANGED) {
		gestellt.clear();
		gesetzt[0] = gesetzt[1] = {};
		figurDa = -1;
		anNr = -1;
		ruht = false;
	} else if (e == OBS_FRONTEND_EVENT_SCENE_COLLECTION_CHANGING || e == OBS_FRONTEND_EVENT_SCRIPTING_SHUTDOWN) {
		if (!gestellt.empty() && !ruht)
			merke();
		ruht = true;
	} else if (e == OBS_FRONTEND_EVENT_SCENE_CHANGED && !ruht) {
		OBSDataAutoRelease ein = lies("einrichtung.json");
		OBSSourceAutoRelease da = obs_frontend_get_current_scene();
		const char *spiel = ein ? obs_data_get_string(ein, "spielszene") : "";
		spielSeit = *spiel && da && !strcmp(obs_source_get_name(da), spiel) ? uhr() : 0;
	}
}
bool obs_module_load()
{
	char *t = nullptr;
	const wchar_t *w = _wgetenv(L"BARWECHSLER");
	os_wcs_to_utf8_ptr(w ? w : _wgetenv(L"USERPROFILE"), 0, &t);
	ordner = std::string(t ? t : "") + (w ? "" : "/Bar-Wechsler");
	bfree(t);
	std::replace(ordner.begin(), ordner.end(), '\\', '/');
	return true;
}
void obs_module_post_load()
{
	sag(LOG_INFO, "Plugin %s, Ordner %s", FASSUNG, ordner.c_str());
	obs_frontend_add_event_callback(ereignis, nullptr);
	faden = std::thread(schaue);
}
void obs_module_unload()
{
	aus = true;
	if (faden.joinable())
		faden.join();
	obs_frontend_remove_event_callback(ereignis, nullptr);
	os_unlink(pfad("obs.json").c_str()); // OBS ist zu, das soll sofort zu sehen sein
}
