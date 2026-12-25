// SPDX-License-Identifier: GPL-2.0-or-later
// Die zwei Docks in OBS: „Bars“ mit Namen, Zufall und Aufzug, „Kamera“ mit den drei Ansichten
#include "grund.hpp"
#include <QCheckBox>
#include <QDockWidget>
#include <QHBoxLayout>
#include <QListWidget>
#include <QMainWindow>
#include <QMenu>
#include <QMessageBox>
#include <QPushButton>
#include <QVBoxLayout>
#include <QWidgetAction>

static QListWidget *liste = nullptr;
static QPushButton *knopf[3] = {}, *tor = nullptr, *zufall = nullptr, *neues = nullptr;

static QPushButton *neuerKnopf(QBoxLayout *l, const QString &t, bool rastet = false)
{
	auto *k = new QPushButton(t);
	k->setCheckable(rastet);
	k->setMinimumWidth(10);
	k->setMinimumHeight(28);
	l->addWidget(k);
	return k;
}
static void blaettere(int um)
{
	if (const int n = liste->count())
		zeigeBar(liste->item((std::max(0, liste->currentRow()) + um + n) % n)->data(Qt::UserRole).toString().toStdString());
}
// Zahnrad am Zufall: welche Bars drankommen dürfen. Das Feld bleibt beim Anhaken offen
static void auswahl(QWidget *an)
{
	QMenu m(an);
	const std::vector<std::string> ohne = ohneZufall();
	auto *titel = m.addAction(QString::fromUtf8("Diese Bars dürfen beim Zufall drankommen"));
	titel->setEnabled(false);
	for (int i = 0; i < liste->count(); i++) {
		const std::string id = liste->item(i)->data(Qt::UserRole).toString().toStdString();
		auto *h = new QCheckBox(liste->item(i)->text() + (inSaison(id) ? "" : QString::fromUtf8("  (gerade nicht Saison)")), &m);
		h->setStyleSheet("padding:4px 12px");
		h->setChecked(std::find(ohne.begin(), ohne.end(), id) == ohne.end());
		QObject::connect(h, &QCheckBox::toggled, &m, [id](bool ja) { ohneZufallSetzen(id, !ja); });
		auto *a = new QWidgetAction(&m);
		a->setDefaultWidget(h);
		m.addAction(a);
	}
	m.exec(an->mapToGlobal(QPoint(0, an->height())));
}
static void neuesHolen(QWidget *f)
{
	OBSDataAutoRelease u = lies("update.json");
	if (text(u, "stand") != "da" && text(u, "stand") != "fehler")
		return;
	const QString was = QString::fromStdString(text(u, "text")).left(700);
	if (QMessageBox::question(f, "Bar-Wechsler " + QString::fromStdString(text(u, "neu")), was + QString::fromUtf8("\n\nJetzt laden? Eingebaut wird es, wenn du OBS das nächste Mal schließt. Deine Bars und Einstellungen bleiben.")) != QMessageBox::Yes)
		return;
	OBSDataAutoRelease w = obs_data_create();
	obs_data_set_string(w, "neu", text(u, "neu").c_str());
	schreibe(w, "update-wunsch.json");
}
void dockBauen()
{
	const char *orange = "QPushButton:checked{background:#ffaa3c;color:#16171c;font-weight:bold}";
	auto *f = new QWidget;
	auto *v = new QVBoxLayout(f);
	v->setContentsMargins(4, 4, 4, 4);
	liste = new QListWidget;
	v->addWidget(liste);
	auto *h = new QHBoxLayout;
	v->addLayout(h);
	QObject::connect(neuerKnopf(h, QString::fromUtf8("◀")), &QPushButton::clicked, f, [] { blaettere(-1); });
	QObject::connect(neuerKnopf(h, "Zufall jetzt"), &QPushButton::clicked, f, [] { zufallsBar(); });
	QObject::connect(neuerKnopf(h, QString::fromUtf8("▶")), &QPushButton::clicked, f, [] { blaettere(1); });
	tor = neuerKnopf(v, "", true);
	auto *zh = new QHBoxLayout;
	v->addLayout(zh);
	zufall = neuerKnopf(zh, "", true);
	auto *rad = neuerKnopf(zh, QString::fromUtf8("⚙"));
	rad->setFixedWidth(38);
	rad->setStyleSheet("font-family:'Segoe UI Symbol';font-size:15px;padding:0");
	rad->setToolTip(QString::fromUtf8("Welche Bars beim Zufall drankommen dürfen"));
	QObject::connect(rad, &QPushButton::clicked, f, [rad] { auswahl(rad); });
	neues = neuerKnopf(v, "");
	neues->setStyleSheet("background:#2f7d4f;color:white;font-weight:bold");
	neues->hide();
	QObject::connect(neues, &QPushButton::clicked, f, [f] { neuesHolen(f); });
	tor->setToolTip(QString::fromUtf8("Beim Wechsel fahren die Aufzugtore zu"));
	zufall->setToolTip(QString::fromUtf8("Jedes Mal, wenn du die Bar verlässt, kommt im Hintergrund eine andere dran"));
	QObject::connect(tor, &QPushButton::clicked, f, [](bool an) { schalte("tor", an); });
	QObject::connect(zufall, &QPushButton::clicked, f, [](bool an) { schalte("zufall", an); });
	QObject::connect(liste, &QListWidget::itemClicked, f, [](QListWidgetItem *i) { zeigeBar(i->data(Qt::UserRole).toString().toStdString()); });
	f->setStyleSheet(orange);
	obs_frontend_add_dock_by_id("bar-wechsler", "Bars", f);

	auto *kf = new QWidget;
	auto *kv = new QVBoxLayout(kf);
	kv->setContentsMargins(4, 4, 4, 4);
	const char *namen[3] = {"Normal", "Hochkant", "Beides"};
	for (int i = 0; i < 3; i++) {
		knopf[i] = neuerKnopf(kv, namen[i], true);
		QObject::connect(knopf[i], &QPushButton::clicked, kf, [i] {
			zeigeAnsicht(i);
			dockAuffrischen();
		});
	}
	kv->addStretch();
	kf->setStyleSheet(orange);
	obs_frontend_add_dock_by_id("bar-wechsler-kamera", "Kamera", kf);
}
void dockAuffrischen()
{
	static QStringList alt;
	QList<std::pair<QString, QString>> l;
	for (const std::string &id : alleBars()) {
		OBSDataAutoRelease p = lies("bars/" + id + "/platz.json");
		const std::string n = text(p, "name");
		l.append({QString::fromStdString(n.empty() ? id : n), QString::fromStdString(id)});
	}
	std::sort(l.begin(), l.end(), [](auto &a, auto &b) { return a.first.localeAwareCompare(b.first) < 0; });
	QStringList neu;
	for (auto &x : l)
		neu << x.second + "|" + x.first;
	if (neu != alt) {
		alt = neu;
		liste->clear();
		for (auto &x : l)
			(new QListWidgetItem(x.first, liste))->setData(Qt::UserRole, x.second);
	}
	OBSDataAutoRelease a = lies("an.json");
	const QString an = QString::fromStdString(text(a, "bar"));
	for (int i = 0; i < liste->count(); i++)
		if (liste->item(i)->data(Qt::UserRole).toString() == an && liste->currentRow() != i)
			liste->setCurrentRow(i);
	for (auto [k, name, schrift] : {std::tuple{tor, "tor", "Aufzug"}, {zufall, "zufall", "Zufall"}}) {
		const bool ein = schalter(name);
		k->setChecked(ein);
		k->setText(QString("%1: %2").arg(schrift, ein ? "an" : "aus"));
	}
	OBSDataAutoRelease u = lies("update.json");
	const std::string stand = text(u, "stand"), v = text(u, "neu");
	const bool gewuenscht = gibt("update-wunsch.json");
	neues->setVisible(!stand.empty());
	neues->setText(stand == "bereit" ? QString::fromUtf8("Update %1 bereit: OBS neu starten").arg(v.c_str()) : gewuenscht || stand == "laedt" ? QString::fromUtf8("Update %1 wird geladen …").arg(v.c_str()) : stand == "fehler" ? QString::fromUtf8("Update hat nicht geklappt, noch einmal?") : QString::fromUtf8("Update %1 ist da").arg(v.c_str()));
	for (int i = 0; i < 3; i++) {
		knopf[i]->setChecked(i == ansicht());
		knopf[i]->setEnabled(ansicht() >= 0);
	}
}
void dockZeigen() // beim ersten Mal von selbst, danach merkt sich OBS, wo sie liegen. „Kamera“ erst, wenn es sie gibt
{
	for (auto [start, name, an] : {std::tuple<QWidget *, const char *, bool>{knopf[0], "dock-kamera-gezeigt", ansicht() >= 0}, {liste, "dock-gezeigt", true}}) {
		if (!an || gibt(name))
			continue;
		for (QWidget *w = start; w; w = w->parentWidget())
			if (auto *d = qobject_cast<QDockWidget *>(w)) {
				((QMainWindow *)obs_frontend_get_main_window())->addDockWidget(Qt::LeftDockWidgetArea, d);
				d->setFloating(false);
				d->show();
				os_quick_write_utf8_file(pfad(name).c_str(), "1", 1, false);
			}
	}
}
