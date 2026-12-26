// SPDX-License-Identifier: GPL-2.0-or-later
// Bilder aus OBS: die laufende Bar für die KI, das Notbild, und eine vorhandene Szene als neue Bar.
// Beim Import kommen Avatar, Bildschirm und Alerts nicht mit aufs Bild, nur was davor und dahinter liegt
#include "grund.hpp"
#include <graphics/matrix4.h>

static void ablegen(const std::string &name, const std::string &daten)
{
	const std::string neu = pfad(name) + ".plugin";
	if (FILE *f = os_fopen(neu.c_str(), "wb")) {
		const bool ganz = fwrite(daten.data(), 1, daten.size(), f) == daten.size();
		if (fclose(f) == 0 && ganz) // Platte voll: die alte Datei behalten
			os_rename(neu.c_str(), pfad(name).c_str());
		else
			os_unlink(neu.c_str());
	}
}
// Zeichnet eine Quelle auf b x h Punkte: Breite, Höhe, dann BGRA
static std::string zeichne(obs_source_t *q, uint32_t b, uint32_t h, float qb, float qh, bool mischen, obs_source_t *davor = nullptr)
{
	std::string roh;
	obs_enter_graphics();
	gs_texrender_t *r = gs_texrender_create(GS_BGRA, GS_ZS_NONE);
	gs_stagesurf_t *s = gs_stagesurface_create(b, h, GS_BGRA);
	if (q && gs_texrender_begin(r, b, h)) {
		vec4 leer;
		vec4_zero(&leer);
		gs_clear(GS_CLEAR_COLOR, &leer, 0, 0);
		gs_ortho(0, qb, 0, qh, -100, 100);
		gs_blend_state_push();
		if (mischen)
			gs_blend_function_separate(GS_BLEND_SRCALPHA, GS_BLEND_INVSRCALPHA, GS_BLEND_ONE, GS_BLEND_INVSRCALPHA);
		else
			gs_blend_function(GS_BLEND_ONE, GS_BLEND_ZERO);
		obs_source_video_render(q);
		if (davor) {
			gs_blend_function(GS_BLEND_ONE, GS_BLEND_INVSRCALPHA); // Browserquellen liefern die Farbe schon mit der Deckkraft malgenommen
			obs_source_video_render(davor);
		}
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
	return roh;
}
void bild(bool hoch) // nur die Bar selbst, nie der Bildschirm oder der Avatar
{
	OBSSourceAutoRelease q = seitenQuelle(hoch ? "hoch.html" : "bar.html"), v = seitenQuelle(hoch ? "hoch-vorn.html" : "bar-vorn.html"); // der Tresen vor dem Avatar gehört dazu
	ablegen("bild.roh", hoch ? zeichne(q, 720, 1280, 1080, 1920, false, v) : zeichne(q, 1280, 720, 1920, 1080, false, v));
}

// ---------- Notbild: ein ganz normales Bild unter allem anderen. Es steht auch dann, wenn die Browserquellen von OBS ausfallen
static std::string bmp(const std::string &roh)
{
	const uint32_t b = *(const uint32_t *)roh.data(), h = *(const uint32_t *)(roh.data() + 4), groesse = b * h * 4 + 54;
	std::string k(54, '\0');
	auto z32 = [&](size_t i, uint32_t v) { memcpy(&k[i], &v, 4); };
	k[0] = 'B', k[1] = 'M', k[26] = 1, k[28] = 32;
	z32(2, groesse), z32(10, 54), z32(14, 40), z32(18, b), z32(22, (uint32_t) - (int32_t)h), z32(34, b * h * 4);
	return k + roh.substr(8);
}
void notbild(const std::string &bar) // aufgerufen, wenn die Backup-Bar schon einige Sekunden ruhig zu sehen ist
{
	OBSDataAutoRelease alt = lies("notbild.json"), e = einrichtung();
	const bool hoch = !text(e, "hochkant").empty();
	const std::string soll = bar + (hoch ? "+hoch" : "");
	if (text(alt, "bar") == soll && gibt("notbild.bmp"))
		return;
	for (int a : {QUER, HOCH}) {
		if (a && !hoch)
			continue;
		OBSSourceAutoRelease q = seitenQuelle(a ? "hoch.html" : "bar.html"), v = seitenQuelle(a ? "hoch-vorn.html" : "bar-vorn.html");
		const uint32_t b = a ? 1080 : 1920, h = a ? 1920 : 1080;
		const std::string roh = zeichne(q, b, h, (float)b, (float)h, false, v);
		size_t hell = 0;
		for (size_t i = 8; i + 4 < roh.size(); i += 4004)
			hell += (uint8_t)roh[i] + (uint8_t)roh[i + 1] + (uint8_t)roh[i + 2] > 30;
		static std::string welche;
		static int mal = 0;
		if (welche != soll)
			welche = soll, mal = 0;
		if (hell < 20 && ++mal < 6) // noch schwarz oder leer: später noch einmal. Bleibt es dabei, ist die Bar so dunkel
			return;
		ablegen(a ? "notbild-hoch.bmp" : "notbild.bmp", bmp(roh));
	}
	OBSDataAutoRelease d = obs_data_create();
	obs_data_set_string(d, "bar", soll.c_str());
	schreibe(d, "notbild.json");
	sag(LOG_INFO, "Notbild von %s abgelegt", bar.c_str());
}

// ---------- Eine vorhandene Szene als Bar
static struct {
	OBSSceneAutoRelease hinten, vorn; // Kopien, die niemand sieht
	OBSDataAutoRelease auftrag, ergebnis;
	bool hoch = false;
	long long um = 0;
} im;
static bool drin(obs_data_t *d, const char *k, const std::string &name)
{
	OBSDataArrayAutoRelease a = obs_data_get_array(d, k);
	for (size_t i = 0; i < obs_data_array_count(a); i++) {
		OBSDataAutoRelease o = obs_data_array_item(a, i);
		if (text(o, "name") == name)
			return true;
	}
	return false;
}
static void fertig(const char *fehler)
{
	if (fehler)
		obs_data_set_string(im.ergebnis, "fehler", fehler);
	obs_data_set_int(im.ergebnis, "nr", obs_data_get_int(im.auftrag, "nr"));
	schreibe(im.ergebnis, "import.json");
	for (OBSSceneAutoRelease *s : {&im.hinten, &im.vorn})
		if (*s) {
			obs_source_dec_showing(obs_scene_get_source(*s));
			*s = nullptr;
		}
	im.um = 0;
}
void importBeginnen(obs_data_t *auftrag)
{
	if (im.um)
		return;
	im.auftrag = obs_data_create_from_json(obs_data_get_json(auftrag));
	im.ergebnis = obs_data_create();
	im.hoch = obs_data_get_bool(auftrag, "hoch");
	OBSDataAutoRelease wo = obs_data_create();
	obs_data_set_string(wo, im.hoch ? "hochkant" : "szene", text(auftrag, "szene").c_str());
	OBSScene s = buehne(im.hoch ? HOCH : QUER, wo);
	if (!s)
		return fertig("Diese Szene gibt es nicht.");
	struct Durch {
		std::vector<std::pair<std::string, bool>> l; // von unten nach oben: Name, sichtbar
		std::vector<Lage> masse; // die Kopie rechnet in der normalen Leinwand, ohne das wäre Hochkant verkleinert
		OBSDataAutoRelease lagen = obs_data_create(), kasten = obs_data_create();
		OBSDataArrayAutoRelease quellen = obs_data_array_create();
		obs_data_t *auftrag;
	} d;
	d.auftrag = auftrag;
	obs_scene_enum_items(
		s,
		[](obs_scene_t *, obs_sceneitem_t *t, void *p) {
			Durch &d = *(Durch *)p;
			obs_source_t *q = obs_sceneitem_get_source(t);
			const std::string n = obs_source_get_name(q);
			d.l.push_back({n, obs_sceneitem_visible(t)});
			d.masse.push_back(lage(t));
			std::string rolle = n == text(d.auftrag, "avatar") ? "avatar" : n == text(d.auftrag, "bildschirm") ? "bildschirm" : drin(d.auftrag, "alerts", n) ? "alerts:" + n : "";
			if (!rolle.empty()) {
				OBSDataAutoRelease o = lageAlsDaten(lage(t)), k = obs_data_create();
				obs_data_set_obj(d.lagen, rolle.c_str(), o);
				matrix4 m;
				obs_sceneitem_get_box_transform(t, &m);
				vec3 ecke[4], a, b;
				for (int i = 0; i < 4; i++) {
					vec3_set(&ecke[i], (float)(i & 1), (float)(i >> 1), 0);
					vec3_transform(&ecke[i], &ecke[i], &m);
				}
				a = b = ecke[0];
				for (vec3 &x : ecke)
					vec3_min(&a, &a, &x), vec3_max(&b, &b, &x);
				obs_data_set_double(k, "x", a.x), obs_data_set_double(k, "y", a.y), obs_data_set_double(k, "b", b.x - a.x), obs_data_set_double(k, "h", b.y - a.y);
				obs_data_set_obj(d.kasten, rolle.c_str(), k);
			}
			OBSDataAutoRelease o = obs_data_create(), e = obs_source_get_settings(q); // womit sich eine KI die Bar auch bewegt nachbauen kann
			obs_data_set_string(o, "name", n.c_str());
			obs_data_set_string(o, "art", obs_source_get_unversioned_id(q));
			obs_data_set_bool(o, "sichtbar", obs_sceneitem_visible(t));
			for (const char *f : {"file", "local_file"})
				if (*obs_data_get_string(e, f))
					obs_data_set_string(o, "datei", obs_data_get_string(e, f));
			if (!rolle.empty())
				obs_data_set_string(o, "rolle", rolle.c_str());
			obs_data_array_push_back(d.quellen, o);
			return true;
		},
		&d);
	size_t grenze = d.l.size(); // Was über dem Avatar liegt, kommt nach vorn. Ohne Avatar ist alles Hintergrund
	for (size_t i = 0; i < d.l.size(); i++)
		if (d.l[i].first == text(auftrag, "avatar"))
			grenze = i;
	int vorn = 0;
	for (int w = 0; w < 2; w++) {
		OBSSceneAutoRelease &k = w ? im.vorn : im.hinten;
		k = obs_scene_duplicate(s, w ? "Bar-Import vorn" : "Bar-Import hinten", OBS_SCENE_DUP_PRIVATE_REFS);
		if (!k)
			return fertig("Die Szene ließ sich nicht lesen.");
		struct Weg {
			Durch &d;
			size_t i, grenze;
			int w, &vorn;
		} x{d, 0, grenze, w, vorn};
		obs_scene_enum_items(
			k,
			[](obs_scene_t *, obs_sceneitem_t *t, void *p) {
				Weg &x = *(Weg *)p;
				const std::string n = obs_source_get_name(obs_sceneitem_get_source(t));
				const bool rolle = n == text(x.d.auftrag, "avatar") || n == text(x.d.auftrag, "bildschirm") || drin(x.d.auftrag, "alerts", n) || drin(x.d.auftrag, "ohne", n);
				if (x.i < x.d.masse.size())
					lageSetzen(t, x.d.masse[x.i]);
				const bool hier = x.w ? x.i > x.grenze : x.i < x.grenze;
				if (rolle || !hier)
					obs_sceneitem_set_visible(t, false);
				else if (x.w && obs_sceneitem_visible(t))
					x.vorn++;
				x.i++;
				return true;
			},
			&x);
		obs_source_inc_showing(obs_scene_get_source(k));
	}
	obs_data_set_obj(im.ergebnis, "lagen", d.lagen);
	obs_data_set_obj(im.ergebnis, "kasten", d.kasten);
	obs_data_set_array(im.ergebnis, "quellen", d.quellen);
	obs_data_set_bool(im.ergebnis, "vorn", vorn > 0);
	im.um = uhr() + 3000; // Browserquellen und Videos brauchen einen Moment
}
void importWeiter()
{
	if (!im.um || uhr() < im.um)
		return;
	obs_video_info v{};
	obs_get_video_info(&v);
	float hb, hh;
	hochMass(hb, hh);
	const float qb = im.hoch ? hb : (float)v.base_width, qh = im.hoch ? hh : (float)v.base_height;
	const uint32_t b = im.hoch ? 1080 : 1920, h = im.hoch ? 1920 : 1080;
	ablegen("import-hinten.roh", zeichne(obs_scene_get_source(im.hinten), b, h, qb, qh, true));
	ablegen("import-vorn.roh", zeichne(obs_scene_get_source(im.vorn), b, h, qb, qh, true));
	obs_data_set_double(im.ergebnis, "leinwand", qb);
	fertig(nullptr);
}
void importAbbrechen() // OBS lädt um oder macht zu: nichts festhalten
{
	if (im.um)
		fertig("Abgebrochen, OBS hat die Szenensammlung gewechselt oder wurde geschlossen. Noch einmal versuchen.");
	im.auftrag = nullptr;
	im.ergebnis = nullptr;
}
