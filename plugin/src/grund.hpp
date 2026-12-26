// SPDX-License-Identifier: GPL-2.0-or-later
// Was alle Teile brauchen. Alles läuft im Bedienfaden von OBS
#pragma once
#include <obs-module.h>
#include <obs-frontend-api.h>
#include <obs.hpp>
#include <util/dstr.h>
#include <util/platform.h>
#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstring>
#include <filesystem>
#include <map>
#include <string>
#include <vector>
#define sag(art, f, ...) blog(art, "[Bar-Wechsler] " f, ##__VA_ARGS__)

extern std::string ordner; // %USERPROFILE%\Bar-Wechsler
extern bool ruht;          // OBS lädt gerade eine Szenensammlung oder macht zu
extern std::string sammlung; // die offene Szenensammlung

inline long long uhr()
{
	return std::chrono::duration_cast<std::chrono::milliseconds>(std::chrono::system_clock::now().time_since_epoch()).count();
}
inline std::string pfad(const std::string &n) { return ordner + "/" + n; }
inline bool gibt(const std::string &n) { return os_file_exists(pfad(n).c_str()); }
// Im selben Ordner lesen und schreiben auch der Dienst und die Seiten, dazu Virenscanner. Ist eine Datei kurz gesperrt, darf nichts verloren gehen:
// Gelesen wird dann der letzte gute Stand, Geschriebenes wartet hier und wird im Takt nachgeholt. Schreibt inzwischen jemand anders, gilt dessen Stand
inline std::filesystem::file_time_type geaendert(const std::string &n)
{
	std::error_code f;
	return std::filesystem::last_write_time(std::filesystem::u8path(pfad(n)), f);
}
struct Wartet {
	std::string text;
	std::filesystem::file_time_type seit; // so alt war die Datei, als es nicht ging
	long long wieder = 0;
	int mal = 0;
};
inline std::map<std::string, std::string> gelesen;
inline std::map<std::string, Wartet> wartet;
inline OBSDataAutoRelease lies(const std::string &n)
{
	if (auto w = wartet.find(n); w != wartet.end()) {
		if (geaendert(n) == w->second.seit)
			return obs_data_create_from_json(w->second.text.c_str());
		wartet.erase(w);
	}
	OBSDataAutoRelease d;
	bool da = false;
	for (int i = 0; i < 4 && !d && (da = gibt(n)); i++) {
		if (i)
			os_sleep_ms(3);
		d = obs_data_create_from_json_file(pfad(n).c_str());
	}
	if (d)
		gelesen[n] = obs_data_get_json(d);
	else if (!da)
		gelesen.erase(n);
	else if (auto g = gelesen.find(n); g != gelesen.end())
		return obs_data_create_from_json(g->second.c_str());
	return d;
}
inline bool legeAb(const std::string &n, const std::string &t) // erst daneben, dann umbenennen: niemand sieht je eine halbe Datei. false: gesperrt
{
	const std::string neu = pfad(n) + ".plugin";
	if (!os_quick_write_utf8_file(neu.c_str(), t.c_str(), t.size(), false) || os_get_file_size(neu.c_str()) != (int64_t)t.size()) { // Platte voll: lieber die alte Datei behalten als eine leere
		os_unlink(neu.c_str());
		return true;
	}
	for (int i = 0; i < 5; i++) {
		if (!os_rename(neu.c_str(), pfad(n).c_str()))
			return true;
		os_sleep_ms(3);
	}
	return false;
}
inline void holeNach()
{
	for (auto w = wartet.begin(); w != wartet.end();) {
		if (uhr() < w->second.wieder) {
			++w;
			continue;
		}
		if (geaendert(w->first) != w->second.seit || legeAb(w->first, w->second.text)) {
			w = wartet.erase(w);
			continue;
		}
		w->second.wieder = uhr() + (++w->second.mal > 10 ? 2000 : 50); // bleibt sie gesperrt, seltener, sonst wird OBS zäh
		++w;
	}
}
inline void schreibe(obs_data_t *d, const std::string &n)
{
	const std::string t = obs_data_get_json(d);
	wartet.erase(n);
	gelesen[n] = t;
	const auto seit = geaendert(n);
	if (!legeAb(n, t))
		wartet[n] = {t, seit};
}
inline void loesche(const std::string &n)
{
	wartet.erase(n);
	gelesen.erase(n);
	os_unlink(pfad(n).c_str());
}
inline bool brav(const std::string &id) // Kennungen kommen aus einer Datei und werden Teil eines Pfads
{
	return !id.empty() && id.size() <= 40 && id.find_first_not_of("abcdefghijklmnopqrstuvwxyz0123456789-") == std::string::npos;
}
inline std::string text(obs_data_t *d, const char *k) { return d ? obs_data_get_string(d, k) : ""; }

// Eingerichtet ist immer nur eine Szenensammlung. In jeder anderen tut das Plugin nichts
inline OBSDataAutoRelease einrichtung()
{
	OBSDataAutoRelease e = lies("einrichtung.json");
	if (const std::string s = text(e, "sammlung"); !s.empty() && s != sammlung)
		return nullptr;
	return e;
}

// ---------- plaetze.cpp
enum { QUER, HOCH };
struct Teil {
	std::string art, name, schluessel; // art: avatar, bildschirm oder alerts. schluessel: so heißt es in gemerkt.json
};
struct Lage {
	obs_transform_info i{};
	obs_sceneitem_crop c{};
	bool da = false;
	bool gleich(const Lage &a) const;
};
extern std::string gestellt[2];
std::vector<Teil> teile(obs_data_t *e);
OBSScene buehne(int a, obs_data_t *e);
std::vector<std::string> hochSzenen(); // Szenen in anderen Leinwänden, etwa von Aitum Vertical
void hochSzeneAnlegen(const std::string &name);
Lage lage(obs_sceneitem_t *t);
void lageSetzen(obs_sceneitem_t *t, const Lage &l);
OBSDataAutoRelease lageAlsDaten(const Lage &l);
Lage lageAusDaten(obs_data_t *o, Lage l);
void merke(int a);
void stelle(int a, const std::string &bar);
void vergiss();
void figurNeu(); // den Avatar neu ausmessen
void hochMass(float &b, float &h); // Größe der Hochkant-Leinwand
void nachsehen(); // alle 3 s: Avatar ausmessen, auf die Kamera warten
void alertMessen(const std::string &name);
bool figurFertig();
std::string messstand();

// ---------- einrichten.cpp
extern std::string problem;
OBSSourceAutoRelease seitenQuelle(const char *seite);
void richteEin();
bool legeWeiter(); // legt höchstens eine Quelle dazu. false: fertig
void bauAb();
void umbenannt(const std::string &alt, const std::string &neu);
void wiederfinden(); // hat er unsere Szene umbenannt, ohne dass OBS es gemeldet hat?
void hochFolgt(bool bar); // Aitum zeigt in der Bar unsere Hochkant-Szene, sonst wieder seine

// ---------- import.cpp
void bild(bool hoch);
void notbild(const std::string &bar);
void importBeginnen(obs_data_t *auftrag);
void importWeiter();
void importAbbrechen();

// ---------- dienst.cpp
void dienstTakt();
bool dienstDa();

// ---------- dock.cpp
void dockBauen();
void dockAuffrischen();
void dockZeigen();

// ---------- plugin.cpp
std::vector<std::string> alleBars();
void zeigeBar(const std::string &bar);
void zufallsBar();
bool inSaison(const std::string &bar);
bool schalter(const char *k);
std::vector<std::string> ohneZufall();
void ohneZufallSetzen(const std::string &bar, bool ohne);
void schalte(const char *k, bool an);
