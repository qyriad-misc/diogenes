// The hand-written supplement; see dio_kde_supplement.h and SUPPLEMENT.md.

#include "dio_kde_supplement.h"

#include <KConfig>
#include <KConfigWatcher>
#include <KCoreConfigSkeleton>
#include <KDBusService>
#include <KJob>
#include <KProtocolManager>
#include <KSharedConfig>
#include <QAbstractItemModel>
#include <QAbstractListModel>
#include <QAbstractTableModel>
#include <QAction>
#include <QItemSelection>
#include <QList>
#include <QLoggingCategory>
#include <QMenu>
#include <QString>
#include <QStringList>
#include <QUrl>

// The generated subclass, which every generated function on a model wants.
#include <libqabstractitemmodel.hxx>

#include <cstdlib>
#include <cstring>

// The header restates KDBusService's options so that Rust can name them;
// these fail the build the day KDE renumbers one.
static_assert(int(KDBusService::Unique) == DIO_KDE_DBUS_SERVICE_UNIQUE);
static_assert(int(KDBusService::Multiple) == DIO_KDE_DBUS_SERVICE_MULTIPLE);
static_assert(int(KDBusService::NoExitOnFailure) == DIO_KDE_DBUS_SERVICE_NO_EXIT_ON_FAILURE);
static_assert(int(KDBusService::Replace) == DIO_KDE_DBUS_SERVICE_REPLACE);

namespace {

libqt_string returned(const QString& text) {
	const QByteArray utf8 = text.toUtf8();
	char* copy = static_cast<char*>(std::malloc(size_t(utf8.size()) + 1));
	std::memcpy(copy, utf8.constData(), size_t(utf8.size()) + 1);
	return libqt_string{size_t(utf8.size()), copy};
}

QString read(libqt_string text) {
	return QString::fromUtf8(text.data, qsizetype(text.len));
}

/// Views into `utf8`, which must outlive them.
QList<libqt_string> borrowed(const QList<QByteArray>& utf8) {
	QList<libqt_string> views;
	for (const QByteArray& text : utf8) {
		views.append(libqt_string{size_t(text.size()), text.constData()});
	}
	return views;
}

/// What `QAbstractTableModel::parent` says, on the class the generated ABI is written for.
class FlatItemModel final : public VirtualQAbstractItemModel {
public:
	QModelIndex parent(const QModelIndex&) const override { return QModelIndex(); }
};

} // namespace

KDBusService* dio_kde_dbus_service_new(int options, QObject* parent) {
	return new KDBusService(KDBusService::StartupOptions(options), parent);
}

bool dio_kde_dbus_service_is_registered(const KDBusService* self) {
	return self->isRegistered();
}

libqt_string dio_kde_dbus_service_service_name(const KDBusService* self) {
	return returned(self->serviceName());
}

libqt_string dio_kde_dbus_service_error_message(const KDBusService* self) {
	return returned(self->errorMessage());
}

void dio_kde_dbus_service_connect_activate_requested(KDBusService* self, void* user, DioKdeActivateRequested slot) {
	QObject::connect(self, &KDBusService::activateRequested, self, [user, slot](const QStringList& arguments, const QString& workingDirectory) {
		QList<QByteArray> utf8;
		for (const QString& argument : arguments) {
			utf8.append(argument.toUtf8());
		}
		const QByteArray directory = workingDirectory.toUtf8();
		slot(user, borrowed(utf8).constData(), size_t(utf8.size()), libqt_string{size_t(directory.size()), directory.constData()});
	});
}

void dio_kde_dbus_service_connect_open_requested(KDBusService* self, void* user, DioKdeOpenRequested slot) {
	QObject::connect(self, &KDBusService::openRequested, self, [user, slot](const QList<QUrl>& urls) {
		QList<QByteArray> utf8;
		for (const QUrl& url : urls) {
			utf8.append(url.toEncoded());
		}
		slot(user, borrowed(utf8).constData(), size_t(utf8.size()));
	});
}

void dio_kde_item_selection_ranges(const QItemSelection* self, void* user, DioKdeSelectionRangeSink sink) {
	for (const QItemSelectionRange& range : *self) {
		sink(user, range.parent().internalId(), range.top(), range.bottom());
	}
}

void dio_kde_action_set_menu(QAction* self, QMenu* menu) {
	self->setMenu(menu);
}

QAbstractItemModel* dio_kde_flat_item_model_new() {
	return new FlatItemModel();
}

void dio_kde_job_describe(KJob* self, libqt_string title, libqt_string label1, libqt_string value1, libqt_string label2, libqt_string value2) {
	Q_EMIT self->description(self, read(title), {read(label1), read(value1)}, {read(label2), read(value2)});
}

libqt_string dio_kde_archive_scheme(libqt_string mime_type) {
	return returned(KProtocolManager::protocolForArchiveMimetype(read(mime_type)));
}

struct DioKdeWatchedConfig {
	KSharedConfig::Ptr config;
	KConfigWatcher::Ptr watcher;
};

DioKdeWatchedConfig* dio_kde_watched_config_new(void* user, DioKdeConfigChanged changed) {
	const KSharedConfig::Ptr config = KSharedConfig::openConfig();
	auto* self = new DioKdeWatchedConfig{config, KConfigWatcher::create(config)};
	QObject::connect(self->watcher.data(), &KConfigWatcher::configChanged, self->watcher.data(), [user, changed] { changed(user); });
	return self;
}

KConfig* dio_kde_watched_config_config(const DioKdeWatchedConfig* self) {
	return self->config.data();
}

void dio_kde_watched_config_delete(DioKdeWatchedConfig* self) {
	delete self;
}

KCoreConfigSkeleton* dio_kde_config_skeleton_in_memory(QObject* parent) {
	return new KCoreConfigSkeleton(KSharedConfig::openConfig(QString(), KConfig::SimpleConfig), parent);
}

QLoggingCategory* dio_kde_log_category_new(const char* name) {
	return new QLoggingCategory(name, QtInfoMsg);
}
