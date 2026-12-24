// ENVIRONMENT SMOKE TEST, not product code.
//
// A KXmlGuiWindow with KStandardAction entries and a .rc file, over a
// QTreeView showing 100 000 rows from a custom QAbstractItemModel. If this
// renders with Breeze styling, Breeze icons and Noto Sans, and shows up on
// the session bus and in the AT-SPI tree, the KDE half of the dev shell works.
#include "smoke.h"

#include <KAboutData>
#include <KActionCollection>
#include <KCrash>
#include <KDBusService>
#include <KIO/Global>
#include <KLocalizedString>
#include <KStandardAction>
#include <KXmlGuiWindow>
#include <kcoreaddons_version.h>

#include <QAbstractItemModel>
#include <QAction>
#include <QApplication>
#include <QHeaderView>
#include <QIcon>
#include <QStatusBar>
#include <QTreeView>

#include <cstdio>

namespace
{

constexpr int ROW_COUNT = 100'000;

/// Rows are synthesised from their index; the model holds no per-row state.
class SmokeModel : public QAbstractItemModel
{
public:
	using QAbstractItemModel::QAbstractItemModel;

	enum Column { Name, Size, Modified, ColumnCount };

	QModelIndex index(int row, int column, const QModelIndex &parent = {}) const override
	{
		if (parent.isValid() || row < 0 || row >= ROW_COUNT || column < 0 || column >= ColumnCount) {
			return {};
		}
		return createIndex(row, column);
	}

	QModelIndex parent(const QModelIndex &) const override
	{
		return {};
	}

	int rowCount(const QModelIndex &parent = {}) const override
	{
		return parent.isValid() ? 0 : ROW_COUNT;
	}

	int columnCount(const QModelIndex & = {}) const override
	{
		return ColumnCount;
	}

	QVariant headerData(int section, Qt::Orientation orientation, int role) const override
	{
		if (orientation != Qt::Horizontal || role != Qt::DisplayRole) {
			return {};
		}
		switch (section) {
		case Name:
			return i18nc("@title:column", "Name");
		case Size:
			return i18nc("@title:column", "Size");
		case Modified:
			return i18nc("@title:column", "Modified");
		}
		return {};
	}

	QVariant data(const QModelIndex &index, int role) const override
	{
		if (!index.isValid()) {
			return {};
		}
		const int row = index.row();
		const bool isFolder = row % 7 == 0;

		if (role == Qt::DecorationRole && index.column() == Name) {
			return QIcon::fromTheme(isFolder ? QStringLiteral("folder") : QStringLiteral("text-plain"));
		}
		if (role != Qt::DisplayRole) {
			return {};
		}
		switch (index.column()) {
		case Name:
			return isFolder
				? QStringLiteral("folder-%1").arg(row, 6, 10, QLatin1Char('0'))
				: QStringLiteral("file-%1.txt").arg(row, 6, 10, QLatin1Char('0'));
		case Size:
			return isFolder ? QString() : KIO::convertSize(KIO::filesize_t(row) * 1337 + 12);
		case Modified:
			return QStringLiteral("2026-%1-%2")
				.arg(row % 12 + 1, 2, 10, QLatin1Char('0'))
				.arg(row % 28 + 1, 2, 10, QLatin1Char('0'));
		}
		return {};
	}
};

class SmokeWindow : public KXmlGuiWindow
{
public:
	SmokeWindow()
	{
		auto *view = new QTreeView(this);
		view->setModel(new SmokeModel(view));
		view->setRootIsDecorated(false);
		view->setUniformRowHeights(true);
		view->setAlternatingRowColors(true);
		view->setSelectionMode(QAbstractItemView::ExtendedSelection);
		view->header()->setStretchLastSection(false);
		view->header()->setSectionResizeMode(SmokeModel::Name, QHeaderView::Stretch);
		setCentralWidget(view);

		KStandardAction::open(this, &SmokeWindow::report, actionCollection());
		KStandardAction::find(this, &SmokeWindow::report, actionCollection());
		KStandardAction::preferences(this, &SmokeWindow::report, actionCollection());
		KStandardAction::quit(qApp, &QCoreApplication::quit, actionCollection());

		auto *extract = new QAction(QIcon::fromTheme(QStringLiteral("archive-extract")), i18nc("@action", "E&xtract"), this);
		actionCollection()->addAction(QStringLiteral("extract_selection"), extract);
		actionCollection()->setDefaultShortcut(extract, Qt::CTRL | Qt::Key_E);
		connect(extract, &QAction::triggered, this, &SmokeWindow::report);

		statusBar()->showMessage(i18np("%1 row", "%1 rows", ROW_COUNT));

		setupGUI(QSize(760, 560), Default, QStringLiteral("diogenes-smoke-kdeui.rc"));
	}

private:
	void report()
	{
		std::puts("smoke: action triggered");
		std::fflush(stdout);
	}
};

} // namespace

int diogenes_smoke_kde_run(int argc, char **argv)
{
	// A static library's resources are not registered by a static
	// initialiser that the linker is free to drop.
	Q_INIT_RESOURCE(smoke);

	QApplication app(argc, argv);
	KLocalizedString::setApplicationDomain(QByteArrayLiteral("diogenes-smoke-kde"));

	KAboutData about(
		QStringLiteral("diogenes-smoke-kde"),
		i18n("Smoke Test"),
		QStringLiteral("0.0.0"),
		i18n("Environment smoke test for the KDE half of the dev shell"),
		KAboutLicense::Unknown);
	about.setOrganizationDomain(QByteArrayLiteral("example.org"));
	about.setDesktopFileName(QStringLiteral("org.example.diogenes-smoke-kde"));
	KAboutData::setApplicationData(about);
	QApplication::setWindowIcon(QIcon::fromTheme(QStringLiteral("ark")));

	KCrash::initialize();
	KDBusService service(KDBusService::Unique);

	std::printf("smoke: Qt %s, KDE Frameworks %s, style %s, platform %s\n",
		qVersion(),
		KCOREADDONS_VERSION_STRING,
		qPrintable(QApplication::style()->name()),
		qPrintable(QGuiApplication::platformName()));
	std::fflush(stdout);

	auto *window = new SmokeWindow;
	window->show();

	return app.exec();
}
