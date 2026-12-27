// Written by `cargo xtask kde-bindings --write` from
// `supplement/dio_kde_supplement.h`. Do not edit.

use crate::bindings::*;

#[repr(C)]
#[derive(Debug)]
pub struct KDBusService {
    _unused: [u8; 0],
}
pub const DIO_KDE_DBUS_SERVICE_UNIQUE: DioKdeDBusServiceOption = 1;
pub const DIO_KDE_DBUS_SERVICE_MULTIPLE: DioKdeDBusServiceOption = 2;
pub const DIO_KDE_DBUS_SERVICE_NO_EXIT_ON_FAILURE: DioKdeDBusServiceOption = 4;
pub const DIO_KDE_DBUS_SERVICE_REPLACE: DioKdeDBusServiceOption = 8;
pub type DioKdeDBusServiceOption = ::std::os::raw::c_uint;
pub type DioKdeActivateRequested = ::std::option::Option<
    unsafe extern "C" fn(
        user: *mut ::std::os::raw::c_void,
        arguments: *const libqt_string,
        argument_count: usize,
        working_directory: libqt_string,
    ),
>;
pub type DioKdeOpenRequested = ::std::option::Option<
    unsafe extern "C" fn(
        user: *mut ::std::os::raw::c_void,
        urls: *const libqt_string,
        url_count: usize,
    ),
>;
pub type DioKdeSelectionRangeSink = ::std::option::Option<
    unsafe extern "C" fn(
        user: *mut ::std::os::raw::c_void,
        parent_internal_id: usize,
        top: ::std::os::raw::c_int,
        bottom: ::std::os::raw::c_int,
    ),
>;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct DioKdeWatchedConfig {
    _unused: [u8; 0],
}
pub type DioKdeConfigChanged = ::std::option::Option<
    unsafe extern "C" fn(user: *mut ::std::os::raw::c_void),
>;
unsafe extern "C" {
    pub fn dio_kde_dbus_service_new(
        options: ::std::os::raw::c_int,
        parent: *mut QObject,
    ) -> *mut KDBusService;
    pub fn dio_kde_dbus_service_is_registered(self_: *const KDBusService) -> bool;
    pub fn dio_kde_dbus_service_service_name(self_: *const KDBusService) -> libqt_string;
    pub fn dio_kde_dbus_service_error_message(
        self_: *const KDBusService,
    ) -> libqt_string;
    pub fn dio_kde_dbus_service_connect_activate_requested(
        self_: *mut KDBusService,
        user: *mut ::std::os::raw::c_void,
        slot: DioKdeActivateRequested,
    );
    pub fn dio_kde_dbus_service_connect_open_requested(
        self_: *mut KDBusService,
        user: *mut ::std::os::raw::c_void,
        slot: DioKdeOpenRequested,
    );
    pub fn dio_kde_item_selection_ranges(
        self_: *const QItemSelection,
        user: *mut ::std::os::raw::c_void,
        sink: DioKdeSelectionRangeSink,
    );
    pub fn dio_kde_action_set_menu(self_: *mut QAction, menu: *mut QMenu);
    pub fn dio_kde_flat_item_model_new() -> *mut QAbstractItemModel;
    pub fn dio_kde_job_describe(
        self_: *mut KJob,
        title: libqt_string,
        label1: libqt_string,
        value1: libqt_string,
        label2: libqt_string,
        value2: libqt_string,
    );
    pub fn dio_kde_archive_scheme(mime_type: libqt_string) -> libqt_string;
    pub fn dio_kde_watched_config_new(
        user: *mut ::std::os::raw::c_void,
        changed: DioKdeConfigChanged,
    ) -> *mut DioKdeWatchedConfig;
    pub fn dio_kde_watched_config_config(
        self_: *const DioKdeWatchedConfig,
    ) -> *mut KConfig;
    pub fn dio_kde_watched_config_delete(self_: *mut DioKdeWatchedConfig);
    pub fn dio_kde_config_skeleton_in_memory(
        parent: *mut QObject,
    ) -> *mut KCoreConfigSkeleton;
    pub fn dio_kde_log_category_new(
        name: *const ::std::os::raw::c_char,
    ) -> *mut QLoggingCategory;
}
