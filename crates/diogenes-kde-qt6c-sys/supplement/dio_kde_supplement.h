// The C ABI of the hand-written supplement (0004 D4): what the pinned
// generated ABI lacks and the application needs, one projected symbol per
// function. SUPPLEMENT.md has a row for each. No function here may decide
// anything, and neither file may hold a string literal.
//
// Conventions are the generated ABI's: strings cross as `libqt_string` (UTF-8
// with a length); one that is returned was malloc'd and is the caller's to
// free; one passed to a callback is borrowed for the length of the call.
#pragma once

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

// The generated ABI's string type; vendored.
#include <qtlibc.h>

#ifdef __cplusplus
class KConfig;
class KCoreConfigSkeleton;
class KDBusService;
class KJob;
class QAbstractItemModel;
class QAction;
class QItemSelection;
class QLoggingCategory;
class QMenu;
class QObject;
extern "C" {
#else
typedef struct KConfig KConfig;
typedef struct KCoreConfigSkeleton KCoreConfigSkeleton;
typedef struct KDBusService KDBusService;
typedef struct KJob KJob;
typedef struct QAbstractItemModel QAbstractItemModel;
typedef struct QAction QAction;
typedef struct QItemSelection QItemSelection;
typedef struct QLoggingCategory QLoggingCategory;
typedef struct QMenu QMenu;
typedef struct QObject QObject;
#endif

// S1: KDBusService.

typedef enum {
	DIO_KDE_DBUS_SERVICE_UNIQUE = 1,
	DIO_KDE_DBUS_SERVICE_MULTIPLE = 2,
	DIO_KDE_DBUS_SERVICE_NO_EXIT_ON_FAILURE = 4,
	DIO_KDE_DBUS_SERVICE_REPLACE = 8
} DioKdeDBusServiceOption;

typedef void (*DioKdeActivateRequested)(void* user, const libqt_string* arguments, size_t argument_count, libqt_string working_directory);
typedef void (*DioKdeOpenRequested)(void* user, const libqt_string* urls, size_t url_count);

KDBusService* dio_kde_dbus_service_new(int options, QObject* parent);
bool dio_kde_dbus_service_is_registered(const KDBusService* self);
libqt_string dio_kde_dbus_service_service_name(const KDBusService* self);
libqt_string dio_kde_dbus_service_error_message(const KDBusService* self);
void dio_kde_dbus_service_connect_activate_requested(KDBusService* self, void* user, DioKdeActivateRequested slot);
void dio_kde_dbus_service_connect_open_requested(KDBusService* self, void* user, DioKdeOpenRequested slot);

// S2: the QItemSelectionRanges of a QItemSelection.

typedef void (*DioKdeSelectionRangeSink)(void* user, uintptr_t parent_internal_id, int top, int bottom);

void dio_kde_item_selection_ranges(const QItemSelection* self, void* user, DioKdeSelectionRangeSink sink);

// S3: the menu of a QAction.

void dio_kde_action_set_menu(QAction* self, QMenu* menu);

// S4: a table's parent(). Shaped, on a measurement (0004 D4): Qt asks for the parent of
// a painted cell once for every selected range.

QAbstractItemModel* dio_kde_flat_item_model_new(void);

// S5: KJob's signal `description`. A second label that is empty means that there is none.

void dio_kde_job_describe(KJob* self, libqt_string title, libqt_string label1, libqt_string value1, libqt_string label2, libqt_string value2);

// S6: the scheme by which KIO goes into an archive of a type. Empty: by none.

libqt_string dio_kde_archive_scheme(libqt_string mime_type);

// S7: the app's own configuration on the thread that asks, with whoever watches it. To be deleted on that thread, by which
// `changed` has run there for the last time.

typedef struct DioKdeWatchedConfig DioKdeWatchedConfig;
typedef void (*DioKdeConfigChanged)(void* user);

DioKdeWatchedConfig* dio_kde_watched_config_new(void* user, DioKdeConfigChanged changed);
KConfig* dio_kde_watched_config_config(const DioKdeWatchedConfig* self);
void dio_kde_watched_config_delete(DioKdeWatchedConfig* self);

// S8: a form's items over a configuration that is in memory and in no file.

KCoreConfigSkeleton* dio_kde_config_skeleton_in_memory(QObject* parent);

// S9: a log whose debug messages are off until somebody asks for them. Qt keeps `name`.

QLoggingCategory* dio_kde_log_category_new(const char* name);

#ifdef __cplusplus
}
#endif
