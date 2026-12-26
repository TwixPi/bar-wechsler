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
	OBSSourceAutoRelease q = sucheSeite(hoch ? "hoch.html" : "bar.html"), v = sucheSeite(hoch ? "hoch-vorn.html" : "bar-vorn.html"); // der Tresen vor dem Avatar gehört dazu
	if (!q)
		return; // nicht eingerichtet oder eine andere Szenensammlung ist offen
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
	if (!e)
		return;
	const bool hoch = !text(e, "hochkant").empty();
	const std::string soll = bar + (hoch ? "+hoch" : "");
	if (text(alt, "bar") == soll && gibt("notbild.bmp"))
		return;
	for (int a : {QUER, HOCH}) {
		if (a && !hoch)
			continue;
		OBSSourceAutoRelease q = sucheSeite(a ? "hoch.html" : "bar.html"), v = sucheSeite(a ? "hoch-vorn.html" : "bar-vorn.html");
		if (!q)
			return;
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

// ---------- Eine vorhandene Szene als Bar. Oft steckt jedes bewegte Kleinteil in einer eigenen Szene, darum geht die Suche in die Tiefe.
// GIFs und Videos kommen bewegt mit: Sie bleiben aus dem Bild heraus und liegen in der Bar als eigene Datei an derselben Stelle
struct Kasten {
	float x1, y1, x2, y2;
	bool trifft(const Kasten &k) const { return x1 < k.x2 && k.x1 < x2 && y1 < k.y2 && k.y1 < y2; }
};
struct Regung { // etwas, das sich bewegt oder bewegen könnte
	std::string name, art, datei;
	matrix4 m;
	float b, h;
	obs_sceneitem_crop c;
	Kasten k;
	bool selbst; // GIF oder Video, das die Bar selbst abspielen kann
};
struct Inhalt {
	std::vector<Regung> regt;
	std::vector<Kasten> flaechen;
	int64_t groesse = 0;
	bool nurSelbst = true;
};
struct Ebene {
	OBSSceneAutoRelease szene; // eine Kopie, die niemand sieht
	bool vorn = false;
	std::vector<size_t> bild; // was auf dem Standbild ist
	std::vector<Regung> regt; // was darüber läuft
};
static struct {
	std::vector<Ebene> ebenen;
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
static obs_scene_t *innen(obs_source_t *q)
{
	obs_scene_t *s = obs_scene_from_source(q);
	return s ? s : obs_group_from_source(q);
}
static Kasten kasten(const matrix4 &m, float b, float h, const obs_sceneitem_crop &c)
{
	Kasten k{1e9f, 1e9f, -1e9f, -1e9f};
	for (int i = 0; i < 4; i++) {
		vec3 e;
		vec3_set(&e, i & 1 ? b - c.right : (float)c.left, i >> 1 ? h - c.bottom : (float)c.top, 0);
		vec3_transform(&e, &e, &m);
		k = {std::min(k.x1, e.x), std::min(k.y1, e.y), std::max(k.x2, e.x), std::max(k.y2, e.y)};
	}
	return k;
}
static matrix4 lageIn(obs_sceneitem_t *t, const matrix4 &aussen) // von den Punkten der Quelle auf die Leinwand
{
	matrix4 m, e;
	obs_sceneitem_crop c;
	obs_sceneitem_get_crop(t, &c);
	obs_sceneitem_get_draw_transform(t, &m);
	matrix4_identity(&e);
	matrix4_translate3f(&e, &e, (float)-c.left, (float)-c.top, 0);
	matrix4_mul(&m, &e, &m);
	matrix4_mul(&m, &m, &aussen);
	return m;
}
template<class F> static void jedes(obs_scene_t *s, F f)
{
	obs_scene_enum_items(
		s,
		[](obs_scene_t *, obs_sceneitem_t *t, void *p) {
			(*(F *)p)(t);
			return true;
		},
		&f);
}
static bool schlicht(obs_sceneitem_t *t) // ohne Filter und Mischungen: So sieht es im Browser genauso aus
{
	bool filter = false;
	obs_source_enum_filters(obs_sceneitem_get_source(t), [](obs_source_t *, obs_source_t *f, void *p) { *(bool *)p |= obs_source_enabled(f); }, &filter);
	obs_transform_info i{};
	obs_sceneitem_get_info2(t, &i);
	return !filter && !i.crop_to_bounds && obs_sceneitem_get_blending_mode(t) == OBS_BLEND_NORMAL;
}
static void schau(obs_sceneitem_t *t, const matrix4 &aussen, Inhalt &o, int tiefe = 0)
{
	obs_source_t *q = obs_sceneitem_get_source(t);
	if (!obs_sceneitem_visible(t) || !(obs_source_get_output_flags(q) & OBS_SOURCE_VIDEO))
		return;
	const matrix4 m = lageIn(t, aussen);
	obs_sceneitem_crop c;
	obs_sceneitem_get_crop(t, &c);
	const bool rein = schlicht(t);
	if (obs_scene_t *s = innen(q)) {
		if (!rein || c.left || c.top || c.right || c.bottom)
			o.nurSelbst = false;
		if (tiefe < 8)
			jedes(s, [&](obs_sceneitem_t *x) { schau(x, m, o, tiefe + 1); });
		return;
	}
	const float b = (float)obs_source_get_width(q), h = (float)obs_source_get_height(q);
	const Kasten k = kasten(m, b, h, c);
	if (b > 0 && h > 0)
		o.flaechen.push_back(k);
	OBSDataAutoRelease e = obs_source_get_settings(q);
	const std::string art = obs_source_get_unversioned_id(q);
	std::string datei = text(e, "file").empty() ? text(e, "local_file") : text(e, "file"), endung = datei.substr(std::min(datei.size(), datei.rfind('.') + 1));
	std::transform(endung.begin(), endung.end(), endung.begin(), [](unsigned char z) { return (char)tolower(z); });
	const bool gif = art == "image_source" && endung == "gif", film = art == "ffmpeg_source" && obs_data_get_bool(e, "is_local_file") && obs_data_get_bool(e, "looping") && (endung == "webm" || endung == "mp4");
	if (!gif && (art == "image_source" || art == "color_source" || art.rfind("text_", 0) == 0)) {
		o.nurSelbst = false;
		return;
	}
	const int64_t gross = gif || film ? os_get_file_size(datei.c_str()) : 0;
	const bool selbst = rein && gross > 0 && gross <= 12 << 20 && b > 0 && h > 0;
	o.groesse += gross;
	o.nurSelbst &= selbst;
	if (art == "browser_source" && !obs_data_get_bool(e, "is_local_file"))
		datei.clear();
	o.regt.push_back({obs_source_get_name(q), art, datei, m, b, h, c, k, selbst});
}
static bool steckt(obs_scene_t *s, const std::string &name, int tiefe = 0)
{
	bool ja = false;
	if (s && tiefe < 8)
		jedes(s, [&](obs_sceneitem_t *t) {
			obs_source_t *q = obs_sceneitem_get_source(t);
			ja = ja || name == obs_source_get_name(q) || steckt(innen(q), name, tiefe + 1);
		});
	return ja;
}
static bool sucheIn(obs_scene_t *s, const std::string &name, const matrix4 &aussen, Kasten &k, int tiefe = 0) // wo auf der Leinwand liegt sie?
{
	bool ja = false;
	if (s && tiefe < 8)
		jedes(s, [&](obs_sceneitem_t *t) {
			if (ja)
				return;
			obs_source_t *q = obs_sceneitem_get_source(t);
			const matrix4 m = lageIn(t, aussen);
			if (name == obs_source_get_name(q)) {
				obs_sceneitem_crop c;
				obs_sceneitem_get_crop(t, &c);
				k = kasten(m, (float)obs_source_get_width(q), (float)obs_source_get_height(q), c);
				ja = true;
			} else
				ja = sucheIn(innen(q), name, m, k, tiefe + 1);
		});
	return ja;
}
static void fertig(const char *fehler)
{
	if (fehler)
		obs_data_set_string(im.ergebnis, "fehler", fehler);
	obs_data_set_int(im.ergebnis, "nr", obs_data_get_int(im.auftrag, "nr"));
	schreibe(im.ergebnis, "import.json");
	for (Ebene &x : im.ebenen)
		if (x.szene)
			obs_source_dec_showing(obs_scene_get_source(x.szene));
	im.ebenen.clear();
	im.um = 0;
}
static OBSDataAutoRelease alsKasten(const Kasten &k, float f = 1)
{
	OBSDataAutoRelease d = obs_data_create();
	obs_data_set_double(d, "x", k.x1 * f), obs_data_set_double(d, "y", k.y1 * f), obs_data_set_double(d, "b", (k.x2 - k.x1) * f), obs_data_set_double(d, "h", (k.y2 - k.y1) * f);
	return d;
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
	obs_video_info v{};
	obs_get_video_info(&v);
	float qb, qh;
	hochMass(qb, qh);
	if (!im.hoch)
		qb = (float)v.base_width;
	const float f = (im.hoch ? 1080.f : 1920.f) / qb; // auf die Punkte der Bar

	// Wer ist Avatar, Bildschirm, Alert? Auch, wenn er hier in einer anderen Szene steckt, oder nur sein Inhalt direkt daliegt
	std::vector<std::pair<std::string, std::string>> rollen; // Rolle, Name
	for (const char *k : {"avatar", "bildschirm"})
		if (!text(auftrag, k).empty())
			rollen.push_back({k, text(auftrag, k)});
	OBSDataArrayAutoRelease al = obs_data_get_array(auftrag, "alerts");
	for (size_t i = 0; i < obs_data_array_count(al); i++) {
		OBSDataAutoRelease o = obs_data_array_item(al, i);
		rollen.push_back({"alerts:" + text(o, "name"), text(o, "name")});
	}
	struct Posten {
		std::string name;
		bool da; // kommt mit
		Inhalt in;
	};
	std::vector<Posten> l; // von unten nach oben
	std::vector<Lage> masse; // die Kopie rechnet in der normalen Leinwand, ohne das wäre Hochkant verkleinert
	OBSDataAutoRelease lagen = obs_data_create(), kaesten = obs_data_create();
	OBSDataArrayAutoRelease drinnen = obs_data_array_create(), still = obs_data_array_create();
	std::string ganz; // darin steckt seine ganze Bar
	size_t grenze = SIZE_MAX; // Was über dem Avatar liegt, kommt nach vorn. Ohne Avatar ist alles Hintergrund
	matrix4 null;
	matrix4_identity(&null);
	jedes(s, [&](obs_sceneitem_t *t) {
		obs_source_t *q = obs_sceneitem_get_source(t);
		const std::string n = obs_source_get_name(q);
		masse.push_back(lage(t));
		Posten p{n, obs_sceneitem_visible(t) && !drin(auftrag, "ohne", n), {}};
		int stecken = 0;
		for (const auto &[rolle, name] : rollen) {
			OBSSourceAutoRelease rq = obs_get_source_by_name(name.c_str());
			const bool genau = n == name;
			Kasten k{};
			if (genau) {
				OBSDataAutoRelease o = lageAlsDaten(lage(t));
				obs_data_set_obj(lagen, rolle.c_str(), o);
				matrix4 m;
				obs_sceneitem_get_box_transform(t, &m);
				k = kasten(m, 1, 1, {});
			} else if (steckt(innen(q), name)) { // seine Kameraszene liegt hier, eingerichtet ist die Kamera darin
				sucheIn(innen(q), name, lageIn(t, null), k);
				OBSDataAutoRelease o = obs_data_create();
				obs_data_set_string(o, "name", n.c_str());
				obs_data_array_push_back(drinnen, o);
				stecken += rolle == "avatar" || rolle == "bildschirm";
			} else if (rq && steckt(innen(rq), n)) { // umgekehrt
				obs_sceneitem_crop c;
				obs_sceneitem_get_crop(t, &c);
				k = kasten(lageIn(t, null), (float)obs_source_get_width(q), (float)obs_source_get_height(q), c);
			} else
				continue;
			if (rolle == "avatar" && (genau || (p.da && grenze == SIZE_MAX)))
				grenze = l.size();
			if (genau || (p.da && !obs_data_has_user_value(kaesten, rolle.c_str())))
				obs_data_set_obj(kaesten, rolle.c_str(), alsKasten(k));
			p.da = false;
		}
		if (stecken > 1 && obs_sceneitem_visible(t))
			ganz = n;
		if (p.da)
			schau(t, null, p.in);
		l.push_back(std::move(p));
	});

	if (!ganz.empty())
		return fertig(("In dieser Szene liegt nur eine andere, „" + ganz + "“, mit Avatar und Bildschirm darin. Importiere diese.").c_str());

	// Aufteilen: Liegt ein stehendes Teil über einem bewegten, beginnt darüber ein neues Bild. So verdeckt alles, was es vorher verdeckt hat
	int64_t gesamt = 0;
	bool vorn = false;
	for (int w = 0; w < 2; w++) {
		im.ebenen.emplace_back().vorn = w == 1;
		int bilder = 1;
		for (size_t i = 0; i < l.size(); i++) {
			const Posten &p = l[i];
			if (!p.da || (w ? grenze == SIZE_MAX || i <= grenze : i >= grenze))
				continue;
			vorn = vorn || w;
			if (!p.in.regt.empty() && p.in.nurSelbst && bilder < 6 && gesamt + p.in.groesse <= 40 << 20) {
				gesamt += p.in.groesse;
				for (const Regung &r : p.in.regt)
					im.ebenen.back().regt.push_back(r);
				continue;
			}
			const auto &unten = im.ebenen.back().regt;
			if (std::any_of(unten.begin(), unten.end(), [&](const Regung &r) { return std::any_of(p.in.flaechen.begin(), p.in.flaechen.end(), [&](const Kasten &k) { return k.trifft(r.k); }); }))
				im.ebenen.emplace_back().vorn = w == 1, bilder++;
			im.ebenen.back().bild.push_back(i);
			for (const Regung &r : p.in.regt) { // steht still. Damit kann eine KI es nachbauen
				OBSDataAutoRelease o = obs_data_create();
				obs_data_set_string(o, "name", r.name.c_str());
				obs_data_set_string(o, "in", p.name.c_str());
				obs_data_set_string(o, "art", r.art.c_str());
				if (!r.datei.empty())
					obs_data_set_string(o, "datei", r.datei.c_str());
				obs_data_set_obj(o, "platz", alsKasten(r.k, f));
				obs_data_set_string(o, "teil", im.hoch ? (w ? "hoch-vorn" : "hoch") : (w ? "vorn" : "bar"));
				obs_data_array_push_back(still, o);
			}
		}
	}
	OBSDataArrayAutoRelease eb = obs_data_array_create();
	for (size_t n = 0; n < im.ebenen.size(); n++) {
		Ebene &x = im.ebenen[n];
		OBSDataAutoRelease d = obs_data_create();
		obs_data_set_bool(d, "vorn", x.vorn);
		if (!x.bild.empty()) {
			x.szene = obs_scene_duplicate(s, "Bar-Import", OBS_SCENE_DUP_PRIVATE_REFS);
			if (!x.szene)
				return fertig("Die Szene ließ sich nicht lesen.");
			size_t i = 0;
			jedes(x.szene, [&](obs_sceneitem_t *t) {
				if (i < masse.size())
					lageSetzen(t, masse[i]);
				obs_sceneitem_set_visible(t, std::find(x.bild.begin(), x.bild.end(), i) != x.bild.end());
				i++;
			});
			obs_source_inc_showing(obs_scene_get_source(x.szene));
			obs_data_set_string(d, "bild", ("import-" + std::to_string(n) + ".roh").c_str());
		}
		OBSDataArrayAutoRelease te = obs_data_array_create();
		for (const Regung &r : x.regt) {
			OBSDataAutoRelease o = obs_data_create();
			obs_data_set_string(o, "datei", r.datei.c_str());
			auto z = [](float x) { // immer mit Punkt, egal welche Sprache Windows hat
				char t[40];
				os_dtostr(std::round(x * 10000) / 10000., t, sizeof t);
				return std::string(t);
			};
			const std::string css = "width:" + z(r.b) + "px;height:" + z(r.h) + "px;transform:matrix(" + z(r.m.x.x * f) + "," + z(r.m.x.y * f) + "," + z(r.m.y.x * f) + "," + z(r.m.y.y * f) + "," + z(r.m.t.x * f) + "," + z(r.m.t.y * f) +
						");clip-path:inset(" + std::to_string(r.c.top) + "px " + std::to_string(r.c.right) + "px " + std::to_string(r.c.bottom) + "px " + std::to_string(r.c.left) + "px)";
			obs_data_set_string(o, "stil", css.c_str());
			obs_data_array_push_back(te, o);
		}
		obs_data_set_array(d, "teile", te);
		obs_data_array_push_back(eb, d);
	}
	obs_data_set_obj(im.ergebnis, "lagen", lagen);
	obs_data_set_obj(im.ergebnis, "kasten", kaesten);
	obs_data_set_array(im.ergebnis, "ebenen", eb);
	obs_data_set_array(im.ergebnis, "still", still);
	obs_data_set_array(im.ergebnis, "enthalten", drinnen);
	obs_data_set_bool(im.ergebnis, "vorn", vorn);
	obs_data_set_double(im.ergebnis, "leinwand", qb);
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
	for (size_t n = 0; n < im.ebenen.size(); n++)
		if (im.ebenen[n].szene)
			ablegen("import-" + std::to_string(n) + ".roh", zeichne(obs_scene_get_source(im.ebenen[n].szene), b, h, qb, qh, true));
	fertig(nullptr);
}
void importAbbrechen() // OBS lädt um oder macht zu: nichts festhalten
{
	if (im.um)
		fertig("Abgebrochen, OBS hat die Szenensammlung gewechselt oder wurde geschlossen. Noch einmal versuchen.");
	im.auftrag = nullptr;
	im.ergebnis = nullptr;
}
