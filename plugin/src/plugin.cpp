// SPDX-License-Identifier: GPL-2.0-or-later
// Bar-Wechsler für OBS. Liest den Ordner %USERPROFILE%\Bar-Wechsler, öffnet keinen Port und braucht den Dienst nicht.
//   an.json           welche Bar läuft. Wer wechseln will, schreibt dort
//   einrichtung.json  welche Szenen und Quellen gemeint sind, siehe einrichten.cpp
//   schalter.json     Aufzug und Zufall an oder aus, welche Bars der Zufall auslässt
//   befehl.json       einmalige Befehle: zufall, alert_messen, import
//   obs.json          schreibt das Plugin alle 3 s: Szenen, Quellen, Zustand
// Die Bars zeichnen Browserquellen (bar.html, hoch.html …). Sie wechseln und fallen aufs Backup zurück, ohne dieses Plugin.
#include "grund.hpp"
#include <mutex>
#include <QTimer>
#include <ctime>
#include <random>
OBS_DECLARE_MODULE()
OBS_MODULE_AUTHOR("TwixPi")

std::string ordner;
bool ruht = true;
std::string sammlung;
static QTimer *uhrwerk = nullptr;
static long long anNr = -1, einNr = 0, befehlNr = -1, um = 0, wegSeit = 0, hochUm = 0;
static std::string ziel;
static bool offen = false, warBar = false, amLegen = false;

// ---------- Bars und Schalter
std::vector<std::string> alleBars()
{
	std::vector<std::string> l;
	if (os_dir_t *o = os_opendir(pfad("bars").c_str())) {
		while (os_dirent *d = os_readdir(o))
			if (brav(d->d_name) && gibt(std::string("bars/") + d->d_name + "/bar.html"))
				l.push_back(d->d_name);
		os_closedir(o);
	}
	std::sort(l.begin(), l.end());
	return l;
}
void zeigeBar(const std::string &bar)
{
	OBSDataAutoRelease a = lies("an.json");
	if (!a)
		a = obs_data_create();
	if (!brav(bar) || bar == text(a, "bar"))
		return;
	obs_data_set_string(a, "bar", bar.c_str());
	if (text(a, "backup").empty())
		obs_data_set_string(a, "backup", bar.c_str());
	obs_data_set_int(a, "um", uhr() + (schalter("tor") ? 1800 : 1000)); // auf einem ausgelasteten PC braucht das Tor bis zu 1,6 s, bis es zu ist
	obs_data_set_int(a, "nr", obs_data_get_int(a, "nr") + 1);
	schreibe(a, "an.json");
}
bool schalter(const char *k)
{
	OBSDataAutoRelease d = lies("schalter.json");
	return !d || !obs_data_has_user_value(d, k) || obs_data_get_bool(d, k); // ab Werk an
}
void schalte(const char *k, bool an)
{
	OBSDataAutoRelease d = lies("schalter.json");
	if (!d)
		d = obs_data_create();
	obs_data_set_bool(d, k, an);
	schreibe(d, "schalter.json");
	dockAuffrischen();
}
static std::vector<std::string> namen(obs_data_t *d, const char *k)
{
	std::vector<std::string> l;
	OBSDataArrayAutoRelease a = d ? obs_data_get_array(d, k) : nullptr;
	for (size_t i = 0; i < obs_data_array_count(a); i++) {
		OBSDataAutoRelease o = obs_data_array_item(a, i);
		l.push_back(text(o, "bar"));
	}
	return l;
}
std::vector<std::string> ohneZufall()
{
	OBSDataAutoRelease d = lies("schalter.json");
	return namen(d, "ohne");
}
static OBSDataArrayAutoRelease alsListe(const std::vector<std::string> &l)
{
	OBSDataArrayAutoRelease a = obs_data_array_create();
	for (const std::string &x : l) {
		OBSDataAutoRelease o = obs_data_create();
		obs_data_set_string(o, "bar", x.c_str());
		obs_data_array_push_back(a, o);
	}
	return a;
}
void ohneZufallSetzen(const std::string &bar, bool ohne)
{
	OBSDataAutoRelease d = lies("schalter.json");
	if (!d)
		d = obs_data_create();
	std::vector<std::string> l = namen(d, "ohne");
	l.erase(std::remove(l.begin(), l.end(), bar), l.end());
	if (ohne)
		l.push_back(bar);
	OBSDataArrayAutoRelease a = alsListe(l);
	obs_data_set_array(d, "ohne", a);
	schreibe(d, "schalter.json");
}
// Eine Bar kann in platz.json sagen, wann sie passt: "saison": {"von": "10-15", "bis": "11-02"}. Der Zufall hält sich daran, von Hand geht jede immer
bool inSaison(const std::string &bar)
{
	OBSDataAutoRelease p = lies("bars/" + bar + "/platz.json"), s = p ? obs_data_get_obj(p, "saison") : nullptr;
	const std::string von = text(s, "von"), bis = text(s, "bis");
	if (von.size() != 5 || bis.size() != 5)
		return true;
	const time_t t = time(nullptr);
	tm h = {};
	localtime_s(&h, &t);
	char heute[8];
	strftime(heute, sizeof heute, "%m-%d", &h);
	return von <= bis ? von <= heute && heute <= bis : von <= heute || heute <= bis; // auch über den Jahreswechsel
}
// Wie ein gemischter Stapel: Jede Bar kommt einmal dran, bevor sich eine wiederholt. Der Stapel überlebt auch einen Neustart
void zufallsBar()
{
	OBSDataAutoRelease s = lies("schalter.json"), z = lies("zufall.json"), a = lies("an.json"), kaputt = lies("ausgefallen.json");
	const std::vector<std::string> ohne = namen(s, "ohne");
	const std::string jetzt = a ? text(a, "bar") : ziel;
	auto drin = [](const std::vector<std::string> &l, const std::string &x) { return std::find(l.begin(), l.end(), x) != l.end(); };
	std::vector<std::string> alle = alleBars(), rest;
	alle.erase(std::remove_if(alle.begin(), alle.end(), [&](auto &b) {
				OBSDataAutoRelease k = kaputt ? obs_data_get_obj(kaputt, b.c_str()) : nullptr; // zweimal ausgefallen: weglassen, bis sie neu gebaut ist
				return drin(ohne, b) || !inSaison(b) || (k && obs_data_get_int(k, "mal") > 1);
			}), alle.end());
	for (const std::string &b : namen(z, "rest"))
		if (drin(alle, b) && b != jetzt)
			rest.push_back(b);
	if (rest.empty())
		for (const std::string &b : alle)
			if (b != jetzt)
				rest.push_back(b);
	if (rest.empty())
		return;
	static std::mt19937 wuerfel{std::random_device{}()};
	const size_t n = std::uniform_int_distribution<size_t>(0, rest.size() - 1)(wuerfel);
	const std::string neu = rest[n];
	rest.erase(rest.begin() + n);
	OBSDataAutoRelease d = obs_data_create();
	OBSDataArrayAutoRelease l = alsListe(rest);
	obs_data_set_array(d, "rest", l);
	schreibe(d, "zufall.json");
	zeigeBar(neu);
	sag(LOG_INFO, "Zufall: %s", neu.c_str());
}

// ---------- Was die KI über OBS wissen muss
static void rein(obs_data_t *d, const char *k, const std::vector<std::string> &l)
{
	OBSDataArrayAutoRelease a = obs_data_array_create();
	for (const std::string &x : l) {
		OBSDataAutoRelease o = obs_data_create();
		obs_data_set_string(o, "name", x.c_str());
		obs_data_array_push_back(a, o);
	}
	obs_data_set_array(d, k, a);
}
static bool darinLesen(obs_scene_t *, obs_sceneitem_t *t, void *p) // auch, was in einer Gruppe steckt
{
	((std::vector<std::string> *)p)->push_back(obs_source_get_name(obs_sceneitem_get_source(t)));
	if (obs_sceneitem_is_group(t))
		obs_sceneitem_group_enum_items(t, darinLesen, p);
	return true;
}
static void melde()
{
	OBSDataAutoRelease d = obs_data_create();
	OBSDataArrayAutoRelease qu = obs_data_array_create(), sz = obs_data_array_create();
	obs_enum_sources(
		[](void *p, obs_source_t *q) {
			if (!(obs_source_get_output_flags(q) & OBS_SOURCE_VIDEO))
				return true;
			OBSDataAutoRelease o = obs_data_create(), e = obs_source_get_settings(q);
			obs_data_set_string(o, "name", obs_source_get_name(q));
			obs_data_set_string(o, "art", obs_source_get_unversioned_id(q));
			obs_data_set_int(o, "breite", obs_source_get_width(q));
			obs_data_set_int(o, "hoehe", obs_source_get_height(q));
			if (!strncmp(obs_source_get_unversioned_id(q), "text_", 5)) { // Uhr oder Todeszähler? Das verrät oft nur der Text
				std::string t = obs_data_get_string(e, "text");
				size_t n = std::min<size_t>(t.size(), 60);
				while (n < t.size() && n && ((unsigned char)t[n] & 0xC0) == 0x80)
					n--;
				obs_data_set_string(o, "text", t.substr(0, n).c_str());
			}
			if (!strcmp(obs_source_get_unversioned_id(q), "browser_source")) { // nur der Name der Seite: In Adressen von Alerts steckt der geheime Schlüssel
				std::string u = obs_data_get_string(e, "url");
				const size_t i = u.find("://");
				if (!obs_data_get_bool(e, "is_local_file") && i != std::string::npos)
					obs_data_set_string(o, "seite", u.substr(i + 3, u.find_first_of("/?#", i + 3) - i - 3).c_str());
				obs_data_set_bool(o, "laedt_neu", obs_data_get_bool(e, "shutdown") || obs_data_get_bool(e, "restart_when_active"));
			}
			obs_data_array_push_back((obs_data_array_t *)p, o);
			return true;
		},
		qu.Get());
	obs_frontend_source_list l = {};
	obs_frontend_get_scenes(&l);
	for (size_t i = 0; i < l.sources.num; i++) {
		OBSDataAutoRelease o = obs_data_create();
		obs_data_set_string(o, "name", obs_source_get_name(l.sources.array[i]));
		std::vector<std::string> in;
		obs_scene_enum_items(obs_scene_from_source(l.sources.array[i]), darinLesen, &in);
		rein(o, "darin", in);
		obs_data_array_push_back(sz, o);
	}
	obs_frontend_source_list_free(&l);
	OBSSourceAutoRelease jetzt = obs_frontend_get_current_scene();
	obs_video_info v{};
	obs_get_video_info(&v);
	obs_data_set_bool(d, "offen", true);
	obs_data_set_int(d, "zeit", uhr());
	obs_data_set_string(d, "obs", obs_get_version_string());
	obs_data_set_string(d, "plugin", FASSUNG);
	std::vector<std::string> alle;
	if (char **s = obs_frontend_get_scene_collections()) {
		for (char **x = s; *x; x++)
			alle.push_back(*x);
		bfree(s);
	}
	rein(d, "sammlungen", alle);
	if (char *p = obs_frontend_get_current_profile_path()) { // …/basic/profiles/<name>, die Szenen liegen daneben. Stimmt auch bei einem tragbaren OBS
		std::string s = p;
		bfree(p);
		std::replace(s.begin(), s.end(), '\\', '/');
		if (const size_t i = s.rfind("/profiles/"); i != std::string::npos)
			obs_data_set_string(d, "szenen_ordner", (s.substr(0, i) + "/scenes").c_str());
	}
	obs_data_set_string(d, "sammlung", sammlung.c_str());
	obs_data_set_string(d, "bild", (std::to_string(v.base_width) + "x" + std::to_string(v.base_height)).c_str());
	obs_data_set_string(d, "szene_im_bild", jetzt ? obs_source_get_name(jetzt) : "");
	obs_data_set_bool(d, "live", obs_frontend_streaming_active());
	obs_data_set_bool(d, "aufnahme", obs_frontend_recording_active());
	obs_data_set_bool(d, "virtuelle_kamera", obs_frontend_virtualcam_active());
	obs_data_set_bool(d, "avatar_ausgemessen", figurFertig());
	obs_data_set_bool(d, "dienst", dienstDa());
	obs_data_set_bool(d, "notbild", gibt("notbild.bmp"));
	obs_data_set_string(d, "alert_messen", messstand().c_str());
	obs_data_set_int(d, "eingerichtet_nr", amLegen ? 0 : einNr);
	obs_data_set_string(d, "gestellt", gestellt[QUER].c_str());
	if (!problem.empty())
		obs_data_set_string(d, "problem", problem.c_str());
	obs_data_set_array(d, "szenen", sz);
	obs_data_set_array(d, "quellen", qu);
	OBSDataArrayAutoRelease hoch = obs_data_array_create();
	for (const std::string &n : hochSzenen()) {
		OBSDataAutoRelease o = obs_data_create();
		obs_data_set_string(o, "name", n.c_str());
		obs_data_set_string(o, "hochkant", n.c_str()); // danach sucht buehne()
		std::vector<std::string> in;
		if (OBSScene s = buehne(HOCH, o))
			obs_scene_enum_items(s, darinLesen, &in);
		rein(o, "darin", in);
		obs_data_erase(o, "hochkant");
		obs_data_array_push_back(hoch, o);
	}
	obs_data_set_array(d, "hochkant_szenen", hoch);
	schreibe(d, "obs.json");
}
// ---------- Eine Seite meldet: Diese Bar lädt nicht oder hängt
// Sie sagt es mit console.error, obs-browser schreibt das ins Protokoll von OBS, und dort hören wir mit. Einen anderen Weg vom Browser zum Plugin gibt es nicht
static log_handler_t protokoll = nullptr;
static void *protokollMit = nullptr;
static std::mutex ausfallSchloss;
static std::string ausfall;
static void hoere(int art, const char *f, va_list w, void *)
{
	if (!strncmp(f, "[obs-browser: ", 14)) {
		char z[600];
		va_list k;
		va_copy(k, w);
		vsnprintf(z, sizeof z, f, k);
		va_end(k);
		if (const char *t = strstr(z, "Error: Bar-Ausfall: ")) {
			t += 20;
			std::lock_guard<std::mutex> l(ausfallSchloss);
			ausfall.assign(t, strcspn(t, " "));
		}
	}
	protokoll(art, f, w, protokollMit);
}
static void ausgefallen() // Backup zur laufenden Bar machen, mit allen Plätzen. Fällt eine Bar zweimal aus, lässt der Zufall sie weg
{
	std::string id;
	{
		std::lock_guard<std::mutex> l(ausfallSchloss);
		id.swap(ausfall);
	}
	if (id.empty() || !brav(id))
		return;
	OBSDataAutoRelease a = lies("an.json"), d = lies("ausgefallen.json");
	const std::string b = text(a, "backup");
	if (!a || text(a, "bar") != id || b == id || !brav(b) || !gibt("bars/" + b + "/bar.html"))
		return; // schon gemeldet oder längst gewechselt
	if (!d)
		d = obs_data_create();
	OBSDataAutoRelease alt = obs_data_get_obj(d, id.c_str()), neu = obs_data_create();
	obs_data_set_int(neu, "mal", (alt ? obs_data_get_int(alt, "mal") : 0) + 1);
	obs_data_set_int(neu, "zuletzt", uhr());
	obs_data_set_obj(d, id.c_str(), neu);
	schreibe(d, "ausgefallen.json");
	obs_data_set_string(a, "bar", b.c_str());
	obs_data_set_int(a, "um", uhr() + 300);
	obs_data_set_int(a, "nr", obs_data_get_int(a, "nr") + 1);
	schreibe(a, "an.json");
	sag(LOG_WARNING, "Bar %s ist ausgefallen, jetzt läuft das Backup %s", id.c_str(), b.c_str());
}
// ---------- Nach jedem Wechsel zeichnen die Seiten ein paar Sekunden weiter, auch wenn sie gerade niemand sieht. Sonst steht beim Zurückkommen kurz die alte Bar da
static std::vector<OBSSource> wach;
static long long wachBis = 0;
static void schlafen()
{
	for (const OBSSource &q : wach)
		obs_source_dec_showing(q);
	wach.clear();
	wachBis = 0;
}
static void wecken(long long bis)
{
	schlafen();
	for (const char *n : {"bar.html", "bar-vorn.html", "hoch.html", "hoch-vorn.html"})
		if (OBSSourceAutoRelease q = sucheSeite(n)) {
			obs_source_inc_showing(q);
			wach.emplace_back(q.Get());
		}
	wachBis = bis;
}
// ---------- Der Takt, alle 50 ms
static void takt()
{
	static int n = 0;
	static long long bildUm = 0;
	static bool bildHoch = false;
	n++;
	holeNach();
	ausgefallen();
	if (n % 6 == 0)
		dockAuffrischen();
	if (ruht)
		return;
	if (n % 2 == 0)
		if (OBSDataAutoRelease a = lies("an.json"); a && obs_data_get_int(a, "nr") != anNr) {
			const std::string bar = text(a, "bar");
			if (brav(bar)) {
				anNr = obs_data_get_int(a, "nr"), ziel = bar, um = std::min(uhr() + 3000, (long long)obs_data_get_int(a, "um") + 150), offen = true; // mitten in der Blende der Seite
				wecken(um + 5000);
			}
		}
	if (wachBis && uhr() >= wachBis)
		schlafen();
	if (offen && uhr() >= um && !amLegen) {
		offen = false;
		for (int a : {QUER, HOCH}) {
			if (ziel != gestellt[a])
				merke(a);
			stelle(a, ziel);
		}
	}
	if (hochUm && uhr() >= hochUm && !amLegen) {
		hochUm = 0;
		hochFolgt(warBar);
	}
	if (wegSeit && uhr() - wegSeit > 2000) { // erst, wenn die Blende von OBS vorbei ist
		wegSeit = 0;
		if (schalter("zufall"))
			zufallsBar();
	}
	if (n % 5 == 0)
		if (OBSDataAutoRelease e = einrichtung(); e && obs_data_get_int(e, "nr") != einNr) {
			einNr = obs_data_get_int(e, "nr");
			richteEin();
			amLegen = true;
		}
	if (amLegen && n % 8 == 0 && !legeWeiter()) {
		amLegen = false;
		if (!ziel.empty())
			for (int a : {QUER, HOCH})
				stelle(a, ziel);
		dockZeigen();
		hochUm = uhr();
		melde();
	}
	if (n % 4 == 0)
		if (OBSDataAutoRelease b = lies("befehl.json"); b && obs_data_get_int(b, "nr") != befehlNr) {
			const bool alt = befehlNr < 0 && uhr() - obs_data_get_int(b, "nr") > 5000; // liegt noch von früher da
			befehlNr = obs_data_get_int(b, "nr");
			const std::string tat = alt ? "" : text(b, "tat");
			if (tat == "zufall")
				zufallsBar();
			else if (tat == "alert_messen")
				alertMessen(text(b, "name"));
			else if (tat == "import")
				importBeginnen(b);
		}
	if (!bildUm && n % 2 && gibt("bild.wunsch")) {
		char *w = os_quick_read_utf8_file(pfad("bild.wunsch").c_str());
		bildHoch = w && strstr(w, "hoch");
		bfree(w);
		os_unlink(pfad("bild.wunsch").c_str());
		bildUm = uhr() + 500; // eine Quelle, die gerade niemand sieht, zeichnet sonst nichts Neues
		for (const char *n : {bildHoch ? "hoch.html" : "bar.html", bildHoch ? "hoch-vorn.html" : "bar-vorn.html"})
			if (OBSSourceAutoRelease q = sucheSeite(n))
				obs_source_inc_showing(q);
	}
	if (bildUm && uhr() >= bildUm) {
		bildUm = 0;
		bild(bildHoch);
		for (const char *n : {bildHoch ? "hoch.html" : "bar.html", bildHoch ? "hoch-vorn.html" : "bar-vorn.html"})
			if (OBSSourceAutoRelease q = sucheSeite(n))
				obs_source_dec_showing(q);
	}
	if (n % 6 == 3)
		nachsehen();
	importWeiter();
	if (n % 20 == 0)
		dienstTakt();
	if (n % 40 == 0) { // steht die Backup-Bar schon acht Sekunden, davon das Notbild
		static std::string seit;
		static long long ab = 0;
		OBSDataAutoRelease a = lies("an.json");
		if (const std::string jetzt = text(a, "bar"); jetzt != seit)
			seit = jetzt, ab = uhr();
		else if (!jetzt.empty() && jetzt == text(a, "backup") && jetzt == gestellt[QUER] && uhr() - ab > 8000 && !amLegen)
			notbild(jetzt);
	}
	if (n % 60 == 0) {
		if (!amLegen)
			wiederfinden();
		if (!amLegen)
			for (int a : {QUER, HOCH})
				if (!gestellt[a].empty())
					merke(a);
		melde();
	}
}
static bool zeigtBar(obs_source_t *szene, const std::string &name)
{
	struct Suche {
		const std::string &name;
		bool da;
	} x{name, szene && name == obs_source_get_name(szene)};
	if (szene && !x.da)
		obs_source_enum_active_tree(
			szene, [](obs_source_t *, obs_source_t *q, void *p) { ((Suche *)p)->da |= ((Suche *)p)->name == obs_source_get_name(q); }, &x);
	return x.da;
}
static void barPruefen() // läuft gerade die Bar? Hat er sie verlassen, kommt im Hintergrund eine andere dran. In die Szene, die dann läuft, wird nie etwas gelegt
{
	OBSDataAutoRelease ein = einrichtung();
	OBSSourceAutoRelease da = obs_frontend_get_current_scene();
	const std::string szene = text(ein, "szene");
	const bool bar = !szene.empty() && zeigtBar(da, szene);
	wegSeit = warBar && !bar ? uhr() : 0;
	warBar = bar;
	hochUm = uhr() + 250; // erst, wenn Aitum mit seinen eigenen Verknüpfungen durch ist
}
static void nameNeu(void *, calldata_t *c) // kommt aus jedem Faden, darum erst in den von OBS
{
	auto *n = new std::pair<std::string, std::string>(calldata_string(c, "prev_name"), calldata_string(c, "new_name"));
	obs_queue_task(
		OBS_TASK_UI,
		[](void *p) {
			auto *n = (std::pair<std::string, std::string> *)p;
			if (!ruht)
				umbenannt(n->first, n->second);
			delete n;
		},
		n, false);
}
static void ereignis(obs_frontend_event e, void *)
{
	if (e == OBS_FRONTEND_EVENT_FINISHED_LOADING || e == OBS_FRONTEND_EVENT_SCENE_COLLECTION_CHANGED || e == OBS_FRONTEND_EVENT_SCENE_COLLECTION_RENAMED) {
		char *name = obs_frontend_get_current_scene_collection();
		const std::string alt = sammlung;
		sammlung = name ? name : "";
		bfree(name);
		if (e == OBS_FRONTEND_EVENT_SCENE_COLLECTION_RENAMED) {
			if (OBSDataAutoRelease d = lies("einrichtung.json"); d && !alt.empty() && text(d, "sammlung") == alt) {
				obs_data_set_string(d, "sammlung", sammlung.c_str());
				schreibe(d, "einrichtung.json");
			}
			return;
		}
		vergiss();
		anNr = -1;
		einNr = 0;
		wegSeit = 0;
		warBar = amLegen = false;
		ruht = false;
		barPruefen();
	} else if (e == OBS_FRONTEND_EVENT_SCENE_COLLECTION_CHANGING || e == OBS_FRONTEND_EVENT_SCRIPTING_SHUTDOWN) {
		if (!ruht && !amLegen)
			for (int a : {QUER, HOCH})
				if (!gestellt[a].empty())
					merke(a);
		ruht = true;
		schlafen();
		importAbbrechen();
	} else if (e == OBS_FRONTEND_EVENT_SCENE_CHANGED && !ruht) {
		barPruefen();
	} else if (e == OBS_FRONTEND_EVENT_EXIT && uhrwerk)
		uhrwerk->stop();
}
bool obs_module_load()
{
	char *t = nullptr;
	const wchar_t *w = _wgetenv(L"BARWECHSLER");
	os_wcs_to_utf8_ptr(w ? w : _wgetenv(L"USERPROFILE"), 0, &t);
	ordner = std::string(t ? t : "") + (w ? "" : "/Bar-Wechsler");
	bfree(t);
	std::replace(ordner.begin(), ordner.end(), '\\', '/');
	dockBauen();
	uhrwerk = new QTimer;
	QObject::connect(uhrwerk, &QTimer::timeout, takt);
	uhrwerk->start(50);
	obs_frontend_add_event_callback(ereignis, nullptr);
	signal_handler_connect(obs_get_signal_handler(), "source_rename", nameNeu, nullptr);
	base_get_log_handler(&protokoll, &protokollMit);
	base_set_log_handler(hoere, nullptr);
	sag(LOG_INFO, "Plugin %s, Ordner %s", FASSUNG, ordner.c_str());
	return true;
}
void obs_module_unload()
{
	signal_handler_disconnect(obs_get_signal_handler(), "source_rename", nameNeu, nullptr);
	obs_frontend_remove_event_callback(ereignis, nullptr);
	vergiss();
	holeNach();
	delete uhrwerk;
	log_handler_t h;
	void *mit;
	base_get_log_handler(&h, &mit);
	if (h == hoere) // hat sich noch jemand dahintergehängt, bleibt es. OBS entlädt Plugins nie wirklich
		base_set_log_handler(protokoll, protokollMit);
	loesche("obs.json"); // OBS ist zu, das soll sofort zu sehen sein
}
