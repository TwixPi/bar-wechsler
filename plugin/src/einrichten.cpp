// SPDX-License-Identifier: GPL-2.0-or-later
// Legt die Quellen in die Szenen und nimmt sie auf Wunsch wieder heraus. Was vorher war, steht in vorher.json
#include "grund.hpp"

std::string problem;
static bool legen[2] = {false, false}; // hier fehlt noch etwas
static bool dazu[2] = {false, false};  // in diesem Durchgang kam etwas dazu, am Ende wird sortiert
static const char *WO[2] = {"quer", "hochkant"};

// ---------- Unsere Browserquellen. An der Datei erkannt, so dürfen sie jeden Namen haben
struct Seite {
	const char *datei, *name;
	int b, h;
};
static const Seite SEITEN[] = {{"bar.html", "Bar hinten", 1920, 1080},          {"bar-vorn.html", "Bar vorn", 1920, 1080},        {"hoch.html", "Hochkant hinten", 1080, 1920}, {"hoch-vorn.html", "Hochkant vorn", 1080, 1920},
			       {"chat.html", "Bar Chat", 1920, 1080},           {"tor.html", "Aufzugtor", 1920, 1080},            {"tor-hoch.html", "Aufzugtor hochkant", 1080, 1920}};
OBSSourceAutoRelease sucheSeite(const char *seite) // legt nie etwas an
{
	struct Suche {
		std::string datei;
		obs_source_t *q = nullptr;
	} su{pfad(seite)};
	obs_enum_sources(
		[](void *p, obs_source_t *q) {
			Suche &s = *(Suche *)p;
			if (strcmp(obs_source_get_unversioned_id(q), "browser_source"))
				return true;
			OBSDataAutoRelease d = obs_source_get_settings(q);
			std::string l = obs_data_get_string(d, "local_file");
			std::replace(l.begin(), l.end(), '\\', '/');
			if (!astrcmpi(l.c_str(), s.datei.c_str()))
				s.q = obs_source_get_ref(q);
			return !s.q;
		},
		&su);
	return su.q;
}
static OBSSourceAutoRelease seitenQuelle(const char *seite) // legt an, was fehlt. Nur beim Einrichten, sonst entstünde sie auch in fremden Szenensammlungen
{
	OBSSourceAutoRelease da = sucheSeite(seite);
	if (da)
		return da;
	const Seite *s = nullptr;
	for (const Seite &x : SEITEN)
		if (!strcmp(x.datei, seite))
			s = &x;
	if (!s)
		return nullptr;
	OBSDataAutoRelease d = obs_data_create();
	obs_data_set_bool(d, "is_local_file", true);
	obs_data_set_string(d, "local_file", pfad(seite).c_str());
	obs_data_set_int(d, "width", s->b);
	obs_data_set_int(d, "height", s->h);
	obs_data_set_string(d, "css", "");
	obs_data_set_bool(d, "shutdown", false);
	obs_data_set_bool(d, "restart_when_active", false);
	obs_data_set_bool(d, "reroute_audio", true);
	std::string frei = s->name;
	for (int i = 2;; i++) {
		OBSSourceAutoRelease name = obs_get_source_by_name(frei.c_str());
		if (!name)
			break;
		frei = std::string(s->name) + " " + std::to_string(i);
	}
	OBSSourceAutoRelease q = obs_source_create("browser_source", frei.c_str(), d, nullptr);
	if (q && strcmp(seite, "bar.html")) { // dieselbe Bar läuft bis zu fünfmal: Ton kommt nur aus einer, die anderen stehen auch nicht im Mixer
		obs_source_set_muted(q, true);
		OBSDataAutoRelease p = obs_source_get_private_settings(q);
		obs_data_set_bool(p, "mixer_hidden", true);
	}
	return q;
}

static OBSSourceAutoRelease notbildDa(int a) // an der Datei erkannt: Eine Quelle des Nutzers, die auch Notbild heißt, ist nicht unsere
{
	struct Suche {
		std::string datei;
		obs_source_t *q = nullptr;
	} su{pfad(a ? "notbild-hoch.bmp" : "notbild.bmp")};
	obs_enum_sources(
		[](void *p, obs_source_t *q) {
			Suche &s = *(Suche *)p;
			if (strcmp(obs_source_get_unversioned_id(q), "image_source"))
				return true;
			OBSDataAutoRelease d = obs_source_get_settings(q);
			std::string l = obs_data_get_string(d, "file");
			std::replace(l.begin(), l.end(), '\\', '/');
			if (!astrcmpi(l.c_str(), s.datei.c_str()))
				s.q = obs_source_get_ref(q);
			return !s.q;
		},
		&su);
	return su.q;
}
static std::string freierName(const std::string &name)
{
	std::string frei = name;
	for (int i = 2;; i++) {
		OBSSourceAutoRelease da = obs_get_source_by_name(frei.c_str());
		if (!da)
			return frei;
		frei = name + " " + std::to_string(i);
	}
}
static OBSSourceAutoRelease notbildQuelle(int a)
{
	if (OBSSourceAutoRelease da = notbildDa(a))
		return da;
	OBSDataAutoRelease d = obs_data_create();
	obs_data_set_string(d, "file", pfad(a ? "notbild-hoch.bmp" : "notbild.bmp").c_str());
	return obs_source_create("image_source", freierName(a ? "Notbild hochkant" : "Notbild").c_str(), d, nullptr);
}

// ---------- Was in unsere Szenen gehört, von unten nach oben. Was der Nutzer selbst dazulegt, bleibt darüber
struct Stueck {
	std::string name, seite, art; // eins von name und seite
};
static std::vector<Stueck> stuecke(int a, obs_data_t *e)
{
	std::vector<Stueck> l{{a ? "Notbild hochkant" : "Notbild", "", "notbild"}, {"", a ? "hoch.html" : "bar.html", ""}};
	const std::vector<Teil> t = teile(e);
	for (const Teil &x : t)
		if (x.art != "alerts")
			l.push_back({x.name, "", x.art});
	l.push_back({"", a ? "hoch-vorn.html" : "bar-vorn.html", ""});
	if (!a && !text(e, "chat").empty())
		l.push_back({"", "chat.html", ""});
	for (const Teil &x : t)
		if (x.art == "alerts")
			l.push_back({x.name, "", x.art});
	l.push_back({"", a ? "tor-hoch.html" : "tor.html", ""});
	return l;
}
static OBSDataAutoRelease vorher()
{
	OBSDataAutoRelease v = lies("vorher.json");
	if (!v)
		v = obs_data_create();
	return v;
}
static void merkeVorher(int a, const char *liste, const char *name, obs_data_t *wert)
{
	OBSDataAutoRelease v = vorher(), w = obs_data_get_obj(v, WO[a]);
	if (!w)
		w = obs_data_create();
	OBSDataAutoRelease l = obs_data_get_obj(w, liste);
	if (!l)
		l = obs_data_create();
	if (obs_data_has_user_value(l, name))
		return; // das Erste zählt
	obs_data_set_obj(l, name, wert);
	obs_data_set_obj(w, liste, l);
	obs_data_set_obj(v, WO[a], w);
	schreibe(v, "vorher.json");
}
// Wo liegt die Quelle bisher? So steht ein Alert in der Bar genau dort, wo der Nutzer ihn kennt
static Lage lageAnderswo(int a, const char *name)
{
	Lage l;
	if (a == HOCH) {
		for (const std::string &n : hochSzenen()) {
			OBSDataAutoRelease wo = obs_data_create();
			obs_data_set_string(wo, "hochkant", n.c_str());
			if (OBSScene s = buehne(HOCH, wo); s && !l.da)
				l = lage(obs_scene_find_source(s, name));
		}
		return l;
	}
	obs_frontend_source_list z = {};
	obs_frontend_get_scenes(&z);
	for (size_t i = 0; i < z.sources.num && !l.da; i++)
		if (obs_scene_t *s = obs_scene_from_source(z.sources.array[i]))
			l = lage(obs_scene_find_source(s, name));
	obs_frontend_source_list_free(&z);
	return l;
}
// Alerts dürfen beim Szenenwechsel weder ausgehen noch neu laden, sonst kommen sie doppelt oder gar nicht
static void alertRuhig(obs_source_t *q)
{
	if (strcmp(obs_source_get_unversioned_id(q), "browser_source"))
		return;
	OBSDataAutoRelease d = obs_source_get_settings(q);
	if (!obs_data_get_bool(d, "shutdown") && !obs_data_get_bool(d, "restart_when_active"))
		return;
	OBSDataAutoRelease alt = obs_data_create(), neu = obs_data_create();
	for (const char *k : {"shutdown", "restart_when_active"}) {
		obs_data_set_bool(alt, k, obs_data_get_bool(d, k));
		obs_data_set_bool(neu, k, false);
	}
	merkeVorher(QUER, "alerts", obs_source_get_name(q), alt);
	obs_source_update(q, neu);
}
static bool legeEins(int a, obs_data_t *e) // true: es kam eine Quelle dazu
{
	OBSScene s = buehne(a, e);
	if (!s)
		return false;
	obs_video_info v{};
	obs_get_video_info(&v);
	float hb, hh;
	hochMass(hb, hh);
	for (const Stueck &x : stuecke(a, e)) {
		const bool not_ = x.art == "notbild", unser = not_ || !x.seite.empty();
		OBSSourceAutoRelease q = not_ ? notbildQuelle(a) : unser ? seitenQuelle(x.seite.c_str()) : OBSSourceAutoRelease(obs_get_source_by_name(x.name.c_str()));
		if (!q) {
			if (problem.find(x.name) == std::string::npos)
				problem += "Die Quelle „" + x.name + "“ gibt es in OBS nicht. ";
			continue;
		}
		const char *name = obs_source_get_name(q);
		if (x.art == "alerts")
			alertRuhig(q);
		OBSDataAutoRelease leer = obs_data_create();
		if (obs_scene_find_source(s, name))
			continue;
		const Lage anderswo = x.art == "alerts" ? lageAnderswo(a, name) : Lage();
		OBSSceneItem t = obs_scene_add(s, q);
		if (!t) {
			problem += std::string("„") + name + "“ ließ sich nicht in die Szene legen. ";
			continue;
		}
		merkeVorher(a, "dazu", name, leer);
		if (unser) {
			obs_transform_info i{};
			obs_sceneitem_get_info2(t, &i);
			vec2_set(&i.pos, 0, 0);
			vec2_set(&i.bounds, a ? hb : (float)v.base_width, a ? hh : (float)v.base_height);
			i.alignment = OBS_ALIGN_LEFT | OBS_ALIGN_TOP;
			i.bounds_type = OBS_BOUNDS_STRETCH;
			obs_sceneitem_set_info2(t, &i);
			obs_sceneitem_set_locked(t, true);
		} else if (anderswo.da)
			lageSetzen(t, anderswo);
		else if (x.art == "alerts" && a == HOCH) { // sein Overlay ist breit, die Leinwand schmal: ganz zu sehen, mittig über dem Bildschirm
			obs_transform_info i{};
			obs_sceneitem_get_info2(t, &i);
			vec2_set(&i.pos, 0, 0);
			vec2_set(&i.bounds, hb, hh);
			i.alignment = OBS_ALIGN_LEFT | OBS_ALIGN_TOP;
			i.bounds_alignment = OBS_ALIGN_CENTER;
			i.bounds_type = OBS_BOUNDS_MAX_ONLY;
			obs_sceneitem_set_info2(t, &i);
		}
		return true;
	}
	return false;
}
static void sortiere(int a, obs_data_t *e)
{
	OBSScene s = buehne(a, e);
	int platz = 0;
	for (const Stueck &x : stuecke(a, e)) {
		OBSSourceAutoRelease q = x.art == "notbild" ? notbildDa(a) : x.seite.empty() ? OBSSourceAutoRelease(obs_get_source_by_name(x.name.c_str())) : sucheSeite(x.seite.c_str());
		if (OBSSceneItem t = s && q ? obs_scene_find_source(s, obs_source_get_name(q)) : nullptr)
			obs_sceneitem_set_order_position(t, platz++);
	}
}
static bool unsereSeite(obs_source_t *q)
{
	OBSDataAutoRelease e = obs_source_get_settings(q);
	std::string l = obs_data_get_string(e, "local_file");
	std::replace(l.begin(), l.end(), '\\', '/');
	return !l.empty() && std::any_of(std::begin(SEITEN), std::end(SEITEN), [&](const Seite &x) { return !astrcmpi(l.c_str(), pfad(x.datei).c_str()); });
}
// Eine Szene gehört uns, wenn sie leer ist oder eine unserer Seiten darin liegt. In alles andere legen wir nie etwas
static bool unsere(obs_scene_t *s)
{
	struct Blick {
		bool leer = true, eigen = false;
	} b;
	obs_scene_enum_items(
		s,
		[](obs_scene_t *, obs_sceneitem_t *t, void *p) {
			((Blick *)p)->leer = false;
			((Blick *)p)->eigen |= unsereSeite(obs_sceneitem_get_source(t));
			return true;
		},
		&b);
	return b.leer || b.eigen;
}
static void neueSzene(int a, const std::string &name)
{
	if (a == HOCH)
		hochSzeneAnlegen(name);
	else
		OBSSceneAutoRelease neu = obs_scene_create(name.c_str());
	OBSDataAutoRelease leer = obs_data_create();
	merkeVorher(a, "szenen", name.c_str(), leer);
}
void richteEin()
{
	problem.clear();
	if (!gibt("figur.json"))
		figurNeu(); // neuer Avatar: nicht mit den Maßen des alten stellen
	wiederfinden(); // sonst entstünde nach dem Umbenennen eine zweite
	OBSDataAutoRelease e = einrichtung();
	if (!e)
		return;
	if (obs_data_get_bool(e, "weg"))
		return bauAb();
	bool abgelehnt = false;
	for (int a : {QUER, HOCH}) {
		legen[a] = dazu[a] = false;
		const char *k = a ? "hochkant" : "szene";
		const std::string name = text(e, k);
		if (name.empty())
			continue;
		OBSSourceAutoRelease da = a ? nullptr : obs_get_source_by_name(name.c_str());
		OBSScene s = buehne(a, e);
		if (da && !s) {
			problem += "Es gibt schon eine Quelle mit dem Namen „" + name + "“. Nimm für die Szene einen anderen. ";
			obs_data_set_string(e, k, "");
			abgelehnt = true;
			continue;
		}
		if (!s) {
			neueSzene(a, name);
			s = buehne(a, e);
		}
		if (!s)
			problem += "Für Hochkant fehlt eine zweite Leinwand. Ist Aitum Vertical installiert? ";
		else if (!unsere(s)) {
			obs_data_set_string(e, k, ""); // sonst würden seine Quellen darin bei jedem Wechsel verschoben
			abgelehnt = true;
			problem += "Die Szene „" + name + "“ gehört dem Nutzer und ist nicht leer. Nimm einen neuen Namen, dann wird eine eigene angelegt. ";
		} else {
			legen[a] = true;
			OBSDataArrayAutoRelease alt = obs_data_get_array(e, "nicht_mehr"); // jetzt ist etwas anderes Avatar, Bildschirm oder Alert. Bliebe der alte liegen, käme jeder Alert doppelt
			for (size_t i = 0; i < obs_data_array_count(alt); i++) {
				OBSDataAutoRelease o = obs_data_array_item(alt, i);
				if (OBSSceneItem t = obs_scene_find_source(s, text(o, "name").c_str()))
					obs_sceneitem_remove(t);
			}
		}
	}
	if (abgelehnt)
		schreibe(e, "einrichtung.json");
}
bool legeWeiter() // eine Quelle je Aufruf: In der Leinwand von Aitum blitzen sonst rote Rahmen
{
	OBSDataAutoRelease e = einrichtung();
	for (int a : {QUER, HOCH}) {
		if (!legen[a])
			continue;
		if (e && legeEins(a, e)) {
			dazu[a] = true;
			return true;
		}
		legen[a] = false;
		if (e && dazu[a])
			sortiere(a, e);
	}
	sag(LOG_INFO, "Eingerichtet. %s", problem.c_str());
	return false;
}

// ---------- Aitum: In der Bar läuft unsere Hochkant-Szene, sonst wieder die, die vorher lief
static std::string hochJetzt()
{
	calldata_t c = {};
	calldata_set_int(&c, "width", 0);
	calldata_set_int(&c, "height", 0);
	std::string n;
	if (proc_handler_call(obs_get_proc_handler(), "aitum_vertical_get_scene", &c))
		if (const char *s = calldata_string(&c, "scene"))
			n = s;
	calldata_free(&c);
	return n;
}
static void hochZeige(const std::string &name)
{
	calldata_t c = {};
	calldata_set_int(&c, "width", 0);
	calldata_set_int(&c, "height", 0);
	calldata_set_string(&c, "scene", name.c_str());
	proc_handler_call(obs_get_proc_handler(), "aitum_vertical_switch_scene", &c);
	calldata_free(&c);
}
void hochFolgt(bool bar)
{
	OBSDataAutoRelease e = einrichtung();
	const std::string unser = text(e, "hochkant"), jetzt = unser.empty() ? "" : hochJetzt();
	if (jetzt.empty())
		return;
	bar |= obs_data_get_bool(e, "hochkant_immer") && !obs_data_get_bool(e, "weg");
	if (bar && jetzt != unser) {
		OBSDataAutoRelease d = obs_data_create();
		obs_data_set_string(d, "szene", jetzt.c_str());
		schreibe(d, "hochkant-davor.json");
		hochZeige(unser);
	} else if (!bar && jetzt == unser) { // hat er in Aitum selbst etwas verknüpft, läuft längst das, dann bleibt es dabei
		OBSDataAutoRelease d = lies("hochkant-davor.json");
		if (const std::string n = text(d, "szene"); !n.empty())
			hochZeige(n);
	}
}

// ---------- Der Nutzer benennt in OBS etwas um: überall mitziehen, sonst ginge es dem Bar-Wechsler verloren
void umbenannt(const std::string &alt, const std::string &neu)
{
	OBSDataAutoRelease e = einrichtung();
	if (!e || alt == neu)
		return;
	bool ja = false;
	for (const char *k : {"szene", "hochkant", "avatar", "bildschirm"})
		if (text(e, k) == alt)
			obs_data_set_string(e, k, neu.c_str()), ja = true;
	OBSDataArrayAutoRelease l = obs_data_get_array(e, "alerts");
	for (size_t i = 0; i < obs_data_array_count(l); i++) {
		OBSDataAutoRelease o = obs_data_array_item(l, i);
		if (text(o, "name") == alt)
			obs_data_set_string(o, "name", neu.c_str()), ja = true;
	}
	if (ja)
		schreibe(e, "einrichtung.json");
	auto zieheUm = [&](obs_data_t *l) {
		OBSDataAutoRelease o = l ? obs_data_get_obj(l, alt.c_str()) : nullptr;
		if (!o)
			return false;
		obs_data_set_obj(l, neu.c_str(), o);
		obs_data_erase(l, alt.c_str());
		return true;
	};
	OBSDataAutoRelease v = lies("vorher.json"), aus = lies("ausschnitt.json");
	bool vor = false;
	for (const char *wo : WO)
		if (OBSDataAutoRelease w = v ? obs_data_get_obj(v, wo) : nullptr)
			for (const char *k : {"dazu", "szenen", "alerts"}) {
				OBSDataAutoRelease l = obs_data_get_obj(w, k);
				vor |= zieheUm(l);
			}
	if (vor)
		schreibe(v, "vorher.json");
	if (zieheUm(aus))
		schreibe(aus, "ausschnitt.json");
	if (ja) // wo er seine Alerts in den einzelnen Bars hingeschoben hat
		for (const std::string &b : alleBars())
			for (const char *n : {"gemerkt.json", "hoch-gemerkt.json"}) {
				const std::string datei = "bars/" + b + "/" + n;
				OBSDataAutoRelease g = lies(datei), o = g ? obs_data_get_obj(g, ("alerts:" + alt).c_str()) : nullptr;
				if (!o)
					continue;
				obs_data_set_obj(g, ("alerts:" + neu).c_str(), o);
				obs_data_erase(g, ("alerts:" + alt).c_str());
				schreibe(g, datei);
			}
	if (ja)
		sag(LOG_INFO, "„%s“ heißt jetzt „%s“", alt.c_str(), neu.c_str());
}

// Umbenennungen in der zweiten Leinwand meldet OBS nur dort. Darum: Fehlt unsere Szene, gibt es eine andere mit unserer Seite darin?
void wiederfinden()
{
	for (int a : {QUER, HOCH}) {
		OBSDataAutoRelease e = einrichtung();
		const char *k = a ? "hochkant" : "szene";
		const std::string alt = text(e, k);
		if (alt.empty() || obs_data_get_bool(e, "weg") || buehne(a, e))
			continue;
		// Alle drei Seiten müssen darin liegen. Hat er nur „Bar hinten“ in eine eigene Szene gelegt, ist die nicht unsere
		OBSSourceAutoRelease seite[3] = {sucheSeite(a ? "hoch.html" : "bar.html"), sucheSeite(a ? "hoch-vorn.html" : "bar-vorn.html"), sucheSeite(a ? "tor-hoch.html" : "tor.html")};
		if (!seite[0] || !seite[1] || !seite[2])
			continue;
		std::vector<std::string> namen;
		if (a)
			namen = hochSzenen();
		else {
			obs_frontend_source_list z = {};
			obs_frontend_get_scenes(&z);
			for (size_t i = 0; i < z.sources.num; i++)
				namen.push_back(obs_source_get_name(z.sources.array[i]));
			obs_frontend_source_list_free(&z);
		}
		for (const std::string &n : namen) {
			OBSDataAutoRelease wo = obs_data_create();
			obs_data_set_string(wo, k, n.c_str());
			if (OBSScene s = buehne(a, wo); s && std::all_of(std::begin(seite), std::end(seite), [&](obs_source_t *q) { return obs_scene_find_source(s, obs_source_get_name(q)); })) {
				umbenannt(alt, n);
				break;
			}
		}
	}
}

// ---------- Wieder heraus: unsere Szenen und Quellen weg, seine waren nie verändert
void bauAb()
{
	OBSDataAutoRelease v = vorher(), e = einrichtung();
	hochFolgt(false);
	for (int a : {QUER, HOCH}) {
		OBSDataAutoRelease w = obs_data_get_obj(v, WO[a]);
		if (!w)
			continue;
		OBSDataAutoRelease weg = obs_data_get_obj(w, "dazu"), neu = obs_data_get_obj(w, "szenen"), al = obs_data_get_obj(w, "alerts");
		std::vector<std::string> namen{text(e, a ? "hochkant" : "szene")};
		for (obs_data_item_t *i = obs_data_first(neu); i; obs_data_item_next(&i))
			if (namen[0] != obs_data_item_get_name(i))
				namen.push_back(obs_data_item_get_name(i));
		for (const std::string &name : namen) {
			OBSDataAutoRelease wo = obs_data_create();
			obs_data_set_string(wo, a ? "hochkant" : "szene", name.c_str());
			OBSScene s = name.empty() ? nullptr : buehne(a, wo);
			if (!s || !unsere(s)) // heißt inzwischen etwas von ihm so, bleibt es ganz, wie es ist
				continue;
			for (obs_data_item_t *i = obs_data_first(weg); i; obs_data_item_next(&i))
				if (OBSSceneItem t = obs_scene_find_source(s, obs_data_item_get_name(i)))
					obs_sceneitem_remove(t);
			int rest = 0; // hat er inzwischen selbst etwas hineingelegt, bleibt die Szene
			obs_scene_enum_items(
				s, [](obs_scene_t *, obs_sceneitem_t *, void *p) { return ++*(int *)p > 0; }, &rest);
			if (!rest && neu && obs_data_has_user_value(neu, name.c_str()))
				obs_source_remove(obs_scene_get_source(s));
		}
		for (obs_data_item_t *i = obs_data_first(al); i; obs_data_item_next(&i))
			if (OBSSourceAutoRelease q = obs_get_source_by_name(obs_data_item_get_name(i))) {
				OBSDataAutoRelease o = obs_data_item_get_obj(i);
				obs_source_update(q, o);
			}
	}
	for (const Seite &x : SEITEN)
		if (OBSSourceAutoRelease q = sucheSeite(x.datei))
			obs_source_remove(q);
	for (int a : {QUER, HOCH})
		if (OBSSourceAutoRelease q = notbildDa(a))
			obs_source_remove(q);
	vergiss();
	for (const char *n : {"einrichtung.json", "vorher.json", "figur.json", "ausschnitt.json", "hochkant-davor.json"})
		loesche(n);
	sag(LOG_INFO, "Aus OBS entfernt, alles andere steht wieder wie vorher");
}
