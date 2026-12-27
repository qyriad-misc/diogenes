# The hand-written C++ supplement

Every function `dio_kde_supplement.h` exports, the one Qt or KDE symbol it
projects, and why the generated ABI cannot supply it (0004 D4). `cargo xtask
kde-check` fails if a function has no row, a row has no function, either file
holds a string literal, or the two files together pass 300 counted lines
(neither blank nor comment).

| Function | Projects | Why the generated ABI cannot |
|---|---|---|
| `dio_kde_dbus_service_new` | `KDBusService::KDBusService(StartupOptions, QObject*)` | S1. libqt6c has no KDBusAddons at all. |
| `dio_kde_dbus_service_is_registered` | `KDBusService::isRegistered` | S1, as above. |
| `dio_kde_dbus_service_service_name` | `KDBusService::serviceName` | S1, as above. |
| `dio_kde_dbus_service_error_message` | `KDBusService::errorMessage` | S1, as above. |
| `dio_kde_dbus_service_connect_activate_requested` | `KDBusService::activateRequested` | S1, as above. |
| `dio_kde_dbus_service_connect_open_requested` | `KDBusService::openRequested` | S1, as above. URLs cross percent-encoded (`QUrl::toEncoded`). |
| `dio_kde_item_selection_ranges` | iteration of `QItemSelection` as a `QList<QItemSelectionRange>` | S2. The generator does not project an inherited `QList`; its only way to read a selection is one heap `QModelIndex` per cell. |
| `dio_kde_action_set_menu` | `QAction::setMenu<QMenu*>` | S3. It is a function template since Qt 6, because QAction moved to QtGui and QMenu did not; the generator projects no template. |
| `dio_kde_flat_item_model_new` | `QAbstractTableModel::parent`, on a `QAbstractItemModel` | S4, and shaped: the generated ABI can override `parent`, and is too slow for one use. `QItemSelectionRange::contains` asks for the cell's parent for each range, 70 ns each across the ABI. Measured (`docs/research/kde-collections-at-scale.md`): see "The parent of a cell". |
| `dio_kde_job_describe` | the signal `KJob::description` | S5. The generator leaves out this one of KJob's signals, and with it the only way to give a job a title: its two last arguments are `std::pair`s of `QString`s. |
| `dio_kde_archive_scheme` | `KProtocolManager::protocolForArchiveMimetype` | S6. libqt6c has no KProtocolManager. It is how Ark writes a place inside an archive (`kerfuffle/queries.cpp`). |
| `dio_kde_watched_config_new` | `KSharedConfig::openConfig` and `KConfigWatcher::create` | S7. Both return smart pointers (`QExplicitlySharedDataPointer`, `QSharedPointer`), and the generator projects no function that does. A `KConfigWatcher` has no other constructor. |
| `dio_kde_watched_config_config` | the `KConfig` in the first of them | S7, as above. |
| `dio_kde_watched_config_delete` | the end of both | S7, as above. |
| `dio_kde_config_skeleton_in_memory` | `KCoreConfigSkeleton::KCoreConfigSkeleton(KSharedConfig::Ptr, QObject*)` | S8, for the same reason. By a name it always opens a file, and `save()` would write what the form holds into the app's own (0045 section 5). |
| `dio_kde_log_category_new` | `QLoggingCategory::QLoggingCategory(const char*, QtMsgType)` | S9: the generator projects only the constructor without a level, and such a category writes its debug messages unless a rule forbids them (`qloggingcategory.cpp`). A rule of ours would overrule KDebugSettings. |
