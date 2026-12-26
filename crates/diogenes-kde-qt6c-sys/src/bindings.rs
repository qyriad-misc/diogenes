// Written by `cargo xtask kde-bindings --write` from the vendored units. Do not edit.
//
// Declarations of the units `wrappers.toml` lists, `core` ones first and `gui`
// ones in a module of their own. Registrations of callbacks are absent: see
// `callback_signatures.rs`.

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct libqt_string {
    pub len: usize,
    pub data: *const ::std::os::raw::c_char,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of libqt_string"][::std::mem::size_of::<libqt_string>() - 16usize];
    ["Alignment of libqt_string"][::std::mem::align_of::<libqt_string>() - 8usize];
    [
        "Offset of field: libqt_string::len",
    ][::std::mem::offset_of!(libqt_string, len) - 0usize];
    [
        "Offset of field: libqt_string::data",
    ][::std::mem::offset_of!(libqt_string, data) - 8usize];
};
#[repr(C)]
#[derive(Copy, Clone)]
pub struct libqt_list {
    pub len: usize,
    pub data: libqt_list__bindgen_ty_1,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union libqt_list__bindgen_ty_1 {
    pub chars: *mut ::std::os::raw::c_char,
    pub doubles: *mut f64,
    pub floats: *mut f32,
    pub ints: *mut ::std::os::raw::c_int,
    pub ptrdiffs: *mut isize,
    pub longlongs: *mut ::std::os::raw::c_longlong,
    pub uint16_ts: *mut u16,
    pub uint32_ts: *mut u32,
    pub uint64_ts: *mut u64,
    pub uintptrs: *mut usize,
    pub unsignedchars: *mut ::std::os::raw::c_uchar,
    pub unsignedints: *mut ::std::os::raw::c_uint,
    pub ptr: *mut ::std::os::raw::c_void,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    [
        "Size of libqt_list__bindgen_ty_1",
    ][::std::mem::size_of::<libqt_list__bindgen_ty_1>() - 8usize];
    [
        "Alignment of libqt_list__bindgen_ty_1",
    ][::std::mem::align_of::<libqt_list__bindgen_ty_1>() - 8usize];
    [
        "Offset of field: libqt_list__bindgen_ty_1::chars",
    ][::std::mem::offset_of!(libqt_list__bindgen_ty_1, chars) - 0usize];
    [
        "Offset of field: libqt_list__bindgen_ty_1::doubles",
    ][::std::mem::offset_of!(libqt_list__bindgen_ty_1, doubles) - 0usize];
    [
        "Offset of field: libqt_list__bindgen_ty_1::floats",
    ][::std::mem::offset_of!(libqt_list__bindgen_ty_1, floats) - 0usize];
    [
        "Offset of field: libqt_list__bindgen_ty_1::ints",
    ][::std::mem::offset_of!(libqt_list__bindgen_ty_1, ints) - 0usize];
    [
        "Offset of field: libqt_list__bindgen_ty_1::ptrdiffs",
    ][::std::mem::offset_of!(libqt_list__bindgen_ty_1, ptrdiffs) - 0usize];
    [
        "Offset of field: libqt_list__bindgen_ty_1::longlongs",
    ][::std::mem::offset_of!(libqt_list__bindgen_ty_1, longlongs) - 0usize];
    [
        "Offset of field: libqt_list__bindgen_ty_1::uint16_ts",
    ][::std::mem::offset_of!(libqt_list__bindgen_ty_1, uint16_ts) - 0usize];
    [
        "Offset of field: libqt_list__bindgen_ty_1::uint32_ts",
    ][::std::mem::offset_of!(libqt_list__bindgen_ty_1, uint32_ts) - 0usize];
    [
        "Offset of field: libqt_list__bindgen_ty_1::uint64_ts",
    ][::std::mem::offset_of!(libqt_list__bindgen_ty_1, uint64_ts) - 0usize];
    [
        "Offset of field: libqt_list__bindgen_ty_1::uintptrs",
    ][::std::mem::offset_of!(libqt_list__bindgen_ty_1, uintptrs) - 0usize];
    [
        "Offset of field: libqt_list__bindgen_ty_1::unsignedchars",
    ][::std::mem::offset_of!(libqt_list__bindgen_ty_1, unsignedchars) - 0usize];
    [
        "Offset of field: libqt_list__bindgen_ty_1::unsignedints",
    ][::std::mem::offset_of!(libqt_list__bindgen_ty_1, unsignedints) - 0usize];
    [
        "Offset of field: libqt_list__bindgen_ty_1::ptr",
    ][::std::mem::offset_of!(libqt_list__bindgen_ty_1, ptr) - 0usize];
};
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of libqt_list"][::std::mem::size_of::<libqt_list>() - 16usize];
    ["Alignment of libqt_list"][::std::mem::align_of::<libqt_list>() - 8usize];
    [
        "Offset of field: libqt_list::len",
    ][::std::mem::offset_of!(libqt_list, len) - 0usize];
    [
        "Offset of field: libqt_list::data",
    ][::std::mem::offset_of!(libqt_list, data) - 8usize];
};
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct libqt_map {
    pub len: usize,
    pub keys: *mut ::std::os::raw::c_void,
    pub values: *mut ::std::os::raw::c_void,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of libqt_map"][::std::mem::size_of::<libqt_map>() - 24usize];
    ["Alignment of libqt_map"][::std::mem::align_of::<libqt_map>() - 8usize];
    ["Offset of field: libqt_map::len"][::std::mem::offset_of!(libqt_map, len) - 0usize];
    [
        "Offset of field: libqt_map::keys",
    ][::std::mem::offset_of!(libqt_map, keys) - 8usize];
    [
        "Offset of field: libqt_map::values",
    ][::std::mem::offset_of!(libqt_map, values) - 16usize];
};
#[repr(C)]
#[derive(Debug)]
pub struct QBindingStorage {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QChildEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QMetaMethod {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QMetaObject {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QMetaObject__Connection {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QObject {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QRegularExpression {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QSignalBlocker {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QThread {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QTimerEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QVariant {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QAbstractEventDispatcher {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QAbstractNativeEventFilter {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QCoreApplication {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QDeadlineTimer {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QPermission {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QTranslator {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QDynamicPropertyChangeEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KConfig {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KConfigBase {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KConfigGroup {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KCoreAddons {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KFormat {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KJob {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KJobTrackerInterface {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KJobUiDelegate {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KLocalizedString {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QAbstractItemModel {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QAbstractListModel {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QAbstractTableModel {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QBitArray {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QCalendar {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QChar {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QDataStream {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QDate {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QDateTime {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QEasingCurve {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QFileInfo {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QIODevice {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QItemSelection {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QItemSelectionModel {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QItemSelectionRange {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QJsonArray {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QJsonDocument {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QJsonObject {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QJsonValue {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QKeyCombination {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QLine {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QLineF {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QLocale {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QMargins {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QMarginsF {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QMetaType {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QMimeData {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QMimeDatabase {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QMimeType {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QModelIndex {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QModelRoleData {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QModelRoleDataSpan {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QPartialOrdering {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QPersistentModelIndex {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QPoint {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QPointF {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QRect {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QRectF {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QSize {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QSizeF {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QTime {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QTimeZone {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QTimer {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QUrl {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QUrlQuery {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QUuid {
    _unused: [u8; 0],
}
pub const QEVENT_TYPE_NONE: QEvent__Type = 0;
pub const QEVENT_TYPE_TIMER: QEvent__Type = 1;
pub const QEVENT_TYPE_MOUSEBUTTONPRESS: QEvent__Type = 2;
pub const QEVENT_TYPE_MOUSEBUTTONRELEASE: QEvent__Type = 3;
pub const QEVENT_TYPE_MOUSEBUTTONDBLCLICK: QEvent__Type = 4;
pub const QEVENT_TYPE_MOUSEMOVE: QEvent__Type = 5;
pub const QEVENT_TYPE_KEYPRESS: QEvent__Type = 6;
pub const QEVENT_TYPE_KEYRELEASE: QEvent__Type = 7;
pub const QEVENT_TYPE_FOCUSIN: QEvent__Type = 8;
pub const QEVENT_TYPE_FOCUSOUT: QEvent__Type = 9;
pub const QEVENT_TYPE_FOCUSABOUTTOCHANGE: QEvent__Type = 23;
pub const QEVENT_TYPE_ENTER: QEvent__Type = 10;
pub const QEVENT_TYPE_LEAVE: QEvent__Type = 11;
pub const QEVENT_TYPE_PAINT: QEvent__Type = 12;
pub const QEVENT_TYPE_MOVE: QEvent__Type = 13;
pub const QEVENT_TYPE_RESIZE: QEvent__Type = 14;
pub const QEVENT_TYPE_CREATE: QEvent__Type = 15;
pub const QEVENT_TYPE_DESTROY: QEvent__Type = 16;
pub const QEVENT_TYPE_SHOW: QEvent__Type = 17;
pub const QEVENT_TYPE_HIDE: QEvent__Type = 18;
pub const QEVENT_TYPE_CLOSE: QEvent__Type = 19;
pub const QEVENT_TYPE_QUIT: QEvent__Type = 20;
pub const QEVENT_TYPE_PARENTCHANGE: QEvent__Type = 21;
pub const QEVENT_TYPE_PARENTABOUTTOCHANGE: QEvent__Type = 131;
pub const QEVENT_TYPE_THREADCHANGE: QEvent__Type = 22;
pub const QEVENT_TYPE_WINDOWACTIVATE: QEvent__Type = 24;
pub const QEVENT_TYPE_WINDOWDEACTIVATE: QEvent__Type = 25;
pub const QEVENT_TYPE_SHOWTOPARENT: QEvent__Type = 26;
pub const QEVENT_TYPE_HIDETOPARENT: QEvent__Type = 27;
pub const QEVENT_TYPE_WHEEL: QEvent__Type = 31;
pub const QEVENT_TYPE_WINDOWTITLECHANGE: QEvent__Type = 33;
pub const QEVENT_TYPE_WINDOWICONCHANGE: QEvent__Type = 34;
pub const QEVENT_TYPE_APPLICATIONWINDOWICONCHANGE: QEvent__Type = 35;
pub const QEVENT_TYPE_APPLICATIONFONTCHANGE: QEvent__Type = 36;
pub const QEVENT_TYPE_APPLICATIONLAYOUTDIRECTIONCHANGE: QEvent__Type = 37;
pub const QEVENT_TYPE_APPLICATIONPALETTECHANGE: QEvent__Type = 38;
pub const QEVENT_TYPE_PALETTECHANGE: QEvent__Type = 39;
pub const QEVENT_TYPE_CLIPBOARD: QEvent__Type = 40;
pub const QEVENT_TYPE_SPEECH: QEvent__Type = 42;
pub const QEVENT_TYPE_METACALL: QEvent__Type = 43;
pub const QEVENT_TYPE_SOCKACT: QEvent__Type = 50;
pub const QEVENT_TYPE_WINEVENTACT: QEvent__Type = 132;
pub const QEVENT_TYPE_DEFERREDDELETE: QEvent__Type = 52;
pub const QEVENT_TYPE_DRAGENTER: QEvent__Type = 60;
pub const QEVENT_TYPE_DRAGMOVE: QEvent__Type = 61;
pub const QEVENT_TYPE_DRAGLEAVE: QEvent__Type = 62;
pub const QEVENT_TYPE_DROP: QEvent__Type = 63;
pub const QEVENT_TYPE_DRAGRESPONSE: QEvent__Type = 64;
pub const QEVENT_TYPE_CHILDADDED: QEvent__Type = 68;
pub const QEVENT_TYPE_CHILDPOLISHED: QEvent__Type = 69;
pub const QEVENT_TYPE_CHILDREMOVED: QEvent__Type = 71;
pub const QEVENT_TYPE_SHOWWINDOWREQUEST: QEvent__Type = 73;
pub const QEVENT_TYPE_POLISHREQUEST: QEvent__Type = 74;
pub const QEVENT_TYPE_POLISH: QEvent__Type = 75;
pub const QEVENT_TYPE_LAYOUTREQUEST: QEvent__Type = 76;
pub const QEVENT_TYPE_UPDATEREQUEST: QEvent__Type = 77;
pub const QEVENT_TYPE_UPDATELATER: QEvent__Type = 78;
pub const QEVENT_TYPE_EMBEDDINGCONTROL: QEvent__Type = 79;
pub const QEVENT_TYPE_ACTIVATECONTROL: QEvent__Type = 80;
pub const QEVENT_TYPE_DEACTIVATECONTROL: QEvent__Type = 81;
pub const QEVENT_TYPE_CONTEXTMENU: QEvent__Type = 82;
pub const QEVENT_TYPE_INPUTMETHOD: QEvent__Type = 83;
pub const QEVENT_TYPE_TABLETMOVE: QEvent__Type = 87;
pub const QEVENT_TYPE_LOCALECHANGE: QEvent__Type = 88;
pub const QEVENT_TYPE_LANGUAGECHANGE: QEvent__Type = 89;
pub const QEVENT_TYPE_LAYOUTDIRECTIONCHANGE: QEvent__Type = 90;
pub const QEVENT_TYPE_STYLE: QEvent__Type = 91;
pub const QEVENT_TYPE_TABLETPRESS: QEvent__Type = 92;
pub const QEVENT_TYPE_TABLETRELEASE: QEvent__Type = 93;
pub const QEVENT_TYPE_OKREQUEST: QEvent__Type = 94;
pub const QEVENT_TYPE_HELPREQUEST: QEvent__Type = 95;
pub const QEVENT_TYPE_ICONDRAG: QEvent__Type = 96;
pub const QEVENT_TYPE_FONTCHANGE: QEvent__Type = 97;
pub const QEVENT_TYPE_ENABLEDCHANGE: QEvent__Type = 98;
pub const QEVENT_TYPE_ACTIVATIONCHANGE: QEvent__Type = 99;
pub const QEVENT_TYPE_STYLECHANGE: QEvent__Type = 100;
pub const QEVENT_TYPE_ICONTEXTCHANGE: QEvent__Type = 101;
pub const QEVENT_TYPE_MODIFIEDCHANGE: QEvent__Type = 102;
pub const QEVENT_TYPE_MOUSETRACKINGCHANGE: QEvent__Type = 109;
pub const QEVENT_TYPE_WINDOWBLOCKED: QEvent__Type = 103;
pub const QEVENT_TYPE_WINDOWUNBLOCKED: QEvent__Type = 104;
pub const QEVENT_TYPE_WINDOWSTATECHANGE: QEvent__Type = 105;
pub const QEVENT_TYPE_READONLYCHANGE: QEvent__Type = 106;
pub const QEVENT_TYPE_TOOLTIP: QEvent__Type = 110;
pub const QEVENT_TYPE_WHATSTHIS: QEvent__Type = 111;
pub const QEVENT_TYPE_STATUSTIP: QEvent__Type = 112;
pub const QEVENT_TYPE_ACTIONCHANGED: QEvent__Type = 113;
pub const QEVENT_TYPE_ACTIONADDED: QEvent__Type = 114;
pub const QEVENT_TYPE_ACTIONREMOVED: QEvent__Type = 115;
pub const QEVENT_TYPE_FILEOPEN: QEvent__Type = 116;
pub const QEVENT_TYPE_SHORTCUT: QEvent__Type = 117;
pub const QEVENT_TYPE_SHORTCUTOVERRIDE: QEvent__Type = 51;
pub const QEVENT_TYPE_WHATSTHISCLICKED: QEvent__Type = 118;
pub const QEVENT_TYPE_TOOLBARCHANGE: QEvent__Type = 120;
pub const QEVENT_TYPE_APPLICATIONACTIVATE: QEvent__Type = 121;
pub const QEVENT_TYPE_APPLICATIONACTIVATED: QEvent__Type = 121;
pub const QEVENT_TYPE_APPLICATIONDEACTIVATE: QEvent__Type = 122;
pub const QEVENT_TYPE_APPLICATIONDEACTIVATED: QEvent__Type = 122;
pub const QEVENT_TYPE_QUERYWHATSTHIS: QEvent__Type = 123;
pub const QEVENT_TYPE_ENTERWHATSTHISMODE: QEvent__Type = 124;
pub const QEVENT_TYPE_LEAVEWHATSTHISMODE: QEvent__Type = 125;
pub const QEVENT_TYPE_ZORDERCHANGE: QEvent__Type = 126;
pub const QEVENT_TYPE_HOVERENTER: QEvent__Type = 127;
pub const QEVENT_TYPE_HOVERLEAVE: QEvent__Type = 128;
pub const QEVENT_TYPE_HOVERMOVE: QEvent__Type = 129;
pub const QEVENT_TYPE_ACCEPTDROPSCHANGE: QEvent__Type = 152;
pub const QEVENT_TYPE_ZEROTIMEREVENT: QEvent__Type = 154;
pub const QEVENT_TYPE_GRAPHICSSCENEMOUSEMOVE: QEvent__Type = 155;
pub const QEVENT_TYPE_GRAPHICSSCENEMOUSEPRESS: QEvent__Type = 156;
pub const QEVENT_TYPE_GRAPHICSSCENEMOUSERELEASE: QEvent__Type = 157;
pub const QEVENT_TYPE_GRAPHICSSCENEMOUSEDOUBLECLICK: QEvent__Type = 158;
pub const QEVENT_TYPE_GRAPHICSSCENECONTEXTMENU: QEvent__Type = 159;
pub const QEVENT_TYPE_GRAPHICSSCENEHOVERENTER: QEvent__Type = 160;
pub const QEVENT_TYPE_GRAPHICSSCENEHOVERMOVE: QEvent__Type = 161;
pub const QEVENT_TYPE_GRAPHICSSCENEHOVERLEAVE: QEvent__Type = 162;
pub const QEVENT_TYPE_GRAPHICSSCENEHELP: QEvent__Type = 163;
pub const QEVENT_TYPE_GRAPHICSSCENEDRAGENTER: QEvent__Type = 164;
pub const QEVENT_TYPE_GRAPHICSSCENEDRAGMOVE: QEvent__Type = 165;
pub const QEVENT_TYPE_GRAPHICSSCENEDRAGLEAVE: QEvent__Type = 166;
pub const QEVENT_TYPE_GRAPHICSSCENEDROP: QEvent__Type = 167;
pub const QEVENT_TYPE_GRAPHICSSCENEWHEEL: QEvent__Type = 168;
pub const QEVENT_TYPE_GRAPHICSSCENELEAVE: QEvent__Type = 220;
pub const QEVENT_TYPE_KEYBOARDLAYOUTCHANGE: QEvent__Type = 169;
pub const QEVENT_TYPE_DYNAMICPROPERTYCHANGE: QEvent__Type = 170;
pub const QEVENT_TYPE_TABLETENTERPROXIMITY: QEvent__Type = 171;
pub const QEVENT_TYPE_TABLETLEAVEPROXIMITY: QEvent__Type = 172;
pub const QEVENT_TYPE_NONCLIENTAREAMOUSEMOVE: QEvent__Type = 173;
pub const QEVENT_TYPE_NONCLIENTAREAMOUSEBUTTONPRESS: QEvent__Type = 174;
pub const QEVENT_TYPE_NONCLIENTAREAMOUSEBUTTONRELEASE: QEvent__Type = 175;
pub const QEVENT_TYPE_NONCLIENTAREAMOUSEBUTTONDBLCLICK: QEvent__Type = 176;
pub const QEVENT_TYPE_MACSIZECHANGE: QEvent__Type = 177;
pub const QEVENT_TYPE_CONTENTSRECTCHANGE: QEvent__Type = 178;
pub const QEVENT_TYPE_MACGLWINDOWCHANGE: QEvent__Type = 179;
pub const QEVENT_TYPE_FUTURECALLOUT: QEvent__Type = 180;
pub const QEVENT_TYPE_GRAPHICSSCENERESIZE: QEvent__Type = 181;
pub const QEVENT_TYPE_GRAPHICSSCENEMOVE: QEvent__Type = 182;
pub const QEVENT_TYPE_CURSORCHANGE: QEvent__Type = 183;
pub const QEVENT_TYPE_TOOLTIPCHANGE: QEvent__Type = 184;
pub const QEVENT_TYPE_NETWORKREPLYUPDATED: QEvent__Type = 185;
pub const QEVENT_TYPE_GRABMOUSE: QEvent__Type = 186;
pub const QEVENT_TYPE_UNGRABMOUSE: QEvent__Type = 187;
pub const QEVENT_TYPE_GRABKEYBOARD: QEvent__Type = 188;
pub const QEVENT_TYPE_UNGRABKEYBOARD: QEvent__Type = 189;
pub const QEVENT_TYPE_STATEMACHINESIGNAL: QEvent__Type = 192;
pub const QEVENT_TYPE_STATEMACHINEWRAPPED: QEvent__Type = 193;
pub const QEVENT_TYPE_TOUCHBEGIN: QEvent__Type = 194;
pub const QEVENT_TYPE_TOUCHUPDATE: QEvent__Type = 195;
pub const QEVENT_TYPE_TOUCHEND: QEvent__Type = 196;
pub const QEVENT_TYPE_NATIVEGESTURE: QEvent__Type = 197;
pub const QEVENT_TYPE_REQUESTSOFTWAREINPUTPANEL: QEvent__Type = 199;
pub const QEVENT_TYPE_CLOSESOFTWAREINPUTPANEL: QEvent__Type = 200;
pub const QEVENT_TYPE_WINIDCHANGE: QEvent__Type = 203;
pub const QEVENT_TYPE_GESTURE: QEvent__Type = 198;
pub const QEVENT_TYPE_GESTUREOVERRIDE: QEvent__Type = 202;
pub const QEVENT_TYPE_SCROLLPREPARE: QEvent__Type = 204;
pub const QEVENT_TYPE_SCROLL: QEvent__Type = 205;
pub const QEVENT_TYPE_EXPOSE: QEvent__Type = 206;
pub const QEVENT_TYPE_INPUTMETHODQUERY: QEvent__Type = 207;
pub const QEVENT_TYPE_ORIENTATIONCHANGE: QEvent__Type = 208;
pub const QEVENT_TYPE_TOUCHCANCEL: QEvent__Type = 209;
pub const QEVENT_TYPE_THEMECHANGE: QEvent__Type = 210;
pub const QEVENT_TYPE_SOCKCLOSE: QEvent__Type = 211;
pub const QEVENT_TYPE_PLATFORMPANEL: QEvent__Type = 212;
pub const QEVENT_TYPE_STYLEANIMATIONUPDATE: QEvent__Type = 213;
pub const QEVENT_TYPE_APPLICATIONSTATECHANGE: QEvent__Type = 214;
pub const QEVENT_TYPE_WINDOWCHANGEINTERNAL: QEvent__Type = 215;
pub const QEVENT_TYPE_SCREENCHANGEINTERNAL: QEvent__Type = 216;
pub const QEVENT_TYPE_PLATFORMSURFACE: QEvent__Type = 217;
pub const QEVENT_TYPE_POINTER: QEvent__Type = 218;
pub const QEVENT_TYPE_TABLETTRACKINGCHANGE: QEvent__Type = 219;
pub const QEVENT_TYPE_WINDOWABOUTTOCHANGEINTERNAL: QEvent__Type = 221;
pub const QEVENT_TYPE_DEVICEPIXELRATIOCHANGE: QEvent__Type = 222;
pub const QEVENT_TYPE_CHILDWINDOWADDED: QEvent__Type = 223;
pub const QEVENT_TYPE_CHILDWINDOWREMOVED: QEvent__Type = 224;
pub const QEVENT_TYPE_PARENTWINDOWABOUTTOCHANGE: QEvent__Type = 225;
pub const QEVENT_TYPE_PARENTWINDOWCHANGE: QEvent__Type = 226;
pub const QEVENT_TYPE_USER: QEvent__Type = 1000;
pub const QEVENT_TYPE_MAXUSER: QEvent__Type = 65535;
pub type QEvent__Type = ::std::os::raw::c_uint;
pub const QT_ORIENTATION_HORIZONTAL: Qt__Orientation = 1;
pub const QT_ORIENTATION_VERTICAL: Qt__Orientation = 2;
pub type Qt__Orientation = ::std::os::raw::c_uint;
pub const QT_SORTORDER_ASCENDINGORDER: Qt__SortOrder = 0;
pub const QT_SORTORDER_DESCENDINGORDER: Qt__SortOrder = 1;
pub type Qt__SortOrder = ::std::os::raw::c_uint;
pub const QT_ALIGNMENTFLAG_ALIGNLEFT: Qt__AlignmentFlag = 1;
pub const QT_ALIGNMENTFLAG_ALIGNLEADING: Qt__AlignmentFlag = 1;
pub const QT_ALIGNMENTFLAG_ALIGNRIGHT: Qt__AlignmentFlag = 2;
pub const QT_ALIGNMENTFLAG_ALIGNTRAILING: Qt__AlignmentFlag = 2;
pub const QT_ALIGNMENTFLAG_ALIGNHCENTER: Qt__AlignmentFlag = 4;
pub const QT_ALIGNMENTFLAG_ALIGNJUSTIFY: Qt__AlignmentFlag = 8;
pub const QT_ALIGNMENTFLAG_ALIGNABSOLUTE: Qt__AlignmentFlag = 16;
pub const QT_ALIGNMENTFLAG_ALIGNHORIZONTAL_MASK: Qt__AlignmentFlag = 31;
pub const QT_ALIGNMENTFLAG_ALIGNTOP: Qt__AlignmentFlag = 32;
pub const QT_ALIGNMENTFLAG_ALIGNBOTTOM: Qt__AlignmentFlag = 64;
pub const QT_ALIGNMENTFLAG_ALIGNVCENTER: Qt__AlignmentFlag = 128;
pub const QT_ALIGNMENTFLAG_ALIGNBASELINE: Qt__AlignmentFlag = 256;
pub const QT_ALIGNMENTFLAG_ALIGNVERTICAL_MASK: Qt__AlignmentFlag = 480;
pub const QT_ALIGNMENTFLAG_ALIGNCENTER: Qt__AlignmentFlag = 132;
pub type Qt__AlignmentFlag = ::std::os::raw::c_uint;
pub const QT_WIDGETATTRIBUTE_WA_DISABLED: Qt__WidgetAttribute = 0;
pub const QT_WIDGETATTRIBUTE_WA_UNDERMOUSE: Qt__WidgetAttribute = 1;
pub const QT_WIDGETATTRIBUTE_WA_MOUSETRACKING: Qt__WidgetAttribute = 2;
pub const QT_WIDGETATTRIBUTE_WA_OPAQUEPAINTEVENT: Qt__WidgetAttribute = 4;
pub const QT_WIDGETATTRIBUTE_WA_STATICCONTENTS: Qt__WidgetAttribute = 5;
pub const QT_WIDGETATTRIBUTE_WA_LAIDOUT: Qt__WidgetAttribute = 7;
pub const QT_WIDGETATTRIBUTE_WA_PAINTONSCREEN: Qt__WidgetAttribute = 8;
pub const QT_WIDGETATTRIBUTE_WA_NOSYSTEMBACKGROUND: Qt__WidgetAttribute = 9;
pub const QT_WIDGETATTRIBUTE_WA_UPDATESDISABLED: Qt__WidgetAttribute = 10;
pub const QT_WIDGETATTRIBUTE_WA_MAPPED: Qt__WidgetAttribute = 11;
pub const QT_WIDGETATTRIBUTE_WA_INPUTMETHODENABLED: Qt__WidgetAttribute = 14;
pub const QT_WIDGETATTRIBUTE_WA_WSTATE_VISIBLE: Qt__WidgetAttribute = 15;
pub const QT_WIDGETATTRIBUTE_WA_WSTATE_HIDDEN: Qt__WidgetAttribute = 16;
pub const QT_WIDGETATTRIBUTE_WA_FORCEDISABLED: Qt__WidgetAttribute = 32;
pub const QT_WIDGETATTRIBUTE_WA_KEYCOMPRESSION: Qt__WidgetAttribute = 33;
pub const QT_WIDGETATTRIBUTE_WA_PENDINGMOVEEVENT: Qt__WidgetAttribute = 34;
pub const QT_WIDGETATTRIBUTE_WA_PENDINGRESIZEEVENT: Qt__WidgetAttribute = 35;
pub const QT_WIDGETATTRIBUTE_WA_SETPALETTE: Qt__WidgetAttribute = 36;
pub const QT_WIDGETATTRIBUTE_WA_SETFONT: Qt__WidgetAttribute = 37;
pub const QT_WIDGETATTRIBUTE_WA_SETCURSOR: Qt__WidgetAttribute = 38;
pub const QT_WIDGETATTRIBUTE_WA_NOCHILDEVENTSFROMCHILDREN: Qt__WidgetAttribute = 39;
pub const QT_WIDGETATTRIBUTE_WA_WINDOWMODIFIED: Qt__WidgetAttribute = 41;
pub const QT_WIDGETATTRIBUTE_WA_RESIZED: Qt__WidgetAttribute = 42;
pub const QT_WIDGETATTRIBUTE_WA_MOVED: Qt__WidgetAttribute = 43;
pub const QT_WIDGETATTRIBUTE_WA_PENDINGUPDATE: Qt__WidgetAttribute = 44;
pub const QT_WIDGETATTRIBUTE_WA_INVALIDSIZE: Qt__WidgetAttribute = 45;
pub const QT_WIDGETATTRIBUTE_WA_CUSTOMWHATSTHIS: Qt__WidgetAttribute = 47;
pub const QT_WIDGETATTRIBUTE_WA_LAYOUTONENTIRERECT: Qt__WidgetAttribute = 48;
pub const QT_WIDGETATTRIBUTE_WA_OUTSIDEWSRANGE: Qt__WidgetAttribute = 49;
pub const QT_WIDGETATTRIBUTE_WA_GRABBEDSHORTCUT: Qt__WidgetAttribute = 50;
pub const QT_WIDGETATTRIBUTE_WA_TRANSPARENTFORMOUSEEVENTS: Qt__WidgetAttribute = 51;
pub const QT_WIDGETATTRIBUTE_WA_PAINTUNCLIPPED: Qt__WidgetAttribute = 52;
pub const QT_WIDGETATTRIBUTE_WA_SETWINDOWICON: Qt__WidgetAttribute = 53;
pub const QT_WIDGETATTRIBUTE_WA_NOMOUSEREPLAY: Qt__WidgetAttribute = 54;
pub const QT_WIDGETATTRIBUTE_WA_DELETEONCLOSE: Qt__WidgetAttribute = 55;
pub const QT_WIDGETATTRIBUTE_WA_RIGHTTOLEFT: Qt__WidgetAttribute = 56;
pub const QT_WIDGETATTRIBUTE_WA_SETLAYOUTDIRECTION: Qt__WidgetAttribute = 57;
pub const QT_WIDGETATTRIBUTE_WA_NOCHILDEVENTSFORPARENT: Qt__WidgetAttribute = 58;
pub const QT_WIDGETATTRIBUTE_WA_FORCEUPDATESDISABLED: Qt__WidgetAttribute = 59;
pub const QT_WIDGETATTRIBUTE_WA_WSTATE_CREATED: Qt__WidgetAttribute = 60;
pub const QT_WIDGETATTRIBUTE_WA_WSTATE_COMPRESSKEYS: Qt__WidgetAttribute = 61;
pub const QT_WIDGETATTRIBUTE_WA_WSTATE_INPAINTEVENT: Qt__WidgetAttribute = 62;
pub const QT_WIDGETATTRIBUTE_WA_WSTATE_REPARENTED: Qt__WidgetAttribute = 63;
pub const QT_WIDGETATTRIBUTE_WA_WSTATE_CONFIGPENDING: Qt__WidgetAttribute = 64;
pub const QT_WIDGETATTRIBUTE_WA_WSTATE_POLISHED: Qt__WidgetAttribute = 66;
pub const QT_WIDGETATTRIBUTE_WA_WSTATE_OWNSIZEPOLICY: Qt__WidgetAttribute = 68;
pub const QT_WIDGETATTRIBUTE_WA_WSTATE_EXPLICITSHOWHIDE: Qt__WidgetAttribute = 69;
pub const QT_WIDGETATTRIBUTE_WA_SHOWMODAL: Qt__WidgetAttribute = 70;
pub const QT_WIDGETATTRIBUTE_WA_MOUSENOMASK: Qt__WidgetAttribute = 71;
pub const QT_WIDGETATTRIBUTE_WA_NOMOUSEPROPAGATION: Qt__WidgetAttribute = 73;
pub const QT_WIDGETATTRIBUTE_WA_HOVER: Qt__WidgetAttribute = 74;
pub const QT_WIDGETATTRIBUTE_WA_INPUTMETHODTRANSPARENT: Qt__WidgetAttribute = 75;
pub const QT_WIDGETATTRIBUTE_WA_QUITONCLOSE: Qt__WidgetAttribute = 76;
pub const QT_WIDGETATTRIBUTE_WA_KEYBOARDFOCUSCHANGE: Qt__WidgetAttribute = 77;
pub const QT_WIDGETATTRIBUTE_WA_ACCEPTDROPS: Qt__WidgetAttribute = 78;
pub const QT_WIDGETATTRIBUTE_WA_DROPSITEREGISTERED: Qt__WidgetAttribute = 79;
pub const QT_WIDGETATTRIBUTE_WA_WINDOWPROPAGATION: Qt__WidgetAttribute = 80;
pub const QT_WIDGETATTRIBUTE_WA_NOX11EVENTCOMPRESSION: Qt__WidgetAttribute = 81;
pub const QT_WIDGETATTRIBUTE_WA_TINTEDBACKGROUND: Qt__WidgetAttribute = 82;
pub const QT_WIDGETATTRIBUTE_WA_X11OPENGLOVERLAY: Qt__WidgetAttribute = 83;
pub const QT_WIDGETATTRIBUTE_WA_ALWAYSSHOWTOOLTIPS: Qt__WidgetAttribute = 84;
pub const QT_WIDGETATTRIBUTE_WA_MACOPAQUESIZEGRIP: Qt__WidgetAttribute = 85;
pub const QT_WIDGETATTRIBUTE_WA_SETSTYLE: Qt__WidgetAttribute = 86;
pub const QT_WIDGETATTRIBUTE_WA_SETLOCALE: Qt__WidgetAttribute = 87;
pub const QT_WIDGETATTRIBUTE_WA_MACSHOWFOCUSRECT: Qt__WidgetAttribute = 88;
pub const QT_WIDGETATTRIBUTE_WA_MACNORMALSIZE: Qt__WidgetAttribute = 89;
pub const QT_WIDGETATTRIBUTE_WA_MACSMALLSIZE: Qt__WidgetAttribute = 90;
pub const QT_WIDGETATTRIBUTE_WA_MACMINISIZE: Qt__WidgetAttribute = 91;
pub const QT_WIDGETATTRIBUTE_WA_LAYOUTUSESWIDGETRECT: Qt__WidgetAttribute = 92;
pub const QT_WIDGETATTRIBUTE_WA_STYLEDBACKGROUND: Qt__WidgetAttribute = 93;
pub const QT_WIDGETATTRIBUTE_WA_CANHOSTQMDISUBWINDOWTITLEBAR: Qt__WidgetAttribute = 95;
pub const QT_WIDGETATTRIBUTE_WA_MACALWAYSSHOWTOOLWINDOW: Qt__WidgetAttribute = 96;
pub const QT_WIDGETATTRIBUTE_WA_STYLESHEET: Qt__WidgetAttribute = 97;
pub const QT_WIDGETATTRIBUTE_WA_SHOWWITHOUTACTIVATING: Qt__WidgetAttribute = 98;
pub const QT_WIDGETATTRIBUTE_WA_X11BYPASSTRANSIENTFORHINT: Qt__WidgetAttribute = 99;
pub const QT_WIDGETATTRIBUTE_WA_NATIVEWINDOW: Qt__WidgetAttribute = 100;
pub const QT_WIDGETATTRIBUTE_WA_DONTCREATENATIVEANCESTORS: Qt__WidgetAttribute = 101;
pub const QT_WIDGETATTRIBUTE_WA_DONTSHOWONSCREEN: Qt__WidgetAttribute = 103;
pub const QT_WIDGETATTRIBUTE_WA_X11NETWMWINDOWTYPEDESKTOP: Qt__WidgetAttribute = 104;
pub const QT_WIDGETATTRIBUTE_WA_X11NETWMWINDOWTYPEDOCK: Qt__WidgetAttribute = 105;
pub const QT_WIDGETATTRIBUTE_WA_X11NETWMWINDOWTYPETOOLBAR: Qt__WidgetAttribute = 106;
pub const QT_WIDGETATTRIBUTE_WA_X11NETWMWINDOWTYPEMENU: Qt__WidgetAttribute = 107;
pub const QT_WIDGETATTRIBUTE_WA_X11NETWMWINDOWTYPEUTILITY: Qt__WidgetAttribute = 108;
pub const QT_WIDGETATTRIBUTE_WA_X11NETWMWINDOWTYPESPLASH: Qt__WidgetAttribute = 109;
pub const QT_WIDGETATTRIBUTE_WA_X11NETWMWINDOWTYPEDIALOG: Qt__WidgetAttribute = 110;
pub const QT_WIDGETATTRIBUTE_WA_X11NETWMWINDOWTYPEDROPDOWNMENU: Qt__WidgetAttribute = 111;
pub const QT_WIDGETATTRIBUTE_WA_X11NETWMWINDOWTYPEPOPUPMENU: Qt__WidgetAttribute = 112;
pub const QT_WIDGETATTRIBUTE_WA_X11NETWMWINDOWTYPETOOLTIP: Qt__WidgetAttribute = 113;
pub const QT_WIDGETATTRIBUTE_WA_X11NETWMWINDOWTYPENOTIFICATION: Qt__WidgetAttribute = 114;
pub const QT_WIDGETATTRIBUTE_WA_X11NETWMWINDOWTYPECOMBO: Qt__WidgetAttribute = 115;
pub const QT_WIDGETATTRIBUTE_WA_X11NETWMWINDOWTYPEDND: Qt__WidgetAttribute = 116;
pub const QT_WIDGETATTRIBUTE_WA_SETWINDOWMODALITY: Qt__WidgetAttribute = 118;
pub const QT_WIDGETATTRIBUTE_WA_WSTATE_WINDOWOPACITYSET: Qt__WidgetAttribute = 119;
pub const QT_WIDGETATTRIBUTE_WA_TRANSLUCENTBACKGROUND: Qt__WidgetAttribute = 120;
pub const QT_WIDGETATTRIBUTE_WA_ACCEPTTOUCHEVENTS: Qt__WidgetAttribute = 121;
pub const QT_WIDGETATTRIBUTE_WA_WSTATE_ACCEPTEDTOUCHBEGINEVENT: Qt__WidgetAttribute = 122;
pub const QT_WIDGETATTRIBUTE_WA_TOUCHPADACCEPTSINGLETOUCHEVENTS: Qt__WidgetAttribute = 123;
pub const QT_WIDGETATTRIBUTE_WA_X11DONOTACCEPTFOCUS: Qt__WidgetAttribute = 126;
pub const QT_WIDGETATTRIBUTE_WA_ALWAYSSTACKONTOP: Qt__WidgetAttribute = 128;
pub const QT_WIDGETATTRIBUTE_WA_TABLETTRACKING: Qt__WidgetAttribute = 129;
pub const QT_WIDGETATTRIBUTE_WA_CONTENTSMARGINSRESPECTSSAFEAREA: Qt__WidgetAttribute = 130;
pub const QT_WIDGETATTRIBUTE_WA_STYLESHEETTARGET: Qt__WidgetAttribute = 131;
pub const QT_WIDGETATTRIBUTE_WA_ATTRIBUTECOUNT: Qt__WidgetAttribute = 132;
pub type Qt__WidgetAttribute = ::std::os::raw::c_uint;
pub const QT_TEXTFORMAT_PLAINTEXT: Qt__TextFormat = 0;
pub const QT_TEXTFORMAT_RICHTEXT: Qt__TextFormat = 1;
pub const QT_TEXTFORMAT_AUTOTEXT: Qt__TextFormat = 2;
pub const QT_TEXTFORMAT_MARKDOWNTEXT: Qt__TextFormat = 3;
pub type Qt__TextFormat = ::std::os::raw::c_uint;
pub const QT_CONTEXTMENUPOLICY_NOCONTEXTMENU: Qt__ContextMenuPolicy = 0;
pub const QT_CONTEXTMENUPOLICY_DEFAULTCONTEXTMENU: Qt__ContextMenuPolicy = 1;
pub const QT_CONTEXTMENUPOLICY_ACTIONSCONTEXTMENU: Qt__ContextMenuPolicy = 2;
pub const QT_CONTEXTMENUPOLICY_CUSTOMCONTEXTMENU: Qt__ContextMenuPolicy = 3;
pub const QT_CONTEXTMENUPOLICY_PREVENTCONTEXTMENU: Qt__ContextMenuPolicy = 4;
pub type Qt__ContextMenuPolicy = ::std::os::raw::c_uint;
pub const QT_TOOLBUTTONSTYLE_TOOLBUTTONICONONLY: Qt__ToolButtonStyle = 0;
pub const QT_TOOLBUTTONSTYLE_TOOLBUTTONTEXTONLY: Qt__ToolButtonStyle = 1;
pub const QT_TOOLBUTTONSTYLE_TOOLBUTTONTEXTBESIDEICON: Qt__ToolButtonStyle = 2;
pub const QT_TOOLBUTTONSTYLE_TOOLBUTTONTEXTUNDERICON: Qt__ToolButtonStyle = 3;
pub const QT_TOOLBUTTONSTYLE_TOOLBUTTONFOLLOWSTYLE: Qt__ToolButtonStyle = 4;
pub type Qt__ToolButtonStyle = ::std::os::raw::c_uint;
pub const QT_CHECKSTATE_UNCHECKED: Qt__CheckState = 0;
pub const QT_CHECKSTATE_PARTIALLYCHECKED: Qt__CheckState = 1;
pub const QT_CHECKSTATE_CHECKED: Qt__CheckState = 2;
pub type Qt__CheckState = ::std::os::raw::c_uint;
pub const QT_ITEMDATAROLE_DISPLAYROLE: Qt__ItemDataRole = 0;
pub const QT_ITEMDATAROLE_DECORATIONROLE: Qt__ItemDataRole = 1;
pub const QT_ITEMDATAROLE_EDITROLE: Qt__ItemDataRole = 2;
pub const QT_ITEMDATAROLE_TOOLTIPROLE: Qt__ItemDataRole = 3;
pub const QT_ITEMDATAROLE_STATUSTIPROLE: Qt__ItemDataRole = 4;
pub const QT_ITEMDATAROLE_WHATSTHISROLE: Qt__ItemDataRole = 5;
pub const QT_ITEMDATAROLE_FONTROLE: Qt__ItemDataRole = 6;
pub const QT_ITEMDATAROLE_TEXTALIGNMENTROLE: Qt__ItemDataRole = 7;
pub const QT_ITEMDATAROLE_BACKGROUNDROLE: Qt__ItemDataRole = 8;
pub const QT_ITEMDATAROLE_FOREGROUNDROLE: Qt__ItemDataRole = 9;
pub const QT_ITEMDATAROLE_CHECKSTATEROLE: Qt__ItemDataRole = 10;
pub const QT_ITEMDATAROLE_ACCESSIBLETEXTROLE: Qt__ItemDataRole = 11;
pub const QT_ITEMDATAROLE_ACCESSIBLEDESCRIPTIONROLE: Qt__ItemDataRole = 12;
pub const QT_ITEMDATAROLE_SIZEHINTROLE: Qt__ItemDataRole = 13;
pub const QT_ITEMDATAROLE_INITIALSORTORDERROLE: Qt__ItemDataRole = 14;
pub const QT_ITEMDATAROLE_DISPLAYPROPERTYROLE: Qt__ItemDataRole = 27;
pub const QT_ITEMDATAROLE_DECORATIONPROPERTYROLE: Qt__ItemDataRole = 28;
pub const QT_ITEMDATAROLE_TOOLTIPPROPERTYROLE: Qt__ItemDataRole = 29;
pub const QT_ITEMDATAROLE_STATUSTIPPROPERTYROLE: Qt__ItemDataRole = 30;
pub const QT_ITEMDATAROLE_WHATSTHISPROPERTYROLE: Qt__ItemDataRole = 31;
pub const QT_ITEMDATAROLE_USERROLE: Qt__ItemDataRole = 256;
pub type Qt__ItemDataRole = ::std::os::raw::c_uint;
pub const QABSTRACTITEMMODEL_LAYOUTCHANGEHINT_NOLAYOUTCHANGEHINT: QAbstractItemModel__LayoutChangeHint = 0;
pub const QABSTRACTITEMMODEL_LAYOUTCHANGEHINT_VERTICALSORTHINT: QAbstractItemModel__LayoutChangeHint = 1;
pub const QABSTRACTITEMMODEL_LAYOUTCHANGEHINT_HORIZONTALSORTHINT: QAbstractItemModel__LayoutChangeHint = 2;
pub type QAbstractItemModel__LayoutChangeHint = ::std::os::raw::c_uint;
pub const QITEMSELECTIONMODEL_SELECTIONFLAG_NOUPDATE: QItemSelectionModel__SelectionFlag = 0;
pub const QITEMSELECTIONMODEL_SELECTIONFLAG_CLEAR: QItemSelectionModel__SelectionFlag = 1;
pub const QITEMSELECTIONMODEL_SELECTIONFLAG_SELECT: QItemSelectionModel__SelectionFlag = 2;
pub const QITEMSELECTIONMODEL_SELECTIONFLAG_DESELECT: QItemSelectionModel__SelectionFlag = 4;
pub const QITEMSELECTIONMODEL_SELECTIONFLAG_TOGGLE: QItemSelectionModel__SelectionFlag = 8;
pub const QITEMSELECTIONMODEL_SELECTIONFLAG_CURRENT: QItemSelectionModel__SelectionFlag = 16;
pub const QITEMSELECTIONMODEL_SELECTIONFLAG_ROWS: QItemSelectionModel__SelectionFlag = 32;
pub const QITEMSELECTIONMODEL_SELECTIONFLAG_COLUMNS: QItemSelectionModel__SelectionFlag = 64;
pub const QITEMSELECTIONMODEL_SELECTIONFLAG_SELECTCURRENT: QItemSelectionModel__SelectionFlag = 18;
pub const QITEMSELECTIONMODEL_SELECTIONFLAG_TOGGLECURRENT: QItemSelectionModel__SelectionFlag = 24;
pub const QITEMSELECTIONMODEL_SELECTIONFLAG_CLEARANDSELECT: QItemSelectionModel__SelectionFlag = 3;
pub type QItemSelectionModel__SelectionFlag = ::std::os::raw::c_uint;
pub const QLOCALE_FORMATTYPE_LONGFORMAT: QLocale__FormatType = 0;
pub const QLOCALE_FORMATTYPE_SHORTFORMAT: QLocale__FormatType = 1;
pub const QLOCALE_FORMATTYPE_NARROWFORMAT: QLocale__FormatType = 2;
pub type QLocale__FormatType = ::std::os::raw::c_uint;
pub const QMIMEDATABASE_MATCHMODE_MATCHDEFAULT: QMimeDatabase__MatchMode = 0;
pub const QMIMEDATABASE_MATCHMODE_MATCHEXTENSION: QMimeDatabase__MatchMode = 1;
pub const QMIMEDATABASE_MATCHMODE_MATCHCONTENT: QMimeDatabase__MatchMode = 2;
pub type QMimeDatabase__MatchMode = ::std::os::raw::c_uint;
pub const KJOB_UNIT_BYTES: KJob__Unit = 0;
pub const KJOB_UNIT_FILES: KJob__Unit = 1;
pub const KJOB_UNIT_DIRECTORIES: KJob__Unit = 2;
pub const KJOB_UNIT_ITEMS: KJob__Unit = 3;
pub const KJOB_UNIT_UNITSCOUNT: KJob__Unit = 4;
pub type KJob__Unit = ::std::os::raw::c_uint;
pub const KJOB_CAPABILITY_NOCAPABILITIES: KJob__Capability = 0;
pub const KJOB_CAPABILITY_KILLABLE: KJob__Capability = 1;
pub const KJOB_CAPABILITY_SUSPENDABLE: KJob__Capability = 2;
pub type KJob__Capability = ::std::os::raw::c_uint;
pub const KJOB_KILLVERBOSITY_QUIETLY: KJob__KillVerbosity = 0;
pub const KJOB_KILLVERBOSITY_EMITRESULT: KJob__KillVerbosity = 1;
pub type KJob__KillVerbosity = ::std::os::raw::c_uint;
unsafe extern "C" {
    pub fn qobject_QFindChildrenHelper(
        parent: *const QObject,
        name: *const ::std::os::raw::c_char,
        mo: *const QMetaObject,
        list: libqt_list,
        options: ::std::os::raw::c_int,
    );
    pub fn qobject_QFindChildrenHelper2(
        parent: *const QObject,
        re: *const QRegularExpression,
        mo: *const QMetaObject,
        list: libqt_list,
        options: ::std::os::raw::c_int,
    );
    pub fn qobject_QFindChildHelper(
        parent: *const QObject,
        name: *const ::std::os::raw::c_char,
        mo: *const QMetaObject,
        options: ::std::os::raw::c_int,
    ) -> *mut QObject;
    pub fn qobject_QGetBindingStorage(o: *const QObject) -> *mut QBindingStorage;
    pub fn qobject_QGetBindingStorage2(o: *mut QObject) -> *mut QBindingStorage;
    pub fn QObject_New() -> *mut QObject;
    pub fn QObject_New2(parent: *mut QObject) -> *mut QObject;
    pub fn QObject_MetaObject(self_: *const QObject) -> *mut QMetaObject;
    pub fn QObject_Metacast(
        self_: *mut QObject,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QObject_Metacall(
        self_: *mut QObject,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QObject_Tr(s: *const ::std::os::raw::c_char) -> libqt_string;
    pub fn QObject_Event(self_: *mut QObject, event: *mut QEvent) -> bool;
    pub fn QObject_EventFilter(
        self_: *mut QObject,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QObject_ObjectName(self_: *const QObject) -> libqt_string;
    pub fn QObject_SetObjectName(
        self_: *mut QObject,
        name: *const ::std::os::raw::c_char,
    );
    pub fn QObject_IsWidgetType(self_: *const QObject) -> bool;
    pub fn QObject_IsWindowType(self_: *const QObject) -> bool;
    pub fn QObject_IsQuickItemType(self_: *const QObject) -> bool;
    pub fn QObject_SignalsBlocked(self_: *const QObject) -> bool;
    pub fn QObject_BlockSignals(self_: *mut QObject, b: bool) -> bool;
    pub fn QObject_Thread(self_: *const QObject) -> *mut QThread;
    pub fn QObject_MoveToThread(self_: *mut QObject, thread: *mut QThread) -> bool;
    pub fn QObject_StartTimer(
        self_: *mut QObject,
        interval: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QObject_StartTimer2(self_: *mut QObject, time: i64) -> ::std::os::raw::c_int;
    pub fn QObject_KillTimer(self_: *mut QObject, id: ::std::os::raw::c_int);
    pub fn QObject_KillTimer2(self_: *mut QObject, id: ::std::os::raw::c_int);
    pub fn QObject_Children(self_: *const QObject) -> libqt_list;
    pub fn QObject_SetParent(self_: *mut QObject, parent: *mut QObject);
    pub fn QObject_InstallEventFilter(self_: *mut QObject, filterObj: *mut QObject);
    pub fn QObject_RemoveEventFilter(self_: *mut QObject, obj: *mut QObject);
    pub fn QObject_Connect(
        sender: *const QObject,
        signal: *const ::std::os::raw::c_char,
        receiver: *const QObject,
        member: *const ::std::os::raw::c_char,
    ) -> *mut QMetaObject__Connection;
    pub fn QObject_Connect2(
        sender: *const QObject,
        signal: *const QMetaMethod,
        receiver: *const QObject,
        method: *const QMetaMethod,
    ) -> *mut QMetaObject__Connection;
    pub fn QObject_Connect3(
        self_: *const QObject,
        sender: *const QObject,
        signal: *const ::std::os::raw::c_char,
        member: *const ::std::os::raw::c_char,
    ) -> *mut QMetaObject__Connection;
    pub fn QObject_Disconnect(
        sender: *const QObject,
        signal: *const ::std::os::raw::c_char,
        receiver: *const QObject,
        member: *const ::std::os::raw::c_char,
    ) -> bool;
    pub fn QObject_Disconnect2(
        sender: *const QObject,
        signal: *const QMetaMethod,
        receiver: *const QObject,
        member: *const QMetaMethod,
    ) -> bool;
    pub fn QObject_Disconnect3(self_: *const QObject) -> bool;
    pub fn QObject_Disconnect4(self_: *const QObject, receiver: *const QObject) -> bool;
    pub fn QObject_Disconnect5(param1: *const QMetaObject__Connection) -> bool;
    pub fn QObject_DumpObjectTree(self_: *const QObject);
    pub fn QObject_DumpObjectInfo(self_: *const QObject);
    pub fn QObject_SetProperty(
        self_: *mut QObject,
        name: *const ::std::os::raw::c_char,
        value: *const QVariant,
    ) -> bool;
    pub fn QObject_Property(
        self_: *const QObject,
        name: *const ::std::os::raw::c_char,
    ) -> *mut QVariant;
    pub fn QObject_DynamicPropertyNames(self_: *const QObject) -> libqt_list;
    pub fn QObject_BindingStorage(self_: *mut QObject) -> *mut QBindingStorage;
    pub fn QObject_BindingStorage2(self_: *const QObject) -> *mut QBindingStorage;
    pub fn QObject_Destroyed(self_: *mut QObject);
    pub fn QObject_Parent(self_: *const QObject) -> *mut QObject;
    pub fn QObject_Inherits(
        self_: *const QObject,
        classname: *const ::std::os::raw::c_char,
    ) -> bool;
    pub fn QObject_DeleteLater(self_: *mut QObject);
    pub fn QObject_TimerEvent(self_: *mut QObject, event: *mut QTimerEvent);
    pub fn QObject_ChildEvent(self_: *mut QObject, event: *mut QChildEvent);
    pub fn QObject_CustomEvent(self_: *mut QObject, event: *mut QEvent);
    pub fn QObject_ConnectNotify(self_: *mut QObject, signal: *const QMetaMethod);
    pub fn QObject_DisconnectNotify(self_: *mut QObject, signal: *const QMetaMethod);
    pub fn QObject_Tr2(
        s: *const ::std::os::raw::c_char,
        c: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn QObject_Tr3(
        s: *const ::std::os::raw::c_char,
        c: *const ::std::os::raw::c_char,
        n: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QObject_StartTimer22(
        self_: *mut QObject,
        interval: ::std::os::raw::c_int,
        timerType: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QObject_StartTimer23(
        self_: *mut QObject,
        time: i64,
        timerType: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QObject_Connect5(
        sender: *const QObject,
        signal: *const ::std::os::raw::c_char,
        receiver: *const QObject,
        member: *const ::std::os::raw::c_char,
        param5: ::std::os::raw::c_int,
    ) -> *mut QMetaObject__Connection;
    pub fn QObject_Connect52(
        sender: *const QObject,
        signal: *const QMetaMethod,
        receiver: *const QObject,
        method: *const QMetaMethod,
        type_: ::std::os::raw::c_int,
    ) -> *mut QMetaObject__Connection;
    pub fn QObject_Connect4(
        self_: *const QObject,
        sender: *const QObject,
        signal: *const ::std::os::raw::c_char,
        member: *const ::std::os::raw::c_char,
        type_: ::std::os::raw::c_int,
    ) -> *mut QMetaObject__Connection;
    pub fn QObject_Disconnect1(
        self_: *const QObject,
        signal: *const ::std::os::raw::c_char,
    ) -> bool;
    pub fn QObject_Disconnect22(
        self_: *const QObject,
        signal: *const ::std::os::raw::c_char,
        receiver: *const QObject,
    ) -> bool;
    pub fn QObject_Disconnect32(
        self_: *const QObject,
        signal: *const ::std::os::raw::c_char,
        receiver: *const QObject,
        member: *const ::std::os::raw::c_char,
    ) -> bool;
    pub fn QObject_Disconnect23(
        self_: *const QObject,
        receiver: *const QObject,
        member: *const ::std::os::raw::c_char,
    ) -> bool;
    pub fn QObject_Destroyed1(self_: *mut QObject, param1: *mut QObject);
    pub fn QObject_SuperMetaObject(self_: *const QObject) -> *mut QMetaObject;
    pub fn QObject_SuperMetacast(
        self_: *mut QObject,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QObject_SuperMetacall(
        self_: *mut QObject,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QObject_SuperEvent(self_: *mut QObject, event: *mut QEvent) -> bool;
    pub fn QObject_SuperEventFilter(
        self_: *mut QObject,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QObject_SuperTimerEvent(self_: *mut QObject, event: *mut QTimerEvent);
    pub fn QObject_SuperChildEvent(self_: *mut QObject, event: *mut QChildEvent);
    pub fn QObject_SuperCustomEvent(self_: *mut QObject, event: *mut QEvent);
    pub fn QObject_SuperConnectNotify(self_: *mut QObject, signal: *const QMetaMethod);
    pub fn QObject_SuperDisconnectNotify(
        self_: *mut QObject,
        signal: *const QMetaMethod,
    );
    pub fn QObject_Sender(self_: *const QObject) -> *mut QObject;
    pub fn QObject_SenderSignalIndex(self_: *const QObject) -> ::std::os::raw::c_int;
    pub fn QObject_Receivers(
        self_: *const QObject,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QObject_IsSignalConnected(
        self_: *const QObject,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QObject_Delete(self_: *mut QObject);
    pub fn QSignalBlocker_New(o: *mut QObject) -> *mut QSignalBlocker;
    pub fn QSignalBlocker_New2(o: *mut QObject) -> *mut QSignalBlocker;
    pub fn QSignalBlocker_Reblock(self_: *mut QSignalBlocker);
    pub fn QSignalBlocker_Unblock(self_: *mut QSignalBlocker);
    pub fn QSignalBlocker_Dismiss(self_: *mut QSignalBlocker);
    pub fn QSignalBlocker_Delete(self_: *mut QSignalBlocker);
    pub fn QCoreApplication_New(
        argc: *mut ::std::os::raw::c_int,
        argv: *mut *mut ::std::os::raw::c_char,
    ) -> *mut QCoreApplication;
    pub fn QCoreApplication_New2(
        argc: *mut ::std::os::raw::c_int,
        argv: *mut *mut ::std::os::raw::c_char,
        param3: ::std::os::raw::c_int,
    ) -> *mut QCoreApplication;
    pub fn QCoreApplication_MetaObject(
        self_: *const QCoreApplication,
    ) -> *mut QMetaObject;
    pub fn QCoreApplication_Metacast(
        self_: *mut QCoreApplication,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QCoreApplication_Metacall(
        self_: *mut QCoreApplication,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QCoreApplication_Arguments() -> libqt_list;
    pub fn QCoreApplication_SetAttribute(attribute: ::std::os::raw::c_int);
    pub fn QCoreApplication_TestAttribute(attribute: ::std::os::raw::c_int) -> bool;
    pub fn QCoreApplication_SetOrganizationDomain(orgDomain: libqt_string);
    pub fn QCoreApplication_OrganizationDomain() -> libqt_string;
    pub fn QCoreApplication_SetOrganizationName(orgName: libqt_string);
    pub fn QCoreApplication_OrganizationName() -> libqt_string;
    pub fn QCoreApplication_SetApplicationName(application: libqt_string);
    pub fn QCoreApplication_ApplicationName() -> libqt_string;
    pub fn QCoreApplication_SetApplicationVersion(version: libqt_string);
    pub fn QCoreApplication_ApplicationVersion() -> libqt_string;
    pub fn QCoreApplication_SetSetuidAllowed(allow: bool);
    pub fn QCoreApplication_IsSetuidAllowed() -> bool;
    pub fn QCoreApplication_Instance() -> *mut QCoreApplication;
    pub fn QCoreApplication_Exec() -> ::std::os::raw::c_int;
    pub fn QCoreApplication_ProcessEvents();
    pub fn QCoreApplication_ProcessEvents2(
        flags: ::std::os::raw::c_int,
        maxtime: ::std::os::raw::c_int,
    );
    pub fn QCoreApplication_ProcessEvents3(
        flags: ::std::os::raw::c_int,
        deadline: *mut QDeadlineTimer,
    );
    pub fn QCoreApplication_SendEvent(
        receiver: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QCoreApplication_PostEvent(receiver: *mut QObject, event: *mut QEvent);
    pub fn QCoreApplication_SendPostedEvents();
    pub fn QCoreApplication_RemovePostedEvents(receiver: *mut QObject);
    pub fn QCoreApplication_EventDispatcher() -> *mut QAbstractEventDispatcher;
    pub fn QCoreApplication_SetEventDispatcher(
        eventDispatcher: *mut QAbstractEventDispatcher,
    );
    pub fn QCoreApplication_Notify(
        self_: *mut QCoreApplication,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn QCoreApplication_StartingUp() -> bool;
    pub fn QCoreApplication_ClosingDown() -> bool;
    pub fn QCoreApplication_ApplicationDirPath() -> libqt_string;
    pub fn QCoreApplication_ApplicationFilePath() -> libqt_string;
    pub fn QCoreApplication_ApplicationPid() -> ::std::os::raw::c_longlong;
    pub fn QCoreApplication_CheckPermission(
        self_: *mut QCoreApplication,
        permission: *const QPermission,
    ) -> ::std::os::raw::c_int;
    pub fn QCoreApplication_SetLibraryPaths(libraryPaths: libqt_list);
    pub fn QCoreApplication_LibraryPaths() -> libqt_list;
    pub fn QCoreApplication_AddLibraryPath(param1: libqt_string);
    pub fn QCoreApplication_RemoveLibraryPath(param1: libqt_string);
    pub fn QCoreApplication_InstallTranslator(messageFile: *mut QTranslator) -> bool;
    pub fn QCoreApplication_RemoveTranslator(messageFile: *mut QTranslator) -> bool;
    pub fn QCoreApplication_Translate(
        context: *const ::std::os::raw::c_char,
        key: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn QCoreApplication_InstallNativeEventFilter(
        self_: *mut QCoreApplication,
        filterObj: *mut QAbstractNativeEventFilter,
    );
    pub fn QCoreApplication_RemoveNativeEventFilter(
        self_: *mut QCoreApplication,
        filterObj: *mut QAbstractNativeEventFilter,
    );
    pub fn QCoreApplication_IsQuitLockEnabled() -> bool;
    pub fn QCoreApplication_SetQuitLockEnabled(enabled: bool);
    pub fn QCoreApplication_Quit();
    pub fn QCoreApplication_Exit();
    pub fn QCoreApplication_OrganizationNameChanged(self_: *mut QCoreApplication);
    pub fn QCoreApplication_OrganizationDomainChanged(self_: *mut QCoreApplication);
    pub fn QCoreApplication_ApplicationNameChanged(self_: *mut QCoreApplication);
    pub fn QCoreApplication_ApplicationVersionChanged(self_: *mut QCoreApplication);
    pub fn QCoreApplication_Event(
        self_: *mut QCoreApplication,
        param1: *mut QEvent,
    ) -> bool;
    pub fn QCoreApplication_SetAttribute2(attribute: ::std::os::raw::c_int, on: bool);
    pub fn QCoreApplication_ProcessEvents1(flags: ::std::os::raw::c_int);
    pub fn QCoreApplication_PostEvent3(
        receiver: *mut QObject,
        event: *mut QEvent,
        priority: ::std::os::raw::c_int,
    );
    pub fn QCoreApplication_SendPostedEvents1(receiver: *mut QObject);
    pub fn QCoreApplication_SendPostedEvents2(
        receiver: *mut QObject,
        event_type: ::std::os::raw::c_int,
    );
    pub fn QCoreApplication_RemovePostedEvents2(
        receiver: *mut QObject,
        eventType: ::std::os::raw::c_int,
    );
    pub fn QCoreApplication_Translate3(
        context: *const ::std::os::raw::c_char,
        key: *const ::std::os::raw::c_char,
        disambiguation: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn QCoreApplication_Translate4(
        context: *const ::std::os::raw::c_char,
        key: *const ::std::os::raw::c_char,
        disambiguation: *const ::std::os::raw::c_char,
        n: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QCoreApplication_Exit1(retcode: ::std::os::raw::c_int);
    pub fn QCoreApplication_SuperMetaObject(
        self_: *const QCoreApplication,
    ) -> *mut QMetaObject;
    pub fn QCoreApplication_SuperMetacast(
        self_: *mut QCoreApplication,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QCoreApplication_SuperMetacall(
        self_: *mut QCoreApplication,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QCoreApplication_SuperNotify(
        self_: *mut QCoreApplication,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn QCoreApplication_SuperEvent(
        self_: *mut QCoreApplication,
        param1: *mut QEvent,
    ) -> bool;
    pub fn QCoreApplication_EventFilter(
        self_: *mut QCoreApplication,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QCoreApplication_SuperEventFilter(
        self_: *mut QCoreApplication,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QCoreApplication_TimerEvent(
        self_: *mut QCoreApplication,
        event: *mut QTimerEvent,
    );
    pub fn QCoreApplication_SuperTimerEvent(
        self_: *mut QCoreApplication,
        event: *mut QTimerEvent,
    );
    pub fn QCoreApplication_ChildEvent(
        self_: *mut QCoreApplication,
        event: *mut QChildEvent,
    );
    pub fn QCoreApplication_SuperChildEvent(
        self_: *mut QCoreApplication,
        event: *mut QChildEvent,
    );
    pub fn QCoreApplication_CustomEvent(
        self_: *mut QCoreApplication,
        event: *mut QEvent,
    );
    pub fn QCoreApplication_SuperCustomEvent(
        self_: *mut QCoreApplication,
        event: *mut QEvent,
    );
    pub fn QCoreApplication_ConnectNotify(
        self_: *mut QCoreApplication,
        signal: *const QMetaMethod,
    );
    pub fn QCoreApplication_SuperConnectNotify(
        self_: *mut QCoreApplication,
        signal: *const QMetaMethod,
    );
    pub fn QCoreApplication_DisconnectNotify(
        self_: *mut QCoreApplication,
        signal: *const QMetaMethod,
    );
    pub fn QCoreApplication_SuperDisconnectNotify(
        self_: *mut QCoreApplication,
        signal: *const QMetaMethod,
    );
    pub fn QCoreApplication_ResolveInterface(
        self_: *const QCoreApplication,
        name: *const ::std::os::raw::c_char,
        revision: ::std::os::raw::c_int,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QCoreApplication_Sender(self_: *const QCoreApplication) -> *mut QObject;
    pub fn QCoreApplication_SenderSignalIndex(
        self_: *const QCoreApplication,
    ) -> ::std::os::raw::c_int;
    pub fn QCoreApplication_Receivers(
        self_: *const QCoreApplication,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QCoreApplication_IsSignalConnected(
        self_: *const QCoreApplication,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QCoreApplication_Delete(self_: *mut QCoreApplication);
    pub fn qcoreapplication_QAddPreRoutine(param1: isize);
    pub fn qcoreapplication_QAddPostRoutine(param1: isize);
    pub fn qcoreapplication_QRemovePostRoutine(param1: isize);
    pub fn qcoreapplication_QAppName() -> libqt_string;
    pub fn QEvent_New(type_: ::std::os::raw::c_int) -> *mut QEvent;
    pub fn QEvent_Type(self_: *const QEvent) -> ::std::os::raw::c_int;
    pub fn QEvent_Spontaneous(self_: *const QEvent) -> bool;
    pub fn QEvent_SetAccepted(self_: *mut QEvent, accepted: bool);
    pub fn QEvent_IsAccepted(self_: *const QEvent) -> bool;
    pub fn QEvent_Accept(self_: *mut QEvent);
    pub fn QEvent_Ignore(self_: *mut QEvent);
    pub fn QEvent_IsInputEvent(self_: *const QEvent) -> bool;
    pub fn QEvent_IsPointerEvent(self_: *const QEvent) -> bool;
    pub fn QEvent_IsSinglePointEvent(self_: *const QEvent) -> bool;
    pub fn QEvent_RegisterEventType() -> ::std::os::raw::c_int;
    pub fn QEvent_Clone(self_: *const QEvent) -> *mut QEvent;
    pub fn QEvent_RegisterEventType1(
        hint: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QEvent_SuperSetAccepted(self_: *mut QEvent, accepted: bool);
    pub fn QEvent_SuperClone(self_: *const QEvent) -> *mut QEvent;
    pub fn QEvent_Delete(self_: *mut QEvent);
    pub fn QTimerEvent_New(timerId: ::std::os::raw::c_int) -> *mut QTimerEvent;
    pub fn QTimerEvent_New2(timerId: ::std::os::raw::c_int) -> *mut QTimerEvent;
    pub fn QTimerEvent_Clone(self_: *const QTimerEvent) -> *mut QTimerEvent;
    pub fn QTimerEvent_TimerId(self_: *const QTimerEvent) -> ::std::os::raw::c_int;
    pub fn QTimerEvent_Id(self_: *const QTimerEvent) -> ::std::os::raw::c_int;
    pub fn QTimerEvent_SuperClone(self_: *const QTimerEvent) -> *mut QTimerEvent;
    pub fn QTimerEvent_SetAccepted(self_: *mut QTimerEvent, accepted: bool);
    pub fn QTimerEvent_SuperSetAccepted(self_: *mut QTimerEvent, accepted: bool);
    pub fn QTimerEvent_Delete(self_: *mut QTimerEvent);
    pub fn QChildEvent_New(
        type_: ::std::os::raw::c_int,
        child: *mut QObject,
    ) -> *mut QChildEvent;
    pub fn QChildEvent_Clone(self_: *const QChildEvent) -> *mut QChildEvent;
    pub fn QChildEvent_Child(self_: *const QChildEvent) -> *mut QObject;
    pub fn QChildEvent_Added(self_: *const QChildEvent) -> bool;
    pub fn QChildEvent_Polished(self_: *const QChildEvent) -> bool;
    pub fn QChildEvent_Removed(self_: *const QChildEvent) -> bool;
    pub fn QChildEvent_SuperClone(self_: *const QChildEvent) -> *mut QChildEvent;
    pub fn QChildEvent_SetAccepted(self_: *mut QChildEvent, accepted: bool);
    pub fn QChildEvent_SuperSetAccepted(self_: *mut QChildEvent, accepted: bool);
    pub fn QChildEvent_Delete(self_: *mut QChildEvent);
    pub fn QDynamicPropertyChangeEvent_New(
        name: libqt_string,
    ) -> *mut QDynamicPropertyChangeEvent;
    pub fn QDynamicPropertyChangeEvent_Clone(
        self_: *const QDynamicPropertyChangeEvent,
    ) -> *mut QDynamicPropertyChangeEvent;
    pub fn QDynamicPropertyChangeEvent_PropertyName(
        self_: *const QDynamicPropertyChangeEvent,
    ) -> libqt_string;
    pub fn QDynamicPropertyChangeEvent_SuperClone(
        self_: *const QDynamicPropertyChangeEvent,
    ) -> *mut QDynamicPropertyChangeEvent;
    pub fn QDynamicPropertyChangeEvent_SetAccepted(
        self_: *mut QDynamicPropertyChangeEvent,
        accepted: bool,
    );
    pub fn QDynamicPropertyChangeEvent_SuperSetAccepted(
        self_: *mut QDynamicPropertyChangeEvent,
        accepted: bool,
    );
    pub fn QDynamicPropertyChangeEvent_Delete(self_: *mut QDynamicPropertyChangeEvent);
    pub fn KCoreAddons_VersionString() -> libqt_string;
    pub fn KCoreAddons_Version() -> ::std::os::raw::c_uint;
    pub fn KLocalizedString_New() -> *mut KLocalizedString;
    pub fn KLocalizedString_New2(rhs: *const KLocalizedString) -> *mut KLocalizedString;
    pub fn KLocalizedString_OperatorAssign(
        self_: *mut KLocalizedString,
        rhs: *const KLocalizedString,
    );
    pub fn KLocalizedString_IsEmpty(self_: *const KLocalizedString) -> bool;
    pub fn KLocalizedString_ToString(self_: *const KLocalizedString) -> libqt_string;
    pub fn KLocalizedString_ToString2(
        self_: *const KLocalizedString,
        languages: libqt_list,
    ) -> libqt_string;
    pub fn KLocalizedString_ToString3(
        self_: *const KLocalizedString,
        domain: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn KLocalizedString_ToString4(
        self_: *const KLocalizedString,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KLocalizedString_WithLanguages(
        self_: *const KLocalizedString,
        languages: libqt_list,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_WithDomain(
        self_: *const KLocalizedString,
        domain: *const ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_WithFormat(
        self_: *const KLocalizedString,
        format: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs2(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_uint,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs3(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_long,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs4(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_ulong,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs5(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_longlong,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs6(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_ulonglong,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs7(
        self_: *const KLocalizedString,
        a: f64,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs8(
        self_: *const KLocalizedString,
        a: *mut QChar,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs9(
        self_: *const KLocalizedString,
        a: libqt_string,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs10(
        self_: *const KLocalizedString,
        a: *const KLocalizedString,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_InContext(
        self_: *const KLocalizedString,
        key: libqt_string,
        value: libqt_string,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_RelaxSubs(
        self_: *const KLocalizedString,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_IgnoreMarkup(
        self_: *const KLocalizedString,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_UntranslatedText(
        self_: *const KLocalizedString,
    ) -> libqt_string;
    pub fn KLocalizedString_SetApplicationDomain(domain: libqt_string);
    pub fn KLocalizedString_ApplicationDomain() -> libqt_string;
    pub fn KLocalizedString_Languages() -> libqt_list;
    pub fn KLocalizedString_SetLanguages(languages: libqt_list);
    pub fn KLocalizedString_ClearLanguages();
    pub fn KLocalizedString_IsApplicationTranslatedInto(language: libqt_string) -> bool;
    pub fn KLocalizedString_AvailableApplicationTranslations() -> libqt_list;
    pub fn KLocalizedString_AvailableDomainTranslations(
        domain: libqt_string,
    ) -> libqt_list;
    pub fn KLocalizedString_AddDomainLocaleDir(domain: libqt_string, path: libqt_string);
    pub fn KLocalizedString_LocalizedFilePath(filePath: libqt_string) -> libqt_string;
    pub fn KLocalizedString_RemoveAcceleratorMarker(label: libqt_string) -> libqt_string;
    pub fn KLocalizedString_Subs22(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_int,
        fieldWidth: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs32(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_int,
        fieldWidth: ::std::os::raw::c_int,
        base: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs42(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_int,
        fieldWidth: ::std::os::raw::c_int,
        base: ::std::os::raw::c_int,
        fillChar: *mut QChar,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs23(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_uint,
        fieldWidth: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs33(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_uint,
        fieldWidth: ::std::os::raw::c_int,
        base: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs43(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_uint,
        fieldWidth: ::std::os::raw::c_int,
        base: ::std::os::raw::c_int,
        fillChar: *mut QChar,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs24(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_long,
        fieldWidth: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs34(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_long,
        fieldWidth: ::std::os::raw::c_int,
        base: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs44(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_long,
        fieldWidth: ::std::os::raw::c_int,
        base: ::std::os::raw::c_int,
        fillChar: *mut QChar,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs25(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_ulong,
        fieldWidth: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs35(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_ulong,
        fieldWidth: ::std::os::raw::c_int,
        base: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs45(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_ulong,
        fieldWidth: ::std::os::raw::c_int,
        base: ::std::os::raw::c_int,
        fillChar: *mut QChar,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs26(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_longlong,
        fieldWidth: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs36(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_longlong,
        fieldWidth: ::std::os::raw::c_int,
        base: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs46(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_longlong,
        fieldWidth: ::std::os::raw::c_int,
        base: ::std::os::raw::c_int,
        fillChar: *mut QChar,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs27(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_ulonglong,
        fieldWidth: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs37(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_ulonglong,
        fieldWidth: ::std::os::raw::c_int,
        base: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs47(
        self_: *const KLocalizedString,
        a: ::std::os::raw::c_ulonglong,
        fieldWidth: ::std::os::raw::c_int,
        base: ::std::os::raw::c_int,
        fillChar: *mut QChar,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs28(
        self_: *const KLocalizedString,
        a: f64,
        fieldWidth: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs38(
        self_: *const KLocalizedString,
        a: f64,
        fieldWidth: ::std::os::raw::c_int,
        format: ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs48(
        self_: *const KLocalizedString,
        a: f64,
        fieldWidth: ::std::os::raw::c_int,
        format: ::std::os::raw::c_char,
        precision: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs52(
        self_: *const KLocalizedString,
        a: f64,
        fieldWidth: ::std::os::raw::c_int,
        format: ::std::os::raw::c_char,
        precision: ::std::os::raw::c_int,
        fillChar: *mut QChar,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs29(
        self_: *const KLocalizedString,
        a: *mut QChar,
        fieldWidth: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs39(
        self_: *const KLocalizedString,
        a: *mut QChar,
        fieldWidth: ::std::os::raw::c_int,
        fillChar: *mut QChar,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs210(
        self_: *const KLocalizedString,
        a: libqt_string,
        fieldWidth: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs310(
        self_: *const KLocalizedString,
        a: libqt_string,
        fieldWidth: ::std::os::raw::c_int,
        fillChar: *mut QChar,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs211(
        self_: *const KLocalizedString,
        a: *const KLocalizedString,
        fieldWidth: ::std::os::raw::c_int,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Subs311(
        self_: *const KLocalizedString,
        a: *const KLocalizedString,
        fieldWidth: ::std::os::raw::c_int,
        fillChar: *mut QChar,
    ) -> *mut KLocalizedString;
    pub fn KLocalizedString_Delete(self_: *mut KLocalizedString);
    pub fn klocalizedstring_h_Ki18n(
        text: *const ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn klocalizedstring_h_Ki18nc(
        context: *const ::std::os::raw::c_char,
        text: *const ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn klocalizedstring_h_Ki18np(
        singular: *const ::std::os::raw::c_char,
        plural: *const ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn klocalizedstring_h_Ki18ncp(
        context: *const ::std::os::raw::c_char,
        singular: *const ::std::os::raw::c_char,
        plural: *const ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn klocalizedstring_h_Ki18nd(
        domain: *const ::std::os::raw::c_char,
        text: *const ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn klocalizedstring_h_Ki18ndc(
        domain: *const ::std::os::raw::c_char,
        context: *const ::std::os::raw::c_char,
        text: *const ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn klocalizedstring_h_Ki18ndp(
        domain: *const ::std::os::raw::c_char,
        singular: *const ::std::os::raw::c_char,
        plural: *const ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn klocalizedstring_h_Ki18ndcp(
        domain: *const ::std::os::raw::c_char,
        context: *const ::std::os::raw::c_char,
        singular: *const ::std::os::raw::c_char,
        plural: *const ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn klocalizedstring_h_Kxi18n(
        text: *const ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn klocalizedstring_h_Kxi18nc(
        context: *const ::std::os::raw::c_char,
        text: *const ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn klocalizedstring_h_Kxi18np(
        singular: *const ::std::os::raw::c_char,
        plural: *const ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn klocalizedstring_h_Kxi18ncp(
        context: *const ::std::os::raw::c_char,
        singular: *const ::std::os::raw::c_char,
        plural: *const ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn klocalizedstring_h_Kxi18nd(
        domain: *const ::std::os::raw::c_char,
        text: *const ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn klocalizedstring_h_Kxi18ndc(
        domain: *const ::std::os::raw::c_char,
        context: *const ::std::os::raw::c_char,
        text: *const ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn klocalizedstring_h_Kxi18ndp(
        domain: *const ::std::os::raw::c_char,
        singular: *const ::std::os::raw::c_char,
        plural: *const ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn klocalizedstring_h_Kxi18ndcp(
        domain: *const ::std::os::raw::c_char,
        context: *const ::std::os::raw::c_char,
        singular: *const ::std::os::raw::c_char,
        plural: *const ::std::os::raw::c_char,
    ) -> *mut KLocalizedString;
    pub fn klocalizedstring_h_Tr2i18n(
        text: *const ::std::os::raw::c_char,
        comment: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn klocalizedstring_h_Tr2i18nd(
        domain: *const ::std::os::raw::c_char,
        text: *const ::std::os::raw::c_char,
        comment: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn klocalizedstring_h_Tr2xi18n(
        text: *const ::std::os::raw::c_char,
        comment: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn klocalizedstring_h_Tr2xi18nd(
        domain: *const ::std::os::raw::c_char,
        text: *const ::std::os::raw::c_char,
        comment: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn klocalizedstring_h_I18n(text: *const ::std::os::raw::c_char) -> libqt_string;
    pub fn klocalizedstring_h_I18nc(
        context: *const ::std::os::raw::c_char,
        text: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn klocalizedstring_h_I18nd(
        domain: *const ::std::os::raw::c_char,
        text: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn klocalizedstring_h_I18ndc(
        domain: *const ::std::os::raw::c_char,
        context: *const ::std::os::raw::c_char,
        text: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn klocalizedstring_h_Xi18n(text: *const ::std::os::raw::c_char) -> libqt_string;
    pub fn klocalizedstring_h_Xi18nc(
        context: *const ::std::os::raw::c_char,
        text: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn klocalizedstring_h_Xi18nd(
        domain: *const ::std::os::raw::c_char,
        text: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn klocalizedstring_h_Xi18ndc(
        domain: *const ::std::os::raw::c_char,
        context: *const ::std::os::raw::c_char,
        text: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn QKeyCombination_New(other: *const QKeyCombination) -> *mut QKeyCombination;
    pub fn QKeyCombination_New2(other: *mut QKeyCombination) -> *mut QKeyCombination;
    pub fn QKeyCombination_New3() -> *mut QKeyCombination;
    pub fn QKeyCombination_New4(
        modifiers: ::std::os::raw::c_int,
    ) -> *mut QKeyCombination;
    pub fn QKeyCombination_New5(
        modifiers: ::std::os::raw::c_int,
    ) -> *mut QKeyCombination;
    pub fn QKeyCombination_New6(param1: *const QKeyCombination) -> *mut QKeyCombination;
    pub fn QKeyCombination_New7(key: ::std::os::raw::c_int) -> *mut QKeyCombination;
    pub fn QKeyCombination_New8(
        modifiers: ::std::os::raw::c_int,
        key: ::std::os::raw::c_int,
    ) -> *mut QKeyCombination;
    pub fn QKeyCombination_New9(
        modifiers: ::std::os::raw::c_int,
        key: ::std::os::raw::c_int,
    ) -> *mut QKeyCombination;
    pub fn QKeyCombination_CopyAssign(
        self_: *mut QKeyCombination,
        other: *mut QKeyCombination,
    );
    pub fn QKeyCombination_MoveAssign(
        self_: *mut QKeyCombination,
        other: *mut QKeyCombination,
    );
    pub fn QKeyCombination_KeyboardModifiers(
        self_: *const QKeyCombination,
    ) -> ::std::os::raw::c_int;
    pub fn QKeyCombination_Key(self_: *const QKeyCombination) -> ::std::os::raw::c_int;
    pub fn QKeyCombination_FromCombined(
        combined: ::std::os::raw::c_int,
    ) -> *mut QKeyCombination;
    pub fn QKeyCombination_ToCombined(
        self_: *const QKeyCombination,
    ) -> ::std::os::raw::c_int;
    pub fn QKeyCombination_ToInt(self_: *const QKeyCombination) -> ::std::os::raw::c_int;
    pub fn QKeyCombination_Delete(self_: *mut QKeyCombination);
    pub fn QVariant_New() -> *mut QVariant;
    pub fn QVariant_New2(type_: *mut QMetaType) -> *mut QVariant;
    pub fn QVariant_New3(other: *const QVariant) -> *mut QVariant;
    pub fn QVariant_New4(i: ::std::os::raw::c_int) -> *mut QVariant;
    pub fn QVariant_New5(ui: ::std::os::raw::c_uint) -> *mut QVariant;
    pub fn QVariant_New6(ll: ::std::os::raw::c_longlong) -> *mut QVariant;
    pub fn QVariant_New7(ull: ::std::os::raw::c_ulonglong) -> *mut QVariant;
    pub fn QVariant_New8(b: bool) -> *mut QVariant;
    pub fn QVariant_New9(d: f64) -> *mut QVariant;
    pub fn QVariant_New10(f: f32) -> *mut QVariant;
    pub fn QVariant_New11(qchar: *mut QChar) -> *mut QVariant;
    pub fn QVariant_New12(date: *mut QDate) -> *mut QVariant;
    pub fn QVariant_New13(time: *mut QTime) -> *mut QVariant;
    pub fn QVariant_New14(bitarray: *const QBitArray) -> *mut QVariant;
    pub fn QVariant_New15(bytearray: libqt_string) -> *mut QVariant;
    pub fn QVariant_New16(datetime: *const QDateTime) -> *mut QVariant;
    pub fn QVariant_New17(hash: libqt_map) -> *mut QVariant;
    pub fn QVariant_New18(jsonArray: *const QJsonArray) -> *mut QVariant;
    pub fn QVariant_New19(jsonObject: *const QJsonObject) -> *mut QVariant;
    pub fn QVariant_New20(list: libqt_list) -> *mut QVariant;
    pub fn QVariant_New21(locale: *const QLocale) -> *mut QVariant;
    pub fn QVariant_New22(map: libqt_map) -> *mut QVariant;
    pub fn QVariant_New23(re: *const QRegularExpression) -> *mut QVariant;
    pub fn QVariant_New24(string: libqt_string) -> *mut QVariant;
    pub fn QVariant_New25(stringlist: libqt_list) -> *mut QVariant;
    pub fn QVariant_New26(url: *const QUrl) -> *mut QVariant;
    pub fn QVariant_New27(jsonValue: *const QJsonValue) -> *mut QVariant;
    pub fn QVariant_New28(modelIndex: *const QModelIndex) -> *mut QVariant;
    pub fn QVariant_New29(uuid: *mut QUuid) -> *mut QVariant;
    pub fn QVariant_New30(size: *mut QSize) -> *mut QVariant;
    pub fn QVariant_New31(size: *mut QSizeF) -> *mut QVariant;
    pub fn QVariant_New32(pt: *mut QPoint) -> *mut QVariant;
    pub fn QVariant_New33(pt: *mut QPointF) -> *mut QVariant;
    pub fn QVariant_New34(line: *mut QLine) -> *mut QVariant;
    pub fn QVariant_New35(line: *mut QLineF) -> *mut QVariant;
    pub fn QVariant_New36(rect: *mut QRect) -> *mut QVariant;
    pub fn QVariant_New37(rect: *mut QRectF) -> *mut QVariant;
    pub fn QVariant_New38(easing: *const QEasingCurve) -> *mut QVariant;
    pub fn QVariant_New39(jsonDocument: *const QJsonDocument) -> *mut QVariant;
    pub fn QVariant_New40(modelIndex: *const QPersistentModelIndex) -> *mut QVariant;
    pub fn QVariant_New41(str_: *const ::std::os::raw::c_char) -> *mut QVariant;
    pub fn QVariant_New42(string: libqt_string) -> *mut QVariant;
    pub fn QVariant_New43(type_: ::std::os::raw::c_int) -> *mut QVariant;
    pub fn QVariant_New44(
        type_: *mut QMetaType,
        copy: *const ::std::os::raw::c_void,
    ) -> *mut QVariant;
    pub fn QVariant_OperatorAssign(self_: *mut QVariant, other: *const QVariant);
    pub fn QVariant_Swap(self_: *mut QVariant, other: *mut QVariant);
    pub fn QVariant_UserType(self_: *const QVariant) -> ::std::os::raw::c_int;
    pub fn QVariant_TypeId(self_: *const QVariant) -> ::std::os::raw::c_int;
    pub fn QVariant_TypeName(self_: *const QVariant) -> *const ::std::os::raw::c_char;
    pub fn QVariant_MetaType(self_: *const QVariant) -> *mut QMetaType;
    pub fn QVariant_CanConvert(
        self_: *const QVariant,
        targetType: *mut QMetaType,
    ) -> bool;
    pub fn QVariant_Convert(self_: *mut QVariant, type_: *mut QMetaType) -> bool;
    pub fn QVariant_CanView(self_: *const QVariant, targetType: *mut QMetaType) -> bool;
    pub fn QVariant_CanConvert2(
        self_: *const QVariant,
        targetTypeId: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QVariant_Convert2(
        self_: *mut QVariant,
        targetTypeId: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QVariant_IsValid(self_: *const QVariant) -> bool;
    pub fn QVariant_IsNull(self_: *const QVariant) -> bool;
    pub fn QVariant_Clear(self_: *mut QVariant);
    pub fn QVariant_Detach(self_: *mut QVariant);
    pub fn QVariant_IsDetached(self_: *const QVariant) -> bool;
    pub fn QVariant_ToInt(self_: *const QVariant) -> ::std::os::raw::c_int;
    pub fn QVariant_ToUInt(self_: *const QVariant) -> ::std::os::raw::c_uint;
    pub fn QVariant_ToLongLong(self_: *const QVariant) -> ::std::os::raw::c_longlong;
    pub fn QVariant_ToULongLong(self_: *const QVariant) -> ::std::os::raw::c_ulonglong;
    pub fn QVariant_ToBool(self_: *const QVariant) -> bool;
    pub fn QVariant_ToDouble(self_: *const QVariant) -> f64;
    pub fn QVariant_ToFloat(self_: *const QVariant) -> f32;
    pub fn QVariant_ToReal(self_: *const QVariant) -> f64;
    pub fn QVariant_ToByteArray(self_: *const QVariant) -> libqt_string;
    pub fn QVariant_ToBitArray(self_: *const QVariant) -> *mut QBitArray;
    pub fn QVariant_ToString(self_: *const QVariant) -> libqt_string;
    pub fn QVariant_ToStringList(self_: *const QVariant) -> libqt_list;
    pub fn QVariant_ToChar(self_: *const QVariant) -> *mut QChar;
    pub fn QVariant_ToDate(self_: *const QVariant) -> *mut QDate;
    pub fn QVariant_ToTime(self_: *const QVariant) -> *mut QTime;
    pub fn QVariant_ToDateTime(self_: *const QVariant) -> *mut QDateTime;
    pub fn QVariant_ToList(self_: *const QVariant) -> libqt_list;
    pub fn QVariant_ToMap(self_: *const QVariant) -> libqt_map;
    pub fn QVariant_ToHash(self_: *const QVariant) -> libqt_map;
    pub fn QVariant_ToPoint(self_: *const QVariant) -> *mut QPoint;
    pub fn QVariant_ToPointF(self_: *const QVariant) -> *mut QPointF;
    pub fn QVariant_ToRect(self_: *const QVariant) -> *mut QRect;
    pub fn QVariant_ToSize(self_: *const QVariant) -> *mut QSize;
    pub fn QVariant_ToSizeF(self_: *const QVariant) -> *mut QSizeF;
    pub fn QVariant_ToLine(self_: *const QVariant) -> *mut QLine;
    pub fn QVariant_ToLineF(self_: *const QVariant) -> *mut QLineF;
    pub fn QVariant_ToRectF(self_: *const QVariant) -> *mut QRectF;
    pub fn QVariant_ToLocale(self_: *const QVariant) -> *mut QLocale;
    pub fn QVariant_ToRegularExpression(
        self_: *const QVariant,
    ) -> *mut QRegularExpression;
    pub fn QVariant_ToEasingCurve(self_: *const QVariant) -> *mut QEasingCurve;
    pub fn QVariant_ToUuid(self_: *const QVariant) -> *mut QUuid;
    pub fn QVariant_ToUrl(self_: *const QVariant) -> *mut QUrl;
    pub fn QVariant_ToJsonValue(self_: *const QVariant) -> *mut QJsonValue;
    pub fn QVariant_ToJsonObject(self_: *const QVariant) -> *mut QJsonObject;
    pub fn QVariant_ToJsonArray(self_: *const QVariant) -> *mut QJsonArray;
    pub fn QVariant_ToJsonDocument(self_: *const QVariant) -> *mut QJsonDocument;
    pub fn QVariant_ToModelIndex(self_: *const QVariant) -> *mut QModelIndex;
    pub fn QVariant_ToPersistentModelIndex(
        self_: *const QVariant,
    ) -> *mut QPersistentModelIndex;
    pub fn QVariant_Load(self_: *mut QVariant, ds: *mut QDataStream);
    pub fn QVariant_Save(self_: *const QVariant, ds: *mut QDataStream);
    pub fn QVariant_Type(self_: *const QVariant) -> ::std::os::raw::c_int;
    pub fn QVariant_TypeToName(
        typeId: ::std::os::raw::c_int,
    ) -> *const ::std::os::raw::c_char;
    pub fn QVariant_NameToType(
        name: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QVariant_Data(self_: *mut QVariant) -> *mut ::std::os::raw::c_void;
    pub fn QVariant_ConstData(self_: *const QVariant) -> *const ::std::os::raw::c_void;
    pub fn QVariant_Data2(self_: *const QVariant) -> *const ::std::os::raw::c_void;
    pub fn QVariant_SetValue(self_: *mut QVariant, avalue: *const QVariant);
    pub fn QVariant_FromMetaType(type_: *mut QMetaType) -> *mut QVariant;
    pub fn QVariant_Compare(
        lhs: *const QVariant,
        rhs: *const QVariant,
    ) -> *mut QPartialOrdering;
    pub fn QVariant_ToInt1(
        self_: *const QVariant,
        ok: *mut bool,
    ) -> ::std::os::raw::c_int;
    pub fn QVariant_ToUInt1(
        self_: *const QVariant,
        ok: *mut bool,
    ) -> ::std::os::raw::c_uint;
    pub fn QVariant_ToLongLong1(
        self_: *const QVariant,
        ok: *mut bool,
    ) -> ::std::os::raw::c_longlong;
    pub fn QVariant_ToULongLong1(
        self_: *const QVariant,
        ok: *mut bool,
    ) -> ::std::os::raw::c_ulonglong;
    pub fn QVariant_ToDouble1(self_: *const QVariant, ok: *mut bool) -> f64;
    pub fn QVariant_ToFloat1(self_: *const QVariant, ok: *mut bool) -> f32;
    pub fn QVariant_ToReal1(self_: *const QVariant, ok: *mut bool) -> f64;
    pub fn QVariant_FromMetaType2(
        type_: *mut QMetaType,
        copy: *const ::std::os::raw::c_void,
    ) -> *mut QVariant;
    pub fn QVariant_Delete(self_: *mut QVariant);
    pub fn QModelRoleData_New(role: ::std::os::raw::c_int) -> *mut QModelRoleData;
    pub fn QModelRoleData_New2(param1: *const QModelRoleData) -> *mut QModelRoleData;
    pub fn QModelRoleData_Role(self_: *const QModelRoleData) -> ::std::os::raw::c_int;
    pub fn QModelRoleData_Data(self_: *mut QModelRoleData) -> *mut QVariant;
    pub fn QModelRoleData_Data2(self_: *const QModelRoleData) -> *mut QVariant;
    pub fn QModelRoleData_ClearData(self_: *mut QModelRoleData);
    pub fn QModelRoleData_OperatorAssign(
        self_: *mut QModelRoleData,
        param1: *const QModelRoleData,
    );
    pub fn QModelRoleData_Delete(self_: *mut QModelRoleData);
    pub fn QModelRoleDataSpan_New(
        other: *const QModelRoleDataSpan,
    ) -> *mut QModelRoleDataSpan;
    pub fn QModelRoleDataSpan_New2(
        other: *mut QModelRoleDataSpan,
    ) -> *mut QModelRoleDataSpan;
    pub fn QModelRoleDataSpan_New3() -> *mut QModelRoleDataSpan;
    pub fn QModelRoleDataSpan_New4(
        modelRoleData: *mut QModelRoleData,
    ) -> *mut QModelRoleDataSpan;
    pub fn QModelRoleDataSpan_New5(
        modelRoleData: *mut QModelRoleData,
        len: isize,
    ) -> *mut QModelRoleDataSpan;
    pub fn QModelRoleDataSpan_New6(
        param1: *const QModelRoleDataSpan,
    ) -> *mut QModelRoleDataSpan;
    pub fn QModelRoleDataSpan_CopyAssign(
        self_: *mut QModelRoleDataSpan,
        other: *mut QModelRoleDataSpan,
    );
    pub fn QModelRoleDataSpan_MoveAssign(
        self_: *mut QModelRoleDataSpan,
        other: *mut QModelRoleDataSpan,
    );
    pub fn QModelRoleDataSpan_Size(self_: *const QModelRoleDataSpan) -> isize;
    pub fn QModelRoleDataSpan_Length(self_: *const QModelRoleDataSpan) -> isize;
    pub fn QModelRoleDataSpan_Data(
        self_: *const QModelRoleDataSpan,
    ) -> *mut QModelRoleData;
    pub fn QModelRoleDataSpan_Begin(
        self_: *const QModelRoleDataSpan,
    ) -> *mut QModelRoleData;
    pub fn QModelRoleDataSpan_End(
        self_: *const QModelRoleDataSpan,
    ) -> *mut QModelRoleData;
    pub fn QModelRoleDataSpan_OperatorSubscript(
        self_: *const QModelRoleDataSpan,
        index: isize,
    ) -> *mut QModelRoleData;
    pub fn QModelRoleDataSpan_DataForRole(
        self_: *const QModelRoleDataSpan,
        role: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QModelRoleDataSpan_Delete(self_: *mut QModelRoleDataSpan);
    pub fn QModelIndex_New(other: *const QModelIndex) -> *mut QModelIndex;
    pub fn QModelIndex_New2(other: *mut QModelIndex) -> *mut QModelIndex;
    pub fn QModelIndex_New3() -> *mut QModelIndex;
    pub fn QModelIndex_New4(param1: *const QModelIndex) -> *mut QModelIndex;
    pub fn QModelIndex_CopyAssign(self_: *mut QModelIndex, other: *mut QModelIndex);
    pub fn QModelIndex_MoveAssign(self_: *mut QModelIndex, other: *mut QModelIndex);
    pub fn QModelIndex_Row(self_: *const QModelIndex) -> ::std::os::raw::c_int;
    pub fn QModelIndex_Column(self_: *const QModelIndex) -> ::std::os::raw::c_int;
    pub fn QModelIndex_InternalId(self_: *const QModelIndex) -> usize;
    pub fn QModelIndex_InternalPointer(
        self_: *const QModelIndex,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QModelIndex_ConstInternalPointer(
        self_: *const QModelIndex,
    ) -> *const ::std::os::raw::c_void;
    pub fn QModelIndex_Parent(self_: *const QModelIndex) -> *mut QModelIndex;
    pub fn QModelIndex_Sibling(
        self_: *const QModelIndex,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
    ) -> *mut QModelIndex;
    pub fn QModelIndex_SiblingAtColumn(
        self_: *const QModelIndex,
        column: ::std::os::raw::c_int,
    ) -> *mut QModelIndex;
    pub fn QModelIndex_SiblingAtRow(
        self_: *const QModelIndex,
        row: ::std::os::raw::c_int,
    ) -> *mut QModelIndex;
    pub fn QModelIndex_Data(self_: *const QModelIndex) -> *mut QVariant;
    pub fn QModelIndex_MultiData(
        self_: *const QModelIndex,
        roleDataSpan: *mut QModelRoleDataSpan,
    );
    pub fn QModelIndex_Flags(self_: *const QModelIndex) -> ::std::os::raw::c_int;
    pub fn QModelIndex_Model(self_: *const QModelIndex) -> *mut QAbstractItemModel;
    pub fn QModelIndex_IsValid(self_: *const QModelIndex) -> bool;
    pub fn QModelIndex_Data1(
        self_: *const QModelIndex,
        role: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QModelIndex_Delete(self_: *mut QModelIndex);
    pub fn qabstractitemmodel_QHash(
        index: *const QPersistentModelIndex,
        seed: usize,
    ) -> usize;
    pub fn qabstractitemmodel_QHash2(
        index: *const QPersistentModelIndex,
        seed: usize,
    ) -> usize;
    pub fn qabstractitemmodel_QHash3(index: *const QModelIndex, seed: usize) -> usize;
    pub fn QPersistentModelIndex_New() -> *mut QPersistentModelIndex;
    pub fn QPersistentModelIndex_New2(
        index: *const QModelIndex,
    ) -> *mut QPersistentModelIndex;
    pub fn QPersistentModelIndex_New3(
        other: *const QPersistentModelIndex,
    ) -> *mut QPersistentModelIndex;
    pub fn QPersistentModelIndex_OperatorAssign(
        self_: *mut QPersistentModelIndex,
        other: *const QPersistentModelIndex,
    );
    pub fn QPersistentModelIndex_Swap(
        self_: *mut QPersistentModelIndex,
        other: *mut QPersistentModelIndex,
    );
    pub fn QPersistentModelIndex_OperatorAssign2(
        self_: *mut QPersistentModelIndex,
        other: *const QModelIndex,
    );
    pub fn QPersistentModelIndex_ToQModelIndex(
        self_: *const QPersistentModelIndex,
    ) -> *mut QModelIndex;
    pub fn QPersistentModelIndex_Row(
        self_: *const QPersistentModelIndex,
    ) -> ::std::os::raw::c_int;
    pub fn QPersistentModelIndex_Column(
        self_: *const QPersistentModelIndex,
    ) -> ::std::os::raw::c_int;
    pub fn QPersistentModelIndex_InternalPointer(
        self_: *const QPersistentModelIndex,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QPersistentModelIndex_ConstInternalPointer(
        self_: *const QPersistentModelIndex,
    ) -> *const ::std::os::raw::c_void;
    pub fn QPersistentModelIndex_InternalId(
        self_: *const QPersistentModelIndex,
    ) -> usize;
    pub fn QPersistentModelIndex_Parent(
        self_: *const QPersistentModelIndex,
    ) -> *mut QModelIndex;
    pub fn QPersistentModelIndex_Sibling(
        self_: *const QPersistentModelIndex,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
    ) -> *mut QModelIndex;
    pub fn QPersistentModelIndex_Data(
        self_: *const QPersistentModelIndex,
    ) -> *mut QVariant;
    pub fn QPersistentModelIndex_MultiData(
        self_: *const QPersistentModelIndex,
        roleDataSpan: *mut QModelRoleDataSpan,
    );
    pub fn QPersistentModelIndex_Flags(
        self_: *const QPersistentModelIndex,
    ) -> ::std::os::raw::c_int;
    pub fn QPersistentModelIndex_Model(
        self_: *const QPersistentModelIndex,
    ) -> *mut QAbstractItemModel;
    pub fn QPersistentModelIndex_IsValid(self_: *const QPersistentModelIndex) -> bool;
    pub fn QPersistentModelIndex_Data1(
        self_: *const QPersistentModelIndex,
        role: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QPersistentModelIndex_Delete(self_: *mut QPersistentModelIndex);
    pub fn QAbstractItemModel_New() -> *mut QAbstractItemModel;
    pub fn QAbstractItemModel_New2(parent: *mut QObject) -> *mut QAbstractItemModel;
    pub fn QAbstractItemModel_MetaObject(
        self_: *const QAbstractItemModel,
    ) -> *mut QMetaObject;
    pub fn QAbstractItemModel_Metacast(
        self_: *mut QAbstractItemModel,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QAbstractItemModel_Metacall(
        self_: *mut QAbstractItemModel,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemModel_HasIndex(
        self_: *const QAbstractItemModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_Index(
        self_: *const QAbstractItemModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractItemModel_Parent(
        self_: *const QAbstractItemModel,
        child: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractItemModel_Sibling(
        self_: *const QAbstractItemModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        idx: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractItemModel_RowCount(
        self_: *const QAbstractItemModel,
        parent: *const QModelIndex,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemModel_ColumnCount(
        self_: *const QAbstractItemModel,
        parent: *const QModelIndex,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemModel_HasChildren(
        self_: *const QAbstractItemModel,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_Data(
        self_: *const QAbstractItemModel,
        index: *const QModelIndex,
        role: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QAbstractItemModel_SetData(
        self_: *mut QAbstractItemModel,
        index: *const QModelIndex,
        value: *const QVariant,
        role: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_HeaderData(
        self_: *const QAbstractItemModel,
        section: ::std::os::raw::c_int,
        orientation: ::std::os::raw::c_int,
        role: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QAbstractItemModel_SetHeaderData(
        self_: *mut QAbstractItemModel,
        section: ::std::os::raw::c_int,
        orientation: ::std::os::raw::c_int,
        value: *const QVariant,
        role: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_ItemData(
        self_: *const QAbstractItemModel,
        index: *const QModelIndex,
    ) -> libqt_map;
    pub fn QAbstractItemModel_SetItemData(
        self_: *mut QAbstractItemModel,
        index: *const QModelIndex,
        roles: libqt_map,
    ) -> bool;
    pub fn QAbstractItemModel_ClearItemData(
        self_: *mut QAbstractItemModel,
        index: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_MimeTypes(self_: *const QAbstractItemModel) -> libqt_list;
    pub fn QAbstractItemModel_MimeData(
        self_: *const QAbstractItemModel,
        indexes: libqt_list,
    ) -> *mut QMimeData;
    pub fn QAbstractItemModel_CanDropMimeData(
        self_: *const QAbstractItemModel,
        data: *const QMimeData,
        action: ::std::os::raw::c_int,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_DropMimeData(
        self_: *mut QAbstractItemModel,
        data: *const QMimeData,
        action: ::std::os::raw::c_int,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_SupportedDropActions(
        self_: *const QAbstractItemModel,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemModel_SupportedDragActions(
        self_: *const QAbstractItemModel,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemModel_InsertRows(
        self_: *mut QAbstractItemModel,
        row: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_InsertColumns(
        self_: *mut QAbstractItemModel,
        column: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_RemoveRows(
        self_: *mut QAbstractItemModel,
        row: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_RemoveColumns(
        self_: *mut QAbstractItemModel,
        column: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_MoveRows(
        self_: *mut QAbstractItemModel,
        sourceParent: *const QModelIndex,
        sourceRow: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationChild: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_MoveColumns(
        self_: *mut QAbstractItemModel,
        sourceParent: *const QModelIndex,
        sourceColumn: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationChild: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_InsertRow(
        self_: *mut QAbstractItemModel,
        row: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_InsertColumn(
        self_: *mut QAbstractItemModel,
        column: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_RemoveRow(
        self_: *mut QAbstractItemModel,
        row: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_RemoveColumn(
        self_: *mut QAbstractItemModel,
        column: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_MoveRow(
        self_: *mut QAbstractItemModel,
        sourceParent: *const QModelIndex,
        sourceRow: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationChild: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_MoveColumn(
        self_: *mut QAbstractItemModel,
        sourceParent: *const QModelIndex,
        sourceColumn: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationChild: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_FetchMore(
        self_: *mut QAbstractItemModel,
        parent: *const QModelIndex,
    );
    pub fn QAbstractItemModel_CanFetchMore(
        self_: *const QAbstractItemModel,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_Flags(
        self_: *const QAbstractItemModel,
        index: *const QModelIndex,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemModel_Sort(
        self_: *mut QAbstractItemModel,
        column: ::std::os::raw::c_int,
        order: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemModel_Buddy(
        self_: *const QAbstractItemModel,
        index: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractItemModel_Match(
        self_: *const QAbstractItemModel,
        start: *const QModelIndex,
        role: ::std::os::raw::c_int,
        value: *const QVariant,
        hits: ::std::os::raw::c_int,
        flags: ::std::os::raw::c_int,
    ) -> libqt_list;
    pub fn QAbstractItemModel_Span(
        self_: *const QAbstractItemModel,
        index: *const QModelIndex,
    ) -> *mut QSize;
    pub fn QAbstractItemModel_RoleNames(self_: *const QAbstractItemModel) -> libqt_map;
    pub fn QAbstractItemModel_CheckIndex(
        self_: *const QAbstractItemModel,
        index: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_MultiData(
        self_: *const QAbstractItemModel,
        index: *const QModelIndex,
        roleDataSpan: *mut QModelRoleDataSpan,
    );
    pub fn QAbstractItemModel_DataChanged(
        self_: *mut QAbstractItemModel,
        topLeft: *const QModelIndex,
        bottomRight: *const QModelIndex,
    );
    pub fn QAbstractItemModel_HeaderDataChanged(
        self_: *mut QAbstractItemModel,
        orientation: ::std::os::raw::c_int,
        first: ::std::os::raw::c_int,
        last: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemModel_LayoutChanged(self_: *mut QAbstractItemModel);
    pub fn QAbstractItemModel_LayoutAboutToBeChanged(self_: *mut QAbstractItemModel);
    pub fn QAbstractItemModel_Submit(self_: *mut QAbstractItemModel) -> bool;
    pub fn QAbstractItemModel_Revert(self_: *mut QAbstractItemModel);
    pub fn QAbstractItemModel_ResetInternalData(self_: *mut QAbstractItemModel);
    pub fn QAbstractItemModel_HasIndex3(
        self_: *const QAbstractItemModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_InsertRow2(
        self_: *mut QAbstractItemModel,
        row: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_InsertColumn2(
        self_: *mut QAbstractItemModel,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_RemoveRow2(
        self_: *mut QAbstractItemModel,
        row: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_RemoveColumn2(
        self_: *mut QAbstractItemModel,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_CheckIndex2(
        self_: *const QAbstractItemModel,
        index: *const QModelIndex,
        options: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_DataChanged3(
        self_: *mut QAbstractItemModel,
        topLeft: *const QModelIndex,
        bottomRight: *const QModelIndex,
        roles: libqt_list,
    );
    pub fn QAbstractItemModel_LayoutChanged1(
        self_: *mut QAbstractItemModel,
        parents: libqt_list,
    );
    pub fn QAbstractItemModel_LayoutChanged2(
        self_: *mut QAbstractItemModel,
        parents: libqt_list,
        hint: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemModel_LayoutAboutToBeChanged1(
        self_: *mut QAbstractItemModel,
        parents: libqt_list,
    );
    pub fn QAbstractItemModel_LayoutAboutToBeChanged2(
        self_: *mut QAbstractItemModel,
        parents: libqt_list,
        hint: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemModel_SuperMetaObject(
        self_: *const QAbstractItemModel,
    ) -> *mut QMetaObject;
    pub fn QAbstractItemModel_SuperMetacast(
        self_: *mut QAbstractItemModel,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QAbstractItemModel_SuperMetacall(
        self_: *mut QAbstractItemModel,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemModel_SuperSibling(
        self_: *const QAbstractItemModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        idx: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractItemModel_SuperHasChildren(
        self_: *const QAbstractItemModel,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_SuperSetData(
        self_: *mut QAbstractItemModel,
        index: *const QModelIndex,
        value: *const QVariant,
        role: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_SuperHeaderData(
        self_: *const QAbstractItemModel,
        section: ::std::os::raw::c_int,
        orientation: ::std::os::raw::c_int,
        role: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QAbstractItemModel_SuperSetHeaderData(
        self_: *mut QAbstractItemModel,
        section: ::std::os::raw::c_int,
        orientation: ::std::os::raw::c_int,
        value: *const QVariant,
        role: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_SuperItemData(
        self_: *const QAbstractItemModel,
        index: *const QModelIndex,
    ) -> libqt_map;
    pub fn QAbstractItemModel_SuperSetItemData(
        self_: *mut QAbstractItemModel,
        index: *const QModelIndex,
        roles: libqt_map,
    ) -> bool;
    pub fn QAbstractItemModel_SuperClearItemData(
        self_: *mut QAbstractItemModel,
        index: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_SuperMimeTypes(
        self_: *const QAbstractItemModel,
    ) -> libqt_list;
    pub fn QAbstractItemModel_SuperMimeData(
        self_: *const QAbstractItemModel,
        indexes: libqt_list,
    ) -> *mut QMimeData;
    pub fn QAbstractItemModel_SuperCanDropMimeData(
        self_: *const QAbstractItemModel,
        data: *const QMimeData,
        action: ::std::os::raw::c_int,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_SuperDropMimeData(
        self_: *mut QAbstractItemModel,
        data: *const QMimeData,
        action: ::std::os::raw::c_int,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_SuperSupportedDropActions(
        self_: *const QAbstractItemModel,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemModel_SuperSupportedDragActions(
        self_: *const QAbstractItemModel,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemModel_SuperInsertRows(
        self_: *mut QAbstractItemModel,
        row: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_SuperInsertColumns(
        self_: *mut QAbstractItemModel,
        column: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_SuperRemoveRows(
        self_: *mut QAbstractItemModel,
        row: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_SuperRemoveColumns(
        self_: *mut QAbstractItemModel,
        column: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_SuperMoveRows(
        self_: *mut QAbstractItemModel,
        sourceParent: *const QModelIndex,
        sourceRow: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationChild: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_SuperMoveColumns(
        self_: *mut QAbstractItemModel,
        sourceParent: *const QModelIndex,
        sourceColumn: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationChild: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_SuperFetchMore(
        self_: *mut QAbstractItemModel,
        parent: *const QModelIndex,
    );
    pub fn QAbstractItemModel_SuperCanFetchMore(
        self_: *const QAbstractItemModel,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemModel_SuperFlags(
        self_: *const QAbstractItemModel,
        index: *const QModelIndex,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemModel_SuperSort(
        self_: *mut QAbstractItemModel,
        column: ::std::os::raw::c_int,
        order: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemModel_SuperBuddy(
        self_: *const QAbstractItemModel,
        index: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractItemModel_SuperMatch(
        self_: *const QAbstractItemModel,
        start: *const QModelIndex,
        role: ::std::os::raw::c_int,
        value: *const QVariant,
        hits: ::std::os::raw::c_int,
        flags: ::std::os::raw::c_int,
    ) -> libqt_list;
    pub fn QAbstractItemModel_SuperSpan(
        self_: *const QAbstractItemModel,
        index: *const QModelIndex,
    ) -> *mut QSize;
    pub fn QAbstractItemModel_SuperRoleNames(
        self_: *const QAbstractItemModel,
    ) -> libqt_map;
    pub fn QAbstractItemModel_SuperMultiData(
        self_: *const QAbstractItemModel,
        index: *const QModelIndex,
        roleDataSpan: *mut QModelRoleDataSpan,
    );
    pub fn QAbstractItemModel_SuperSubmit(self_: *mut QAbstractItemModel) -> bool;
    pub fn QAbstractItemModel_SuperRevert(self_: *mut QAbstractItemModel);
    pub fn QAbstractItemModel_SuperResetInternalData(self_: *mut QAbstractItemModel);
    pub fn QAbstractItemModel_Event(
        self_: *mut QAbstractItemModel,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractItemModel_SuperEvent(
        self_: *mut QAbstractItemModel,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractItemModel_EventFilter(
        self_: *mut QAbstractItemModel,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractItemModel_SuperEventFilter(
        self_: *mut QAbstractItemModel,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractItemModel_TimerEvent(
        self_: *mut QAbstractItemModel,
        event: *mut QTimerEvent,
    );
    pub fn QAbstractItemModel_SuperTimerEvent(
        self_: *mut QAbstractItemModel,
        event: *mut QTimerEvent,
    );
    pub fn QAbstractItemModel_ChildEvent(
        self_: *mut QAbstractItemModel,
        event: *mut QChildEvent,
    );
    pub fn QAbstractItemModel_SuperChildEvent(
        self_: *mut QAbstractItemModel,
        event: *mut QChildEvent,
    );
    pub fn QAbstractItemModel_CustomEvent(
        self_: *mut QAbstractItemModel,
        event: *mut QEvent,
    );
    pub fn QAbstractItemModel_SuperCustomEvent(
        self_: *mut QAbstractItemModel,
        event: *mut QEvent,
    );
    pub fn QAbstractItemModel_ConnectNotify(
        self_: *mut QAbstractItemModel,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractItemModel_SuperConnectNotify(
        self_: *mut QAbstractItemModel,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractItemModel_DisconnectNotify(
        self_: *mut QAbstractItemModel,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractItemModel_SuperDisconnectNotify(
        self_: *mut QAbstractItemModel,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractItemModel_CreateIndex(
        self_: *const QAbstractItemModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
    ) -> *mut QModelIndex;
    pub fn QAbstractItemModel_CreateIndex2(
        self_: *const QAbstractItemModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        id: usize,
    ) -> *mut QModelIndex;
    pub fn QAbstractItemModel_EncodeData(
        self_: *const QAbstractItemModel,
        indexes: libqt_list,
        stream: *mut QDataStream,
    );
    pub fn QAbstractItemModel_DecodeData(
        self_: *mut QAbstractItemModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
        stream: *mut QDataStream,
    ) -> bool;
    pub fn QAbstractItemModel_BeginInsertRows(
        self_: *mut QAbstractItemModel,
        parent: *const QModelIndex,
        first: ::std::os::raw::c_int,
        last: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemModel_EndInsertRows(self_: *mut QAbstractItemModel);
    pub fn QAbstractItemModel_BeginRemoveRows(
        self_: *mut QAbstractItemModel,
        parent: *const QModelIndex,
        first: ::std::os::raw::c_int,
        last: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemModel_EndRemoveRows(self_: *mut QAbstractItemModel);
    pub fn QAbstractItemModel_BeginMoveRows(
        self_: *mut QAbstractItemModel,
        sourceParent: *const QModelIndex,
        sourceFirst: ::std::os::raw::c_int,
        sourceLast: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationRow: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_EndMoveRows(self_: *mut QAbstractItemModel);
    pub fn QAbstractItemModel_BeginInsertColumns(
        self_: *mut QAbstractItemModel,
        parent: *const QModelIndex,
        first: ::std::os::raw::c_int,
        last: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemModel_EndInsertColumns(self_: *mut QAbstractItemModel);
    pub fn QAbstractItemModel_BeginRemoveColumns(
        self_: *mut QAbstractItemModel,
        parent: *const QModelIndex,
        first: ::std::os::raw::c_int,
        last: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemModel_EndRemoveColumns(self_: *mut QAbstractItemModel);
    pub fn QAbstractItemModel_BeginMoveColumns(
        self_: *mut QAbstractItemModel,
        sourceParent: *const QModelIndex,
        sourceFirst: ::std::os::raw::c_int,
        sourceLast: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationColumn: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractItemModel_EndMoveColumns(self_: *mut QAbstractItemModel);
    pub fn QAbstractItemModel_BeginResetModel(self_: *mut QAbstractItemModel);
    pub fn QAbstractItemModel_EndResetModel(self_: *mut QAbstractItemModel);
    pub fn QAbstractItemModel_ChangePersistentIndex(
        self_: *mut QAbstractItemModel,
        from: *const QModelIndex,
        to: *const QModelIndex,
    );
    pub fn QAbstractItemModel_ChangePersistentIndexList(
        self_: *mut QAbstractItemModel,
        from: libqt_list,
        to: libqt_list,
    );
    pub fn QAbstractItemModel_PersistentIndexList(
        self_: *const QAbstractItemModel,
    ) -> libqt_list;
    pub fn QAbstractItemModel_CreateIndex3(
        self_: *const QAbstractItemModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        data: *const ::std::os::raw::c_void,
    ) -> *mut QModelIndex;
    pub fn QAbstractItemModel_Sender(self_: *const QAbstractItemModel) -> *mut QObject;
    pub fn QAbstractItemModel_SenderSignalIndex(
        self_: *const QAbstractItemModel,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemModel_Receivers(
        self_: *const QAbstractItemModel,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemModel_IsSignalConnected(
        self_: *const QAbstractItemModel,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QAbstractItemModel_Delete(self_: *mut QAbstractItemModel);
    pub fn QAbstractTableModel_New() -> *mut QAbstractTableModel;
    pub fn QAbstractTableModel_New2(parent: *mut QObject) -> *mut QAbstractTableModel;
    pub fn QAbstractTableModel_MetaObject(
        self_: *const QAbstractTableModel,
    ) -> *mut QMetaObject;
    pub fn QAbstractTableModel_Metacast(
        self_: *mut QAbstractTableModel,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QAbstractTableModel_Metacall(
        self_: *mut QAbstractTableModel,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractTableModel_Index(
        self_: *const QAbstractTableModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractTableModel_Sibling(
        self_: *const QAbstractTableModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        idx: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractTableModel_DropMimeData(
        self_: *mut QAbstractTableModel,
        data: *const QMimeData,
        action: ::std::os::raw::c_int,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractTableModel_Flags(
        self_: *const QAbstractTableModel,
        index: *const QModelIndex,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractTableModel_SuperMetaObject(
        self_: *const QAbstractTableModel,
    ) -> *mut QMetaObject;
    pub fn QAbstractTableModel_SuperMetacast(
        self_: *mut QAbstractTableModel,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QAbstractTableModel_SuperMetacall(
        self_: *mut QAbstractTableModel,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractTableModel_SuperIndex(
        self_: *const QAbstractTableModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractTableModel_SuperSibling(
        self_: *const QAbstractTableModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        idx: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractTableModel_SuperDropMimeData(
        self_: *mut QAbstractTableModel,
        data: *const QMimeData,
        action: ::std::os::raw::c_int,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractTableModel_SuperFlags(
        self_: *const QAbstractTableModel,
        index: *const QModelIndex,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractTableModel_RowCount(
        self_: *const QAbstractTableModel,
        parent: *const QModelIndex,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractTableModel_ColumnCount(
        self_: *const QAbstractTableModel,
        parent: *const QModelIndex,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractTableModel_Data(
        self_: *const QAbstractTableModel,
        index: *const QModelIndex,
        role: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QAbstractTableModel_SetData(
        self_: *mut QAbstractTableModel,
        index: *const QModelIndex,
        value: *const QVariant,
        role: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractTableModel_SuperSetData(
        self_: *mut QAbstractTableModel,
        index: *const QModelIndex,
        value: *const QVariant,
        role: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractTableModel_HeaderData(
        self_: *const QAbstractTableModel,
        section: ::std::os::raw::c_int,
        orientation: ::std::os::raw::c_int,
        role: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QAbstractTableModel_SuperHeaderData(
        self_: *const QAbstractTableModel,
        section: ::std::os::raw::c_int,
        orientation: ::std::os::raw::c_int,
        role: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QAbstractTableModel_SetHeaderData(
        self_: *mut QAbstractTableModel,
        section: ::std::os::raw::c_int,
        orientation: ::std::os::raw::c_int,
        value: *const QVariant,
        role: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractTableModel_SuperSetHeaderData(
        self_: *mut QAbstractTableModel,
        section: ::std::os::raw::c_int,
        orientation: ::std::os::raw::c_int,
        value: *const QVariant,
        role: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractTableModel_ItemData(
        self_: *const QAbstractTableModel,
        index: *const QModelIndex,
    ) -> libqt_map;
    pub fn QAbstractTableModel_SuperItemData(
        self_: *const QAbstractTableModel,
        index: *const QModelIndex,
    ) -> libqt_map;
    pub fn QAbstractTableModel_SetItemData(
        self_: *mut QAbstractTableModel,
        index: *const QModelIndex,
        roles: libqt_map,
    ) -> bool;
    pub fn QAbstractTableModel_SuperSetItemData(
        self_: *mut QAbstractTableModel,
        index: *const QModelIndex,
        roles: libqt_map,
    ) -> bool;
    pub fn QAbstractTableModel_ClearItemData(
        self_: *mut QAbstractTableModel,
        index: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractTableModel_SuperClearItemData(
        self_: *mut QAbstractTableModel,
        index: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractTableModel_MimeTypes(
        self_: *const QAbstractTableModel,
    ) -> libqt_list;
    pub fn QAbstractTableModel_SuperMimeTypes(
        self_: *const QAbstractTableModel,
    ) -> libqt_list;
    pub fn QAbstractTableModel_MimeData(
        self_: *const QAbstractTableModel,
        indexes: libqt_list,
    ) -> *mut QMimeData;
    pub fn QAbstractTableModel_SuperMimeData(
        self_: *const QAbstractTableModel,
        indexes: libqt_list,
    ) -> *mut QMimeData;
    pub fn QAbstractTableModel_CanDropMimeData(
        self_: *const QAbstractTableModel,
        data: *const QMimeData,
        action: ::std::os::raw::c_int,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractTableModel_SuperCanDropMimeData(
        self_: *const QAbstractTableModel,
        data: *const QMimeData,
        action: ::std::os::raw::c_int,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractTableModel_SupportedDropActions(
        self_: *const QAbstractTableModel,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractTableModel_SuperSupportedDropActions(
        self_: *const QAbstractTableModel,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractTableModel_SupportedDragActions(
        self_: *const QAbstractTableModel,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractTableModel_SuperSupportedDragActions(
        self_: *const QAbstractTableModel,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractTableModel_InsertRows(
        self_: *mut QAbstractTableModel,
        row: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractTableModel_SuperInsertRows(
        self_: *mut QAbstractTableModel,
        row: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractTableModel_InsertColumns(
        self_: *mut QAbstractTableModel,
        column: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractTableModel_SuperInsertColumns(
        self_: *mut QAbstractTableModel,
        column: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractTableModel_RemoveRows(
        self_: *mut QAbstractTableModel,
        row: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractTableModel_SuperRemoveRows(
        self_: *mut QAbstractTableModel,
        row: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractTableModel_RemoveColumns(
        self_: *mut QAbstractTableModel,
        column: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractTableModel_SuperRemoveColumns(
        self_: *mut QAbstractTableModel,
        column: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractTableModel_MoveRows(
        self_: *mut QAbstractTableModel,
        sourceParent: *const QModelIndex,
        sourceRow: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationChild: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractTableModel_SuperMoveRows(
        self_: *mut QAbstractTableModel,
        sourceParent: *const QModelIndex,
        sourceRow: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationChild: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractTableModel_MoveColumns(
        self_: *mut QAbstractTableModel,
        sourceParent: *const QModelIndex,
        sourceColumn: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationChild: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractTableModel_SuperMoveColumns(
        self_: *mut QAbstractTableModel,
        sourceParent: *const QModelIndex,
        sourceColumn: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationChild: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractTableModel_FetchMore(
        self_: *mut QAbstractTableModel,
        parent: *const QModelIndex,
    );
    pub fn QAbstractTableModel_SuperFetchMore(
        self_: *mut QAbstractTableModel,
        parent: *const QModelIndex,
    );
    pub fn QAbstractTableModel_CanFetchMore(
        self_: *const QAbstractTableModel,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractTableModel_SuperCanFetchMore(
        self_: *const QAbstractTableModel,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractTableModel_Sort(
        self_: *mut QAbstractTableModel,
        column: ::std::os::raw::c_int,
        order: ::std::os::raw::c_int,
    );
    pub fn QAbstractTableModel_SuperSort(
        self_: *mut QAbstractTableModel,
        column: ::std::os::raw::c_int,
        order: ::std::os::raw::c_int,
    );
    pub fn QAbstractTableModel_Buddy(
        self_: *const QAbstractTableModel,
        index: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractTableModel_SuperBuddy(
        self_: *const QAbstractTableModel,
        index: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractTableModel_Match(
        self_: *const QAbstractTableModel,
        start: *const QModelIndex,
        role: ::std::os::raw::c_int,
        value: *const QVariant,
        hits: ::std::os::raw::c_int,
        flags: ::std::os::raw::c_int,
    ) -> libqt_list;
    pub fn QAbstractTableModel_SuperMatch(
        self_: *const QAbstractTableModel,
        start: *const QModelIndex,
        role: ::std::os::raw::c_int,
        value: *const QVariant,
        hits: ::std::os::raw::c_int,
        flags: ::std::os::raw::c_int,
    ) -> libqt_list;
    pub fn QAbstractTableModel_Span(
        self_: *const QAbstractTableModel,
        index: *const QModelIndex,
    ) -> *mut QSize;
    pub fn QAbstractTableModel_SuperSpan(
        self_: *const QAbstractTableModel,
        index: *const QModelIndex,
    ) -> *mut QSize;
    pub fn QAbstractTableModel_RoleNames(self_: *const QAbstractTableModel) -> libqt_map;
    pub fn QAbstractTableModel_SuperRoleNames(
        self_: *const QAbstractTableModel,
    ) -> libqt_map;
    pub fn QAbstractTableModel_MultiData(
        self_: *const QAbstractTableModel,
        index: *const QModelIndex,
        roleDataSpan: *mut QModelRoleDataSpan,
    );
    pub fn QAbstractTableModel_SuperMultiData(
        self_: *const QAbstractTableModel,
        index: *const QModelIndex,
        roleDataSpan: *mut QModelRoleDataSpan,
    );
    pub fn QAbstractTableModel_Submit(self_: *mut QAbstractTableModel) -> bool;
    pub fn QAbstractTableModel_SuperSubmit(self_: *mut QAbstractTableModel) -> bool;
    pub fn QAbstractTableModel_Revert(self_: *mut QAbstractTableModel);
    pub fn QAbstractTableModel_SuperRevert(self_: *mut QAbstractTableModel);
    pub fn QAbstractTableModel_ResetInternalData(self_: *mut QAbstractTableModel);
    pub fn QAbstractTableModel_SuperResetInternalData(self_: *mut QAbstractTableModel);
    pub fn QAbstractTableModel_Event(
        self_: *mut QAbstractTableModel,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractTableModel_SuperEvent(
        self_: *mut QAbstractTableModel,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractTableModel_EventFilter(
        self_: *mut QAbstractTableModel,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractTableModel_SuperEventFilter(
        self_: *mut QAbstractTableModel,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractTableModel_TimerEvent(
        self_: *mut QAbstractTableModel,
        event: *mut QTimerEvent,
    );
    pub fn QAbstractTableModel_SuperTimerEvent(
        self_: *mut QAbstractTableModel,
        event: *mut QTimerEvent,
    );
    pub fn QAbstractTableModel_ChildEvent(
        self_: *mut QAbstractTableModel,
        event: *mut QChildEvent,
    );
    pub fn QAbstractTableModel_SuperChildEvent(
        self_: *mut QAbstractTableModel,
        event: *mut QChildEvent,
    );
    pub fn QAbstractTableModel_CustomEvent(
        self_: *mut QAbstractTableModel,
        event: *mut QEvent,
    );
    pub fn QAbstractTableModel_SuperCustomEvent(
        self_: *mut QAbstractTableModel,
        event: *mut QEvent,
    );
    pub fn QAbstractTableModel_ConnectNotify(
        self_: *mut QAbstractTableModel,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractTableModel_SuperConnectNotify(
        self_: *mut QAbstractTableModel,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractTableModel_DisconnectNotify(
        self_: *mut QAbstractTableModel,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractTableModel_SuperDisconnectNotify(
        self_: *mut QAbstractTableModel,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractTableModel_CreateIndex(
        self_: *const QAbstractTableModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
    ) -> *mut QModelIndex;
    pub fn QAbstractTableModel_EncodeData(
        self_: *const QAbstractTableModel,
        indexes: libqt_list,
        stream: *mut QDataStream,
    );
    pub fn QAbstractTableModel_DecodeData(
        self_: *mut QAbstractTableModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
        stream: *mut QDataStream,
    ) -> bool;
    pub fn QAbstractTableModel_BeginInsertRows(
        self_: *mut QAbstractTableModel,
        parent: *const QModelIndex,
        first: ::std::os::raw::c_int,
        last: ::std::os::raw::c_int,
    );
    pub fn QAbstractTableModel_EndInsertRows(self_: *mut QAbstractTableModel);
    pub fn QAbstractTableModel_BeginRemoveRows(
        self_: *mut QAbstractTableModel,
        parent: *const QModelIndex,
        first: ::std::os::raw::c_int,
        last: ::std::os::raw::c_int,
    );
    pub fn QAbstractTableModel_EndRemoveRows(self_: *mut QAbstractTableModel);
    pub fn QAbstractTableModel_BeginMoveRows(
        self_: *mut QAbstractTableModel,
        sourceParent: *const QModelIndex,
        sourceFirst: ::std::os::raw::c_int,
        sourceLast: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationRow: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractTableModel_EndMoveRows(self_: *mut QAbstractTableModel);
    pub fn QAbstractTableModel_BeginInsertColumns(
        self_: *mut QAbstractTableModel,
        parent: *const QModelIndex,
        first: ::std::os::raw::c_int,
        last: ::std::os::raw::c_int,
    );
    pub fn QAbstractTableModel_EndInsertColumns(self_: *mut QAbstractTableModel);
    pub fn QAbstractTableModel_BeginRemoveColumns(
        self_: *mut QAbstractTableModel,
        parent: *const QModelIndex,
        first: ::std::os::raw::c_int,
        last: ::std::os::raw::c_int,
    );
    pub fn QAbstractTableModel_EndRemoveColumns(self_: *mut QAbstractTableModel);
    pub fn QAbstractTableModel_BeginMoveColumns(
        self_: *mut QAbstractTableModel,
        sourceParent: *const QModelIndex,
        sourceFirst: ::std::os::raw::c_int,
        sourceLast: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationColumn: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractTableModel_EndMoveColumns(self_: *mut QAbstractTableModel);
    pub fn QAbstractTableModel_BeginResetModel(self_: *mut QAbstractTableModel);
    pub fn QAbstractTableModel_EndResetModel(self_: *mut QAbstractTableModel);
    pub fn QAbstractTableModel_ChangePersistentIndex(
        self_: *mut QAbstractTableModel,
        from: *const QModelIndex,
        to: *const QModelIndex,
    );
    pub fn QAbstractTableModel_ChangePersistentIndexList(
        self_: *mut QAbstractTableModel,
        from: libqt_list,
        to: libqt_list,
    );
    pub fn QAbstractTableModel_PersistentIndexList(
        self_: *const QAbstractTableModel,
    ) -> libqt_list;
    pub fn QAbstractTableModel_Sender(self_: *const QAbstractTableModel) -> *mut QObject;
    pub fn QAbstractTableModel_SenderSignalIndex(
        self_: *const QAbstractTableModel,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractTableModel_Receivers(
        self_: *const QAbstractTableModel,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractTableModel_IsSignalConnected(
        self_: *const QAbstractTableModel,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QAbstractTableModel_Delete(self_: *mut QAbstractTableModel);
    pub fn QAbstractListModel_New() -> *mut QAbstractListModel;
    pub fn QAbstractListModel_New2(parent: *mut QObject) -> *mut QAbstractListModel;
    pub fn QAbstractListModel_MetaObject(
        self_: *const QAbstractListModel,
    ) -> *mut QMetaObject;
    pub fn QAbstractListModel_Metacast(
        self_: *mut QAbstractListModel,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QAbstractListModel_Metacall(
        self_: *mut QAbstractListModel,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractListModel_Index(
        self_: *const QAbstractListModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractListModel_Sibling(
        self_: *const QAbstractListModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        idx: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractListModel_DropMimeData(
        self_: *mut QAbstractListModel,
        data: *const QMimeData,
        action: ::std::os::raw::c_int,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractListModel_Flags(
        self_: *const QAbstractListModel,
        index: *const QModelIndex,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractListModel_SuperMetaObject(
        self_: *const QAbstractListModel,
    ) -> *mut QMetaObject;
    pub fn QAbstractListModel_SuperMetacast(
        self_: *mut QAbstractListModel,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QAbstractListModel_SuperMetacall(
        self_: *mut QAbstractListModel,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractListModel_SuperIndex(
        self_: *const QAbstractListModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractListModel_SuperSibling(
        self_: *const QAbstractListModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        idx: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractListModel_SuperDropMimeData(
        self_: *mut QAbstractListModel,
        data: *const QMimeData,
        action: ::std::os::raw::c_int,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractListModel_SuperFlags(
        self_: *const QAbstractListModel,
        index: *const QModelIndex,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractListModel_RowCount(
        self_: *const QAbstractListModel,
        parent: *const QModelIndex,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractListModel_Data(
        self_: *const QAbstractListModel,
        index: *const QModelIndex,
        role: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QAbstractListModel_SetData(
        self_: *mut QAbstractListModel,
        index: *const QModelIndex,
        value: *const QVariant,
        role: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractListModel_SuperSetData(
        self_: *mut QAbstractListModel,
        index: *const QModelIndex,
        value: *const QVariant,
        role: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractListModel_HeaderData(
        self_: *const QAbstractListModel,
        section: ::std::os::raw::c_int,
        orientation: ::std::os::raw::c_int,
        role: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QAbstractListModel_SuperHeaderData(
        self_: *const QAbstractListModel,
        section: ::std::os::raw::c_int,
        orientation: ::std::os::raw::c_int,
        role: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QAbstractListModel_SetHeaderData(
        self_: *mut QAbstractListModel,
        section: ::std::os::raw::c_int,
        orientation: ::std::os::raw::c_int,
        value: *const QVariant,
        role: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractListModel_SuperSetHeaderData(
        self_: *mut QAbstractListModel,
        section: ::std::os::raw::c_int,
        orientation: ::std::os::raw::c_int,
        value: *const QVariant,
        role: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractListModel_ItemData(
        self_: *const QAbstractListModel,
        index: *const QModelIndex,
    ) -> libqt_map;
    pub fn QAbstractListModel_SuperItemData(
        self_: *const QAbstractListModel,
        index: *const QModelIndex,
    ) -> libqt_map;
    pub fn QAbstractListModel_SetItemData(
        self_: *mut QAbstractListModel,
        index: *const QModelIndex,
        roles: libqt_map,
    ) -> bool;
    pub fn QAbstractListModel_SuperSetItemData(
        self_: *mut QAbstractListModel,
        index: *const QModelIndex,
        roles: libqt_map,
    ) -> bool;
    pub fn QAbstractListModel_ClearItemData(
        self_: *mut QAbstractListModel,
        index: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractListModel_SuperClearItemData(
        self_: *mut QAbstractListModel,
        index: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractListModel_MimeTypes(self_: *const QAbstractListModel) -> libqt_list;
    pub fn QAbstractListModel_SuperMimeTypes(
        self_: *const QAbstractListModel,
    ) -> libqt_list;
    pub fn QAbstractListModel_MimeData(
        self_: *const QAbstractListModel,
        indexes: libqt_list,
    ) -> *mut QMimeData;
    pub fn QAbstractListModel_SuperMimeData(
        self_: *const QAbstractListModel,
        indexes: libqt_list,
    ) -> *mut QMimeData;
    pub fn QAbstractListModel_CanDropMimeData(
        self_: *const QAbstractListModel,
        data: *const QMimeData,
        action: ::std::os::raw::c_int,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractListModel_SuperCanDropMimeData(
        self_: *const QAbstractListModel,
        data: *const QMimeData,
        action: ::std::os::raw::c_int,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractListModel_SupportedDropActions(
        self_: *const QAbstractListModel,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractListModel_SuperSupportedDropActions(
        self_: *const QAbstractListModel,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractListModel_SupportedDragActions(
        self_: *const QAbstractListModel,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractListModel_SuperSupportedDragActions(
        self_: *const QAbstractListModel,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractListModel_InsertRows(
        self_: *mut QAbstractListModel,
        row: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractListModel_SuperInsertRows(
        self_: *mut QAbstractListModel,
        row: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractListModel_InsertColumns(
        self_: *mut QAbstractListModel,
        column: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractListModel_SuperInsertColumns(
        self_: *mut QAbstractListModel,
        column: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractListModel_RemoveRows(
        self_: *mut QAbstractListModel,
        row: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractListModel_SuperRemoveRows(
        self_: *mut QAbstractListModel,
        row: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractListModel_RemoveColumns(
        self_: *mut QAbstractListModel,
        column: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractListModel_SuperRemoveColumns(
        self_: *mut QAbstractListModel,
        column: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractListModel_MoveRows(
        self_: *mut QAbstractListModel,
        sourceParent: *const QModelIndex,
        sourceRow: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationChild: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractListModel_SuperMoveRows(
        self_: *mut QAbstractListModel,
        sourceParent: *const QModelIndex,
        sourceRow: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationChild: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractListModel_MoveColumns(
        self_: *mut QAbstractListModel,
        sourceParent: *const QModelIndex,
        sourceColumn: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationChild: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractListModel_SuperMoveColumns(
        self_: *mut QAbstractListModel,
        sourceParent: *const QModelIndex,
        sourceColumn: ::std::os::raw::c_int,
        count: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationChild: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractListModel_FetchMore(
        self_: *mut QAbstractListModel,
        parent: *const QModelIndex,
    );
    pub fn QAbstractListModel_SuperFetchMore(
        self_: *mut QAbstractListModel,
        parent: *const QModelIndex,
    );
    pub fn QAbstractListModel_CanFetchMore(
        self_: *const QAbstractListModel,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractListModel_SuperCanFetchMore(
        self_: *const QAbstractListModel,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractListModel_Sort(
        self_: *mut QAbstractListModel,
        column: ::std::os::raw::c_int,
        order: ::std::os::raw::c_int,
    );
    pub fn QAbstractListModel_SuperSort(
        self_: *mut QAbstractListModel,
        column: ::std::os::raw::c_int,
        order: ::std::os::raw::c_int,
    );
    pub fn QAbstractListModel_Buddy(
        self_: *const QAbstractListModel,
        index: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractListModel_SuperBuddy(
        self_: *const QAbstractListModel,
        index: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QAbstractListModel_Match(
        self_: *const QAbstractListModel,
        start: *const QModelIndex,
        role: ::std::os::raw::c_int,
        value: *const QVariant,
        hits: ::std::os::raw::c_int,
        flags: ::std::os::raw::c_int,
    ) -> libqt_list;
    pub fn QAbstractListModel_SuperMatch(
        self_: *const QAbstractListModel,
        start: *const QModelIndex,
        role: ::std::os::raw::c_int,
        value: *const QVariant,
        hits: ::std::os::raw::c_int,
        flags: ::std::os::raw::c_int,
    ) -> libqt_list;
    pub fn QAbstractListModel_Span(
        self_: *const QAbstractListModel,
        index: *const QModelIndex,
    ) -> *mut QSize;
    pub fn QAbstractListModel_SuperSpan(
        self_: *const QAbstractListModel,
        index: *const QModelIndex,
    ) -> *mut QSize;
    pub fn QAbstractListModel_RoleNames(self_: *const QAbstractListModel) -> libqt_map;
    pub fn QAbstractListModel_SuperRoleNames(
        self_: *const QAbstractListModel,
    ) -> libqt_map;
    pub fn QAbstractListModel_MultiData(
        self_: *const QAbstractListModel,
        index: *const QModelIndex,
        roleDataSpan: *mut QModelRoleDataSpan,
    );
    pub fn QAbstractListModel_SuperMultiData(
        self_: *const QAbstractListModel,
        index: *const QModelIndex,
        roleDataSpan: *mut QModelRoleDataSpan,
    );
    pub fn QAbstractListModel_Submit(self_: *mut QAbstractListModel) -> bool;
    pub fn QAbstractListModel_SuperSubmit(self_: *mut QAbstractListModel) -> bool;
    pub fn QAbstractListModel_Revert(self_: *mut QAbstractListModel);
    pub fn QAbstractListModel_SuperRevert(self_: *mut QAbstractListModel);
    pub fn QAbstractListModel_ResetInternalData(self_: *mut QAbstractListModel);
    pub fn QAbstractListModel_SuperResetInternalData(self_: *mut QAbstractListModel);
    pub fn QAbstractListModel_Event(
        self_: *mut QAbstractListModel,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractListModel_SuperEvent(
        self_: *mut QAbstractListModel,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractListModel_EventFilter(
        self_: *mut QAbstractListModel,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractListModel_SuperEventFilter(
        self_: *mut QAbstractListModel,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractListModel_TimerEvent(
        self_: *mut QAbstractListModel,
        event: *mut QTimerEvent,
    );
    pub fn QAbstractListModel_SuperTimerEvent(
        self_: *mut QAbstractListModel,
        event: *mut QTimerEvent,
    );
    pub fn QAbstractListModel_ChildEvent(
        self_: *mut QAbstractListModel,
        event: *mut QChildEvent,
    );
    pub fn QAbstractListModel_SuperChildEvent(
        self_: *mut QAbstractListModel,
        event: *mut QChildEvent,
    );
    pub fn QAbstractListModel_CustomEvent(
        self_: *mut QAbstractListModel,
        event: *mut QEvent,
    );
    pub fn QAbstractListModel_SuperCustomEvent(
        self_: *mut QAbstractListModel,
        event: *mut QEvent,
    );
    pub fn QAbstractListModel_ConnectNotify(
        self_: *mut QAbstractListModel,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractListModel_SuperConnectNotify(
        self_: *mut QAbstractListModel,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractListModel_DisconnectNotify(
        self_: *mut QAbstractListModel,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractListModel_SuperDisconnectNotify(
        self_: *mut QAbstractListModel,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractListModel_CreateIndex(
        self_: *const QAbstractListModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
    ) -> *mut QModelIndex;
    pub fn QAbstractListModel_EncodeData(
        self_: *const QAbstractListModel,
        indexes: libqt_list,
        stream: *mut QDataStream,
    );
    pub fn QAbstractListModel_DecodeData(
        self_: *mut QAbstractListModel,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
        stream: *mut QDataStream,
    ) -> bool;
    pub fn QAbstractListModel_BeginInsertRows(
        self_: *mut QAbstractListModel,
        parent: *const QModelIndex,
        first: ::std::os::raw::c_int,
        last: ::std::os::raw::c_int,
    );
    pub fn QAbstractListModel_EndInsertRows(self_: *mut QAbstractListModel);
    pub fn QAbstractListModel_BeginRemoveRows(
        self_: *mut QAbstractListModel,
        parent: *const QModelIndex,
        first: ::std::os::raw::c_int,
        last: ::std::os::raw::c_int,
    );
    pub fn QAbstractListModel_EndRemoveRows(self_: *mut QAbstractListModel);
    pub fn QAbstractListModel_BeginMoveRows(
        self_: *mut QAbstractListModel,
        sourceParent: *const QModelIndex,
        sourceFirst: ::std::os::raw::c_int,
        sourceLast: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationRow: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractListModel_EndMoveRows(self_: *mut QAbstractListModel);
    pub fn QAbstractListModel_BeginInsertColumns(
        self_: *mut QAbstractListModel,
        parent: *const QModelIndex,
        first: ::std::os::raw::c_int,
        last: ::std::os::raw::c_int,
    );
    pub fn QAbstractListModel_EndInsertColumns(self_: *mut QAbstractListModel);
    pub fn QAbstractListModel_BeginRemoveColumns(
        self_: *mut QAbstractListModel,
        parent: *const QModelIndex,
        first: ::std::os::raw::c_int,
        last: ::std::os::raw::c_int,
    );
    pub fn QAbstractListModel_EndRemoveColumns(self_: *mut QAbstractListModel);
    pub fn QAbstractListModel_BeginMoveColumns(
        self_: *mut QAbstractListModel,
        sourceParent: *const QModelIndex,
        sourceFirst: ::std::os::raw::c_int,
        sourceLast: ::std::os::raw::c_int,
        destinationParent: *const QModelIndex,
        destinationColumn: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QAbstractListModel_EndMoveColumns(self_: *mut QAbstractListModel);
    pub fn QAbstractListModel_BeginResetModel(self_: *mut QAbstractListModel);
    pub fn QAbstractListModel_EndResetModel(self_: *mut QAbstractListModel);
    pub fn QAbstractListModel_ChangePersistentIndex(
        self_: *mut QAbstractListModel,
        from: *const QModelIndex,
        to: *const QModelIndex,
    );
    pub fn QAbstractListModel_ChangePersistentIndexList(
        self_: *mut QAbstractListModel,
        from: libqt_list,
        to: libqt_list,
    );
    pub fn QAbstractListModel_PersistentIndexList(
        self_: *const QAbstractListModel,
    ) -> libqt_list;
    pub fn QAbstractListModel_Sender(self_: *const QAbstractListModel) -> *mut QObject;
    pub fn QAbstractListModel_SenderSignalIndex(
        self_: *const QAbstractListModel,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractListModel_Receivers(
        self_: *const QAbstractListModel,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractListModel_IsSignalConnected(
        self_: *const QAbstractListModel,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QAbstractListModel_Delete(self_: *mut QAbstractListModel);
    pub fn QItemSelectionRange_New() -> *mut QItemSelectionRange;
    pub fn QItemSelectionRange_New2(
        topL: *const QModelIndex,
        bottomR: *const QModelIndex,
    ) -> *mut QItemSelectionRange;
    pub fn QItemSelectionRange_New3(
        index: *const QModelIndex,
    ) -> *mut QItemSelectionRange;
    pub fn QItemSelectionRange_New4(
        param1: *const QItemSelectionRange,
    ) -> *mut QItemSelectionRange;
    pub fn QItemSelectionRange_Swap(
        self_: *mut QItemSelectionRange,
        other: *mut QItemSelectionRange,
    );
    pub fn QItemSelectionRange_Top(
        self_: *const QItemSelectionRange,
    ) -> ::std::os::raw::c_int;
    pub fn QItemSelectionRange_Left(
        self_: *const QItemSelectionRange,
    ) -> ::std::os::raw::c_int;
    pub fn QItemSelectionRange_Bottom(
        self_: *const QItemSelectionRange,
    ) -> ::std::os::raw::c_int;
    pub fn QItemSelectionRange_Right(
        self_: *const QItemSelectionRange,
    ) -> ::std::os::raw::c_int;
    pub fn QItemSelectionRange_Width(
        self_: *const QItemSelectionRange,
    ) -> ::std::os::raw::c_int;
    pub fn QItemSelectionRange_Height(
        self_: *const QItemSelectionRange,
    ) -> ::std::os::raw::c_int;
    pub fn QItemSelectionRange_TopLeft(
        self_: *const QItemSelectionRange,
    ) -> *mut QPersistentModelIndex;
    pub fn QItemSelectionRange_BottomRight(
        self_: *const QItemSelectionRange,
    ) -> *mut QPersistentModelIndex;
    pub fn QItemSelectionRange_Parent(
        self_: *const QItemSelectionRange,
    ) -> *mut QModelIndex;
    pub fn QItemSelectionRange_Model(
        self_: *const QItemSelectionRange,
    ) -> *mut QAbstractItemModel;
    pub fn QItemSelectionRange_Contains(
        self_: *const QItemSelectionRange,
        index: *const QModelIndex,
    ) -> bool;
    pub fn QItemSelectionRange_Contains2(
        self_: *const QItemSelectionRange,
        row: ::std::os::raw::c_int,
        column: ::std::os::raw::c_int,
        parentIndex: *const QModelIndex,
    ) -> bool;
    pub fn QItemSelectionRange_Intersects(
        self_: *const QItemSelectionRange,
        other: *const QItemSelectionRange,
    ) -> bool;
    pub fn QItemSelectionRange_Intersected(
        self_: *const QItemSelectionRange,
        other: *const QItemSelectionRange,
    ) -> *mut QItemSelectionRange;
    pub fn QItemSelectionRange_IsValid(self_: *const QItemSelectionRange) -> bool;
    pub fn QItemSelectionRange_IsEmpty(self_: *const QItemSelectionRange) -> bool;
    pub fn QItemSelectionRange_Indexes(self_: *const QItemSelectionRange) -> libqt_list;
    pub fn QItemSelectionRange_OperatorAssign(
        self_: *mut QItemSelectionRange,
        param1: *const QItemSelectionRange,
    );
    pub fn QItemSelectionRange_Delete(self_: *mut QItemSelectionRange);
    pub fn QItemSelectionModel_New() -> *mut QItemSelectionModel;
    pub fn QItemSelectionModel_New2(
        model: *mut QAbstractItemModel,
        parent: *mut QObject,
    ) -> *mut QItemSelectionModel;
    pub fn QItemSelectionModel_New3(
        model: *mut QAbstractItemModel,
    ) -> *mut QItemSelectionModel;
    pub fn QItemSelectionModel_MetaObject(
        self_: *const QItemSelectionModel,
    ) -> *mut QMetaObject;
    pub fn QItemSelectionModel_Metacast(
        self_: *mut QItemSelectionModel,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QItemSelectionModel_Metacall(
        self_: *mut QItemSelectionModel,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QItemSelectionModel_CurrentIndex(
        self_: *const QItemSelectionModel,
    ) -> *mut QModelIndex;
    pub fn QItemSelectionModel_IsSelected(
        self_: *const QItemSelectionModel,
        index: *const QModelIndex,
    ) -> bool;
    pub fn QItemSelectionModel_IsRowSelected(
        self_: *const QItemSelectionModel,
        row: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QItemSelectionModel_IsColumnSelected(
        self_: *const QItemSelectionModel,
        column: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QItemSelectionModel_RowIntersectsSelection(
        self_: *const QItemSelectionModel,
        row: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QItemSelectionModel_ColumnIntersectsSelection(
        self_: *const QItemSelectionModel,
        column: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QItemSelectionModel_HasSelection(self_: *const QItemSelectionModel) -> bool;
    pub fn QItemSelectionModel_SelectedIndexes(
        self_: *const QItemSelectionModel,
    ) -> libqt_list;
    pub fn QItemSelectionModel_SelectedRows(
        self_: *const QItemSelectionModel,
    ) -> libqt_list;
    pub fn QItemSelectionModel_SelectedColumns(
        self_: *const QItemSelectionModel,
    ) -> libqt_list;
    pub fn QItemSelectionModel_Selection(
        self_: *const QItemSelectionModel,
    ) -> *mut QItemSelection;
    pub fn QItemSelectionModel_Model(
        self_: *const QItemSelectionModel,
    ) -> *mut QAbstractItemModel;
    pub fn QItemSelectionModel_Model2(
        self_: *mut QItemSelectionModel,
    ) -> *mut QAbstractItemModel;
    pub fn QItemSelectionModel_SetModel(
        self_: *mut QItemSelectionModel,
        model: *mut QAbstractItemModel,
    );
    pub fn QItemSelectionModel_SetCurrentIndex(
        self_: *mut QItemSelectionModel,
        index: *const QModelIndex,
        command: ::std::os::raw::c_int,
    );
    pub fn QItemSelectionModel_Select(
        self_: *mut QItemSelectionModel,
        index: *const QModelIndex,
        command: ::std::os::raw::c_int,
    );
    pub fn QItemSelectionModel_Select2(
        self_: *mut QItemSelectionModel,
        selection: *const QItemSelection,
        command: ::std::os::raw::c_int,
    );
    pub fn QItemSelectionModel_Clear(self_: *mut QItemSelectionModel);
    pub fn QItemSelectionModel_Reset(self_: *mut QItemSelectionModel);
    pub fn QItemSelectionModel_ClearSelection(self_: *mut QItemSelectionModel);
    pub fn QItemSelectionModel_ClearCurrentIndex(self_: *mut QItemSelectionModel);
    pub fn QItemSelectionModel_SelectionChanged(
        self_: *mut QItemSelectionModel,
        selected: *const QItemSelection,
        deselected: *const QItemSelection,
    );
    pub fn QItemSelectionModel_CurrentChanged(
        self_: *mut QItemSelectionModel,
        current: *const QModelIndex,
        previous: *const QModelIndex,
    );
    pub fn QItemSelectionModel_CurrentRowChanged(
        self_: *mut QItemSelectionModel,
        current: *const QModelIndex,
        previous: *const QModelIndex,
    );
    pub fn QItemSelectionModel_CurrentColumnChanged(
        self_: *mut QItemSelectionModel,
        current: *const QModelIndex,
        previous: *const QModelIndex,
    );
    pub fn QItemSelectionModel_ModelChanged(
        self_: *mut QItemSelectionModel,
        model: *mut QAbstractItemModel,
    );
    pub fn QItemSelectionModel_IsRowSelected2(
        self_: *const QItemSelectionModel,
        row: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QItemSelectionModel_IsColumnSelected2(
        self_: *const QItemSelectionModel,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QItemSelectionModel_RowIntersectsSelection2(
        self_: *const QItemSelectionModel,
        row: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QItemSelectionModel_ColumnIntersectsSelection2(
        self_: *const QItemSelectionModel,
        column: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QItemSelectionModel_SelectedRows1(
        self_: *const QItemSelectionModel,
        column: ::std::os::raw::c_int,
    ) -> libqt_list;
    pub fn QItemSelectionModel_SelectedColumns1(
        self_: *const QItemSelectionModel,
        row: ::std::os::raw::c_int,
    ) -> libqt_list;
    pub fn QItemSelectionModel_SuperMetaObject(
        self_: *const QItemSelectionModel,
    ) -> *mut QMetaObject;
    pub fn QItemSelectionModel_SuperMetacast(
        self_: *mut QItemSelectionModel,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QItemSelectionModel_SuperMetacall(
        self_: *mut QItemSelectionModel,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QItemSelectionModel_SuperSetCurrentIndex(
        self_: *mut QItemSelectionModel,
        index: *const QModelIndex,
        command: ::std::os::raw::c_int,
    );
    pub fn QItemSelectionModel_SuperSelect(
        self_: *mut QItemSelectionModel,
        index: *const QModelIndex,
        command: ::std::os::raw::c_int,
    );
    pub fn QItemSelectionModel_SuperSelect2(
        self_: *mut QItemSelectionModel,
        selection: *const QItemSelection,
        command: ::std::os::raw::c_int,
    );
    pub fn QItemSelectionModel_SuperClear(self_: *mut QItemSelectionModel);
    pub fn QItemSelectionModel_SuperReset(self_: *mut QItemSelectionModel);
    pub fn QItemSelectionModel_SuperClearCurrentIndex(self_: *mut QItemSelectionModel);
    pub fn QItemSelectionModel_Event(
        self_: *mut QItemSelectionModel,
        event: *mut QEvent,
    ) -> bool;
    pub fn QItemSelectionModel_SuperEvent(
        self_: *mut QItemSelectionModel,
        event: *mut QEvent,
    ) -> bool;
    pub fn QItemSelectionModel_EventFilter(
        self_: *mut QItemSelectionModel,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QItemSelectionModel_SuperEventFilter(
        self_: *mut QItemSelectionModel,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QItemSelectionModel_TimerEvent(
        self_: *mut QItemSelectionModel,
        event: *mut QTimerEvent,
    );
    pub fn QItemSelectionModel_SuperTimerEvent(
        self_: *mut QItemSelectionModel,
        event: *mut QTimerEvent,
    );
    pub fn QItemSelectionModel_ChildEvent(
        self_: *mut QItemSelectionModel,
        event: *mut QChildEvent,
    );
    pub fn QItemSelectionModel_SuperChildEvent(
        self_: *mut QItemSelectionModel,
        event: *mut QChildEvent,
    );
    pub fn QItemSelectionModel_CustomEvent(
        self_: *mut QItemSelectionModel,
        event: *mut QEvent,
    );
    pub fn QItemSelectionModel_SuperCustomEvent(
        self_: *mut QItemSelectionModel,
        event: *mut QEvent,
    );
    pub fn QItemSelectionModel_ConnectNotify(
        self_: *mut QItemSelectionModel,
        signal: *const QMetaMethod,
    );
    pub fn QItemSelectionModel_SuperConnectNotify(
        self_: *mut QItemSelectionModel,
        signal: *const QMetaMethod,
    );
    pub fn QItemSelectionModel_DisconnectNotify(
        self_: *mut QItemSelectionModel,
        signal: *const QMetaMethod,
    );
    pub fn QItemSelectionModel_SuperDisconnectNotify(
        self_: *mut QItemSelectionModel,
        signal: *const QMetaMethod,
    );
    pub fn QItemSelectionModel_EmitSelectionChanged(
        self_: *mut QItemSelectionModel,
        newSelection: *const QItemSelection,
        oldSelection: *const QItemSelection,
    );
    pub fn QItemSelectionModel_Sender(self_: *const QItemSelectionModel) -> *mut QObject;
    pub fn QItemSelectionModel_SenderSignalIndex(
        self_: *const QItemSelectionModel,
    ) -> ::std::os::raw::c_int;
    pub fn QItemSelectionModel_Receivers(
        self_: *const QItemSelectionModel,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QItemSelectionModel_IsSignalConnected(
        self_: *const QItemSelectionModel,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QItemSelectionModel_Delete(self_: *mut QItemSelectionModel);
    pub fn QItemSelection_New() -> *mut QItemSelection;
    pub fn QItemSelection_New2(
        topLeft: *const QModelIndex,
        bottomRight: *const QModelIndex,
    ) -> *mut QItemSelection;
    pub fn QItemSelection_New3(param1: *const QItemSelection) -> *mut QItemSelection;
    pub fn QItemSelection_Select(
        self_: *mut QItemSelection,
        topLeft: *const QModelIndex,
        bottomRight: *const QModelIndex,
    );
    pub fn QItemSelection_Contains(
        self_: *const QItemSelection,
        index: *const QModelIndex,
    ) -> bool;
    pub fn QItemSelection_Indexes(self_: *const QItemSelection) -> libqt_list;
    pub fn QItemSelection_Merge(
        self_: *mut QItemSelection,
        other: *const QItemSelection,
        command: ::std::os::raw::c_int,
    );
    pub fn QItemSelection_Split(
        range: *const QItemSelectionRange,
        other: *const QItemSelectionRange,
        result: *mut QItemSelection,
    );
    pub fn QItemSelection_Delete(self_: *mut QItemSelection);
    pub fn QPoint_New(other: *const QPoint) -> *mut QPoint;
    pub fn QPoint_New2(other: *mut QPoint) -> *mut QPoint;
    pub fn QPoint_New3() -> *mut QPoint;
    pub fn QPoint_New4(
        xpos: ::std::os::raw::c_int,
        ypos: ::std::os::raw::c_int,
    ) -> *mut QPoint;
    pub fn QPoint_New5(param1: *const QPoint) -> *mut QPoint;
    pub fn QPoint_CopyAssign(self_: *mut QPoint, other: *mut QPoint);
    pub fn QPoint_MoveAssign(self_: *mut QPoint, other: *mut QPoint);
    pub fn QPoint_IsNull(self_: *const QPoint) -> bool;
    pub fn QPoint_X(self_: *const QPoint) -> ::std::os::raw::c_int;
    pub fn QPoint_Y(self_: *const QPoint) -> ::std::os::raw::c_int;
    pub fn QPoint_SetX(self_: *mut QPoint, x: ::std::os::raw::c_int);
    pub fn QPoint_SetY(self_: *mut QPoint, y: ::std::os::raw::c_int);
    pub fn QPoint_ManhattanLength(self_: *const QPoint) -> ::std::os::raw::c_int;
    pub fn QPoint_Transposed(self_: *const QPoint) -> *mut QPoint;
    pub fn QPoint_Rx(self_: *mut QPoint) -> *mut ::std::os::raw::c_int;
    pub fn QPoint_Ry(self_: *mut QPoint) -> *mut ::std::os::raw::c_int;
    pub fn QPoint_OperatorPlusAssign(
        self_: *mut QPoint,
        p: *const QPoint,
    ) -> *mut QPoint;
    pub fn QPoint_OperatorMinusAssign(
        self_: *mut QPoint,
        p: *const QPoint,
    ) -> *mut QPoint;
    pub fn QPoint_OperatorMultiplyAssign(self_: *mut QPoint, factor: f32) -> *mut QPoint;
    pub fn QPoint_OperatorMultiplyAssign2(
        self_: *mut QPoint,
        factor: f64,
    ) -> *mut QPoint;
    pub fn QPoint_OperatorMultiplyAssign3(
        self_: *mut QPoint,
        factor: ::std::os::raw::c_int,
    ) -> *mut QPoint;
    pub fn QPoint_OperatorDivideAssign(self_: *mut QPoint, divisor: f64) -> *mut QPoint;
    pub fn QPoint_DotProduct(
        p1: *const QPoint,
        p2: *const QPoint,
    ) -> ::std::os::raw::c_int;
    pub fn QPoint_ToPointF(self_: *const QPoint) -> *mut QPointF;
    pub fn QPoint_Delete(self_: *mut QPoint);
    pub fn qpoint_QHash(key: *mut QPoint, seed: usize) -> usize;
    pub fn QPointF_New(other: *const QPointF) -> *mut QPointF;
    pub fn QPointF_New2(other: *mut QPointF) -> *mut QPointF;
    pub fn QPointF_New3() -> *mut QPointF;
    pub fn QPointF_New4(p: *const QPoint) -> *mut QPointF;
    pub fn QPointF_New5(xpos: f64, ypos: f64) -> *mut QPointF;
    pub fn QPointF_New6(param1: *const QPointF) -> *mut QPointF;
    pub fn QPointF_CopyAssign(self_: *mut QPointF, other: *mut QPointF);
    pub fn QPointF_MoveAssign(self_: *mut QPointF, other: *mut QPointF);
    pub fn QPointF_ManhattanLength(self_: *const QPointF) -> f64;
    pub fn QPointF_IsNull(self_: *const QPointF) -> bool;
    pub fn QPointF_X(self_: *const QPointF) -> f64;
    pub fn QPointF_Y(self_: *const QPointF) -> f64;
    pub fn QPointF_SetX(self_: *mut QPointF, x: f64);
    pub fn QPointF_SetY(self_: *mut QPointF, y: f64);
    pub fn QPointF_Transposed(self_: *const QPointF) -> *mut QPointF;
    pub fn QPointF_Rx(self_: *mut QPointF) -> *mut f64;
    pub fn QPointF_Ry(self_: *mut QPointF) -> *mut f64;
    pub fn QPointF_OperatorPlusAssign(
        self_: *mut QPointF,
        p: *const QPointF,
    ) -> *mut QPointF;
    pub fn QPointF_OperatorMinusAssign(
        self_: *mut QPointF,
        p: *const QPointF,
    ) -> *mut QPointF;
    pub fn QPointF_OperatorMultiplyAssign(self_: *mut QPointF, c: f64) -> *mut QPointF;
    pub fn QPointF_OperatorDivideAssign(self_: *mut QPointF, c: f64) -> *mut QPointF;
    pub fn QPointF_DotProduct(p1: *const QPointF, p2: *const QPointF) -> f64;
    pub fn QPointF_ToPoint(self_: *const QPointF) -> *mut QPoint;
    pub fn QPointF_Delete(self_: *mut QPointF);
    pub fn KFormat_New() -> *mut KFormat;
    pub fn KFormat_New2(other: *const KFormat) -> *mut KFormat;
    pub fn KFormat_New3(locale: *const QLocale) -> *mut KFormat;
    pub fn KFormat_OperatorAssign(self_: *mut KFormat, other: *const KFormat);
    pub fn KFormat_FormatByteSize(self_: *const KFormat, size: f64) -> libqt_string;
    pub fn KFormat_FormatDuration(
        self_: *const KFormat,
        msecs: ::std::os::raw::c_ulonglong,
    ) -> libqt_string;
    pub fn KFormat_FormatDecimalDuration(
        self_: *const KFormat,
        msecs: ::std::os::raw::c_ulonglong,
    ) -> libqt_string;
    pub fn KFormat_FormatSpelloutDuration(
        self_: *const KFormat,
        msecs: ::std::os::raw::c_ulonglong,
    ) -> libqt_string;
    pub fn KFormat_FormatRelativeDate(
        self_: *const KFormat,
        date: *const QDate,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KFormat_FormatRelativeDateTime(
        self_: *const KFormat,
        dateTime: *const QDateTime,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KFormat_FormatValue(
        self_: *const KFormat,
        value: f64,
        unit: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KFormat_FormatValue2(
        self_: *const KFormat,
        value: f64,
        unit: libqt_string,
    ) -> libqt_string;
    pub fn KFormat_FormatValue3(
        self_: *const KFormat,
        value: f64,
        unit: libqt_string,
        precision: ::std::os::raw::c_int,
        prefix: ::std::os::raw::c_int,
        dialect: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KFormat_FormatDistance(self_: *const KFormat, distance: f64) -> libqt_string;
    pub fn KFormat_FormatByteSize2(
        self_: *const KFormat,
        size: f64,
        precision: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KFormat_FormatByteSize3(
        self_: *const KFormat,
        size: f64,
        precision: ::std::os::raw::c_int,
        dialect: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KFormat_FormatByteSize4(
        self_: *const KFormat,
        size: f64,
        precision: ::std::os::raw::c_int,
        dialect: ::std::os::raw::c_int,
        units: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KFormat_FormatDuration2(
        self_: *const KFormat,
        msecs: ::std::os::raw::c_ulonglong,
        options: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KFormat_FormatDecimalDuration2(
        self_: *const KFormat,
        msecs: ::std::os::raw::c_ulonglong,
        decimalPlaces: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KFormat_FormatValue32(
        self_: *const KFormat,
        value: f64,
        unit: ::std::os::raw::c_int,
        precision: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KFormat_FormatValue4(
        self_: *const KFormat,
        value: f64,
        unit: ::std::os::raw::c_int,
        precision: ::std::os::raw::c_int,
        prefix: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KFormat_FormatValue5(
        self_: *const KFormat,
        value: f64,
        unit: ::std::os::raw::c_int,
        precision: ::std::os::raw::c_int,
        prefix: ::std::os::raw::c_int,
        dialect: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KFormat_FormatValue33(
        self_: *const KFormat,
        value: f64,
        unit: libqt_string,
        precision: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KFormat_FormatValue42(
        self_: *const KFormat,
        value: f64,
        unit: libqt_string,
        precision: ::std::os::raw::c_int,
        prefix: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KFormat_FormatDistance2(
        self_: *const KFormat,
        distance: f64,
        param2: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KFormat_Delete(self_: *mut KFormat);
    pub fn qlocale_QHash(key: *const QLocale, seed: usize) -> usize;
    pub fn QLocale_New() -> *mut QLocale;
    pub fn QLocale_New2(name: libqt_string) -> *mut QLocale;
    pub fn QLocale_New3(name: libqt_string) -> *mut QLocale;
    pub fn QLocale_New4(language: u16, territory: u16) -> *mut QLocale;
    pub fn QLocale_New5(language: u16) -> *mut QLocale;
    pub fn QLocale_New6(other: *const QLocale) -> *mut QLocale;
    pub fn QLocale_New7(language: u16, script: u16) -> *mut QLocale;
    pub fn QLocale_New8(language: u16, script: u16, territory: u16) -> *mut QLocale;
    pub fn QLocale_OperatorAssign(self_: *mut QLocale, other: *const QLocale);
    pub fn QLocale_Swap(self_: *mut QLocale, other: *mut QLocale);
    pub fn QLocale_Language(self_: *const QLocale) -> u16;
    pub fn QLocale_Script(self_: *const QLocale) -> u16;
    pub fn QLocale_Territory(self_: *const QLocale) -> u16;
    pub fn QLocale_Country(self_: *const QLocale) -> u16;
    pub fn QLocale_Name(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_Bcp47Name(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_NativeLanguageName(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_NativeTerritoryName(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_NativeCountryName(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_ToShort(self_: *const QLocale, s: libqt_string) -> i16;
    pub fn QLocale_ToUShort(self_: *const QLocale, s: libqt_string) -> u16;
    pub fn QLocale_ToInt(
        self_: *const QLocale,
        s: libqt_string,
    ) -> ::std::os::raw::c_int;
    pub fn QLocale_ToUInt(
        self_: *const QLocale,
        s: libqt_string,
    ) -> ::std::os::raw::c_uint;
    pub fn QLocale_ToLong(
        self_: *const QLocale,
        s: libqt_string,
    ) -> ::std::os::raw::c_long;
    pub fn QLocale_ToULong(
        self_: *const QLocale,
        s: libqt_string,
    ) -> ::std::os::raw::c_ulong;
    pub fn QLocale_ToLongLong(
        self_: *const QLocale,
        s: libqt_string,
    ) -> ::std::os::raw::c_longlong;
    pub fn QLocale_ToULongLong(
        self_: *const QLocale,
        s: libqt_string,
    ) -> ::std::os::raw::c_ulonglong;
    pub fn QLocale_ToFloat(self_: *const QLocale, s: libqt_string) -> f32;
    pub fn QLocale_ToDouble(self_: *const QLocale, s: libqt_string) -> f64;
    pub fn QLocale_ToShort2(self_: *const QLocale, s: libqt_string) -> i16;
    pub fn QLocale_ToUShort2(self_: *const QLocale, s: libqt_string) -> u16;
    pub fn QLocale_ToInt2(
        self_: *const QLocale,
        s: libqt_string,
    ) -> ::std::os::raw::c_int;
    pub fn QLocale_ToUInt2(
        self_: *const QLocale,
        s: libqt_string,
    ) -> ::std::os::raw::c_uint;
    pub fn QLocale_ToLong2(
        self_: *const QLocale,
        s: libqt_string,
    ) -> ::std::os::raw::c_long;
    pub fn QLocale_ToULong2(
        self_: *const QLocale,
        s: libqt_string,
    ) -> ::std::os::raw::c_ulong;
    pub fn QLocale_ToLongLong2(
        self_: *const QLocale,
        s: libqt_string,
    ) -> ::std::os::raw::c_longlong;
    pub fn QLocale_ToULongLong2(
        self_: *const QLocale,
        s: libqt_string,
    ) -> ::std::os::raw::c_ulonglong;
    pub fn QLocale_ToFloat2(self_: *const QLocale, s: libqt_string) -> f32;
    pub fn QLocale_ToDouble2(self_: *const QLocale, s: libqt_string) -> f64;
    pub fn QLocale_ToString(
        self_: *const QLocale,
        i: ::std::os::raw::c_longlong,
    ) -> libqt_string;
    pub fn QLocale_ToString2(
        self_: *const QLocale,
        i: ::std::os::raw::c_ulonglong,
    ) -> libqt_string;
    pub fn QLocale_ToString3(
        self_: *const QLocale,
        i: ::std::os::raw::c_long,
    ) -> libqt_string;
    pub fn QLocale_ToString4(
        self_: *const QLocale,
        i: ::std::os::raw::c_ulong,
    ) -> libqt_string;
    pub fn QLocale_ToString5(self_: *const QLocale, i: i16) -> libqt_string;
    pub fn QLocale_ToString6(self_: *const QLocale, i: u16) -> libqt_string;
    pub fn QLocale_ToString7(
        self_: *const QLocale,
        i: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_ToString8(
        self_: *const QLocale,
        i: ::std::os::raw::c_uint,
    ) -> libqt_string;
    pub fn QLocale_ToString9(self_: *const QLocale, f: f64) -> libqt_string;
    pub fn QLocale_ToString10(self_: *const QLocale, f: f32) -> libqt_string;
    pub fn QLocale_ToString11(
        self_: *const QLocale,
        date: *mut QDate,
        format: libqt_string,
    ) -> libqt_string;
    pub fn QLocale_ToString12(
        self_: *const QLocale,
        time: *mut QTime,
        format: libqt_string,
    ) -> libqt_string;
    pub fn QLocale_ToString13(
        self_: *const QLocale,
        dateTime: *const QDateTime,
        format: libqt_string,
    ) -> libqt_string;
    pub fn QLocale_ToString14(
        self_: *const QLocale,
        date: *mut QDate,
        format: libqt_string,
    ) -> libqt_string;
    pub fn QLocale_ToString15(
        self_: *const QLocale,
        time: *mut QTime,
        format: libqt_string,
    ) -> libqt_string;
    pub fn QLocale_ToString16(
        self_: *const QLocale,
        dateTime: *const QDateTime,
        format: libqt_string,
    ) -> libqt_string;
    pub fn QLocale_ToString17(self_: *const QLocale, date: *mut QDate) -> libqt_string;
    pub fn QLocale_ToString18(self_: *const QLocale, time: *mut QTime) -> libqt_string;
    pub fn QLocale_ToString19(
        self_: *const QLocale,
        dateTime: *const QDateTime,
    ) -> libqt_string;
    pub fn QLocale_ToString20(
        self_: *const QLocale,
        date: *mut QDate,
        format: libqt_string,
        cal: *mut QCalendar,
    ) -> libqt_string;
    pub fn QLocale_ToString21(
        self_: *const QLocale,
        date: *mut QDate,
        format: ::std::os::raw::c_int,
        cal: *mut QCalendar,
    ) -> libqt_string;
    pub fn QLocale_ToString22(
        self_: *const QLocale,
        dateTime: *const QDateTime,
        format: ::std::os::raw::c_int,
        cal: *mut QCalendar,
    ) -> libqt_string;
    pub fn QLocale_ToString23(
        self_: *const QLocale,
        dateTime: *const QDateTime,
        format: libqt_string,
        cal: *mut QCalendar,
    ) -> libqt_string;
    pub fn QLocale_DateFormat(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_TimeFormat(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_DateTimeFormat(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_ToTime(self_: *const QLocale, string: libqt_string) -> *mut QTime;
    pub fn QLocale_ToTime2(
        self_: *const QLocale,
        string: libqt_string,
        format: libqt_string,
    ) -> *mut QTime;
    pub fn QLocale_ToDate(self_: *const QLocale, string: libqt_string) -> *mut QDate;
    pub fn QLocale_ToDate2(
        self_: *const QLocale,
        string: libqt_string,
        format: libqt_string,
    ) -> *mut QDate;
    pub fn QLocale_ToDateTime(
        self_: *const QLocale,
        string: libqt_string,
    ) -> *mut QDateTime;
    pub fn QLocale_ToDateTime2(
        self_: *const QLocale,
        string: libqt_string,
        format: libqt_string,
    ) -> *mut QDateTime;
    pub fn QLocale_ToDate3(
        self_: *const QLocale,
        string: libqt_string,
        format: ::std::os::raw::c_int,
        cal: *mut QCalendar,
    ) -> *mut QDate;
    pub fn QLocale_ToDate4(
        self_: *const QLocale,
        string: libqt_string,
        format: libqt_string,
        cal: *mut QCalendar,
    ) -> *mut QDate;
    pub fn QLocale_ToDateTime3(
        self_: *const QLocale,
        string: libqt_string,
        format: ::std::os::raw::c_int,
        cal: *mut QCalendar,
    ) -> *mut QDateTime;
    pub fn QLocale_ToDateTime4(
        self_: *const QLocale,
        string: libqt_string,
        format: libqt_string,
        cal: *mut QCalendar,
    ) -> *mut QDateTime;
    pub fn QLocale_DecimalPoint(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_GroupSeparator(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_Percent(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_ZeroDigit(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_NegativeSign(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_PositiveSign(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_Exponential(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_MonthName(
        self_: *const QLocale,
        param1: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_StandaloneMonthName(
        self_: *const QLocale,
        param1: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_DayName(
        self_: *const QLocale,
        param1: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_StandaloneDayName(
        self_: *const QLocale,
        param1: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_FirstDayOfWeek(self_: *const QLocale) -> ::std::os::raw::c_int;
    pub fn QLocale_Weekdays(self_: *const QLocale) -> libqt_list;
    pub fn QLocale_AmText(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_PmText(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_MeasurementSystem(self_: *const QLocale) -> ::std::os::raw::c_int;
    pub fn QLocale_Collation(self_: *const QLocale) -> *mut QLocale;
    pub fn QLocale_TextDirection(self_: *const QLocale) -> ::std::os::raw::c_int;
    pub fn QLocale_ToUpper(self_: *const QLocale, str_: libqt_string) -> libqt_string;
    pub fn QLocale_ToLower(self_: *const QLocale, str_: libqt_string) -> libqt_string;
    pub fn QLocale_CurrencySymbol(self_: *const QLocale) -> libqt_string;
    pub fn QLocale_ToCurrencyString(
        self_: *const QLocale,
        param1: ::std::os::raw::c_longlong,
    ) -> libqt_string;
    pub fn QLocale_ToCurrencyString2(
        self_: *const QLocale,
        param1: ::std::os::raw::c_ulonglong,
    ) -> libqt_string;
    pub fn QLocale_ToCurrencyString3(self_: *const QLocale, i: i16) -> libqt_string;
    pub fn QLocale_ToCurrencyString4(self_: *const QLocale, i: u16) -> libqt_string;
    pub fn QLocale_ToCurrencyString5(
        self_: *const QLocale,
        i: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_ToCurrencyString6(
        self_: *const QLocale,
        i: ::std::os::raw::c_uint,
    ) -> libqt_string;
    pub fn QLocale_ToCurrencyString7(self_: *const QLocale, param1: f64) -> libqt_string;
    pub fn QLocale_ToCurrencyString8(self_: *const QLocale, i: f32) -> libqt_string;
    pub fn QLocale_FormattedDataSize(
        self_: *const QLocale,
        bytes: ::std::os::raw::c_longlong,
    ) -> libqt_string;
    pub fn QLocale_UiLanguages(self_: *const QLocale) -> libqt_list;
    pub fn QLocale_LanguageToCode(language: u16) -> libqt_string;
    pub fn QLocale_CodeToLanguage(languageCode: libqt_string) -> u16;
    pub fn QLocale_TerritoryToCode(territory: u16) -> libqt_string;
    pub fn QLocale_CodeToTerritory(territoryCode: libqt_string) -> u16;
    pub fn QLocale_CountryToCode(country: u16) -> libqt_string;
    pub fn QLocale_CodeToCountry(countryCode: libqt_string) -> u16;
    pub fn QLocale_ScriptToCode(script: u16) -> libqt_string;
    pub fn QLocale_CodeToScript(scriptCode: libqt_string) -> u16;
    pub fn QLocale_LanguageToString(language: u16) -> libqt_string;
    pub fn QLocale_TerritoryToString(territory: u16) -> libqt_string;
    pub fn QLocale_CountryToString(country: u16) -> libqt_string;
    pub fn QLocale_ScriptToString(script: u16) -> libqt_string;
    pub fn QLocale_SetDefault(locale: *const QLocale);
    pub fn QLocale_C() -> *mut QLocale;
    pub fn QLocale_System() -> *mut QLocale;
    pub fn QLocale_MatchingLocales(
        language: u16,
        script: u16,
        territory: u16,
    ) -> libqt_list;
    pub fn QLocale_CountriesForLanguage(lang: u16) -> libqt_list;
    pub fn QLocale_SetNumberOptions(self_: *mut QLocale, options: ::std::os::raw::c_int);
    pub fn QLocale_NumberOptions(self_: *const QLocale) -> ::std::os::raw::c_int;
    pub fn QLocale_QuoteString(
        self_: *const QLocale,
        str_: libqt_string,
    ) -> libqt_string;
    pub fn QLocale_QuoteString2(
        self_: *const QLocale,
        str_: libqt_string,
    ) -> libqt_string;
    pub fn QLocale_CreateSeparatedList(
        self_: *const QLocale,
        strl: libqt_list,
    ) -> libqt_string;
    pub fn QLocale_Name1(
        self_: *const QLocale,
        separator: ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn QLocale_Bcp47Name1(
        self_: *const QLocale,
        separator: ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn QLocale_ToShort22(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> i16;
    pub fn QLocale_ToUShort22(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> u16;
    pub fn QLocale_ToInt22(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> ::std::os::raw::c_int;
    pub fn QLocale_ToUInt22(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> ::std::os::raw::c_uint;
    pub fn QLocale_ToLong22(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> ::std::os::raw::c_long;
    pub fn QLocale_ToULong22(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> ::std::os::raw::c_ulong;
    pub fn QLocale_ToLongLong22(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> ::std::os::raw::c_longlong;
    pub fn QLocale_ToULongLong22(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> ::std::os::raw::c_ulonglong;
    pub fn QLocale_ToFloat22(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> f32;
    pub fn QLocale_ToDouble22(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> f64;
    pub fn QLocale_ToShort23(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> i16;
    pub fn QLocale_ToUShort23(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> u16;
    pub fn QLocale_ToInt23(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> ::std::os::raw::c_int;
    pub fn QLocale_ToUInt23(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> ::std::os::raw::c_uint;
    pub fn QLocale_ToLong23(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> ::std::os::raw::c_long;
    pub fn QLocale_ToULong23(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> ::std::os::raw::c_ulong;
    pub fn QLocale_ToLongLong23(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> ::std::os::raw::c_longlong;
    pub fn QLocale_ToULongLong23(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> ::std::os::raw::c_ulonglong;
    pub fn QLocale_ToFloat23(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> f32;
    pub fn QLocale_ToDouble23(
        self_: *const QLocale,
        s: libqt_string,
        ok: *mut bool,
    ) -> f64;
    pub fn QLocale_ToString24(
        self_: *const QLocale,
        f: f64,
        format: ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn QLocale_ToString32(
        self_: *const QLocale,
        f: f64,
        format: ::std::os::raw::c_char,
        precision: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_ToString25(
        self_: *const QLocale,
        f: f32,
        format: ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn QLocale_ToString33(
        self_: *const QLocale,
        f: f32,
        format: ::std::os::raw::c_char,
        precision: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_ToString26(
        self_: *const QLocale,
        date: *mut QDate,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_ToString27(
        self_: *const QLocale,
        time: *mut QTime,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_ToString28(
        self_: *const QLocale,
        dateTime: *const QDateTime,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_DateFormat1(
        self_: *const QLocale,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_TimeFormat1(
        self_: *const QLocale,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_DateTimeFormat1(
        self_: *const QLocale,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_ToTime22(
        self_: *const QLocale,
        string: libqt_string,
        param2: ::std::os::raw::c_int,
    ) -> *mut QTime;
    pub fn QLocale_ToDate22(
        self_: *const QLocale,
        string: libqt_string,
        param2: ::std::os::raw::c_int,
    ) -> *mut QDate;
    pub fn QLocale_ToDate32(
        self_: *const QLocale,
        string: libqt_string,
        param2: ::std::os::raw::c_int,
        baseYear: ::std::os::raw::c_int,
    ) -> *mut QDate;
    pub fn QLocale_ToDate33(
        self_: *const QLocale,
        string: libqt_string,
        format: libqt_string,
        baseYear: ::std::os::raw::c_int,
    ) -> *mut QDate;
    pub fn QLocale_ToDateTime22(
        self_: *const QLocale,
        string: libqt_string,
        format: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QLocale_ToDateTime32(
        self_: *const QLocale,
        string: libqt_string,
        format: ::std::os::raw::c_int,
        baseYear: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QLocale_ToDateTime33(
        self_: *const QLocale,
        string: libqt_string,
        format: libqt_string,
        baseYear: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QLocale_ToDate42(
        self_: *const QLocale,
        string: libqt_string,
        format: ::std::os::raw::c_int,
        cal: *mut QCalendar,
        baseYear: ::std::os::raw::c_int,
    ) -> *mut QDate;
    pub fn QLocale_ToDate43(
        self_: *const QLocale,
        string: libqt_string,
        format: libqt_string,
        cal: *mut QCalendar,
        baseYear: ::std::os::raw::c_int,
    ) -> *mut QDate;
    pub fn QLocale_ToDateTime42(
        self_: *const QLocale,
        string: libqt_string,
        format: ::std::os::raw::c_int,
        cal: *mut QCalendar,
        baseYear: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QLocale_ToDateTime43(
        self_: *const QLocale,
        string: libqt_string,
        format: libqt_string,
        cal: *mut QCalendar,
        baseYear: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QLocale_MonthName2(
        self_: *const QLocale,
        param1: ::std::os::raw::c_int,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_StandaloneMonthName2(
        self_: *const QLocale,
        param1: ::std::os::raw::c_int,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_DayName2(
        self_: *const QLocale,
        param1: ::std::os::raw::c_int,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_StandaloneDayName2(
        self_: *const QLocale,
        param1: ::std::os::raw::c_int,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_CurrencySymbol1(
        self_: *const QLocale,
        param1: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_ToCurrencyString22(
        self_: *const QLocale,
        param1: ::std::os::raw::c_longlong,
        symbol: libqt_string,
    ) -> libqt_string;
    pub fn QLocale_ToCurrencyString23(
        self_: *const QLocale,
        param1: ::std::os::raw::c_ulonglong,
        symbol: libqt_string,
    ) -> libqt_string;
    pub fn QLocale_ToCurrencyString24(
        self_: *const QLocale,
        i: i16,
        symbol: libqt_string,
    ) -> libqt_string;
    pub fn QLocale_ToCurrencyString25(
        self_: *const QLocale,
        i: u16,
        symbol: libqt_string,
    ) -> libqt_string;
    pub fn QLocale_ToCurrencyString26(
        self_: *const QLocale,
        i: ::std::os::raw::c_int,
        symbol: libqt_string,
    ) -> libqt_string;
    pub fn QLocale_ToCurrencyString27(
        self_: *const QLocale,
        i: ::std::os::raw::c_uint,
        symbol: libqt_string,
    ) -> libqt_string;
    pub fn QLocale_ToCurrencyString28(
        self_: *const QLocale,
        param1: f64,
        symbol: libqt_string,
    ) -> libqt_string;
    pub fn QLocale_ToCurrencyString32(
        self_: *const QLocale,
        param1: f64,
        symbol: libqt_string,
        precision: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_ToCurrencyString29(
        self_: *const QLocale,
        i: f32,
        symbol: libqt_string,
    ) -> libqt_string;
    pub fn QLocale_ToCurrencyString33(
        self_: *const QLocale,
        i: f32,
        symbol: libqt_string,
        precision: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_FormattedDataSize2(
        self_: *const QLocale,
        bytes: ::std::os::raw::c_longlong,
        precision: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_FormattedDataSize3(
        self_: *const QLocale,
        bytes: ::std::os::raw::c_longlong,
        precision: ::std::os::raw::c_int,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_UiLanguages1(
        self_: *const QLocale,
        separator: ::std::os::raw::c_char,
    ) -> libqt_list;
    pub fn QLocale_LanguageToCode2(
        language: u16,
        codeTypes: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_CodeToLanguage2(
        languageCode: libqt_string,
        codeTypes: ::std::os::raw::c_int,
    ) -> u16;
    pub fn QLocale_QuoteString22(
        self_: *const QLocale,
        str_: libqt_string,
        style: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_QuoteString23(
        self_: *const QLocale,
        str_: libqt_string,
        style: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QLocale_Delete(self_: *mut QLocale);
    pub fn QDate_New(other: *const QDate) -> *mut QDate;
    pub fn QDate_New2(other: *mut QDate) -> *mut QDate;
    pub fn QDate_New3() -> *mut QDate;
    pub fn QDate_New4(
        y: ::std::os::raw::c_int,
        m: ::std::os::raw::c_int,
        d: ::std::os::raw::c_int,
    ) -> *mut QDate;
    pub fn QDate_New5(
        y: ::std::os::raw::c_int,
        m: ::std::os::raw::c_int,
        d: ::std::os::raw::c_int,
        cal: *mut QCalendar,
    ) -> *mut QDate;
    pub fn QDate_New6(param1: *const QDate) -> *mut QDate;
    pub fn QDate_CopyAssign(self_: *mut QDate, other: *mut QDate);
    pub fn QDate_MoveAssign(self_: *mut QDate, other: *mut QDate);
    pub fn QDate_IsNull(self_: *const QDate) -> bool;
    pub fn QDate_IsValid(self_: *const QDate) -> bool;
    pub fn QDate_Year(self_: *const QDate) -> ::std::os::raw::c_int;
    pub fn QDate_Month(self_: *const QDate) -> ::std::os::raw::c_int;
    pub fn QDate_Day(self_: *const QDate) -> ::std::os::raw::c_int;
    pub fn QDate_DayOfWeek(self_: *const QDate) -> ::std::os::raw::c_int;
    pub fn QDate_DayOfYear(self_: *const QDate) -> ::std::os::raw::c_int;
    pub fn QDate_DaysInMonth(self_: *const QDate) -> ::std::os::raw::c_int;
    pub fn QDate_DaysInYear(self_: *const QDate) -> ::std::os::raw::c_int;
    pub fn QDate_WeekNumber(self_: *const QDate) -> ::std::os::raw::c_int;
    pub fn QDate_Year2(
        self_: *const QDate,
        cal: *mut QCalendar,
    ) -> ::std::os::raw::c_int;
    pub fn QDate_Month2(
        self_: *const QDate,
        cal: *mut QCalendar,
    ) -> ::std::os::raw::c_int;
    pub fn QDate_Day2(self_: *const QDate, cal: *mut QCalendar) -> ::std::os::raw::c_int;
    pub fn QDate_DayOfWeek2(
        self_: *const QDate,
        cal: *mut QCalendar,
    ) -> ::std::os::raw::c_int;
    pub fn QDate_DayOfYear2(
        self_: *const QDate,
        cal: *mut QCalendar,
    ) -> ::std::os::raw::c_int;
    pub fn QDate_DaysInMonth2(
        self_: *const QDate,
        cal: *mut QCalendar,
    ) -> ::std::os::raw::c_int;
    pub fn QDate_DaysInYear2(
        self_: *const QDate,
        cal: *mut QCalendar,
    ) -> ::std::os::raw::c_int;
    pub fn QDate_StartOfDay(
        self_: *const QDate,
        spec: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDate_EndOfDay(
        self_: *const QDate,
        spec: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDate_StartOfDay2(
        self_: *const QDate,
        zone: *const QTimeZone,
    ) -> *mut QDateTime;
    pub fn QDate_EndOfDay2(
        self_: *const QDate,
        zone: *const QTimeZone,
    ) -> *mut QDateTime;
    pub fn QDate_StartOfDay3(self_: *const QDate) -> *mut QDateTime;
    pub fn QDate_EndOfDay3(self_: *const QDate) -> *mut QDateTime;
    pub fn QDate_ToString(self_: *const QDate) -> libqt_string;
    pub fn QDate_ToString2(self_: *const QDate, format: libqt_string) -> libqt_string;
    pub fn QDate_ToString3(
        self_: *const QDate,
        format: libqt_string,
        cal: *mut QCalendar,
    ) -> libqt_string;
    pub fn QDate_ToString4(self_: *const QDate, format: libqt_string) -> libqt_string;
    pub fn QDate_ToString5(
        self_: *const QDate,
        format: libqt_string,
        cal: *mut QCalendar,
    ) -> libqt_string;
    pub fn QDate_SetDate(
        self_: *mut QDate,
        year: ::std::os::raw::c_int,
        month: ::std::os::raw::c_int,
        day: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QDate_SetDate2(
        self_: *mut QDate,
        year: ::std::os::raw::c_int,
        month: ::std::os::raw::c_int,
        day: ::std::os::raw::c_int,
        cal: *mut QCalendar,
    ) -> bool;
    pub fn QDate_GetDate(
        self_: *const QDate,
        year: *mut ::std::os::raw::c_int,
        month: *mut ::std::os::raw::c_int,
        day: *mut ::std::os::raw::c_int,
    );
    pub fn QDate_AddDays(
        self_: *const QDate,
        days: ::std::os::raw::c_longlong,
    ) -> *mut QDate;
    pub fn QDate_AddMonths(
        self_: *const QDate,
        months: ::std::os::raw::c_int,
    ) -> *mut QDate;
    pub fn QDate_AddYears(
        self_: *const QDate,
        years: ::std::os::raw::c_int,
    ) -> *mut QDate;
    pub fn QDate_AddMonths2(
        self_: *const QDate,
        months: ::std::os::raw::c_int,
        cal: *mut QCalendar,
    ) -> *mut QDate;
    pub fn QDate_AddYears2(
        self_: *const QDate,
        years: ::std::os::raw::c_int,
        cal: *mut QCalendar,
    ) -> *mut QDate;
    pub fn QDate_DaysTo(
        self_: *const QDate,
        d: *mut QDate,
    ) -> ::std::os::raw::c_longlong;
    pub fn QDate_CurrentDate() -> *mut QDate;
    pub fn QDate_FromString(string: libqt_string) -> *mut QDate;
    pub fn QDate_FromString2(string: libqt_string) -> *mut QDate;
    pub fn QDate_FromString3(
        string: libqt_string,
        format: libqt_string,
        cal: *mut QCalendar,
    ) -> *mut QDate;
    pub fn QDate_FromString4(
        string: libqt_string,
        format: libqt_string,
        cal: *mut QCalendar,
    ) -> *mut QDate;
    pub fn QDate_FromString5(
        string: libqt_string,
        format: libqt_string,
        cal: *mut QCalendar,
    ) -> *mut QDate;
    pub fn QDate_FromString6(string: libqt_string, format: libqt_string) -> *mut QDate;
    pub fn QDate_FromString7(
        string: libqt_string,
        format: libqt_string,
        baseYear: ::std::os::raw::c_int,
        cal: *mut QCalendar,
    ) -> *mut QDate;
    pub fn QDate_FromString8(string: libqt_string, format: libqt_string) -> *mut QDate;
    pub fn QDate_FromString9(
        string: libqt_string,
        format: libqt_string,
        baseYear: ::std::os::raw::c_int,
        cal: *mut QCalendar,
    ) -> *mut QDate;
    pub fn QDate_FromString10(string: libqt_string, format: libqt_string) -> *mut QDate;
    pub fn QDate_FromString11(
        string: libqt_string,
        format: libqt_string,
        baseYear: ::std::os::raw::c_int,
        cal: *mut QCalendar,
    ) -> *mut QDate;
    pub fn QDate_IsValid2(
        y: ::std::os::raw::c_int,
        m: ::std::os::raw::c_int,
        d: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QDate_IsLeapYear(year: ::std::os::raw::c_int) -> bool;
    pub fn QDate_FromJulianDay(jd_: ::std::os::raw::c_longlong) -> *mut QDate;
    pub fn QDate_ToJulianDay(self_: *const QDate) -> ::std::os::raw::c_longlong;
    pub fn QDate_WeekNumber1(
        self_: *const QDate,
        yearNum: *mut ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QDate_StartOfDay22(
        self_: *const QDate,
        spec: ::std::os::raw::c_int,
        offsetSeconds: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDate_EndOfDay22(
        self_: *const QDate,
        spec: ::std::os::raw::c_int,
        offsetSeconds: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDate_ToString1(
        self_: *const QDate,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QDate_FromString22(
        string: libqt_string,
        format: ::std::os::raw::c_int,
    ) -> *mut QDate;
    pub fn QDate_FromString23(
        string: libqt_string,
        format: ::std::os::raw::c_int,
    ) -> *mut QDate;
    pub fn QDate_FromString32(
        string: libqt_string,
        format: libqt_string,
        baseYear: ::std::os::raw::c_int,
    ) -> *mut QDate;
    pub fn QDate_FromString33(
        string: libqt_string,
        format: libqt_string,
        baseYear: ::std::os::raw::c_int,
    ) -> *mut QDate;
    pub fn QDate_FromString34(
        string: libqt_string,
        format: libqt_string,
        baseYear: ::std::os::raw::c_int,
    ) -> *mut QDate;
    pub fn QDate_Delete(self_: *mut QDate);
    pub fn QTime_New(other: *const QTime) -> *mut QTime;
    pub fn QTime_New2(other: *mut QTime) -> *mut QTime;
    pub fn QTime_New3() -> *mut QTime;
    pub fn QTime_New4(h: ::std::os::raw::c_int, m: ::std::os::raw::c_int) -> *mut QTime;
    pub fn QTime_New5(param1: *const QTime) -> *mut QTime;
    pub fn QTime_New6(
        h: ::std::os::raw::c_int,
        m: ::std::os::raw::c_int,
        s: ::std::os::raw::c_int,
    ) -> *mut QTime;
    pub fn QTime_New7(
        h: ::std::os::raw::c_int,
        m: ::std::os::raw::c_int,
        s: ::std::os::raw::c_int,
        ms: ::std::os::raw::c_int,
    ) -> *mut QTime;
    pub fn QTime_CopyAssign(self_: *mut QTime, other: *mut QTime);
    pub fn QTime_MoveAssign(self_: *mut QTime, other: *mut QTime);
    pub fn QTime_IsNull(self_: *const QTime) -> bool;
    pub fn QTime_IsValid(self_: *const QTime) -> bool;
    pub fn QTime_Hour(self_: *const QTime) -> ::std::os::raw::c_int;
    pub fn QTime_Minute(self_: *const QTime) -> ::std::os::raw::c_int;
    pub fn QTime_Second(self_: *const QTime) -> ::std::os::raw::c_int;
    pub fn QTime_Msec(self_: *const QTime) -> ::std::os::raw::c_int;
    pub fn QTime_ToString(self_: *const QTime) -> libqt_string;
    pub fn QTime_ToString2(self_: *const QTime, format: libqt_string) -> libqt_string;
    pub fn QTime_ToString3(self_: *const QTime, format: libqt_string) -> libqt_string;
    pub fn QTime_SetHMS(
        self_: *mut QTime,
        h: ::std::os::raw::c_int,
        m: ::std::os::raw::c_int,
        s: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QTime_AddSecs(self_: *const QTime, secs: ::std::os::raw::c_int) -> *mut QTime;
    pub fn QTime_SecsTo(self_: *const QTime, t: *mut QTime) -> ::std::os::raw::c_int;
    pub fn QTime_AddMSecs(self_: *const QTime, ms: ::std::os::raw::c_int) -> *mut QTime;
    pub fn QTime_MsecsTo(self_: *const QTime, t: *mut QTime) -> ::std::os::raw::c_int;
    pub fn QTime_FromMSecsSinceStartOfDay(msecs: ::std::os::raw::c_int) -> *mut QTime;
    pub fn QTime_MsecsSinceStartOfDay(self_: *const QTime) -> ::std::os::raw::c_int;
    pub fn QTime_CurrentTime() -> *mut QTime;
    pub fn QTime_FromString(string: libqt_string) -> *mut QTime;
    pub fn QTime_FromString2(string: libqt_string, format: libqt_string) -> *mut QTime;
    pub fn QTime_FromString3(string: libqt_string, format: libqt_string) -> *mut QTime;
    pub fn QTime_FromString4(string: libqt_string) -> *mut QTime;
    pub fn QTime_FromString5(string: libqt_string, format: libqt_string) -> *mut QTime;
    pub fn QTime_IsValid2(
        h: ::std::os::raw::c_int,
        m: ::std::os::raw::c_int,
        s: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QTime_ToString1(
        self_: *const QTime,
        f: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QTime_SetHMS4(
        self_: *mut QTime,
        h: ::std::os::raw::c_int,
        m: ::std::os::raw::c_int,
        s: ::std::os::raw::c_int,
        ms: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QTime_FromString22(
        string: libqt_string,
        format: ::std::os::raw::c_int,
    ) -> *mut QTime;
    pub fn QTime_FromString23(
        string: libqt_string,
        format: ::std::os::raw::c_int,
    ) -> *mut QTime;
    pub fn QTime_IsValid4(
        h: ::std::os::raw::c_int,
        m: ::std::os::raw::c_int,
        s: ::std::os::raw::c_int,
        ms: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QTime_Delete(self_: *mut QTime);
    pub fn QDateTime_New() -> *mut QDateTime;
    pub fn QDateTime_New2(
        date: *mut QDate,
        time: *mut QTime,
        spec: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDateTime_New3(
        date: *mut QDate,
        time: *mut QTime,
        timeZone: *const QTimeZone,
    ) -> *mut QDateTime;
    pub fn QDateTime_New4(date: *mut QDate, time: *mut QTime) -> *mut QDateTime;
    pub fn QDateTime_New5(other: *const QDateTime) -> *mut QDateTime;
    pub fn QDateTime_New6(
        date: *mut QDate,
        time: *mut QTime,
        spec: ::std::os::raw::c_int,
        offsetSeconds: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDateTime_New7(
        date: *mut QDate,
        time: *mut QTime,
        timeZone: *const QTimeZone,
        resolve: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDateTime_New8(
        date: *mut QDate,
        time: *mut QTime,
        resolve: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDateTime_OperatorAssign(self_: *mut QDateTime, other: *const QDateTime);
    pub fn QDateTime_Swap(self_: *mut QDateTime, other: *mut QDateTime);
    pub fn QDateTime_IsNull(self_: *const QDateTime) -> bool;
    pub fn QDateTime_IsValid(self_: *const QDateTime) -> bool;
    pub fn QDateTime_Date(self_: *const QDateTime) -> *mut QDate;
    pub fn QDateTime_Time(self_: *const QDateTime) -> *mut QTime;
    pub fn QDateTime_TimeSpec(self_: *const QDateTime) -> ::std::os::raw::c_int;
    pub fn QDateTime_OffsetFromUtc(self_: *const QDateTime) -> ::std::os::raw::c_int;
    pub fn QDateTime_TimeRepresentation(self_: *const QDateTime) -> *mut QTimeZone;
    pub fn QDateTime_TimeZone(self_: *const QDateTime) -> *mut QTimeZone;
    pub fn QDateTime_TimeZoneAbbreviation(self_: *const QDateTime) -> libqt_string;
    pub fn QDateTime_IsDaylightTime(self_: *const QDateTime) -> bool;
    pub fn QDateTime_ToMSecsSinceEpoch(
        self_: *const QDateTime,
    ) -> ::std::os::raw::c_longlong;
    pub fn QDateTime_ToSecsSinceEpoch(
        self_: *const QDateTime,
    ) -> ::std::os::raw::c_longlong;
    pub fn QDateTime_SetDate(self_: *mut QDateTime, date: *mut QDate);
    pub fn QDateTime_SetTime(self_: *mut QDateTime, time: *mut QTime);
    pub fn QDateTime_SetTimeSpec(self_: *mut QDateTime, spec: ::std::os::raw::c_int);
    pub fn QDateTime_SetOffsetFromUtc(
        self_: *mut QDateTime,
        offsetSeconds: ::std::os::raw::c_int,
    );
    pub fn QDateTime_SetTimeZone(self_: *mut QDateTime, toZone: *const QTimeZone);
    pub fn QDateTime_SetMSecsSinceEpoch(
        self_: *mut QDateTime,
        msecs: ::std::os::raw::c_longlong,
    );
    pub fn QDateTime_SetSecsSinceEpoch(
        self_: *mut QDateTime,
        secs: ::std::os::raw::c_longlong,
    );
    pub fn QDateTime_ToString(self_: *const QDateTime) -> libqt_string;
    pub fn QDateTime_ToString2(
        self_: *const QDateTime,
        format: libqt_string,
    ) -> libqt_string;
    pub fn QDateTime_ToString3(
        self_: *const QDateTime,
        format: libqt_string,
        cal: *mut QCalendar,
    ) -> libqt_string;
    pub fn QDateTime_ToString4(
        self_: *const QDateTime,
        format: libqt_string,
    ) -> libqt_string;
    pub fn QDateTime_ToString5(
        self_: *const QDateTime,
        format: libqt_string,
        cal: *mut QCalendar,
    ) -> libqt_string;
    pub fn QDateTime_AddDays(
        self_: *const QDateTime,
        days: ::std::os::raw::c_longlong,
    ) -> *mut QDateTime;
    pub fn QDateTime_AddMonths(
        self_: *const QDateTime,
        months: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDateTime_AddYears(
        self_: *const QDateTime,
        years: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDateTime_AddSecs(
        self_: *const QDateTime,
        secs: ::std::os::raw::c_longlong,
    ) -> *mut QDateTime;
    pub fn QDateTime_AddMSecs(
        self_: *const QDateTime,
        msecs: ::std::os::raw::c_longlong,
    ) -> *mut QDateTime;
    pub fn QDateTime_AddDuration(self_: *const QDateTime, msecs: i64) -> *mut QDateTime;
    pub fn QDateTime_ToTimeSpec(
        self_: *const QDateTime,
        spec: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDateTime_ToLocalTime(self_: *const QDateTime) -> *mut QDateTime;
    pub fn QDateTime_ToUTC(self_: *const QDateTime) -> *mut QDateTime;
    pub fn QDateTime_ToOffsetFromUtc(
        self_: *const QDateTime,
        offsetSeconds: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDateTime_ToTimeZone(
        self_: *const QDateTime,
        toZone: *const QTimeZone,
    ) -> *mut QDateTime;
    pub fn QDateTime_DaysTo(
        self_: *const QDateTime,
        param1: *const QDateTime,
    ) -> ::std::os::raw::c_longlong;
    pub fn QDateTime_SecsTo(
        self_: *const QDateTime,
        param1: *const QDateTime,
    ) -> ::std::os::raw::c_longlong;
    pub fn QDateTime_MsecsTo(
        self_: *const QDateTime,
        param1: *const QDateTime,
    ) -> ::std::os::raw::c_longlong;
    pub fn QDateTime_CurrentDateTime(zone: *const QTimeZone) -> *mut QDateTime;
    pub fn QDateTime_CurrentDateTime2() -> *mut QDateTime;
    pub fn QDateTime_CurrentDateTimeUtc() -> *mut QDateTime;
    pub fn QDateTime_FromString(string: libqt_string) -> *mut QDateTime;
    pub fn QDateTime_FromString2(string: libqt_string) -> *mut QDateTime;
    pub fn QDateTime_FromString3(
        string: libqt_string,
        format: libqt_string,
        cal: *mut QCalendar,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromString4(
        string: libqt_string,
        format: libqt_string,
        cal: *mut QCalendar,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromString5(
        string: libqt_string,
        format: libqt_string,
        cal: *mut QCalendar,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromString6(
        string: libqt_string,
        format: libqt_string,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromString7(
        string: libqt_string,
        format: libqt_string,
        baseYear: ::std::os::raw::c_int,
        cal: *mut QCalendar,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromString8(
        string: libqt_string,
        format: libqt_string,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromString9(
        string: libqt_string,
        format: libqt_string,
        baseYear: ::std::os::raw::c_int,
        cal: *mut QCalendar,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromString10(
        string: libqt_string,
        format: libqt_string,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromString11(
        string: libqt_string,
        format: libqt_string,
        baseYear: ::std::os::raw::c_int,
        cal: *mut QCalendar,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromMSecsSinceEpoch(
        msecs: ::std::os::raw::c_longlong,
        spec: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromSecsSinceEpoch(
        secs: ::std::os::raw::c_longlong,
        spec: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromMSecsSinceEpoch2(
        msecs: ::std::os::raw::c_longlong,
        timeZone: *const QTimeZone,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromSecsSinceEpoch2(
        secs: ::std::os::raw::c_longlong,
        timeZone: *const QTimeZone,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromMSecsSinceEpoch3(
        msecs: ::std::os::raw::c_longlong,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromSecsSinceEpoch3(
        secs: ::std::os::raw::c_longlong,
    ) -> *mut QDateTime;
    pub fn QDateTime_CurrentMSecsSinceEpoch() -> ::std::os::raw::c_longlong;
    pub fn QDateTime_CurrentSecsSinceEpoch() -> ::std::os::raw::c_longlong;
    pub fn QDateTime_OperatorPlusAssign(
        self_: *mut QDateTime,
        duration: i64,
    ) -> *mut QDateTime;
    pub fn QDateTime_OperatorMinusAssign(
        self_: *mut QDateTime,
        duration: i64,
    ) -> *mut QDateTime;
    pub fn QDateTime_SetDate2(
        self_: *mut QDateTime,
        date: *mut QDate,
        resolve: ::std::os::raw::c_int,
    );
    pub fn QDateTime_SetTime2(
        self_: *mut QDateTime,
        time: *mut QTime,
        resolve: ::std::os::raw::c_int,
    );
    pub fn QDateTime_SetTimeZone2(
        self_: *mut QDateTime,
        toZone: *const QTimeZone,
        resolve: ::std::os::raw::c_int,
    );
    pub fn QDateTime_ToString1(
        self_: *const QDateTime,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QDateTime_FromString22(
        string: libqt_string,
        format: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromString23(
        string: libqt_string,
        format: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromString32(
        string: libqt_string,
        format: libqt_string,
        baseYear: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromString33(
        string: libqt_string,
        format: libqt_string,
        baseYear: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromString34(
        string: libqt_string,
        format: libqt_string,
        baseYear: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromMSecsSinceEpoch32(
        msecs: ::std::os::raw::c_longlong,
        spec: ::std::os::raw::c_int,
        offsetFromUtc: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDateTime_FromSecsSinceEpoch32(
        secs: ::std::os::raw::c_longlong,
        spec: ::std::os::raw::c_int,
        offsetFromUtc: ::std::os::raw::c_int,
    ) -> *mut QDateTime;
    pub fn QDateTime_Delete(self_: *mut QDateTime);
    pub fn qdatetime_QHash(key: *const QDateTime, seed: usize) -> usize;
    pub fn qdatetime_QHash2(key: *mut QDate, seed: usize) -> usize;
    pub fn qdatetime_QHash3(key: *mut QTime, seed: usize) -> usize;
    pub fn QMimeDatabase_New() -> *mut QMimeDatabase;
    pub fn QMimeDatabase_MimeTypeForName(
        self_: *const QMimeDatabase,
        nameOrAlias: libqt_string,
    ) -> *mut QMimeType;
    pub fn QMimeDatabase_MimeTypeForFile(
        self_: *const QMimeDatabase,
        fileName: libqt_string,
    ) -> *mut QMimeType;
    pub fn QMimeDatabase_MimeTypeForFile2(
        self_: *const QMimeDatabase,
        fileInfo: *const QFileInfo,
    ) -> *mut QMimeType;
    pub fn QMimeDatabase_MimeTypesForFileName(
        self_: *const QMimeDatabase,
        fileName: libqt_string,
    ) -> libqt_list;
    pub fn QMimeDatabase_MimeTypeForData(
        self_: *const QMimeDatabase,
        data: libqt_string,
    ) -> *mut QMimeType;
    pub fn QMimeDatabase_MimeTypeForData2(
        self_: *const QMimeDatabase,
        device: *mut QIODevice,
    ) -> *mut QMimeType;
    pub fn QMimeDatabase_MimeTypeForUrl(
        self_: *const QMimeDatabase,
        url: *const QUrl,
    ) -> *mut QMimeType;
    pub fn QMimeDatabase_MimeTypeForFileNameAndData(
        self_: *const QMimeDatabase,
        fileName: libqt_string,
        device: *mut QIODevice,
    ) -> *mut QMimeType;
    pub fn QMimeDatabase_MimeTypeForFileNameAndData2(
        self_: *const QMimeDatabase,
        fileName: libqt_string,
        data: libqt_string,
    ) -> *mut QMimeType;
    pub fn QMimeDatabase_SuffixForFileName(
        self_: *const QMimeDatabase,
        fileName: libqt_string,
    ) -> libqt_string;
    pub fn QMimeDatabase_AllMimeTypes(self_: *const QMimeDatabase) -> libqt_list;
    pub fn QMimeDatabase_MimeTypeForFile22(
        self_: *const QMimeDatabase,
        fileName: libqt_string,
        mode: ::std::os::raw::c_int,
    ) -> *mut QMimeType;
    pub fn QMimeDatabase_MimeTypeForFile23(
        self_: *const QMimeDatabase,
        fileInfo: *const QFileInfo,
        mode: ::std::os::raw::c_int,
    ) -> *mut QMimeType;
    pub fn QMimeDatabase_Delete(self_: *mut QMimeDatabase);
    pub fn qmimetype_QHash(key: *const QMimeType, seed: usize) -> usize;
    pub fn QMimeType_New() -> *mut QMimeType;
    pub fn QMimeType_New2(other: *const QMimeType) -> *mut QMimeType;
    pub fn QMimeType_OperatorAssign(self_: *mut QMimeType, other: *const QMimeType);
    pub fn QMimeType_Swap(self_: *mut QMimeType, other: *mut QMimeType);
    pub fn QMimeType_IsValid(self_: *const QMimeType) -> bool;
    pub fn QMimeType_IsDefault(self_: *const QMimeType) -> bool;
    pub fn QMimeType_Name(self_: *const QMimeType) -> libqt_string;
    pub fn QMimeType_Comment(self_: *const QMimeType) -> libqt_string;
    pub fn QMimeType_GenericIconName(self_: *const QMimeType) -> libqt_string;
    pub fn QMimeType_IconName(self_: *const QMimeType) -> libqt_string;
    pub fn QMimeType_GlobPatterns(self_: *const QMimeType) -> libqt_list;
    pub fn QMimeType_ParentMimeTypes(self_: *const QMimeType) -> libqt_list;
    pub fn QMimeType_AllAncestors(self_: *const QMimeType) -> libqt_list;
    pub fn QMimeType_Aliases(self_: *const QMimeType) -> libqt_list;
    pub fn QMimeType_Suffixes(self_: *const QMimeType) -> libqt_list;
    pub fn QMimeType_PreferredSuffix(self_: *const QMimeType) -> libqt_string;
    pub fn QMimeType_Inherits(
        self_: *const QMimeType,
        mimeTypeName: libqt_string,
    ) -> bool;
    pub fn QMimeType_FilterString(self_: *const QMimeType) -> libqt_string;
    pub fn QMimeType_Delete(self_: *mut QMimeType);
    pub fn KConfigGroup_New() -> *mut KConfigGroup;
    pub fn KConfigGroup_New2(
        master: *mut KConfigBase,
        group: libqt_string,
    ) -> *mut KConfigGroup;
    pub fn KConfigGroup_New3(
        master: *const KConfigBase,
        group: libqt_string,
    ) -> *mut KConfigGroup;
    pub fn KConfigGroup_New4(param1: *const KConfigGroup) -> *mut KConfigGroup;
    pub fn KConfigGroup_IsValid(self_: *const KConfigGroup) -> bool;
    pub fn KConfigGroup_Name(self_: *const KConfigGroup) -> libqt_string;
    pub fn KConfigGroup_Exists(self_: *const KConfigGroup) -> bool;
    pub fn KConfigGroup_Sync(self_: *mut KConfigGroup) -> bool;
    pub fn KConfigGroup_MarkAsClean(self_: *mut KConfigGroup);
    pub fn KConfigGroup_AccessMode(self_: *const KConfigGroup) -> ::std::os::raw::c_int;
    pub fn KConfigGroup_Config(self_: *mut KConfigGroup) -> *mut KConfig;
    pub fn KConfigGroup_Config2(self_: *const KConfigGroup) -> *mut KConfig;
    pub fn KConfigGroup_CopyTo(self_: *const KConfigGroup, other: *mut KConfigBase);
    pub fn KConfigGroup_Reparent(self_: *mut KConfigGroup, parent: *mut KConfigBase);
    pub fn KConfigGroup_MoveValuesTo(
        self_: *mut KConfigGroup,
        keys: libqt_list,
        other: *mut KConfigGroup,
    );
    pub fn KConfigGroup_MoveValuesTo2(
        self_: *mut KConfigGroup,
        other: *mut KConfigGroup,
    );
    pub fn KConfigGroup_Parent(self_: *const KConfigGroup) -> *mut KConfigGroup;
    pub fn KConfigGroup_GroupList(self_: *const KConfigGroup) -> libqt_list;
    pub fn KConfigGroup_KeyList(self_: *const KConfigGroup) -> libqt_list;
    pub fn KConfigGroup_DeleteGroup(self_: *mut KConfigGroup);
    pub fn KConfigGroup_ReadEntry(
        self_: *const KConfigGroup,
        key: libqt_string,
        aDefault: *const QVariant,
    ) -> *mut QVariant;
    pub fn KConfigGroup_ReadEntry2(
        self_: *const KConfigGroup,
        key: *const ::std::os::raw::c_char,
        aDefault: *const QVariant,
    ) -> *mut QVariant;
    pub fn KConfigGroup_ReadEntry3(
        self_: *const KConfigGroup,
        key: libqt_string,
        aDefault: libqt_string,
    ) -> libqt_string;
    pub fn KConfigGroup_ReadEntry4(
        self_: *const KConfigGroup,
        key: *const ::std::os::raw::c_char,
        aDefault: libqt_string,
    ) -> libqt_string;
    pub fn KConfigGroup_ReadEntry5(
        self_: *const KConfigGroup,
        key: libqt_string,
    ) -> libqt_string;
    pub fn KConfigGroup_ReadEntry6(
        self_: *const KConfigGroup,
        key: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn KConfigGroup_ReadEntry7(
        self_: *const KConfigGroup,
        key: libqt_string,
        aDefault: libqt_list,
    ) -> libqt_list;
    pub fn KConfigGroup_ReadEntry8(
        self_: *const KConfigGroup,
        key: *const ::std::os::raw::c_char,
        aDefault: libqt_list,
    ) -> libqt_list;
    pub fn KConfigGroup_ReadEntry9(
        self_: *const KConfigGroup,
        key: libqt_string,
        aDefault: libqt_list,
    ) -> libqt_list;
    pub fn KConfigGroup_ReadEntry10(
        self_: *const KConfigGroup,
        key: *const ::std::os::raw::c_char,
        aDefault: libqt_list,
    ) -> libqt_list;
    pub fn KConfigGroup_ReadXdgListEntry(
        self_: *const KConfigGroup,
        pKey: libqt_string,
    ) -> libqt_list;
    pub fn KConfigGroup_ReadXdgListEntry2(
        self_: *const KConfigGroup,
        key: *const ::std::os::raw::c_char,
    ) -> libqt_list;
    pub fn KConfigGroup_ReadPathEntry(
        self_: *const KConfigGroup,
        pKey: libqt_string,
        aDefault: libqt_string,
    ) -> libqt_string;
    pub fn KConfigGroup_ReadPathEntry2(
        self_: *const KConfigGroup,
        key: *const ::std::os::raw::c_char,
        aDefault: libqt_string,
    ) -> libqt_string;
    pub fn KConfigGroup_ReadPathEntry3(
        self_: *const KConfigGroup,
        pKey: libqt_string,
        aDefault: libqt_list,
    ) -> libqt_list;
    pub fn KConfigGroup_ReadPathEntry4(
        self_: *const KConfigGroup,
        key: *const ::std::os::raw::c_char,
        aDefault: libqt_list,
    ) -> libqt_list;
    pub fn KConfigGroup_ReadEntryUntranslated(
        self_: *const KConfigGroup,
        pKey: libqt_string,
    ) -> libqt_string;
    pub fn KConfigGroup_ReadEntryUntranslated2(
        self_: *const KConfigGroup,
        key: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn KConfigGroup_WriteEntry(
        self_: *mut KConfigGroup,
        key: libqt_string,
        value: *const QVariant,
    );
    pub fn KConfigGroup_WriteEntry2(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        value: *const QVariant,
    );
    pub fn KConfigGroup_WriteEntry3(
        self_: *mut KConfigGroup,
        key: libqt_string,
        value: libqt_string,
    );
    pub fn KConfigGroup_WriteEntry4(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        value: libqt_string,
    );
    pub fn KConfigGroup_WriteEntry5(
        self_: *mut KConfigGroup,
        key: libqt_string,
        value: libqt_string,
    );
    pub fn KConfigGroup_WriteEntry6(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        value: libqt_string,
    );
    pub fn KConfigGroup_WriteEntry7(
        self_: *mut KConfigGroup,
        key: libqt_string,
        value: *const ::std::os::raw::c_char,
    );
    pub fn KConfigGroup_WriteEntry8(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        value: *const ::std::os::raw::c_char,
    );
    pub fn KConfigGroup_WriteEntry9(
        self_: *mut KConfigGroup,
        key: libqt_string,
        value: libqt_list,
    );
    pub fn KConfigGroup_WriteEntry10(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        value: libqt_list,
    );
    pub fn KConfigGroup_WriteEntry11(
        self_: *mut KConfigGroup,
        key: libqt_string,
        value: libqt_list,
    );
    pub fn KConfigGroup_WriteEntry12(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        value: libqt_list,
    );
    pub fn KConfigGroup_WriteXdgListEntry(
        self_: *mut KConfigGroup,
        pKey: libqt_string,
        value: libqt_list,
    );
    pub fn KConfigGroup_WriteXdgListEntry2(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        value: libqt_list,
    );
    pub fn KConfigGroup_WritePathEntry(
        self_: *mut KConfigGroup,
        pKey: libqt_string,
        path: libqt_string,
    );
    pub fn KConfigGroup_WritePathEntry2(
        self_: *mut KConfigGroup,
        Key: *const ::std::os::raw::c_char,
        path: libqt_string,
    );
    pub fn KConfigGroup_WritePathEntry3(
        self_: *mut KConfigGroup,
        pKey: libqt_string,
        value: libqt_list,
    );
    pub fn KConfigGroup_WritePathEntry4(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        value: libqt_list,
    );
    pub fn KConfigGroup_DeleteEntry(self_: *mut KConfigGroup, pKey: libqt_string);
    pub fn KConfigGroup_DeleteEntry2(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
    );
    pub fn KConfigGroup_HasKey(self_: *const KConfigGroup, key: libqt_string) -> bool;
    pub fn KConfigGroup_HasKey2(
        self_: *const KConfigGroup,
        key: *const ::std::os::raw::c_char,
    ) -> bool;
    pub fn KConfigGroup_IsImmutable(self_: *const KConfigGroup) -> bool;
    pub fn KConfigGroup_IsEntryImmutable(
        self_: *const KConfigGroup,
        key: libqt_string,
    ) -> bool;
    pub fn KConfigGroup_IsEntryImmutable2(
        self_: *const KConfigGroup,
        key: *const ::std::os::raw::c_char,
    ) -> bool;
    pub fn KConfigGroup_RevertToDefault(self_: *mut KConfigGroup, key: libqt_string);
    pub fn KConfigGroup_RevertToDefault2(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
    );
    pub fn KConfigGroup_HasDefault(
        self_: *const KConfigGroup,
        key: libqt_string,
    ) -> bool;
    pub fn KConfigGroup_HasDefault2(
        self_: *const KConfigGroup,
        key: *const ::std::os::raw::c_char,
    ) -> bool;
    pub fn KConfigGroup_EntryMap(self_: *const KConfigGroup) -> libqt_map;
    pub fn KConfigGroup_HasGroupImpl(
        self_: *const KConfigGroup,
        groupName: libqt_string,
    ) -> bool;
    pub fn KConfigGroup_DeleteGroupImpl(
        self_: *mut KConfigGroup,
        groupName: libqt_string,
        flags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_IsGroupImmutableImpl(
        self_: *const KConfigGroup,
        groupName: libqt_string,
    ) -> bool;
    pub fn KConfigGroup_CopyTo2(
        self_: *const KConfigGroup,
        other: *mut KConfigBase,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_Reparent2(
        self_: *mut KConfigGroup,
        parent: *mut KConfigBase,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_MoveValuesTo3(
        self_: *mut KConfigGroup,
        keys: libqt_list,
        other: *mut KConfigGroup,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_MoveValuesTo22(
        self_: *mut KConfigGroup,
        other: *mut KConfigGroup,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_DeleteGroup1(
        self_: *mut KConfigGroup,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_ReadEntry22(
        self_: *const KConfigGroup,
        key: libqt_string,
        aDefault: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn KConfigGroup_ReadEntry23(
        self_: *const KConfigGroup,
        key: *const ::std::os::raw::c_char,
        aDefault: *const ::std::os::raw::c_char,
    ) -> libqt_string;
    pub fn KConfigGroup_ReadXdgListEntry22(
        self_: *const KConfigGroup,
        pKey: libqt_string,
        aDefault: libqt_list,
    ) -> libqt_list;
    pub fn KConfigGroup_ReadXdgListEntry23(
        self_: *const KConfigGroup,
        key: *const ::std::os::raw::c_char,
        aDefault: libqt_list,
    ) -> libqt_list;
    pub fn KConfigGroup_ReadEntryUntranslated22(
        self_: *const KConfigGroup,
        pKey: libqt_string,
        aDefault: libqt_string,
    ) -> libqt_string;
    pub fn KConfigGroup_ReadEntryUntranslated23(
        self_: *const KConfigGroup,
        key: *const ::std::os::raw::c_char,
        aDefault: libqt_string,
    ) -> libqt_string;
    pub fn KConfigGroup_WriteEntry32(
        self_: *mut KConfigGroup,
        key: libqt_string,
        value: *const QVariant,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_WriteEntry33(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        value: *const QVariant,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_WriteEntry34(
        self_: *mut KConfigGroup,
        key: libqt_string,
        value: libqt_string,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_WriteEntry35(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        value: libqt_string,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_WriteEntry36(
        self_: *mut KConfigGroup,
        key: libqt_string,
        value: libqt_string,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_WriteEntry37(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        value: libqt_string,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_WriteEntry38(
        self_: *mut KConfigGroup,
        key: libqt_string,
        value: *const ::std::os::raw::c_char,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_WriteEntry39(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        value: *const ::std::os::raw::c_char,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_WriteEntry310(
        self_: *mut KConfigGroup,
        key: libqt_string,
        value: libqt_list,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_WriteEntry311(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        value: libqt_list,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_WriteEntry312(
        self_: *mut KConfigGroup,
        key: libqt_string,
        value: libqt_list,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_WriteEntry313(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        value: libqt_list,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_WriteXdgListEntry3(
        self_: *mut KConfigGroup,
        pKey: libqt_string,
        value: libqt_list,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_WriteXdgListEntry32(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        value: libqt_list,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_WritePathEntry32(
        self_: *mut KConfigGroup,
        pKey: libqt_string,
        path: libqt_string,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_WritePathEntry33(
        self_: *mut KConfigGroup,
        Key: *const ::std::os::raw::c_char,
        path: libqt_string,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_WritePathEntry34(
        self_: *mut KConfigGroup,
        pKey: libqt_string,
        value: libqt_list,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_WritePathEntry35(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        value: libqt_list,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_DeleteEntry22(
        self_: *mut KConfigGroup,
        pKey: libqt_string,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_DeleteEntry23(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        pFlags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_RevertToDefault22(
        self_: *mut KConfigGroup,
        key: libqt_string,
        pFlag: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_RevertToDefault23(
        self_: *mut KConfigGroup,
        key: *const ::std::os::raw::c_char,
        pFlag: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_SuperSync(self_: *mut KConfigGroup) -> bool;
    pub fn KConfigGroup_SuperMarkAsClean(self_: *mut KConfigGroup);
    pub fn KConfigGroup_SuperAccessMode(
        self_: *const KConfigGroup,
    ) -> ::std::os::raw::c_int;
    pub fn KConfigGroup_SuperGroupList(self_: *const KConfigGroup) -> libqt_list;
    pub fn KConfigGroup_SuperIsImmutable(self_: *const KConfigGroup) -> bool;
    pub fn KConfigGroup_SuperHasGroupImpl(
        self_: *const KConfigGroup,
        groupName: libqt_string,
    ) -> bool;
    pub fn KConfigGroup_SuperDeleteGroupImpl(
        self_: *mut KConfigGroup,
        groupName: libqt_string,
        flags: ::std::os::raw::c_int,
    );
    pub fn KConfigGroup_SuperIsGroupImmutableImpl(
        self_: *const KConfigGroup,
        groupName: libqt_string,
    ) -> bool;
    pub fn KConfigGroup_VirtualHook(
        self_: *mut KConfigGroup,
        id: ::std::os::raw::c_int,
        data: *mut ::std::os::raw::c_void,
    );
    pub fn KConfigGroup_SuperVirtualHook(
        self_: *mut KConfigGroup,
        id: ::std::os::raw::c_int,
        data: *mut ::std::os::raw::c_void,
    );
    pub fn KConfigGroup_Delete(self_: *mut KConfigGroup);
    pub fn QSize_New(other: *const QSize) -> *mut QSize;
    pub fn QSize_New2(other: *mut QSize) -> *mut QSize;
    pub fn QSize_New3() -> *mut QSize;
    pub fn QSize_New4(w: ::std::os::raw::c_int, h: ::std::os::raw::c_int) -> *mut QSize;
    pub fn QSize_New5(param1: *const QSize) -> *mut QSize;
    pub fn QSize_CopyAssign(self_: *mut QSize, other: *mut QSize);
    pub fn QSize_MoveAssign(self_: *mut QSize, other: *mut QSize);
    pub fn QSize_IsNull(self_: *const QSize) -> bool;
    pub fn QSize_IsEmpty(self_: *const QSize) -> bool;
    pub fn QSize_IsValid(self_: *const QSize) -> bool;
    pub fn QSize_Width(self_: *const QSize) -> ::std::os::raw::c_int;
    pub fn QSize_Height(self_: *const QSize) -> ::std::os::raw::c_int;
    pub fn QSize_SetWidth(self_: *mut QSize, w: ::std::os::raw::c_int);
    pub fn QSize_SetHeight(self_: *mut QSize, h: ::std::os::raw::c_int);
    pub fn QSize_Transpose(self_: *mut QSize);
    pub fn QSize_Transposed(self_: *const QSize) -> *mut QSize;
    pub fn QSize_Scale(
        self_: *mut QSize,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
        mode: ::std::os::raw::c_int,
    );
    pub fn QSize_Scale2(self_: *mut QSize, s: *const QSize, mode: ::std::os::raw::c_int);
    pub fn QSize_Scaled(
        self_: *const QSize,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
        mode: ::std::os::raw::c_int,
    ) -> *mut QSize;
    pub fn QSize_Scaled2(
        self_: *const QSize,
        s: *const QSize,
        mode: ::std::os::raw::c_int,
    ) -> *mut QSize;
    pub fn QSize_ExpandedTo(self_: *const QSize, param1: *const QSize) -> *mut QSize;
    pub fn QSize_BoundedTo(self_: *const QSize, param1: *const QSize) -> *mut QSize;
    pub fn QSize_GrownBy(self_: *const QSize, m: *mut QMargins) -> *mut QSize;
    pub fn QSize_ShrunkBy(self_: *const QSize, m: *mut QMargins) -> *mut QSize;
    pub fn QSize_Rwidth(self_: *mut QSize) -> *mut ::std::os::raw::c_int;
    pub fn QSize_Rheight(self_: *mut QSize) -> *mut ::std::os::raw::c_int;
    pub fn QSize_OperatorPlusAssign(
        self_: *mut QSize,
        param1: *const QSize,
    ) -> *mut QSize;
    pub fn QSize_OperatorMinusAssign(
        self_: *mut QSize,
        param1: *const QSize,
    ) -> *mut QSize;
    pub fn QSize_OperatorMultiplyAssign(self_: *mut QSize, c: f64) -> *mut QSize;
    pub fn QSize_OperatorDivideAssign(self_: *mut QSize, c: f64) -> *mut QSize;
    pub fn QSize_ToSizeF(self_: *const QSize) -> *mut QSizeF;
    pub fn QSize_OperatorAssign(self_: *mut QSize, param1: *const QSize);
    pub fn QSize_Delete(self_: *mut QSize);
    pub fn qsize_QHash(s: *const QSize, seed: usize) -> usize;
    pub fn QSizeF_New(other: *const QSizeF) -> *mut QSizeF;
    pub fn QSizeF_New2(other: *mut QSizeF) -> *mut QSizeF;
    pub fn QSizeF_New3() -> *mut QSizeF;
    pub fn QSizeF_New4(sz: *const QSize) -> *mut QSizeF;
    pub fn QSizeF_New5(w: f64, h: f64) -> *mut QSizeF;
    pub fn QSizeF_New6(param1: *const QSizeF) -> *mut QSizeF;
    pub fn QSizeF_CopyAssign(self_: *mut QSizeF, other: *mut QSizeF);
    pub fn QSizeF_MoveAssign(self_: *mut QSizeF, other: *mut QSizeF);
    pub fn QSizeF_IsNull(self_: *const QSizeF) -> bool;
    pub fn QSizeF_IsEmpty(self_: *const QSizeF) -> bool;
    pub fn QSizeF_IsValid(self_: *const QSizeF) -> bool;
    pub fn QSizeF_Width(self_: *const QSizeF) -> f64;
    pub fn QSizeF_Height(self_: *const QSizeF) -> f64;
    pub fn QSizeF_SetWidth(self_: *mut QSizeF, w: f64);
    pub fn QSizeF_SetHeight(self_: *mut QSizeF, h: f64);
    pub fn QSizeF_Transpose(self_: *mut QSizeF);
    pub fn QSizeF_Transposed(self_: *const QSizeF) -> *mut QSizeF;
    pub fn QSizeF_Scale(self_: *mut QSizeF, w: f64, h: f64, mode: ::std::os::raw::c_int);
    pub fn QSizeF_Scale2(
        self_: *mut QSizeF,
        s: *const QSizeF,
        mode: ::std::os::raw::c_int,
    );
    pub fn QSizeF_Scaled(
        self_: *const QSizeF,
        w: f64,
        h: f64,
        mode: ::std::os::raw::c_int,
    ) -> *mut QSizeF;
    pub fn QSizeF_Scaled2(
        self_: *const QSizeF,
        s: *const QSizeF,
        mode: ::std::os::raw::c_int,
    ) -> *mut QSizeF;
    pub fn QSizeF_ExpandedTo(self_: *const QSizeF, param1: *const QSizeF) -> *mut QSizeF;
    pub fn QSizeF_BoundedTo(self_: *const QSizeF, param1: *const QSizeF) -> *mut QSizeF;
    pub fn QSizeF_GrownBy(self_: *const QSizeF, m: *mut QMarginsF) -> *mut QSizeF;
    pub fn QSizeF_ShrunkBy(self_: *const QSizeF, m: *mut QMarginsF) -> *mut QSizeF;
    pub fn QSizeF_Rwidth(self_: *mut QSizeF) -> *mut f64;
    pub fn QSizeF_Rheight(self_: *mut QSizeF) -> *mut f64;
    pub fn QSizeF_OperatorPlusAssign(
        self_: *mut QSizeF,
        param1: *const QSizeF,
    ) -> *mut QSizeF;
    pub fn QSizeF_OperatorMinusAssign(
        self_: *mut QSizeF,
        param1: *const QSizeF,
    ) -> *mut QSizeF;
    pub fn QSizeF_OperatorMultiplyAssign(self_: *mut QSizeF, c: f64) -> *mut QSizeF;
    pub fn QSizeF_OperatorDivideAssign(self_: *mut QSizeF, c: f64) -> *mut QSizeF;
    pub fn QSizeF_ToSize(self_: *const QSizeF) -> *mut QSize;
    pub fn QSizeF_OperatorAssign(self_: *mut QSizeF, param1: *const QSizeF);
    pub fn QSizeF_Delete(self_: *mut QSizeF);
    pub fn KJob_New() -> *mut KJob;
    pub fn KJob_New2(parent: *mut QObject) -> *mut KJob;
    pub fn KJob_MetaObject(self_: *const KJob) -> *mut QMetaObject;
    pub fn KJob_Metacast(
        self_: *mut KJob,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KJob_Metacall(
        self_: *mut KJob,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KJob_SetUiDelegate(self_: *mut KJob, delegate: *mut KJobUiDelegate);
    pub fn KJob_UiDelegate(self_: *const KJob) -> *mut KJobUiDelegate;
    pub fn KJob_Capabilities(self_: *const KJob) -> ::std::os::raw::c_int;
    pub fn KJob_IsSuspended(self_: *const KJob) -> bool;
    pub fn KJob_Start(self_: *mut KJob);
    pub fn KJob_Kill(self_: *mut KJob) -> bool;
    pub fn KJob_Suspend(self_: *mut KJob) -> bool;
    pub fn KJob_Resume(self_: *mut KJob) -> bool;
    pub fn KJob_DoKill(self_: *mut KJob) -> bool;
    pub fn KJob_DoSuspend(self_: *mut KJob) -> bool;
    pub fn KJob_DoResume(self_: *mut KJob) -> bool;
    pub fn KJob_Exec(self_: *mut KJob) -> bool;
    pub fn KJob_Error(self_: *const KJob) -> ::std::os::raw::c_int;
    pub fn KJob_ErrorText(self_: *const KJob) -> libqt_string;
    pub fn KJob_ErrorString(self_: *const KJob) -> libqt_string;
    pub fn KJob_ProcessedAmount(
        self_: *const KJob,
        unit: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_ulonglong;
    pub fn KJob_TotalAmount(
        self_: *const KJob,
        unit: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_ulonglong;
    pub fn KJob_Percent(self_: *const KJob) -> ::std::os::raw::c_ulong;
    pub fn KJob_SetAutoDelete(self_: *mut KJob, autodelete: bool);
    pub fn KJob_IsAutoDelete(self_: *const KJob) -> bool;
    pub fn KJob_SetFinishedNotificationHidden(self_: *mut KJob);
    pub fn KJob_IsFinishedNotificationHidden(self_: *const KJob) -> bool;
    pub fn KJob_IsStartedWithExec(self_: *const KJob) -> bool;
    pub fn KJob_ElapsedTime(self_: *const KJob) -> ::std::os::raw::c_longlong;
    pub fn KJob_InfoMessage(self_: *mut KJob, job: *mut KJob, message: libqt_string);
    pub fn KJob_Warning(self_: *mut KJob, job: *mut KJob, message: libqt_string);
    pub fn KJob_TotalSize(
        self_: *mut KJob,
        job: *mut KJob,
        size: ::std::os::raw::c_ulonglong,
    );
    pub fn KJob_ProcessedSize(
        self_: *mut KJob,
        job: *mut KJob,
        size: ::std::os::raw::c_ulonglong,
    );
    pub fn KJob_Speed(self_: *mut KJob, job: *mut KJob, speed: ::std::os::raw::c_ulong);
    pub fn KJob_Kill1(self_: *mut KJob, verbosity: ::std::os::raw::c_int) -> bool;
    pub fn KJob_SetFinishedNotificationHidden1(self_: *mut KJob, hide: bool);
    pub fn KJob_SuperMetaObject(self_: *const KJob) -> *mut QMetaObject;
    pub fn KJob_SuperMetacast(
        self_: *mut KJob,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KJob_SuperMetacall(
        self_: *mut KJob,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KJob_SuperDoKill(self_: *mut KJob) -> bool;
    pub fn KJob_SuperDoSuspend(self_: *mut KJob) -> bool;
    pub fn KJob_SuperDoResume(self_: *mut KJob) -> bool;
    pub fn KJob_SuperErrorString(self_: *const KJob) -> libqt_string;
    pub fn KJob_Event(self_: *mut KJob, event: *mut QEvent) -> bool;
    pub fn KJob_SuperEvent(self_: *mut KJob, event: *mut QEvent) -> bool;
    pub fn KJob_EventFilter(
        self_: *mut KJob,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn KJob_SuperEventFilter(
        self_: *mut KJob,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn KJob_TimerEvent(self_: *mut KJob, event: *mut QTimerEvent);
    pub fn KJob_SuperTimerEvent(self_: *mut KJob, event: *mut QTimerEvent);
    pub fn KJob_ChildEvent(self_: *mut KJob, event: *mut QChildEvent);
    pub fn KJob_SuperChildEvent(self_: *mut KJob, event: *mut QChildEvent);
    pub fn KJob_CustomEvent(self_: *mut KJob, event: *mut QEvent);
    pub fn KJob_SuperCustomEvent(self_: *mut KJob, event: *mut QEvent);
    pub fn KJob_ConnectNotify(self_: *mut KJob, signal: *const QMetaMethod);
    pub fn KJob_SuperConnectNotify(self_: *mut KJob, signal: *const QMetaMethod);
    pub fn KJob_DisconnectNotify(self_: *mut KJob, signal: *const QMetaMethod);
    pub fn KJob_SuperDisconnectNotify(self_: *mut KJob, signal: *const QMetaMethod);
    pub fn KJob_SetCapabilities(self_: *mut KJob, capabilities: ::std::os::raw::c_int);
    pub fn KJob_IsFinished(self_: *const KJob) -> bool;
    pub fn KJob_SetError(self_: *mut KJob, errorCode: ::std::os::raw::c_int);
    pub fn KJob_SetErrorText(self_: *mut KJob, errorText: libqt_string);
    pub fn KJob_SetProcessedAmount(
        self_: *mut KJob,
        unit: ::std::os::raw::c_int,
        amount: ::std::os::raw::c_ulonglong,
    );
    pub fn KJob_SetTotalAmount(
        self_: *mut KJob,
        unit: ::std::os::raw::c_int,
        amount: ::std::os::raw::c_ulonglong,
    );
    pub fn KJob_SetProgressUnit(self_: *mut KJob, unit: ::std::os::raw::c_int);
    pub fn KJob_SetPercent(self_: *mut KJob, percentage: ::std::os::raw::c_ulong);
    pub fn KJob_EmitResult(self_: *mut KJob);
    pub fn KJob_EmitPercent(
        self_: *mut KJob,
        processedAmount: ::std::os::raw::c_ulonglong,
        totalAmount: ::std::os::raw::c_ulonglong,
    );
    pub fn KJob_EmitSpeed(self_: *mut KJob, speed: ::std::os::raw::c_ulong);
    pub fn KJob_StartElapsedTimer(self_: *mut KJob);
    pub fn KJob_Sender(self_: *const KJob) -> *mut QObject;
    pub fn KJob_SenderSignalIndex(self_: *const KJob) -> ::std::os::raw::c_int;
    pub fn KJob_Receivers(
        self_: *const KJob,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn KJob_IsSignalConnected(
        self_: *const KJob,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn KJob_Delete(self_: *mut KJob);
    pub fn KJobTrackerInterface_New() -> *mut KJobTrackerInterface;
    pub fn KJobTrackerInterface_New2(parent: *mut QObject) -> *mut KJobTrackerInterface;
    pub fn KJobTrackerInterface_MetaObject(
        self_: *const KJobTrackerInterface,
    ) -> *mut QMetaObject;
    pub fn KJobTrackerInterface_Metacast(
        self_: *mut KJobTrackerInterface,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KJobTrackerInterface_Metacall(
        self_: *mut KJobTrackerInterface,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KJobTrackerInterface_RegisterJob(
        self_: *mut KJobTrackerInterface,
        job: *mut KJob,
    );
    pub fn KJobTrackerInterface_UnregisterJob(
        self_: *mut KJobTrackerInterface,
        job: *mut KJob,
    );
    pub fn KJobTrackerInterface_Delete(self_: *mut KJobTrackerInterface);
    pub fn qurl_QHash(url: *const QUrl, seed: usize) -> usize;
    pub fn QUrl_New() -> *mut QUrl;
    pub fn QUrl_New2(copy: *const QUrl) -> *mut QUrl;
    pub fn QUrl_New3(url: libqt_string) -> *mut QUrl;
    pub fn QUrl_New4(url: libqt_string, mode: ::std::os::raw::c_int) -> *mut QUrl;
    pub fn QUrl_OperatorAssign(self_: *mut QUrl, copy: *const QUrl);
    pub fn QUrl_OperatorAssign2(self_: *mut QUrl, url: libqt_string);
    pub fn QUrl_Swap(self_: *mut QUrl, other: *mut QUrl);
    pub fn QUrl_SetUrl(self_: *mut QUrl, url: libqt_string);
    pub fn QUrl_Url(self_: *const QUrl) -> libqt_string;
    pub fn QUrl_ToString(self_: *const QUrl) -> libqt_string;
    pub fn QUrl_ToDisplayString(self_: *const QUrl) -> libqt_string;
    pub fn QUrl_ToEncoded(self_: *const QUrl) -> libqt_string;
    pub fn QUrl_FromEncoded(input: libqt_string) -> *mut QUrl;
    pub fn QUrl_FromUserInput(userInput: libqt_string) -> *mut QUrl;
    pub fn QUrl_IsValid(self_: *const QUrl) -> bool;
    pub fn QUrl_ErrorString(self_: *const QUrl) -> libqt_string;
    pub fn QUrl_IsEmpty(self_: *const QUrl) -> bool;
    pub fn QUrl_Clear(self_: *mut QUrl);
    pub fn QUrl_SetScheme(self_: *mut QUrl, scheme: libqt_string);
    pub fn QUrl_Scheme(self_: *const QUrl) -> libqt_string;
    pub fn QUrl_SetAuthority(self_: *mut QUrl, authority: libqt_string);
    pub fn QUrl_Authority(self_: *const QUrl) -> libqt_string;
    pub fn QUrl_SetUserInfo(self_: *mut QUrl, userInfo: libqt_string);
    pub fn QUrl_UserInfo(self_: *const QUrl) -> libqt_string;
    pub fn QUrl_SetUserName(self_: *mut QUrl, userName: libqt_string);
    pub fn QUrl_UserName(self_: *const QUrl) -> libqt_string;
    pub fn QUrl_SetPassword(self_: *mut QUrl, password: libqt_string);
    pub fn QUrl_Password(self_: *const QUrl) -> libqt_string;
    pub fn QUrl_SetHost(self_: *mut QUrl, host: libqt_string);
    pub fn QUrl_Host(self_: *const QUrl) -> libqt_string;
    pub fn QUrl_SetPort(self_: *mut QUrl, port: ::std::os::raw::c_int);
    pub fn QUrl_Port(self_: *const QUrl) -> ::std::os::raw::c_int;
    pub fn QUrl_SetPath(self_: *mut QUrl, path: libqt_string);
    pub fn QUrl_Path(self_: *const QUrl) -> libqt_string;
    pub fn QUrl_FileName(self_: *const QUrl) -> libqt_string;
    pub fn QUrl_HasQuery(self_: *const QUrl) -> bool;
    pub fn QUrl_SetQuery(self_: *mut QUrl, query: libqt_string);
    pub fn QUrl_SetQuery2(self_: *mut QUrl, query: *const QUrlQuery);
    pub fn QUrl_Query(self_: *const QUrl) -> libqt_string;
    pub fn QUrl_HasFragment(self_: *const QUrl) -> bool;
    pub fn QUrl_Fragment(self_: *const QUrl) -> libqt_string;
    pub fn QUrl_SetFragment(self_: *mut QUrl, fragment: libqt_string);
    pub fn QUrl_Resolved(self_: *const QUrl, relative: *const QUrl) -> *mut QUrl;
    pub fn QUrl_IsRelative(self_: *const QUrl) -> bool;
    pub fn QUrl_IsParentOf(self_: *const QUrl, url: *const QUrl) -> bool;
    pub fn QUrl_IsLocalFile(self_: *const QUrl) -> bool;
    pub fn QUrl_FromLocalFile(localfile: libqt_string) -> *mut QUrl;
    pub fn QUrl_ToLocalFile(self_: *const QUrl) -> libqt_string;
    pub fn QUrl_Detach(self_: *mut QUrl);
    pub fn QUrl_IsDetached(self_: *const QUrl) -> bool;
    pub fn QUrl_FromPercentEncoding(param1: libqt_string) -> libqt_string;
    pub fn QUrl_ToPercentEncoding(param1: libqt_string) -> libqt_string;
    pub fn QUrl_FromAce(domain: libqt_string) -> libqt_string;
    pub fn QUrl_ToAce(domain: libqt_string) -> libqt_string;
    pub fn QUrl_IdnWhitelist() -> libqt_list;
    pub fn QUrl_ToStringList(uris: libqt_list) -> libqt_list;
    pub fn QUrl_FromStringList(uris: libqt_list) -> libqt_list;
    pub fn QUrl_SetIdnWhitelist(idnWhitelist: libqt_list);
    pub fn QUrl_SetUrl2(
        self_: *mut QUrl,
        url: libqt_string,
        mode: ::std::os::raw::c_int,
    );
    pub fn QUrl_FromEncoded2(
        input: libqt_string,
        mode: ::std::os::raw::c_int,
    ) -> *mut QUrl;
    pub fn QUrl_FromUserInput2(
        userInput: libqt_string,
        workingDirectory: libqt_string,
    ) -> *mut QUrl;
    pub fn QUrl_FromUserInput3(
        userInput: libqt_string,
        workingDirectory: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> *mut QUrl;
    pub fn QUrl_SetAuthority2(
        self_: *mut QUrl,
        authority: libqt_string,
        mode: ::std::os::raw::c_int,
    );
    pub fn QUrl_Authority1(
        self_: *const QUrl,
        options: ::std::os::raw::c_uint,
    ) -> libqt_string;
    pub fn QUrl_SetUserInfo2(
        self_: *mut QUrl,
        userInfo: libqt_string,
        mode: ::std::os::raw::c_int,
    );
    pub fn QUrl_UserInfo1(
        self_: *const QUrl,
        options: ::std::os::raw::c_uint,
    ) -> libqt_string;
    pub fn QUrl_SetUserName2(
        self_: *mut QUrl,
        userName: libqt_string,
        mode: ::std::os::raw::c_int,
    );
    pub fn QUrl_UserName1(
        self_: *const QUrl,
        options: ::std::os::raw::c_uint,
    ) -> libqt_string;
    pub fn QUrl_SetPassword2(
        self_: *mut QUrl,
        password: libqt_string,
        mode: ::std::os::raw::c_int,
    );
    pub fn QUrl_Password1(
        self_: *const QUrl,
        param1: ::std::os::raw::c_uint,
    ) -> libqt_string;
    pub fn QUrl_SetHost2(
        self_: *mut QUrl,
        host: libqt_string,
        mode: ::std::os::raw::c_int,
    );
    pub fn QUrl_Host1(
        self_: *const QUrl,
        param1: ::std::os::raw::c_uint,
    ) -> libqt_string;
    pub fn QUrl_Port1(
        self_: *const QUrl,
        defaultPort: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QUrl_SetPath2(
        self_: *mut QUrl,
        path: libqt_string,
        mode: ::std::os::raw::c_int,
    );
    pub fn QUrl_Path1(
        self_: *const QUrl,
        options: ::std::os::raw::c_uint,
    ) -> libqt_string;
    pub fn QUrl_FileName1(
        self_: *const QUrl,
        options: ::std::os::raw::c_uint,
    ) -> libqt_string;
    pub fn QUrl_SetQuery22(
        self_: *mut QUrl,
        query: libqt_string,
        mode: ::std::os::raw::c_int,
    );
    pub fn QUrl_Query1(
        self_: *const QUrl,
        param1: ::std::os::raw::c_uint,
    ) -> libqt_string;
    pub fn QUrl_Fragment1(
        self_: *const QUrl,
        options: ::std::os::raw::c_uint,
    ) -> libqt_string;
    pub fn QUrl_SetFragment2(
        self_: *mut QUrl,
        fragment: libqt_string,
        mode: ::std::os::raw::c_int,
    );
    pub fn QUrl_ToPercentEncoding2(
        param1: libqt_string,
        exclude: libqt_string,
    ) -> libqt_string;
    pub fn QUrl_ToPercentEncoding3(
        param1: libqt_string,
        exclude: libqt_string,
        include: libqt_string,
    ) -> libqt_string;
    pub fn QUrl_FromAce2(
        domain: libqt_string,
        options: ::std::os::raw::c_uint,
    ) -> libqt_string;
    pub fn QUrl_ToAce2(
        domain: libqt_string,
        options: ::std::os::raw::c_uint,
    ) -> libqt_string;
    pub fn QUrl_FromStringList2(
        uris: libqt_list,
        mode: ::std::os::raw::c_int,
    ) -> libqt_list;
    pub fn QUrl_Delete(self_: *mut QUrl);
    pub fn QTimer_New() -> *mut QTimer;
    pub fn QTimer_New2(parent: *mut QObject) -> *mut QTimer;
    pub fn QTimer_MetaObject(self_: *const QTimer) -> *mut QMetaObject;
    pub fn QTimer_Metacast(
        self_: *mut QTimer,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QTimer_Metacall(
        self_: *mut QTimer,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QTimer_IsActive(self_: *const QTimer) -> bool;
    pub fn QTimer_TimerId(self_: *const QTimer) -> ::std::os::raw::c_int;
    pub fn QTimer_Id(self_: *const QTimer) -> ::std::os::raw::c_int;
    pub fn QTimer_SetInterval(self_: *mut QTimer, msec: ::std::os::raw::c_int);
    pub fn QTimer_Interval(self_: *const QTimer) -> ::std::os::raw::c_int;
    pub fn QTimer_RemainingTime(self_: *const QTimer) -> ::std::os::raw::c_int;
    pub fn QTimer_SetTimerType(self_: *mut QTimer, atype: ::std::os::raw::c_int);
    pub fn QTimer_TimerType(self_: *const QTimer) -> ::std::os::raw::c_int;
    pub fn QTimer_SetSingleShot(self_: *mut QTimer, singleShot: bool);
    pub fn QTimer_IsSingleShot(self_: *const QTimer) -> bool;
    pub fn QTimer_SingleShot(
        msec: ::std::os::raw::c_int,
        receiver: *const QObject,
        member: *const ::std::os::raw::c_char,
    );
    pub fn QTimer_SingleShot2(
        msec: ::std::os::raw::c_int,
        timerType: ::std::os::raw::c_int,
        receiver: *const QObject,
        member: *const ::std::os::raw::c_char,
    );
    pub fn QTimer_Start(self_: *mut QTimer, msec: ::std::os::raw::c_int);
    pub fn QTimer_Start2(self_: *mut QTimer);
    pub fn QTimer_Stop(self_: *mut QTimer);
    pub fn QTimer_SetInterval2(self_: *mut QTimer, value: i64);
    pub fn QTimer_IntervalAsDuration(self_: *const QTimer) -> i64;
    pub fn QTimer_RemainingTimeAsDuration(self_: *const QTimer) -> i64;
    pub fn QTimer_SingleShot3(
        value: i64,
        receiver: *const QObject,
        member: *const ::std::os::raw::c_char,
    );
    pub fn QTimer_SingleShot4(
        interval: i64,
        timerType: ::std::os::raw::c_int,
        receiver: *const QObject,
        member: *const ::std::os::raw::c_char,
    );
    pub fn QTimer_Start3(self_: *mut QTimer, value: i64);
    pub fn QTimer_TimerEvent(self_: *mut QTimer, param1: *mut QTimerEvent);
    pub fn QTimer_SuperMetaObject(self_: *const QTimer) -> *mut QMetaObject;
    pub fn QTimer_SuperMetacast(
        self_: *mut QTimer,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QTimer_SuperMetacall(
        self_: *mut QTimer,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QTimer_SuperTimerEvent(self_: *mut QTimer, param1: *mut QTimerEvent);
    pub fn QTimer_Event(self_: *mut QTimer, event: *mut QEvent) -> bool;
    pub fn QTimer_SuperEvent(self_: *mut QTimer, event: *mut QEvent) -> bool;
    pub fn QTimer_EventFilter(
        self_: *mut QTimer,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QTimer_SuperEventFilter(
        self_: *mut QTimer,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QTimer_ChildEvent(self_: *mut QTimer, event: *mut QChildEvent);
    pub fn QTimer_SuperChildEvent(self_: *mut QTimer, event: *mut QChildEvent);
    pub fn QTimer_CustomEvent(self_: *mut QTimer, event: *mut QEvent);
    pub fn QTimer_SuperCustomEvent(self_: *mut QTimer, event: *mut QEvent);
    pub fn QTimer_ConnectNotify(self_: *mut QTimer, signal: *const QMetaMethod);
    pub fn QTimer_SuperConnectNotify(self_: *mut QTimer, signal: *const QMetaMethod);
    pub fn QTimer_DisconnectNotify(self_: *mut QTimer, signal: *const QMetaMethod);
    pub fn QTimer_SuperDisconnectNotify(self_: *mut QTimer, signal: *const QMetaMethod);
    pub fn QTimer_Sender(self_: *const QTimer) -> *mut QObject;
    pub fn QTimer_SenderSignalIndex(self_: *const QTimer) -> ::std::os::raw::c_int;
    pub fn QTimer_Receivers(
        self_: *const QTimer,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QTimer_IsSignalConnected(
        self_: *const QTimer,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QTimer_Delete(self_: *mut QTimer);
}

/// The units that link a GUI library (0004 D2.8).
#[cfg(feature = "gui")]
pub use gui_units::*;
#[cfg(feature = "gui")]
mod gui_units {
use super::*;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct libqt_pair {
    pub first: *mut ::std::os::raw::c_void,
    pub second: *mut ::std::os::raw::c_void,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of libqt_pair"][::std::mem::size_of::<libqt_pair>() - 16usize];
    ["Alignment of libqt_pair"][::std::mem::align_of::<libqt_pair>() - 8usize];
    [
        "Offset of field: libqt_pair::first",
    ][::std::mem::offset_of!(libqt_pair, first) - 0usize];
    [
        "Offset of field: libqt_pair::second",
    ][::std::mem::offset_of!(libqt_pair, second) - 8usize];
};
#[repr(C)]
#[derive(Debug)]
pub struct KAboutComponent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KAboutData {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KAboutLicense {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KAboutPerson {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KCrash {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QCommandLineParser {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KAbstractWidgetJobTracker {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KActionCollection {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KGuiItem {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KHamburgerMenu {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KIO {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KIO__JobUiDelegateExtension {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KIO__RenameDialog {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KIO__SkipDialog {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KMainWindow {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KMessageBox {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KMessageBoxDontAskAgainInterface {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KMessageBoxNotifyInterface {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KMessageDialog {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KMessageWidget {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KPasswordDialog {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KRecentFilesAction {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KStandardAction {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KStandardGuiItem {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KStandardShortcut {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KStatusBarJobTracker {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KTitleWidget {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KToggleAction {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KToggleFullScreenAction {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KToolBar {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KToolBarPopupAction {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KXMLGUIBuilder {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KXMLGUIClient {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KXMLGUIFactory {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KXmlGuiWindow {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QAbstractButton {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QAbstractFileIconProvider {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QAbstractItemDelegate {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QAbstractItemView {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QAbstractProxyModel {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QAbstractScrollArea {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QAction {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QActionEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QActionGroup {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QApplication {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QBackingStore {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QBitmap {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QBoxLayout {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QClipboard {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QCloseEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QColor {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QContextMenuEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QCursor {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QDialog {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QDialogButtonBox {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QDir {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QDockWidget {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QDomDocument {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QDomElement {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QDragEnterEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QDragLeaveEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QDragMoveEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QDropEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QEnterEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QFileDialog {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QFocusEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QFont {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QFontInfo {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QFontMetrics {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QFrame {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QGraphicsEffect {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QGraphicsProxyWidget {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QGuiApplication {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QHBoxLayout {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QHeaderView {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QHideEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QIcon {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QIconEngine {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QImage {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QImageReader {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QInputMethod {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QInputMethodEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QKeyEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QKeySequence {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QLabel {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QLayout {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QLayoutItem {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QMainWindow {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QMenu {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QMenuBar {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QMouseEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QMoveEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QMovie {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QPaintDevice {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QPaintEngine {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QPaintEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QPainter {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QPalette {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QPicture {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QPixmap {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QPushButton {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QRegion {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QResizeEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QScreen {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QScrollBar {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QSessionManager {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QShowEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QSizePolicy {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QSpacerItem {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QStackedWidget {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QStatusBar {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QStyle {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QStyleHints {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QStyleOptionButton {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QStyleOptionFrame {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QStyleOptionHeader {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QStyleOptionMenuItem {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QStyleOptionTab {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QStyleOptionTabWidgetFrame {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QStyleOptionToolButton {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QStyleOptionViewItem {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QTabBar {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QTabWidget {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QTabletEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QToolBar {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QToolButton {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QTransform {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QTreeView {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QVBoxLayout {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QWheelEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QWidget {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QWidgetAction {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QWindow {
    _unused: [u8; 0],
}
pub const KABOUTLICENSE_LICENSEKEY_CUSTOM: KAboutLicense__LicenseKey = -2;
pub const KABOUTLICENSE_LICENSEKEY_FILE: KAboutLicense__LicenseKey = -1;
pub const KABOUTLICENSE_LICENSEKEY_UNKNOWN: KAboutLicense__LicenseKey = 0;
pub const KABOUTLICENSE_LICENSEKEY_GPL: KAboutLicense__LicenseKey = 1;
pub const KABOUTLICENSE_LICENSEKEY_GPL_V2: KAboutLicense__LicenseKey = 1;
pub const KABOUTLICENSE_LICENSEKEY_LGPL: KAboutLicense__LicenseKey = 2;
pub const KABOUTLICENSE_LICENSEKEY_LGPL_V2: KAboutLicense__LicenseKey = 2;
pub const KABOUTLICENSE_LICENSEKEY_BSDL: KAboutLicense__LicenseKey = 3;
pub const KABOUTLICENSE_LICENSEKEY_BSD_2_CLAUSE: KAboutLicense__LicenseKey = 3;
pub const KABOUTLICENSE_LICENSEKEY_ARTISTIC: KAboutLicense__LicenseKey = 4;
pub const KABOUTLICENSE_LICENSEKEY_GPL_V3: KAboutLicense__LicenseKey = 5;
pub const KABOUTLICENSE_LICENSEKEY_LGPL_V3: KAboutLicense__LicenseKey = 6;
pub const KABOUTLICENSE_LICENSEKEY_LGPL_V2_1: KAboutLicense__LicenseKey = 7;
pub const KABOUTLICENSE_LICENSEKEY_MIT: KAboutLicense__LicenseKey = 8;
pub const KABOUTLICENSE_LICENSEKEY_ODBL_V1: KAboutLicense__LicenseKey = 9;
pub const KABOUTLICENSE_LICENSEKEY_APACHE_V2: KAboutLicense__LicenseKey = 10;
pub const KABOUTLICENSE_LICENSEKEY_FTL: KAboutLicense__LicenseKey = 11;
pub const KABOUTLICENSE_LICENSEKEY_BSL_V1: KAboutLicense__LicenseKey = 12;
pub const KABOUTLICENSE_LICENSEKEY_BSD_3_CLAUSE: KAboutLicense__LicenseKey = 13;
pub const KABOUTLICENSE_LICENSEKEY_CC0_V1: KAboutLicense__LicenseKey = 14;
pub const KABOUTLICENSE_LICENSEKEY_MPL_V2: KAboutLicense__LicenseKey = 15;
pub type KAboutLicense__LicenseKey = ::std::os::raw::c_int;
#[repr(C)]
#[derive(Debug)]
pub struct QPlatformNativeInterface {
    _unused: [u8; 0],
}
pub const KXMLGUIWINDOW_STANDARDWINDOWOPTION_TOOLBAR: KXmlGuiWindow__StandardWindowOption = 1;
pub const KXMLGUIWINDOW_STANDARDWINDOWOPTION_KEYS: KXmlGuiWindow__StandardWindowOption = 2;
pub const KXMLGUIWINDOW_STANDARDWINDOWOPTION_STATUSBAR: KXmlGuiWindow__StandardWindowOption = 4;
pub const KXMLGUIWINDOW_STANDARDWINDOWOPTION_SAVE: KXmlGuiWindow__StandardWindowOption = 8;
pub const KXMLGUIWINDOW_STANDARDWINDOWOPTION_CREATE: KXmlGuiWindow__StandardWindowOption = 16;
pub const KXMLGUIWINDOW_STANDARDWINDOWOPTION_DEFAULT: KXmlGuiWindow__StandardWindowOption = 31;
pub type KXmlGuiWindow__StandardWindowOption = ::std::os::raw::c_uint;
pub const KSTANDARDACTION_STANDARDACTION_ACTIONNONE: KStandardAction__StandardAction = 0;
pub const KSTANDARDACTION_STANDARDACTION_NEW: KStandardAction__StandardAction = 1;
pub const KSTANDARDACTION_STANDARDACTION_OPEN: KStandardAction__StandardAction = 2;
pub const KSTANDARDACTION_STANDARDACTION_OPENRECENT: KStandardAction__StandardAction = 3;
pub const KSTANDARDACTION_STANDARDACTION_SAVE: KStandardAction__StandardAction = 4;
pub const KSTANDARDACTION_STANDARDACTION_SAVEAS: KStandardAction__StandardAction = 5;
pub const KSTANDARDACTION_STANDARDACTION_REVERT: KStandardAction__StandardAction = 6;
pub const KSTANDARDACTION_STANDARDACTION_CLOSE: KStandardAction__StandardAction = 7;
pub const KSTANDARDACTION_STANDARDACTION_PRINT: KStandardAction__StandardAction = 8;
pub const KSTANDARDACTION_STANDARDACTION_PRINTPREVIEW: KStandardAction__StandardAction = 9;
pub const KSTANDARDACTION_STANDARDACTION_MAIL: KStandardAction__StandardAction = 10;
pub const KSTANDARDACTION_STANDARDACTION_QUIT: KStandardAction__StandardAction = 11;
pub const KSTANDARDACTION_STANDARDACTION_UNDO: KStandardAction__StandardAction = 12;
pub const KSTANDARDACTION_STANDARDACTION_REDO: KStandardAction__StandardAction = 13;
pub const KSTANDARDACTION_STANDARDACTION_CUT: KStandardAction__StandardAction = 14;
pub const KSTANDARDACTION_STANDARDACTION_COPY: KStandardAction__StandardAction = 15;
pub const KSTANDARDACTION_STANDARDACTION_PASTE: KStandardAction__StandardAction = 16;
pub const KSTANDARDACTION_STANDARDACTION_SELECTALL: KStandardAction__StandardAction = 17;
pub const KSTANDARDACTION_STANDARDACTION_DESELECT: KStandardAction__StandardAction = 18;
pub const KSTANDARDACTION_STANDARDACTION_FIND: KStandardAction__StandardAction = 19;
pub const KSTANDARDACTION_STANDARDACTION_FINDNEXT: KStandardAction__StandardAction = 20;
pub const KSTANDARDACTION_STANDARDACTION_FINDPREV: KStandardAction__StandardAction = 21;
pub const KSTANDARDACTION_STANDARDACTION_REPLACE: KStandardAction__StandardAction = 22;
pub const KSTANDARDACTION_STANDARDACTION_ACTUALSIZE: KStandardAction__StandardAction = 23;
pub const KSTANDARDACTION_STANDARDACTION_FITTOPAGE: KStandardAction__StandardAction = 24;
pub const KSTANDARDACTION_STANDARDACTION_FITTOWIDTH: KStandardAction__StandardAction = 25;
pub const KSTANDARDACTION_STANDARDACTION_FITTOHEIGHT: KStandardAction__StandardAction = 26;
pub const KSTANDARDACTION_STANDARDACTION_ZOOMIN: KStandardAction__StandardAction = 27;
pub const KSTANDARDACTION_STANDARDACTION_ZOOMOUT: KStandardAction__StandardAction = 28;
pub const KSTANDARDACTION_STANDARDACTION_ZOOM: KStandardAction__StandardAction = 29;
pub const KSTANDARDACTION_STANDARDACTION_REDISPLAY: KStandardAction__StandardAction = 30;
pub const KSTANDARDACTION_STANDARDACTION_UP: KStandardAction__StandardAction = 31;
pub const KSTANDARDACTION_STANDARDACTION_BACK: KStandardAction__StandardAction = 32;
pub const KSTANDARDACTION_STANDARDACTION_FORWARD: KStandardAction__StandardAction = 33;
pub const KSTANDARDACTION_STANDARDACTION_HOME: KStandardAction__StandardAction = 34;
pub const KSTANDARDACTION_STANDARDACTION_PRIOR: KStandardAction__StandardAction = 35;
pub const KSTANDARDACTION_STANDARDACTION_NEXT: KStandardAction__StandardAction = 36;
pub const KSTANDARDACTION_STANDARDACTION_GOTO: KStandardAction__StandardAction = 37;
pub const KSTANDARDACTION_STANDARDACTION_GOTOPAGE: KStandardAction__StandardAction = 38;
pub const KSTANDARDACTION_STANDARDACTION_GOTOLINE: KStandardAction__StandardAction = 39;
pub const KSTANDARDACTION_STANDARDACTION_FIRSTPAGE: KStandardAction__StandardAction = 40;
pub const KSTANDARDACTION_STANDARDACTION_LASTPAGE: KStandardAction__StandardAction = 41;
pub const KSTANDARDACTION_STANDARDACTION_DOCUMENTBACK: KStandardAction__StandardAction = 42;
pub const KSTANDARDACTION_STANDARDACTION_DOCUMENTFORWARD: KStandardAction__StandardAction = 43;
pub const KSTANDARDACTION_STANDARDACTION_ADDBOOKMARK: KStandardAction__StandardAction = 44;
pub const KSTANDARDACTION_STANDARDACTION_EDITBOOKMARKS: KStandardAction__StandardAction = 45;
pub const KSTANDARDACTION_STANDARDACTION_SPELLING: KStandardAction__StandardAction = 46;
pub const KSTANDARDACTION_STANDARDACTION_SHOWMENUBAR: KStandardAction__StandardAction = 47;
pub const KSTANDARDACTION_STANDARDACTION_SHOWTOOLBAR: KStandardAction__StandardAction = 48;
pub const KSTANDARDACTION_STANDARDACTION_SHOWSTATUSBAR: KStandardAction__StandardAction = 49;
pub const KSTANDARDACTION_STANDARDACTION_KEYBINDINGS: KStandardAction__StandardAction = 50;
pub const KSTANDARDACTION_STANDARDACTION_PREFERENCES: KStandardAction__StandardAction = 51;
pub const KSTANDARDACTION_STANDARDACTION_CONFIGURETOOLBARS: KStandardAction__StandardAction = 52;
pub const KSTANDARDACTION_STANDARDACTION_HELPCONTENTS: KStandardAction__StandardAction = 53;
pub const KSTANDARDACTION_STANDARDACTION_WHATSTHIS: KStandardAction__StandardAction = 54;
pub const KSTANDARDACTION_STANDARDACTION_REPORTBUG: KStandardAction__StandardAction = 55;
pub const KSTANDARDACTION_STANDARDACTION_ABOUTAPP: KStandardAction__StandardAction = 56;
pub const KSTANDARDACTION_STANDARDACTION_ABOUTKDE: KStandardAction__StandardAction = 57;
pub const KSTANDARDACTION_STANDARDACTION_CONFIGURENOTIFICATIONS: KStandardAction__StandardAction = 58;
pub const KSTANDARDACTION_STANDARDACTION_FULLSCREEN: KStandardAction__StandardAction = 59;
pub const KSTANDARDACTION_STANDARDACTION_CLEAR: KStandardAction__StandardAction = 60;
pub const KSTANDARDACTION_STANDARDACTION_SWITCHAPPLICATIONLANGUAGE: KStandardAction__StandardAction = 61;
pub const KSTANDARDACTION_STANDARDACTION_DELETEFILE: KStandardAction__StandardAction = 62;
pub const KSTANDARDACTION_STANDARDACTION_RENAMEFILE: KStandardAction__StandardAction = 63;
pub const KSTANDARDACTION_STANDARDACTION_MOVETOTRASH: KStandardAction__StandardAction = 64;
pub const KSTANDARDACTION_STANDARDACTION_DONATE: KStandardAction__StandardAction = 65;
pub const KSTANDARDACTION_STANDARDACTION_HAMBURGERMENU: KStandardAction__StandardAction = 66;
pub type KStandardAction__StandardAction = ::std::os::raw::c_uint;
pub const QABSTRACTITEMVIEW_SELECTIONMODE_NOSELECTION: QAbstractItemView__SelectionMode = 0;
pub const QABSTRACTITEMVIEW_SELECTIONMODE_SINGLESELECTION: QAbstractItemView__SelectionMode = 1;
pub const QABSTRACTITEMVIEW_SELECTIONMODE_MULTISELECTION: QAbstractItemView__SelectionMode = 2;
pub const QABSTRACTITEMVIEW_SELECTIONMODE_EXTENDEDSELECTION: QAbstractItemView__SelectionMode = 3;
pub const QABSTRACTITEMVIEW_SELECTIONMODE_CONTIGUOUSSELECTION: QAbstractItemView__SelectionMode = 4;
pub type QAbstractItemView__SelectionMode = ::std::os::raw::c_uint;
pub const QABSTRACTITEMVIEW_SCROLLHINT_ENSUREVISIBLE: QAbstractItemView__ScrollHint = 0;
pub const QABSTRACTITEMVIEW_SCROLLHINT_POSITIONATTOP: QAbstractItemView__ScrollHint = 1;
pub const QABSTRACTITEMVIEW_SCROLLHINT_POSITIONATBOTTOM: QAbstractItemView__ScrollHint = 2;
pub const QABSTRACTITEMVIEW_SCROLLHINT_POSITIONATCENTER: QAbstractItemView__ScrollHint = 3;
pub type QAbstractItemView__ScrollHint = ::std::os::raw::c_uint;
pub const QABSTRACTITEMVIEW_EDITTRIGGER_NOEDITTRIGGERS: QAbstractItemView__EditTrigger = 0;
pub const QABSTRACTITEMVIEW_EDITTRIGGER_CURRENTCHANGED: QAbstractItemView__EditTrigger = 1;
pub const QABSTRACTITEMVIEW_EDITTRIGGER_DOUBLECLICKED: QAbstractItemView__EditTrigger = 2;
pub const QABSTRACTITEMVIEW_EDITTRIGGER_SELECTEDCLICKED: QAbstractItemView__EditTrigger = 4;
pub const QABSTRACTITEMVIEW_EDITTRIGGER_EDITKEYPRESSED: QAbstractItemView__EditTrigger = 8;
pub const QABSTRACTITEMVIEW_EDITTRIGGER_ANYKEYPRESSED: QAbstractItemView__EditTrigger = 16;
pub const QABSTRACTITEMVIEW_EDITTRIGGER_ALLEDITTRIGGERS: QAbstractItemView__EditTrigger = 31;
pub type QAbstractItemView__EditTrigger = ::std::os::raw::c_uint;
pub const QHEADERVIEW_RESIZEMODE_INTERACTIVE: QHeaderView__ResizeMode = 0;
pub const QHEADERVIEW_RESIZEMODE_STRETCH: QHeaderView__ResizeMode = 1;
pub const QHEADERVIEW_RESIZEMODE_FIXED: QHeaderView__ResizeMode = 2;
pub const QHEADERVIEW_RESIZEMODE_RESIZETOCONTENTS: QHeaderView__ResizeMode = 3;
pub const QHEADERVIEW_RESIZEMODE_CUSTOM: QHeaderView__ResizeMode = 2;
pub type QHeaderView__ResizeMode = ::std::os::raw::c_uint;
pub const KMESSAGEWIDGET_MESSAGETYPE_POSITIVE: KMessageWidget__MessageType = 0;
pub const KMESSAGEWIDGET_MESSAGETYPE_INFORMATION: KMessageWidget__MessageType = 1;
pub const KMESSAGEWIDGET_MESSAGETYPE_WARNING: KMessageWidget__MessageType = 2;
pub const KMESSAGEWIDGET_MESSAGETYPE_ERROR: KMessageWidget__MessageType = 3;
pub type KMessageWidget__MessageType = ::std::os::raw::c_uint;
pub const KMESSAGEWIDGET_POSITION_INLINE: KMessageWidget__Position = 0;
pub const KMESSAGEWIDGET_POSITION_HEADER: KMessageWidget__Position = 1;
pub const KMESSAGEWIDGET_POSITION_FOOTER: KMessageWidget__Position = 2;
pub type KMessageWidget__Position = ::std::os::raw::c_uint;
pub const QDIALOG_DIALOGCODE_REJECTED: QDialog__DialogCode = 0;
pub const QDIALOG_DIALOGCODE_ACCEPTED: QDialog__DialogCode = 1;
pub type QDialog__DialogCode = ::std::os::raw::c_uint;
pub const QFILEDIALOG_FILEMODE_ANYFILE: QFileDialog__FileMode = 0;
pub const QFILEDIALOG_FILEMODE_EXISTINGFILE: QFileDialog__FileMode = 1;
pub const QFILEDIALOG_FILEMODE_DIRECTORY: QFileDialog__FileMode = 2;
pub const QFILEDIALOG_FILEMODE_EXISTINGFILES: QFileDialog__FileMode = 3;
pub type QFileDialog__FileMode = ::std::os::raw::c_uint;
pub const QFILEDIALOG_ACCEPTMODE_ACCEPTOPEN: QFileDialog__AcceptMode = 0;
pub const QFILEDIALOG_ACCEPTMODE_ACCEPTSAVE: QFileDialog__AcceptMode = 1;
pub type QFileDialog__AcceptMode = ::std::os::raw::c_uint;
pub const QFILEDIALOG_DIALOGLABEL_LOOKIN: QFileDialog__DialogLabel = 0;
pub const QFILEDIALOG_DIALOGLABEL_FILENAME: QFileDialog__DialogLabel = 1;
pub const QFILEDIALOG_DIALOGLABEL_FILETYPE: QFileDialog__DialogLabel = 2;
pub const QFILEDIALOG_DIALOGLABEL_ACCEPT: QFileDialog__DialogLabel = 3;
pub const QFILEDIALOG_DIALOGLABEL_REJECT: QFileDialog__DialogLabel = 4;
pub type QFileDialog__DialogLabel = ::std::os::raw::c_uint;
pub const KMESSAGEDIALOG_BUTTONTYPE_OK: KMessageDialog__ButtonType = 1;
pub const KMESSAGEDIALOG_BUTTONTYPE_CANCEL: KMessageDialog__ButtonType = 2;
pub const KMESSAGEDIALOG_BUTTONTYPE_PRIMARYACTION: KMessageDialog__ButtonType = 3;
pub const KMESSAGEDIALOG_BUTTONTYPE_SECONDARYACTION: KMessageDialog__ButtonType = 4;
pub type KMessageDialog__ButtonType = ::std::os::raw::c_uint;
pub const KMESSAGEDIALOG_TYPE_QUESTIONTWOACTIONS: KMessageDialog__Type = 1;
pub const KMESSAGEDIALOG_TYPE_QUESTIONTWOACTIONSCANCEL: KMessageDialog__Type = 2;
pub const KMESSAGEDIALOG_TYPE_WARNINGTWOACTIONS: KMessageDialog__Type = 3;
pub const KMESSAGEDIALOG_TYPE_WARNINGTWOACTIONSCANCEL: KMessageDialog__Type = 4;
pub const KMESSAGEDIALOG_TYPE_WARNINGCONTINUECANCEL: KMessageDialog__Type = 5;
pub const KMESSAGEDIALOG_TYPE_INFORMATION: KMessageDialog__Type = 6;
pub const KMESSAGEDIALOG_TYPE_ERROR: KMessageDialog__Type = 8;
pub type KMessageDialog__Type = ::std::os::raw::c_uint;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_NOBUTTON: QDialogButtonBox__StandardButton = 0;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_OK: QDialogButtonBox__StandardButton = 1024;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_SAVE: QDialogButtonBox__StandardButton = 2048;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_SAVEALL: QDialogButtonBox__StandardButton = 4096;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_OPEN: QDialogButtonBox__StandardButton = 8192;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_YES: QDialogButtonBox__StandardButton = 16384;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_YESTOALL: QDialogButtonBox__StandardButton = 32768;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_NO: QDialogButtonBox__StandardButton = 65536;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_NOTOALL: QDialogButtonBox__StandardButton = 131072;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_ABORT: QDialogButtonBox__StandardButton = 262144;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_RETRY: QDialogButtonBox__StandardButton = 524288;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_IGNORE: QDialogButtonBox__StandardButton = 1048576;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_CLOSE: QDialogButtonBox__StandardButton = 2097152;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_CANCEL: QDialogButtonBox__StandardButton = 4194304;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_DISCARD: QDialogButtonBox__StandardButton = 8388608;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_HELP: QDialogButtonBox__StandardButton = 16777216;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_APPLY: QDialogButtonBox__StandardButton = 33554432;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_RESET: QDialogButtonBox__StandardButton = 67108864;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_RESTOREDEFAULTS: QDialogButtonBox__StandardButton = 134217728;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_FIRSTBUTTON: QDialogButtonBox__StandardButton = 1024;
pub const QDIALOGBUTTONBOX_STANDARDBUTTON_LASTBUTTON: QDialogButtonBox__StandardButton = 134217728;
pub type QDialogButtonBox__StandardButton = ::std::os::raw::c_uint;
pub const KMESSAGEBOX_BUTTONCODE_OK: KMessageBox__ButtonCode = 1;
pub const KMESSAGEBOX_BUTTONCODE_CANCEL: KMessageBox__ButtonCode = 2;
pub const KMESSAGEBOX_BUTTONCODE_PRIMARYACTION: KMessageBox__ButtonCode = 3;
pub const KMESSAGEBOX_BUTTONCODE_SECONDARYACTION: KMessageBox__ButtonCode = 4;
pub const KMESSAGEBOX_BUTTONCODE_CONTINUE: KMessageBox__ButtonCode = 5;
pub type KMessageBox__ButtonCode = ::std::os::raw::c_uint;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pair_kguiitem_kguiitem {
    pub first: *mut KGuiItem,
    pub second: *mut KGuiItem,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    [
        "Size of pair_kguiitem_kguiitem",
    ][::std::mem::size_of::<pair_kguiitem_kguiitem>() - 16usize];
    [
        "Alignment of pair_kguiitem_kguiitem",
    ][::std::mem::align_of::<pair_kguiitem_kguiitem>() - 8usize];
    [
        "Offset of field: pair_kguiitem_kguiitem::first",
    ][::std::mem::offset_of!(pair_kguiitem_kguiitem, first) - 0usize];
    [
        "Offset of field: pair_kguiitem_kguiitem::second",
    ][::std::mem::offset_of!(pair_kguiitem_kguiitem, second) - 8usize];
};
pub const KSTATUSBARJOBTRACKER_STATUSBARMODE_NOINFORMATION: KStatusBarJobTracker__StatusBarMode = 0;
pub const KSTATUSBARJOBTRACKER_STATUSBARMODE_LABELONLY: KStatusBarJobTracker__StatusBarMode = 1;
pub const KSTATUSBARJOBTRACKER_STATUSBARMODE_PROGRESSONLY: KStatusBarJobTracker__StatusBarMode = 2;
pub type KStatusBarJobTracker__StatusBarMode = ::std::os::raw::c_uint;
pub const KIO_RENAMEDIALOG_OPTION_RENAMEDIALOG_OVERWRITE: KIO__RenameDialog_Option = 1;
pub const KIO_RENAMEDIALOG_OPTION_RENAMEDIALOG_OVERWRITEITSELF: KIO__RenameDialog_Option = 2;
pub const KIO_RENAMEDIALOG_OPTION_RENAMEDIALOG_SKIP: KIO__RenameDialog_Option = 4;
pub const KIO_RENAMEDIALOG_OPTION_RENAMEDIALOG_MULTIPLEITEMS: KIO__RenameDialog_Option = 8;
pub const KIO_RENAMEDIALOG_OPTION_RENAMEDIALOG_RESUME: KIO__RenameDialog_Option = 16;
pub const KIO_RENAMEDIALOG_OPTION_RENAMEDIALOG_NORENAME: KIO__RenameDialog_Option = 64;
pub const KIO_RENAMEDIALOG_OPTION_RENAMEDIALOG_DESTISDIRECTORY: KIO__RenameDialog_Option = 128;
pub const KIO_RENAMEDIALOG_OPTION_RENAMEDIALOG_SOURCEISDIRECTORY: KIO__RenameDialog_Option = 256;
pub type KIO__RenameDialog_Option = ::std::os::raw::c_uint;
pub const KIO_SKIPDIALOG_OPTION_SKIPDIALOG_MULTIPLEITEMS: KIO__SkipDialog_Option = 8;
pub const KIO_SKIPDIALOG_OPTION_SKIPDIALOG_REPLACE_INVALID_CHARS: KIO__SkipDialog_Option = 16;
pub const KIO_SKIPDIALOG_OPTION_SKIPDIALOG_HIDE_RETRY: KIO__SkipDialog_Option = 32;
pub type KIO__SkipDialog_Option = ::std::os::raw::c_uint;
pub const KIO_RENAMEDIALOG_RESULT_RESULT_CANCEL: KIO__RenameDialog_Result = 0;
pub const KIO_RENAMEDIALOG_RESULT_RESULT_RENAME: KIO__RenameDialog_Result = 1;
pub const KIO_RENAMEDIALOG_RESULT_RESULT_SKIP: KIO__RenameDialog_Result = 2;
pub const KIO_RENAMEDIALOG_RESULT_RESULT_AUTOSKIP: KIO__RenameDialog_Result = 3;
pub const KIO_RENAMEDIALOG_RESULT_RESULT_OVERWRITE: KIO__RenameDialog_Result = 4;
pub const KIO_RENAMEDIALOG_RESULT_RESULT_OVERWRITEALL: KIO__RenameDialog_Result = 5;
pub const KIO_RENAMEDIALOG_RESULT_RESULT_RESUME: KIO__RenameDialog_Result = 6;
pub const KIO_RENAMEDIALOG_RESULT_RESULT_RESUMEALL: KIO__RenameDialog_Result = 7;
pub const KIO_RENAMEDIALOG_RESULT_RESULT_AUTORENAME: KIO__RenameDialog_Result = 8;
pub const KIO_RENAMEDIALOG_RESULT_RESULT_RETRY: KIO__RenameDialog_Result = 9;
pub const KIO_RENAMEDIALOG_RESULT_RESULT_OVERWRITEWHENOLDER: KIO__RenameDialog_Result = 10;
pub const KIO_RENAMEDIALOG_RESULT_RESULT_REPLACEINVALIDCHARS: KIO__RenameDialog_Result = 11;
pub const KIO_RENAMEDIALOG_RESULT_RESULT_REPLACEALLINVALIDCHARS: KIO__RenameDialog_Result = 12;
pub type KIO__RenameDialog_Result = ::std::os::raw::c_uint;
unsafe extern "C" {
    pub fn KAboutPerson_New() -> *mut KAboutPerson;
    pub fn KAboutPerson_New2(other: *const KAboutPerson) -> *mut KAboutPerson;
    pub fn KAboutPerson_New3(name: libqt_string) -> *mut KAboutPerson;
    pub fn KAboutPerson_New4(
        name: libqt_string,
        task: libqt_string,
    ) -> *mut KAboutPerson;
    pub fn KAboutPerson_New5(
        name: libqt_string,
        task: libqt_string,
        emailAddress: libqt_string,
    ) -> *mut KAboutPerson;
    pub fn KAboutPerson_New6(
        name: libqt_string,
        task: libqt_string,
        emailAddress: libqt_string,
        webAddress: libqt_string,
    ) -> *mut KAboutPerson;
    pub fn KAboutPerson_New7(
        name: libqt_string,
        task: libqt_string,
        emailAddress: libqt_string,
        webAddress: libqt_string,
        avatarUrl: *const QUrl,
    ) -> *mut KAboutPerson;
    pub fn KAboutPerson_OperatorAssign(
        self_: *mut KAboutPerson,
        other: *const KAboutPerson,
    );
    pub fn KAboutPerson_Name(self_: *const KAboutPerson) -> libqt_string;
    pub fn KAboutPerson_Task(self_: *const KAboutPerson) -> libqt_string;
    pub fn KAboutPerson_EmailAddress(self_: *const KAboutPerson) -> libqt_string;
    pub fn KAboutPerson_WebAddress(self_: *const KAboutPerson) -> libqt_string;
    pub fn KAboutPerson_AvatarUrl(self_: *const KAboutPerson) -> *mut QUrl;
    pub fn KAboutPerson_FromJSON(obj: *const QJsonObject) -> *mut KAboutPerson;
    pub fn KAboutPerson_Delete(self_: *mut KAboutPerson);
    pub fn KAboutLicense_New() -> *mut KAboutLicense;
    pub fn KAboutLicense_New2(other: *const KAboutLicense) -> *mut KAboutLicense;
    pub fn KAboutLicense_OperatorAssign(
        self_: *mut KAboutLicense,
        other: *const KAboutLicense,
    );
    pub fn KAboutLicense_Text(self_: *const KAboutLicense) -> libqt_string;
    pub fn KAboutLicense_Name(self_: *const KAboutLicense) -> libqt_string;
    pub fn KAboutLicense_Key(self_: *const KAboutLicense) -> ::std::os::raw::c_int;
    pub fn KAboutLicense_Spdx(self_: *const KAboutLicense) -> libqt_string;
    pub fn KAboutLicense_ByKeyword(keyword: libqt_string) -> *mut KAboutLicense;
    pub fn KAboutLicense_Name1(
        self_: *const KAboutLicense,
        formatName: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KAboutLicense_Delete(self_: *mut KAboutLicense);
    pub fn KAboutComponent_New() -> *mut KAboutComponent;
    pub fn KAboutComponent_New2(
        name: libqt_string,
        description: libqt_string,
        version: libqt_string,
        webAddress: libqt_string,
        pathToLicenseFile: libqt_string,
    ) -> *mut KAboutComponent;
    pub fn KAboutComponent_New3(other: *const KAboutComponent) -> *mut KAboutComponent;
    pub fn KAboutComponent_New4(name: libqt_string) -> *mut KAboutComponent;
    pub fn KAboutComponent_New5(
        name: libqt_string,
        description: libqt_string,
    ) -> *mut KAboutComponent;
    pub fn KAboutComponent_New6(
        name: libqt_string,
        description: libqt_string,
        version: libqt_string,
    ) -> *mut KAboutComponent;
    pub fn KAboutComponent_New7(
        name: libqt_string,
        description: libqt_string,
        version: libqt_string,
        webAddress: libqt_string,
    ) -> *mut KAboutComponent;
    pub fn KAboutComponent_New8(
        name: libqt_string,
        description: libqt_string,
        version: libqt_string,
        webAddress: libqt_string,
        licenseType: ::std::os::raw::c_int,
    ) -> *mut KAboutComponent;
    pub fn KAboutComponent_OperatorAssign(
        self_: *mut KAboutComponent,
        other: *const KAboutComponent,
    );
    pub fn KAboutComponent_Name(self_: *const KAboutComponent) -> libqt_string;
    pub fn KAboutComponent_Description(self_: *const KAboutComponent) -> libqt_string;
    pub fn KAboutComponent_Version(self_: *const KAboutComponent) -> libqt_string;
    pub fn KAboutComponent_WebAddress(self_: *const KAboutComponent) -> libqt_string;
    pub fn KAboutComponent_License(self_: *const KAboutComponent) -> *mut KAboutLicense;
    pub fn KAboutComponent_Delete(self_: *mut KAboutComponent);
    pub fn KAboutData_New(
        componentName: libqt_string,
        displayName: libqt_string,
        version: libqt_string,
        shortDescription: libqt_string,
        licenseType: ::std::os::raw::c_int,
    ) -> *mut KAboutData;
    pub fn KAboutData_New2() -> *mut KAboutData;
    pub fn KAboutData_New3(other: *const KAboutData) -> *mut KAboutData;
    pub fn KAboutData_New4(
        componentName: libqt_string,
        displayName: libqt_string,
        version: libqt_string,
        shortDescription: libqt_string,
        licenseType: ::std::os::raw::c_int,
        copyrightStatement: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_New5(
        componentName: libqt_string,
        displayName: libqt_string,
        version: libqt_string,
        shortDescription: libqt_string,
        licenseType: ::std::os::raw::c_int,
        copyrightStatement: libqt_string,
        otherText: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_New6(
        componentName: libqt_string,
        displayName: libqt_string,
        version: libqt_string,
        shortDescription: libqt_string,
        licenseType: ::std::os::raw::c_int,
        copyrightStatement: libqt_string,
        otherText: libqt_string,
        homePageAddress: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_New7(
        componentName: libqt_string,
        displayName: libqt_string,
        version: libqt_string,
        shortDescription: libqt_string,
        licenseType: ::std::os::raw::c_int,
        copyrightStatement: libqt_string,
        otherText: libqt_string,
        homePageAddress: libqt_string,
        bugAddress: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_New8(componentName: libqt_string) -> *mut KAboutData;
    pub fn KAboutData_New9(
        componentName: libqt_string,
        displayName: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_New10(
        componentName: libqt_string,
        displayName: libqt_string,
        version: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_ApplicationData() -> *mut KAboutData;
    pub fn KAboutData_SetApplicationData(aboutData: *const KAboutData);
    pub fn KAboutData_OperatorAssign(self_: *mut KAboutData, other: *const KAboutData);
    pub fn KAboutData_AddAuthor(
        self_: *mut KAboutData,
        author: *const KAboutPerson,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddAuthor2(
        self_: *mut KAboutData,
        name: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddAuthor3(
        self_: *mut KAboutData,
        name: libqt_string,
        task: libqt_string,
        emailAddress: libqt_string,
        webAddress: libqt_string,
        kdeStoreUsername: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddCredit(
        self_: *mut KAboutData,
        person: *const KAboutPerson,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddCredit2(
        self_: *mut KAboutData,
        name: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddCredit3(
        self_: *mut KAboutData,
        name: libqt_string,
        task: libqt_string,
        emailAddress: libqt_string,
        webAddress: libqt_string,
        kdeStoreUsername: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_SetTranslator(
        self_: *mut KAboutData,
        name: libqt_string,
        emailAddress: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddComponent(
        self_: *mut KAboutData,
        component: *const KAboutComponent,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddComponent2(
        self_: *mut KAboutData,
        name: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddComponent3(
        self_: *mut KAboutData,
        name: libqt_string,
        description: libqt_string,
        version: libqt_string,
        webAddress: libqt_string,
        pathToLicenseFile: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_SetLicenseText(
        self_: *mut KAboutData,
        license: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddLicenseText(
        self_: *mut KAboutData,
        license: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_SetLicenseTextFile(
        self_: *mut KAboutData,
        file: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddLicenseTextFile(
        self_: *mut KAboutData,
        file: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_SetComponentName(
        self_: *mut KAboutData,
        componentName: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_SetDisplayName(
        self_: *mut KAboutData,
        displayName: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_SetProgramLogo(
        self_: *mut KAboutData,
        image: *const QVariant,
    ) -> *mut KAboutData;
    pub fn KAboutData_SetVersion(
        self_: *mut KAboutData,
        version: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_SetShortDescription(
        self_: *mut KAboutData,
        shortDescription: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_SetLicense(
        self_: *mut KAboutData,
        licenseKey: ::std::os::raw::c_int,
    ) -> *mut KAboutData;
    pub fn KAboutData_SetLicense2(
        self_: *mut KAboutData,
        licenseKey: ::std::os::raw::c_int,
        versionRestriction: ::std::os::raw::c_int,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddLicense(
        self_: *mut KAboutData,
        licenseKey: ::std::os::raw::c_int,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddLicense2(
        self_: *mut KAboutData,
        licenseKey: ::std::os::raw::c_int,
        versionRestriction: ::std::os::raw::c_int,
    ) -> *mut KAboutData;
    pub fn KAboutData_SetCopyrightStatement(
        self_: *mut KAboutData,
        copyrightStatement: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_SetOtherText(
        self_: *mut KAboutData,
        otherText: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_SetHomepage(
        self_: *mut KAboutData,
        homepage: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_SetBugAddress(
        self_: *mut KAboutData,
        bugAddress: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_SetOrganizationDomain(
        self_: *mut KAboutData,
        domain: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_SetProductName(
        self_: *mut KAboutData,
        name: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_ComponentName(self_: *const KAboutData) -> libqt_string;
    pub fn KAboutData_ProductName(self_: *const KAboutData) -> libqt_string;
    pub fn KAboutData_InternalProductName(
        self_: *const KAboutData,
    ) -> *const ::std::os::raw::c_char;
    pub fn KAboutData_DisplayName(self_: *const KAboutData) -> libqt_string;
    pub fn KAboutData_OrganizationDomain(self_: *const KAboutData) -> libqt_string;
    pub fn KAboutData_InternalProgramName(
        self_: *const KAboutData,
    ) -> *const ::std::os::raw::c_char;
    pub fn KAboutData_ProgramLogo(self_: *const KAboutData) -> *mut QVariant;
    pub fn KAboutData_Version(self_: *const KAboutData) -> libqt_string;
    pub fn KAboutData_InternalVersion(
        self_: *const KAboutData,
    ) -> *const ::std::os::raw::c_char;
    pub fn KAboutData_ShortDescription(self_: *const KAboutData) -> libqt_string;
    pub fn KAboutData_Homepage(self_: *const KAboutData) -> libqt_string;
    pub fn KAboutData_BugAddress(self_: *const KAboutData) -> libqt_string;
    pub fn KAboutData_InternalBugAddress(
        self_: *const KAboutData,
    ) -> *const ::std::os::raw::c_char;
    pub fn KAboutData_Authors(self_: *const KAboutData) -> libqt_list;
    pub fn KAboutData_Credits(self_: *const KAboutData) -> libqt_list;
    pub fn KAboutData_Translators(self_: *const KAboutData) -> libqt_list;
    pub fn KAboutData_AboutTranslationTeam() -> libqt_string;
    pub fn KAboutData_Components(self_: *const KAboutData) -> libqt_list;
    pub fn KAboutData_OtherText(self_: *const KAboutData) -> libqt_string;
    pub fn KAboutData_Licenses(self_: *const KAboutData) -> libqt_list;
    pub fn KAboutData_CopyrightStatement(self_: *const KAboutData) -> libqt_string;
    pub fn KAboutData_CustomAuthorPlainText(self_: *const KAboutData) -> libqt_string;
    pub fn KAboutData_CustomAuthorRichText(self_: *const KAboutData) -> libqt_string;
    pub fn KAboutData_CustomAuthorTextEnabled(self_: *const KAboutData) -> bool;
    pub fn KAboutData_SetCustomAuthorText(
        self_: *mut KAboutData,
        plainText: libqt_string,
        richText: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_UnsetCustomAuthorText(self_: *mut KAboutData) -> *mut KAboutData;
    pub fn KAboutData_SetupCommandLine(
        self_: *mut KAboutData,
        parser: *mut QCommandLineParser,
    ) -> bool;
    pub fn KAboutData_ProcessCommandLine(
        self_: *mut KAboutData,
        parser: *mut QCommandLineParser,
    );
    pub fn KAboutData_SetDesktopFileName(
        self_: *mut KAboutData,
        desktopFileName: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_DesktopFileName(self_: *const KAboutData) -> libqt_string;
    pub fn KAboutData_AddAuthor22(
        self_: *mut KAboutData,
        name: libqt_string,
        task: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddAuthor32(
        self_: *mut KAboutData,
        name: libqt_string,
        task: libqt_string,
        emailAddress: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddAuthor4(
        self_: *mut KAboutData,
        name: libqt_string,
        task: libqt_string,
        emailAddress: libqt_string,
        webAddress: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddAuthor5(
        self_: *mut KAboutData,
        name: libqt_string,
        task: libqt_string,
        emailAddress: libqt_string,
        webAddress: libqt_string,
        avatarUrl: *const QUrl,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddCredit22(
        self_: *mut KAboutData,
        name: libqt_string,
        task: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddCredit32(
        self_: *mut KAboutData,
        name: libqt_string,
        task: libqt_string,
        emailAddress: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddCredit4(
        self_: *mut KAboutData,
        name: libqt_string,
        task: libqt_string,
        emailAddress: libqt_string,
        webAddress: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddCredit5(
        self_: *mut KAboutData,
        name: libqt_string,
        task: libqt_string,
        emailAddress: libqt_string,
        webAddress: libqt_string,
        avatarUrl: *const QUrl,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddComponent22(
        self_: *mut KAboutData,
        name: libqt_string,
        description: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddComponent32(
        self_: *mut KAboutData,
        name: libqt_string,
        description: libqt_string,
        version: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddComponent4(
        self_: *mut KAboutData,
        name: libqt_string,
        description: libqt_string,
        version: libqt_string,
        webAddress: libqt_string,
    ) -> *mut KAboutData;
    pub fn KAboutData_AddComponent5(
        self_: *mut KAboutData,
        name: libqt_string,
        description: libqt_string,
        version: libqt_string,
        webAddress: libqt_string,
        licenseKey: ::std::os::raw::c_int,
    ) -> *mut KAboutData;
    pub fn KAboutData_Delete(self_: *mut KAboutData);
    pub fn KCrash_Initialize();
    pub fn KCrash_DefaultCrashHandler(signal: ::std::os::raw::c_int);
    pub fn KCrash_SetCrashHandler(handler: isize);
    pub fn KCrash_CrashHandler() -> isize;
    pub fn KCrash_SetEmergencySaveFunction(saveFunction: isize);
    pub fn KCrash_EmergencySaveFunction() -> isize;
    pub fn KCrash_SetFlags(flags: ::std::os::raw::c_int);
    pub fn KCrash_SetDrKonqiEnabled(enabled: bool);
    pub fn KCrash_IsDrKonqiEnabled() -> bool;
    pub fn KCrash_SetErrorMessage(message: libqt_string);
    pub fn KCrash_SetErrorTags(details: libqt_map);
    pub fn KCrash_SetErrorExtraData(details: libqt_map);
    pub fn KCrash_SetGPUData(data: libqt_map);
    pub fn QApplication_New(
        argc: *mut ::std::os::raw::c_int,
        argv: *mut *mut ::std::os::raw::c_char,
    ) -> *mut QApplication;
    pub fn QApplication_New2(
        argc: *mut ::std::os::raw::c_int,
        argv: *mut *mut ::std::os::raw::c_char,
        param3: ::std::os::raw::c_int,
    ) -> *mut QApplication;
    pub fn QApplication_MetaObject(self_: *const QApplication) -> *mut QMetaObject;
    pub fn QApplication_Metacast(
        self_: *mut QApplication,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QApplication_Metacall(
        self_: *mut QApplication,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QApplication_Style() -> *mut QStyle;
    pub fn QApplication_SetStyle(style: *mut QStyle);
    pub fn QApplication_SetStyle2(style: libqt_string) -> *mut QStyle;
    pub fn QApplication_Palette(param1: *const QWidget) -> *mut QPalette;
    pub fn QApplication_Palette2(
        className: *const ::std::os::raw::c_char,
    ) -> *mut QPalette;
    pub fn QApplication_SetPalette(param1: *const QPalette);
    pub fn QApplication_Font() -> *mut QFont;
    pub fn QApplication_Font2(param1: *const QWidget) -> *mut QFont;
    pub fn QApplication_Font3(className: *const ::std::os::raw::c_char) -> *mut QFont;
    pub fn QApplication_SetFont(param1: *const QFont);
    pub fn QApplication_FontMetrics() -> *mut QFontMetrics;
    pub fn QApplication_AllWidgets() -> libqt_list;
    pub fn QApplication_TopLevelWidgets() -> libqt_list;
    pub fn QApplication_ActivePopupWidget() -> *mut QWidget;
    pub fn QApplication_ActiveModalWidget() -> *mut QWidget;
    pub fn QApplication_FocusWidget() -> *mut QWidget;
    pub fn QApplication_ActiveWindow() -> *mut QWidget;
    pub fn QApplication_SetActiveWindow(act: *mut QWidget);
    pub fn QApplication_WidgetAt(p: *const QPoint) -> *mut QWidget;
    pub fn QApplication_WidgetAt2(
        x: ::std::os::raw::c_int,
        y: ::std::os::raw::c_int,
    ) -> *mut QWidget;
    pub fn QApplication_TopLevelAt(p: *const QPoint) -> *mut QWidget;
    pub fn QApplication_TopLevelAt2(
        x: ::std::os::raw::c_int,
        y: ::std::os::raw::c_int,
    ) -> *mut QWidget;
    pub fn QApplication_Beep();
    pub fn QApplication_Alert(widget: *mut QWidget);
    pub fn QApplication_SetCursorFlashTime(cursorFlashTime: ::std::os::raw::c_int);
    pub fn QApplication_CursorFlashTime() -> ::std::os::raw::c_int;
    pub fn QApplication_SetDoubleClickInterval(
        doubleClickInterval: ::std::os::raw::c_int,
    );
    pub fn QApplication_DoubleClickInterval() -> ::std::os::raw::c_int;
    pub fn QApplication_SetKeyboardInputInterval(
        keyboardInputInterval: ::std::os::raw::c_int,
    );
    pub fn QApplication_KeyboardInputInterval() -> ::std::os::raw::c_int;
    pub fn QApplication_SetWheelScrollLines(wheelScrollLines: ::std::os::raw::c_int);
    pub fn QApplication_WheelScrollLines() -> ::std::os::raw::c_int;
    pub fn QApplication_SetStartDragTime(ms: ::std::os::raw::c_int);
    pub fn QApplication_StartDragTime() -> ::std::os::raw::c_int;
    pub fn QApplication_SetStartDragDistance(l: ::std::os::raw::c_int);
    pub fn QApplication_StartDragDistance() -> ::std::os::raw::c_int;
    pub fn QApplication_IsEffectEnabled(param1: ::std::os::raw::c_int) -> bool;
    pub fn QApplication_SetEffectEnabled(param1: ::std::os::raw::c_int);
    pub fn QApplication_Exec() -> ::std::os::raw::c_int;
    pub fn QApplication_Notify(
        self_: *mut QApplication,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn QApplication_FocusChanged(
        self_: *mut QApplication,
        old: *mut QWidget,
        now: *mut QWidget,
    );
    pub fn QApplication_StyleSheet(self_: *const QApplication) -> libqt_string;
    pub fn QApplication_AutoSipEnabled(self_: *const QApplication) -> bool;
    pub fn QApplication_SetStyleSheet(self_: *mut QApplication, sheet: libqt_string);
    pub fn QApplication_SetAutoSipEnabled(self_: *mut QApplication, enabled: bool);
    pub fn QApplication_CloseAllWindows();
    pub fn QApplication_AboutQt();
    pub fn QApplication_Event(self_: *mut QApplication, param1: *mut QEvent) -> bool;
    pub fn QApplication_SetPalette2(
        param1: *const QPalette,
        className: *const ::std::os::raw::c_char,
    );
    pub fn QApplication_SetFont2(
        param1: *const QFont,
        className: *const ::std::os::raw::c_char,
    );
    pub fn QApplication_Alert2(widget: *mut QWidget, duration: ::std::os::raw::c_int);
    pub fn QApplication_SetEffectEnabled2(param1: ::std::os::raw::c_int, enable: bool);
    pub fn QApplication_SuperMetaObject(self_: *const QApplication) -> *mut QMetaObject;
    pub fn QApplication_SuperMetacast(
        self_: *mut QApplication,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QApplication_SuperMetacall(
        self_: *mut QApplication,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QApplication_SuperNotify(
        self_: *mut QApplication,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn QApplication_SuperEvent(
        self_: *mut QApplication,
        param1: *mut QEvent,
    ) -> bool;
    pub fn QApplication_EventFilter(
        self_: *mut QApplication,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QApplication_SuperEventFilter(
        self_: *mut QApplication,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QApplication_TimerEvent(self_: *mut QApplication, event: *mut QTimerEvent);
    pub fn QApplication_SuperTimerEvent(
        self_: *mut QApplication,
        event: *mut QTimerEvent,
    );
    pub fn QApplication_ChildEvent(self_: *mut QApplication, event: *mut QChildEvent);
    pub fn QApplication_SuperChildEvent(
        self_: *mut QApplication,
        event: *mut QChildEvent,
    );
    pub fn QApplication_CustomEvent(self_: *mut QApplication, event: *mut QEvent);
    pub fn QApplication_SuperCustomEvent(self_: *mut QApplication, event: *mut QEvent);
    pub fn QApplication_ConnectNotify(
        self_: *mut QApplication,
        signal: *const QMetaMethod,
    );
    pub fn QApplication_SuperConnectNotify(
        self_: *mut QApplication,
        signal: *const QMetaMethod,
    );
    pub fn QApplication_DisconnectNotify(
        self_: *mut QApplication,
        signal: *const QMetaMethod,
    );
    pub fn QApplication_SuperDisconnectNotify(
        self_: *mut QApplication,
        signal: *const QMetaMethod,
    );
    pub fn QApplication_ResolveInterface(
        self_: *const QApplication,
        name: *const ::std::os::raw::c_char,
        revision: ::std::os::raw::c_int,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QApplication_Sender(self_: *const QApplication) -> *mut QObject;
    pub fn QApplication_SenderSignalIndex(
        self_: *const QApplication,
    ) -> ::std::os::raw::c_int;
    pub fn QApplication_Receivers(
        self_: *const QApplication,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QApplication_IsSignalConnected(
        self_: *const QApplication,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QApplication_Delete(self_: *mut QApplication);
    pub fn QGuiApplication_New(
        argc: *mut ::std::os::raw::c_int,
        argv: *mut *mut ::std::os::raw::c_char,
    ) -> *mut QGuiApplication;
    pub fn QGuiApplication_New2(
        argc: *mut ::std::os::raw::c_int,
        argv: *mut *mut ::std::os::raw::c_char,
        param3: ::std::os::raw::c_int,
    ) -> *mut QGuiApplication;
    pub fn QGuiApplication_MetaObject(self_: *const QGuiApplication) -> *mut QMetaObject;
    pub fn QGuiApplication_Metacast(
        self_: *mut QGuiApplication,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QGuiApplication_Metacall(
        self_: *mut QGuiApplication,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QGuiApplication_SetApplicationDisplayName(name: libqt_string);
    pub fn QGuiApplication_ApplicationDisplayName() -> libqt_string;
    pub fn QGuiApplication_SetBadgeNumber(
        self_: *mut QGuiApplication,
        number: ::std::os::raw::c_longlong,
    );
    pub fn QGuiApplication_SetDesktopFileName(name: libqt_string);
    pub fn QGuiApplication_DesktopFileName() -> libqt_string;
    pub fn QGuiApplication_AllWindows() -> libqt_list;
    pub fn QGuiApplication_TopLevelWindows() -> libqt_list;
    pub fn QGuiApplication_TopLevelAt(pos: *const QPoint) -> *mut QWindow;
    pub fn QGuiApplication_SetWindowIcon(icon: *const QIcon);
    pub fn QGuiApplication_WindowIcon() -> *mut QIcon;
    pub fn QGuiApplication_PlatformName() -> libqt_string;
    pub fn QGuiApplication_ModalWindow() -> *mut QWindow;
    pub fn QGuiApplication_FocusWindow() -> *mut QWindow;
    pub fn QGuiApplication_FocusObject() -> *mut QObject;
    pub fn QGuiApplication_PrimaryScreen() -> *mut QScreen;
    pub fn QGuiApplication_Screens() -> libqt_list;
    pub fn QGuiApplication_ScreenAt(point: *const QPoint) -> *mut QScreen;
    pub fn QGuiApplication_DevicePixelRatio(self_: *const QGuiApplication) -> f64;
    pub fn QGuiApplication_OverrideCursor() -> *mut QCursor;
    pub fn QGuiApplication_SetOverrideCursor(overrideCursor: *const QCursor);
    pub fn QGuiApplication_ChangeOverrideCursor(param1: *const QCursor);
    pub fn QGuiApplication_RestoreOverrideCursor();
    pub fn QGuiApplication_Font() -> *mut QFont;
    pub fn QGuiApplication_SetFont(font: *const QFont);
    pub fn QGuiApplication_Clipboard() -> *mut QClipboard;
    pub fn QGuiApplication_Palette() -> *mut QPalette;
    pub fn QGuiApplication_SetPalette(pal: *const QPalette);
    pub fn QGuiApplication_KeyboardModifiers() -> ::std::os::raw::c_int;
    pub fn QGuiApplication_QueryKeyboardModifiers() -> ::std::os::raw::c_int;
    pub fn QGuiApplication_MouseButtons() -> ::std::os::raw::c_int;
    pub fn QGuiApplication_SetLayoutDirection(direction: ::std::os::raw::c_int);
    pub fn QGuiApplication_LayoutDirection() -> ::std::os::raw::c_int;
    pub fn QGuiApplication_IsRightToLeft() -> bool;
    pub fn QGuiApplication_IsLeftToRight() -> bool;
    pub fn QGuiApplication_StyleHints() -> *mut QStyleHints;
    pub fn QGuiApplication_SetDesktopSettingsAware(on: bool);
    pub fn QGuiApplication_DesktopSettingsAware() -> bool;
    pub fn QGuiApplication_InputMethod() -> *mut QInputMethod;
    pub fn QGuiApplication_PlatformNativeInterface() -> *mut QPlatformNativeInterface;
    pub fn QGuiApplication_PlatformFunction(function: libqt_string) -> isize;
    pub fn QGuiApplication_SetQuitOnLastWindowClosed(quit: bool);
    pub fn QGuiApplication_QuitOnLastWindowClosed() -> bool;
    pub fn QGuiApplication_ApplicationState() -> ::std::os::raw::c_int;
    pub fn QGuiApplication_SetHighDpiScaleFactorRoundingPolicy(
        policy: ::std::os::raw::c_int,
    );
    pub fn QGuiApplication_HighDpiScaleFactorRoundingPolicy() -> ::std::os::raw::c_int;
    pub fn QGuiApplication_Exec() -> ::std::os::raw::c_int;
    pub fn QGuiApplication_Notify(
        self_: *mut QGuiApplication,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn QGuiApplication_IsSessionRestored(self_: *const QGuiApplication) -> bool;
    pub fn QGuiApplication_SessionId(self_: *const QGuiApplication) -> libqt_string;
    pub fn QGuiApplication_SessionKey(self_: *const QGuiApplication) -> libqt_string;
    pub fn QGuiApplication_IsSavingSession(self_: *const QGuiApplication) -> bool;
    pub fn QGuiApplication_Sync();
    pub fn QGuiApplication_FontDatabaseChanged(self_: *mut QGuiApplication);
    pub fn QGuiApplication_ScreenAdded(
        self_: *mut QGuiApplication,
        screen: *mut QScreen,
    );
    pub fn QGuiApplication_ScreenRemoved(
        self_: *mut QGuiApplication,
        screen: *mut QScreen,
    );
    pub fn QGuiApplication_PrimaryScreenChanged(
        self_: *mut QGuiApplication,
        screen: *mut QScreen,
    );
    pub fn QGuiApplication_LastWindowClosed(self_: *mut QGuiApplication);
    pub fn QGuiApplication_FocusObjectChanged(
        self_: *mut QGuiApplication,
        focusObject: *mut QObject,
    );
    pub fn QGuiApplication_FocusWindowChanged(
        self_: *mut QGuiApplication,
        focusWindow: *mut QWindow,
    );
    pub fn QGuiApplication_ApplicationStateChanged(
        self_: *mut QGuiApplication,
        state: ::std::os::raw::c_int,
    );
    pub fn QGuiApplication_LayoutDirectionChanged(
        self_: *mut QGuiApplication,
        direction: ::std::os::raw::c_int,
    );
    pub fn QGuiApplication_CommitDataRequest(
        self_: *mut QGuiApplication,
        sessionManager: *mut QSessionManager,
    );
    pub fn QGuiApplication_SaveStateRequest(
        self_: *mut QGuiApplication,
        sessionManager: *mut QSessionManager,
    );
    pub fn QGuiApplication_ApplicationDisplayNameChanged(self_: *mut QGuiApplication);
    pub fn QGuiApplication_PaletteChanged(
        self_: *mut QGuiApplication,
        pal: *const QPalette,
    );
    pub fn QGuiApplication_FontChanged(self_: *mut QGuiApplication, font: *const QFont);
    pub fn QGuiApplication_Event(
        self_: *mut QGuiApplication,
        param1: *mut QEvent,
    ) -> bool;
    pub fn QGuiApplication_SuperMetaObject(
        self_: *const QGuiApplication,
    ) -> *mut QMetaObject;
    pub fn QGuiApplication_SuperMetacast(
        self_: *mut QGuiApplication,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QGuiApplication_SuperMetacall(
        self_: *mut QGuiApplication,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QGuiApplication_SuperNotify(
        self_: *mut QGuiApplication,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn QGuiApplication_SuperEvent(
        self_: *mut QGuiApplication,
        param1: *mut QEvent,
    ) -> bool;
    pub fn QGuiApplication_EventFilter(
        self_: *mut QGuiApplication,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QGuiApplication_SuperEventFilter(
        self_: *mut QGuiApplication,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QGuiApplication_TimerEvent(
        self_: *mut QGuiApplication,
        event: *mut QTimerEvent,
    );
    pub fn QGuiApplication_SuperTimerEvent(
        self_: *mut QGuiApplication,
        event: *mut QTimerEvent,
    );
    pub fn QGuiApplication_ChildEvent(
        self_: *mut QGuiApplication,
        event: *mut QChildEvent,
    );
    pub fn QGuiApplication_SuperChildEvent(
        self_: *mut QGuiApplication,
        event: *mut QChildEvent,
    );
    pub fn QGuiApplication_CustomEvent(self_: *mut QGuiApplication, event: *mut QEvent);
    pub fn QGuiApplication_SuperCustomEvent(
        self_: *mut QGuiApplication,
        event: *mut QEvent,
    );
    pub fn QGuiApplication_ConnectNotify(
        self_: *mut QGuiApplication,
        signal: *const QMetaMethod,
    );
    pub fn QGuiApplication_SuperConnectNotify(
        self_: *mut QGuiApplication,
        signal: *const QMetaMethod,
    );
    pub fn QGuiApplication_DisconnectNotify(
        self_: *mut QGuiApplication,
        signal: *const QMetaMethod,
    );
    pub fn QGuiApplication_SuperDisconnectNotify(
        self_: *mut QGuiApplication,
        signal: *const QMetaMethod,
    );
    pub fn QGuiApplication_ResolveInterface(
        self_: *const QGuiApplication,
        name: *const ::std::os::raw::c_char,
        revision: ::std::os::raw::c_int,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QGuiApplication_Sender(self_: *const QGuiApplication) -> *mut QObject;
    pub fn QGuiApplication_SenderSignalIndex(
        self_: *const QGuiApplication,
    ) -> ::std::os::raw::c_int;
    pub fn QGuiApplication_Receivers(
        self_: *const QGuiApplication,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QGuiApplication_IsSignalConnected(
        self_: *const QGuiApplication,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QGuiApplication_Delete(self_: *mut QGuiApplication);
    pub fn QWidget_New(parent: *mut QWidget) -> *mut QWidget;
    pub fn QWidget_New2() -> *mut QWidget;
    pub fn QWidget_New3(parent: *mut QWidget, f: ::std::os::raw::c_int) -> *mut QWidget;
    pub fn QWidget_AsQPaintDevice(self_: *const QWidget) -> *mut QPaintDevice;
    pub fn QWidget_FromQPaintDevice(_qpaintdevice: *const QPaintDevice) -> *mut QWidget;
    pub fn QWidget_MetaObject(self_: *const QWidget) -> *mut QMetaObject;
    pub fn QWidget_Metacast(
        self_: *mut QWidget,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QWidget_Metacall(
        self_: *mut QWidget,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QWidget_DevType(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_WinId(self_: *const QWidget) -> usize;
    pub fn QWidget_CreateWinId(self_: *mut QWidget);
    pub fn QWidget_InternalWinId(self_: *const QWidget) -> usize;
    pub fn QWidget_EffectiveWinId(self_: *const QWidget) -> usize;
    pub fn QWidget_Style(self_: *const QWidget) -> *mut QStyle;
    pub fn QWidget_SetStyle(self_: *mut QWidget, style: *mut QStyle);
    pub fn QWidget_IsTopLevel(self_: *const QWidget) -> bool;
    pub fn QWidget_IsWindow(self_: *const QWidget) -> bool;
    pub fn QWidget_IsModal(self_: *const QWidget) -> bool;
    pub fn QWidget_WindowModality(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_SetWindowModality(
        self_: *mut QWidget,
        windowModality: ::std::os::raw::c_int,
    );
    pub fn QWidget_IsEnabled(self_: *const QWidget) -> bool;
    pub fn QWidget_IsEnabledTo(self_: *const QWidget, param1: *const QWidget) -> bool;
    pub fn QWidget_SetEnabled(self_: *mut QWidget, enabled: bool);
    pub fn QWidget_SetDisabled(self_: *mut QWidget, disabled: bool);
    pub fn QWidget_SetWindowModified(self_: *mut QWidget, windowModified: bool);
    pub fn QWidget_FrameGeometry(self_: *const QWidget) -> *mut QRect;
    pub fn QWidget_Geometry(self_: *const QWidget) -> *mut QRect;
    pub fn QWidget_NormalGeometry(self_: *const QWidget) -> *mut QRect;
    pub fn QWidget_X(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_Y(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_Pos(self_: *const QWidget) -> *mut QPoint;
    pub fn QWidget_FrameSize(self_: *const QWidget) -> *mut QSize;
    pub fn QWidget_Size(self_: *const QWidget) -> *mut QSize;
    pub fn QWidget_Width(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_Height(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_Rect(self_: *const QWidget) -> *mut QRect;
    pub fn QWidget_ChildrenRect(self_: *const QWidget) -> *mut QRect;
    pub fn QWidget_ChildrenRegion(self_: *const QWidget) -> *mut QRegion;
    pub fn QWidget_MinimumSize(self_: *const QWidget) -> *mut QSize;
    pub fn QWidget_MaximumSize(self_: *const QWidget) -> *mut QSize;
    pub fn QWidget_MinimumWidth(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_MinimumHeight(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_MaximumWidth(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_MaximumHeight(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_SetMinimumSize(self_: *mut QWidget, minimumSize: *const QSize);
    pub fn QWidget_SetMinimumSize2(
        self_: *mut QWidget,
        minw: ::std::os::raw::c_int,
        minh: ::std::os::raw::c_int,
    );
    pub fn QWidget_SetMaximumSize(self_: *mut QWidget, maximumSize: *const QSize);
    pub fn QWidget_SetMaximumSize2(
        self_: *mut QWidget,
        maxw: ::std::os::raw::c_int,
        maxh: ::std::os::raw::c_int,
    );
    pub fn QWidget_SetMinimumWidth(self_: *mut QWidget, minw: ::std::os::raw::c_int);
    pub fn QWidget_SetMinimumHeight(self_: *mut QWidget, minh: ::std::os::raw::c_int);
    pub fn QWidget_SetMaximumWidth(self_: *mut QWidget, maxw: ::std::os::raw::c_int);
    pub fn QWidget_SetMaximumHeight(self_: *mut QWidget, maxh: ::std::os::raw::c_int);
    pub fn QWidget_SizeIncrement(self_: *const QWidget) -> *mut QSize;
    pub fn QWidget_SetSizeIncrement(self_: *mut QWidget, sizeIncrement: *const QSize);
    pub fn QWidget_SetSizeIncrement2(
        self_: *mut QWidget,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
    );
    pub fn QWidget_BaseSize(self_: *const QWidget) -> *mut QSize;
    pub fn QWidget_SetBaseSize(self_: *mut QWidget, baseSize: *const QSize);
    pub fn QWidget_SetBaseSize2(
        self_: *mut QWidget,
        basew: ::std::os::raw::c_int,
        baseh: ::std::os::raw::c_int,
    );
    pub fn QWidget_SetFixedSize(self_: *mut QWidget, fixedSize: *const QSize);
    pub fn QWidget_SetFixedSize2(
        self_: *mut QWidget,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
    );
    pub fn QWidget_SetFixedWidth(self_: *mut QWidget, w: ::std::os::raw::c_int);
    pub fn QWidget_SetFixedHeight(self_: *mut QWidget, h: ::std::os::raw::c_int);
    pub fn QWidget_MapToGlobal(
        self_: *const QWidget,
        param1: *const QPointF,
    ) -> *mut QPointF;
    pub fn QWidget_MapToGlobal2(
        self_: *const QWidget,
        param1: *const QPoint,
    ) -> *mut QPoint;
    pub fn QWidget_MapFromGlobal(
        self_: *const QWidget,
        param1: *const QPointF,
    ) -> *mut QPointF;
    pub fn QWidget_MapFromGlobal2(
        self_: *const QWidget,
        param1: *const QPoint,
    ) -> *mut QPoint;
    pub fn QWidget_MapToParent(
        self_: *const QWidget,
        param1: *const QPointF,
    ) -> *mut QPointF;
    pub fn QWidget_MapToParent2(
        self_: *const QWidget,
        param1: *const QPoint,
    ) -> *mut QPoint;
    pub fn QWidget_MapFromParent(
        self_: *const QWidget,
        param1: *const QPointF,
    ) -> *mut QPointF;
    pub fn QWidget_MapFromParent2(
        self_: *const QWidget,
        param1: *const QPoint,
    ) -> *mut QPoint;
    pub fn QWidget_MapTo(
        self_: *const QWidget,
        param1: *const QWidget,
        param2: *const QPointF,
    ) -> *mut QPointF;
    pub fn QWidget_MapTo2(
        self_: *const QWidget,
        param1: *const QWidget,
        param2: *const QPoint,
    ) -> *mut QPoint;
    pub fn QWidget_MapFrom(
        self_: *const QWidget,
        param1: *const QWidget,
        param2: *const QPointF,
    ) -> *mut QPointF;
    pub fn QWidget_MapFrom2(
        self_: *const QWidget,
        param1: *const QWidget,
        param2: *const QPoint,
    ) -> *mut QPoint;
    pub fn QWidget_Window(self_: *const QWidget) -> *mut QWidget;
    pub fn QWidget_NativeParentWidget(self_: *const QWidget) -> *mut QWidget;
    pub fn QWidget_TopLevelWidget(self_: *const QWidget) -> *mut QWidget;
    pub fn QWidget_Palette(self_: *const QWidget) -> *mut QPalette;
    pub fn QWidget_SetPalette(self_: *mut QWidget, palette: *const QPalette);
    pub fn QWidget_SetBackgroundRole(
        self_: *mut QWidget,
        backgroundRole: ::std::os::raw::c_int,
    );
    pub fn QWidget_BackgroundRole(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_SetForegroundRole(
        self_: *mut QWidget,
        foregroundRole: ::std::os::raw::c_int,
    );
    pub fn QWidget_ForegroundRole(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_Font(self_: *const QWidget) -> *mut QFont;
    pub fn QWidget_SetFont(self_: *mut QWidget, font: *const QFont);
    pub fn QWidget_FontMetrics(self_: *const QWidget) -> *mut QFontMetrics;
    pub fn QWidget_FontInfo(self_: *const QWidget) -> *mut QFontInfo;
    pub fn QWidget_Cursor(self_: *const QWidget) -> *mut QCursor;
    pub fn QWidget_SetCursor(self_: *mut QWidget, cursor: *const QCursor);
    pub fn QWidget_UnsetCursor(self_: *mut QWidget);
    pub fn QWidget_SetMouseTracking(self_: *mut QWidget, enable: bool);
    pub fn QWidget_HasMouseTracking(self_: *const QWidget) -> bool;
    pub fn QWidget_UnderMouse(self_: *const QWidget) -> bool;
    pub fn QWidget_SetTabletTracking(self_: *mut QWidget, enable: bool);
    pub fn QWidget_HasTabletTracking(self_: *const QWidget) -> bool;
    pub fn QWidget_SetMask(self_: *mut QWidget, mask: *const QBitmap);
    pub fn QWidget_SetMask2(self_: *mut QWidget, mask: *const QRegion);
    pub fn QWidget_Mask(self_: *const QWidget) -> *mut QRegion;
    pub fn QWidget_ClearMask(self_: *mut QWidget);
    pub fn QWidget_Render(self_: *mut QWidget, target: *mut QPaintDevice);
    pub fn QWidget_Render2(self_: *mut QWidget, painter: *mut QPainter);
    pub fn QWidget_Grab(self_: *mut QWidget) -> *mut QPixmap;
    pub fn QWidget_GraphicsEffect(self_: *const QWidget) -> *mut QGraphicsEffect;
    pub fn QWidget_SetGraphicsEffect(self_: *mut QWidget, effect: *mut QGraphicsEffect);
    pub fn QWidget_GrabGesture(self_: *mut QWidget, type_: ::std::os::raw::c_int);
    pub fn QWidget_UngrabGesture(self_: *mut QWidget, type_: ::std::os::raw::c_int);
    pub fn QWidget_SetWindowTitle(self_: *mut QWidget, windowTitle: libqt_string);
    pub fn QWidget_SetStyleSheet(self_: *mut QWidget, styleSheet: libqt_string);
    pub fn QWidget_StyleSheet(self_: *const QWidget) -> libqt_string;
    pub fn QWidget_WindowTitle(self_: *const QWidget) -> libqt_string;
    pub fn QWidget_SetWindowIcon(self_: *mut QWidget, icon: *const QIcon);
    pub fn QWidget_WindowIcon(self_: *const QWidget) -> *mut QIcon;
    pub fn QWidget_SetWindowIconText(self_: *mut QWidget, windowIconText: libqt_string);
    pub fn QWidget_WindowIconText(self_: *const QWidget) -> libqt_string;
    pub fn QWidget_SetWindowRole(self_: *mut QWidget, windowRole: libqt_string);
    pub fn QWidget_WindowRole(self_: *const QWidget) -> libqt_string;
    pub fn QWidget_SetWindowFilePath(self_: *mut QWidget, filePath: libqt_string);
    pub fn QWidget_WindowFilePath(self_: *const QWidget) -> libqt_string;
    pub fn QWidget_SetWindowOpacity(self_: *mut QWidget, level: f64);
    pub fn QWidget_WindowOpacity(self_: *const QWidget) -> f64;
    pub fn QWidget_IsWindowModified(self_: *const QWidget) -> bool;
    pub fn QWidget_SetToolTip(self_: *mut QWidget, toolTip: libqt_string);
    pub fn QWidget_ToolTip(self_: *const QWidget) -> libqt_string;
    pub fn QWidget_SetToolTipDuration(self_: *mut QWidget, msec: ::std::os::raw::c_int);
    pub fn QWidget_ToolTipDuration(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_SetStatusTip(self_: *mut QWidget, statusTip: libqt_string);
    pub fn QWidget_StatusTip(self_: *const QWidget) -> libqt_string;
    pub fn QWidget_SetWhatsThis(self_: *mut QWidget, whatsThis: libqt_string);
    pub fn QWidget_WhatsThis(self_: *const QWidget) -> libqt_string;
    pub fn QWidget_AccessibleName(self_: *const QWidget) -> libqt_string;
    pub fn QWidget_SetAccessibleName(self_: *mut QWidget, name: libqt_string);
    pub fn QWidget_AccessibleDescription(self_: *const QWidget) -> libqt_string;
    pub fn QWidget_SetAccessibleDescription(
        self_: *mut QWidget,
        description: libqt_string,
    );
    pub fn QWidget_SetLayoutDirection(
        self_: *mut QWidget,
        direction: ::std::os::raw::c_int,
    );
    pub fn QWidget_LayoutDirection(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_UnsetLayoutDirection(self_: *mut QWidget);
    pub fn QWidget_SetLocale(self_: *mut QWidget, locale: *const QLocale);
    pub fn QWidget_Locale(self_: *const QWidget) -> *mut QLocale;
    pub fn QWidget_UnsetLocale(self_: *mut QWidget);
    pub fn QWidget_IsRightToLeft(self_: *const QWidget) -> bool;
    pub fn QWidget_IsLeftToRight(self_: *const QWidget) -> bool;
    pub fn QWidget_SetFocus(self_: *mut QWidget);
    pub fn QWidget_IsActiveWindow(self_: *const QWidget) -> bool;
    pub fn QWidget_ActivateWindow(self_: *mut QWidget);
    pub fn QWidget_ClearFocus(self_: *mut QWidget);
    pub fn QWidget_SetFocus2(self_: *mut QWidget, reason: ::std::os::raw::c_int);
    pub fn QWidget_FocusPolicy(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_SetFocusPolicy(self_: *mut QWidget, policy: ::std::os::raw::c_int);
    pub fn QWidget_HasFocus(self_: *const QWidget) -> bool;
    pub fn QWidget_SetTabOrder(param1: *mut QWidget, param2: *mut QWidget);
    pub fn QWidget_SetFocusProxy(self_: *mut QWidget, focusProxy: *mut QWidget);
    pub fn QWidget_FocusProxy(self_: *const QWidget) -> *mut QWidget;
    pub fn QWidget_ContextMenuPolicy(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_SetContextMenuPolicy(
        self_: *mut QWidget,
        policy: ::std::os::raw::c_int,
    );
    pub fn QWidget_GrabMouse(self_: *mut QWidget);
    pub fn QWidget_GrabMouse2(self_: *mut QWidget, param1: *const QCursor);
    pub fn QWidget_ReleaseMouse(self_: *mut QWidget);
    pub fn QWidget_GrabKeyboard(self_: *mut QWidget);
    pub fn QWidget_ReleaseKeyboard(self_: *mut QWidget);
    pub fn QWidget_GrabShortcut(
        self_: *mut QWidget,
        key: *const QKeySequence,
    ) -> ::std::os::raw::c_int;
    pub fn QWidget_ReleaseShortcut(self_: *mut QWidget, id: ::std::os::raw::c_int);
    pub fn QWidget_SetShortcutEnabled(self_: *mut QWidget, id: ::std::os::raw::c_int);
    pub fn QWidget_SetShortcutAutoRepeat(self_: *mut QWidget, id: ::std::os::raw::c_int);
    pub fn QWidget_MouseGrabber() -> *mut QWidget;
    pub fn QWidget_KeyboardGrabber() -> *mut QWidget;
    pub fn QWidget_UpdatesEnabled(self_: *const QWidget) -> bool;
    pub fn QWidget_SetUpdatesEnabled(self_: *mut QWidget, enable: bool);
    pub fn QWidget_GraphicsProxyWidget(
        self_: *const QWidget,
    ) -> *mut QGraphicsProxyWidget;
    pub fn QWidget_Update(self_: *mut QWidget);
    pub fn QWidget_Repaint(self_: *mut QWidget);
    pub fn QWidget_Update2(
        self_: *mut QWidget,
        x: ::std::os::raw::c_int,
        y: ::std::os::raw::c_int,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
    );
    pub fn QWidget_Update3(self_: *mut QWidget, param1: *const QRect);
    pub fn QWidget_Update4(self_: *mut QWidget, param1: *const QRegion);
    pub fn QWidget_Repaint2(
        self_: *mut QWidget,
        x: ::std::os::raw::c_int,
        y: ::std::os::raw::c_int,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
    );
    pub fn QWidget_Repaint3(self_: *mut QWidget, param1: *const QRect);
    pub fn QWidget_Repaint4(self_: *mut QWidget, param1: *const QRegion);
    pub fn QWidget_SetVisible(self_: *mut QWidget, visible: bool);
    pub fn QWidget_SetHidden(self_: *mut QWidget, hidden: bool);
    pub fn QWidget_Show(self_: *mut QWidget);
    pub fn QWidget_Hide(self_: *mut QWidget);
    pub fn QWidget_ShowMinimized(self_: *mut QWidget);
    pub fn QWidget_ShowMaximized(self_: *mut QWidget);
    pub fn QWidget_ShowFullScreen(self_: *mut QWidget);
    pub fn QWidget_ShowNormal(self_: *mut QWidget);
    pub fn QWidget_Close(self_: *mut QWidget) -> bool;
    pub fn QWidget_Raise(self_: *mut QWidget);
    pub fn QWidget_Lower(self_: *mut QWidget);
    pub fn QWidget_StackUnder(self_: *mut QWidget, param1: *mut QWidget);
    pub fn QWidget_Move(
        self_: *mut QWidget,
        x: ::std::os::raw::c_int,
        y: ::std::os::raw::c_int,
    );
    pub fn QWidget_Move2(self_: *mut QWidget, param1: *const QPoint);
    pub fn QWidget_Resize(
        self_: *mut QWidget,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
    );
    pub fn QWidget_Resize2(self_: *mut QWidget, param1: *const QSize);
    pub fn QWidget_SetGeometry(
        self_: *mut QWidget,
        x: ::std::os::raw::c_int,
        y: ::std::os::raw::c_int,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
    );
    pub fn QWidget_SetGeometry2(self_: *mut QWidget, geometry: *const QRect);
    pub fn QWidget_SaveGeometry(self_: *const QWidget) -> libqt_string;
    pub fn QWidget_RestoreGeometry(self_: *mut QWidget, geometry: libqt_string) -> bool;
    pub fn QWidget_AdjustSize(self_: *mut QWidget);
    pub fn QWidget_IsVisible(self_: *const QWidget) -> bool;
    pub fn QWidget_IsVisibleTo(self_: *const QWidget, param1: *const QWidget) -> bool;
    pub fn QWidget_IsHidden(self_: *const QWidget) -> bool;
    pub fn QWidget_IsMinimized(self_: *const QWidget) -> bool;
    pub fn QWidget_IsMaximized(self_: *const QWidget) -> bool;
    pub fn QWidget_IsFullScreen(self_: *const QWidget) -> bool;
    pub fn QWidget_WindowState(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_SetWindowState(self_: *mut QWidget, state: ::std::os::raw::c_int);
    pub fn QWidget_OverrideWindowState(
        self_: *mut QWidget,
        state: ::std::os::raw::c_int,
    );
    pub fn QWidget_SizeHint(self_: *const QWidget) -> *mut QSize;
    pub fn QWidget_MinimumSizeHint(self_: *const QWidget) -> *mut QSize;
    pub fn QWidget_SizePolicy(self_: *const QWidget) -> *mut QSizePolicy;
    pub fn QWidget_SetSizePolicy(self_: *mut QWidget, sizePolicy: *mut QSizePolicy);
    pub fn QWidget_SetSizePolicy2(
        self_: *mut QWidget,
        horizontal: ::std::os::raw::c_int,
        vertical: ::std::os::raw::c_int,
    );
    pub fn QWidget_HeightForWidth(
        self_: *const QWidget,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QWidget_HasHeightForWidth(self_: *const QWidget) -> bool;
    pub fn QWidget_VisibleRegion(self_: *const QWidget) -> *mut QRegion;
    pub fn QWidget_SetContentsMargins(
        self_: *mut QWidget,
        left: ::std::os::raw::c_int,
        top: ::std::os::raw::c_int,
        right: ::std::os::raw::c_int,
        bottom: ::std::os::raw::c_int,
    );
    pub fn QWidget_SetContentsMargins2(self_: *mut QWidget, margins: *const QMargins);
    pub fn QWidget_ContentsMargins(self_: *const QWidget) -> *mut QMargins;
    pub fn QWidget_ContentsRect(self_: *const QWidget) -> *mut QRect;
    pub fn QWidget_Layout(self_: *const QWidget) -> *mut QLayout;
    pub fn QWidget_SetLayout(self_: *mut QWidget, layout: *mut QLayout);
    pub fn QWidget_UpdateGeometry(self_: *mut QWidget);
    pub fn QWidget_SetParent(self_: *mut QWidget, parent: *mut QWidget);
    pub fn QWidget_SetParent2(
        self_: *mut QWidget,
        parent: *mut QWidget,
        f: ::std::os::raw::c_int,
    );
    pub fn QWidget_Scroll(
        self_: *mut QWidget,
        dx: ::std::os::raw::c_int,
        dy: ::std::os::raw::c_int,
    );
    pub fn QWidget_Scroll2(
        self_: *mut QWidget,
        dx: ::std::os::raw::c_int,
        dy: ::std::os::raw::c_int,
        param3: *const QRect,
    );
    pub fn QWidget_FocusWidget(self_: *const QWidget) -> *mut QWidget;
    pub fn QWidget_NextInFocusChain(self_: *const QWidget) -> *mut QWidget;
    pub fn QWidget_PreviousInFocusChain(self_: *const QWidget) -> *mut QWidget;
    pub fn QWidget_AcceptDrops(self_: *const QWidget) -> bool;
    pub fn QWidget_SetAcceptDrops(self_: *mut QWidget, on: bool);
    pub fn QWidget_AddAction(self_: *mut QWidget, action: *mut QAction);
    pub fn QWidget_AddActions(self_: *mut QWidget, actions: libqt_list);
    pub fn QWidget_InsertActions(
        self_: *mut QWidget,
        before: *mut QAction,
        actions: libqt_list,
    );
    pub fn QWidget_InsertAction(
        self_: *mut QWidget,
        before: *mut QAction,
        action: *mut QAction,
    );
    pub fn QWidget_RemoveAction(self_: *mut QWidget, action: *mut QAction);
    pub fn QWidget_Actions(self_: *const QWidget) -> libqt_list;
    pub fn QWidget_AddAction2(self_: *mut QWidget, text: libqt_string) -> *mut QAction;
    pub fn QWidget_AddAction3(
        self_: *mut QWidget,
        icon: *const QIcon,
        text: libqt_string,
    ) -> *mut QAction;
    pub fn QWidget_AddAction4(
        self_: *mut QWidget,
        text: libqt_string,
        shortcut: *const QKeySequence,
    ) -> *mut QAction;
    pub fn QWidget_AddAction5(
        self_: *mut QWidget,
        icon: *const QIcon,
        text: libqt_string,
        shortcut: *const QKeySequence,
    ) -> *mut QAction;
    pub fn QWidget_ParentWidget(self_: *const QWidget) -> *mut QWidget;
    pub fn QWidget_SetWindowFlags(self_: *mut QWidget, type_: ::std::os::raw::c_int);
    pub fn QWidget_WindowFlags(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_SetWindowFlag(self_: *mut QWidget, param1: ::std::os::raw::c_int);
    pub fn QWidget_OverrideWindowFlags(
        self_: *mut QWidget,
        type_: ::std::os::raw::c_int,
    );
    pub fn QWidget_WindowType(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_Find(param1: ::std::os::raw::c_ulonglong) -> *mut QWidget;
    pub fn QWidget_ChildAt(
        self_: *const QWidget,
        x: ::std::os::raw::c_int,
        y: ::std::os::raw::c_int,
    ) -> *mut QWidget;
    pub fn QWidget_ChildAt2(self_: *const QWidget, p: *const QPoint) -> *mut QWidget;
    pub fn QWidget_ChildAt3(self_: *const QWidget, p: *const QPointF) -> *mut QWidget;
    pub fn QWidget_SetAttribute(self_: *mut QWidget, param1: ::std::os::raw::c_int);
    pub fn QWidget_TestAttribute(
        self_: *const QWidget,
        param1: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QWidget_PaintEngine(self_: *const QWidget) -> *mut QPaintEngine;
    pub fn QWidget_EnsurePolished(self_: *const QWidget);
    pub fn QWidget_IsAncestorOf(self_: *const QWidget, child: *const QWidget) -> bool;
    pub fn QWidget_AutoFillBackground(self_: *const QWidget) -> bool;
    pub fn QWidget_SetAutoFillBackground(self_: *mut QWidget, enabled: bool);
    pub fn QWidget_BackingStore(self_: *const QWidget) -> *mut QBackingStore;
    pub fn QWidget_WindowHandle(self_: *const QWidget) -> *mut QWindow;
    pub fn QWidget_Screen(self_: *const QWidget) -> *mut QScreen;
    pub fn QWidget_SetScreen(self_: *mut QWidget, screen: *mut QScreen);
    pub fn QWidget_CreateWindowContainer(window: *mut QWindow) -> *mut QWidget;
    pub fn QWidget_WindowTitleChanged(self_: *mut QWidget, title: libqt_string);
    pub fn QWidget_WindowIconChanged(self_: *mut QWidget, icon: *const QIcon);
    pub fn QWidget_WindowIconTextChanged(self_: *mut QWidget, iconText: libqt_string);
    pub fn QWidget_CustomContextMenuRequested(self_: *mut QWidget, pos: *const QPoint);
    pub fn QWidget_Event(self_: *mut QWidget, event: *mut QEvent) -> bool;
    pub fn QWidget_MousePressEvent(self_: *mut QWidget, event: *mut QMouseEvent);
    pub fn QWidget_MouseReleaseEvent(self_: *mut QWidget, event: *mut QMouseEvent);
    pub fn QWidget_MouseDoubleClickEvent(self_: *mut QWidget, event: *mut QMouseEvent);
    pub fn QWidget_MouseMoveEvent(self_: *mut QWidget, event: *mut QMouseEvent);
    pub fn QWidget_WheelEvent(self_: *mut QWidget, event: *mut QWheelEvent);
    pub fn QWidget_KeyPressEvent(self_: *mut QWidget, event: *mut QKeyEvent);
    pub fn QWidget_KeyReleaseEvent(self_: *mut QWidget, event: *mut QKeyEvent);
    pub fn QWidget_FocusInEvent(self_: *mut QWidget, event: *mut QFocusEvent);
    pub fn QWidget_FocusOutEvent(self_: *mut QWidget, event: *mut QFocusEvent);
    pub fn QWidget_EnterEvent(self_: *mut QWidget, event: *mut QEnterEvent);
    pub fn QWidget_LeaveEvent(self_: *mut QWidget, event: *mut QEvent);
    pub fn QWidget_PaintEvent(self_: *mut QWidget, event: *mut QPaintEvent);
    pub fn QWidget_MoveEvent(self_: *mut QWidget, event: *mut QMoveEvent);
    pub fn QWidget_ResizeEvent(self_: *mut QWidget, event: *mut QResizeEvent);
    pub fn QWidget_CloseEvent(self_: *mut QWidget, event: *mut QCloseEvent);
    pub fn QWidget_ContextMenuEvent(self_: *mut QWidget, event: *mut QContextMenuEvent);
    pub fn QWidget_TabletEvent(self_: *mut QWidget, event: *mut QTabletEvent);
    pub fn QWidget_ActionEvent(self_: *mut QWidget, event: *mut QActionEvent);
    pub fn QWidget_DragEnterEvent(self_: *mut QWidget, event: *mut QDragEnterEvent);
    pub fn QWidget_DragMoveEvent(self_: *mut QWidget, event: *mut QDragMoveEvent);
    pub fn QWidget_DragLeaveEvent(self_: *mut QWidget, event: *mut QDragLeaveEvent);
    pub fn QWidget_DropEvent(self_: *mut QWidget, event: *mut QDropEvent);
    pub fn QWidget_ShowEvent(self_: *mut QWidget, event: *mut QShowEvent);
    pub fn QWidget_HideEvent(self_: *mut QWidget, event: *mut QHideEvent);
    pub fn QWidget_NativeEvent(
        self_: *mut QWidget,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QWidget_ChangeEvent(self_: *mut QWidget, param1: *mut QEvent);
    pub fn QWidget_Metric(
        self_: *const QWidget,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QWidget_InitPainter(self_: *const QWidget, painter: *mut QPainter);
    pub fn QWidget_Redirected(
        self_: *const QWidget,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QWidget_SharedPainter(self_: *const QWidget) -> *mut QPainter;
    pub fn QWidget_InputMethodEvent(self_: *mut QWidget, param1: *mut QInputMethodEvent);
    pub fn QWidget_InputMethodQuery(
        self_: *const QWidget,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QWidget_InputMethodHints(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_SetInputMethodHints(
        self_: *mut QWidget,
        hints: ::std::os::raw::c_int,
    );
    pub fn QWidget_FocusNextPrevChild(self_: *mut QWidget, next: bool) -> bool;
    pub fn QWidget_Render22(
        self_: *mut QWidget,
        target: *mut QPaintDevice,
        targetOffset: *const QPoint,
    );
    pub fn QWidget_Render3(
        self_: *mut QWidget,
        target: *mut QPaintDevice,
        targetOffset: *const QPoint,
        sourceRegion: *const QRegion,
    );
    pub fn QWidget_Render4(
        self_: *mut QWidget,
        target: *mut QPaintDevice,
        targetOffset: *const QPoint,
        sourceRegion: *const QRegion,
        renderFlags: ::std::os::raw::c_int,
    );
    pub fn QWidget_Render23(
        self_: *mut QWidget,
        painter: *mut QPainter,
        targetOffset: *const QPoint,
    );
    pub fn QWidget_Render32(
        self_: *mut QWidget,
        painter: *mut QPainter,
        targetOffset: *const QPoint,
        sourceRegion: *const QRegion,
    );
    pub fn QWidget_Render42(
        self_: *mut QWidget,
        painter: *mut QPainter,
        targetOffset: *const QPoint,
        sourceRegion: *const QRegion,
        renderFlags: ::std::os::raw::c_int,
    );
    pub fn QWidget_Grab1(self_: *mut QWidget, rectangle: *const QRect) -> *mut QPixmap;
    pub fn QWidget_GrabGesture2(
        self_: *mut QWidget,
        type_: ::std::os::raw::c_int,
        flags: ::std::os::raw::c_int,
    );
    pub fn QWidget_GrabShortcut2(
        self_: *mut QWidget,
        key: *const QKeySequence,
        context: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QWidget_SetShortcutEnabled2(
        self_: *mut QWidget,
        id: ::std::os::raw::c_int,
        enable: bool,
    );
    pub fn QWidget_SetShortcutAutoRepeat2(
        self_: *mut QWidget,
        id: ::std::os::raw::c_int,
        enable: bool,
    );
    pub fn QWidget_SetWindowFlag2(
        self_: *mut QWidget,
        param1: ::std::os::raw::c_int,
        on: bool,
    );
    pub fn QWidget_SetAttribute2(
        self_: *mut QWidget,
        param1: ::std::os::raw::c_int,
        on: bool,
    );
    pub fn QWidget_CreateWindowContainer2(
        window: *mut QWindow,
        parent: *mut QWidget,
    ) -> *mut QWidget;
    pub fn QWidget_CreateWindowContainer3(
        window: *mut QWindow,
        parent: *mut QWidget,
        flags: ::std::os::raw::c_int,
    ) -> *mut QWidget;
    pub fn QWidget_SuperMetaObject(self_: *const QWidget) -> *mut QMetaObject;
    pub fn QWidget_SuperMetacast(
        self_: *mut QWidget,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QWidget_SuperMetacall(
        self_: *mut QWidget,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QWidget_SuperDevType(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_SuperSetVisible(self_: *mut QWidget, visible: bool);
    pub fn QWidget_SuperSizeHint(self_: *const QWidget) -> *mut QSize;
    pub fn QWidget_SuperMinimumSizeHint(self_: *const QWidget) -> *mut QSize;
    pub fn QWidget_SuperHeightForWidth(
        self_: *const QWidget,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QWidget_SuperHasHeightForWidth(self_: *const QWidget) -> bool;
    pub fn QWidget_SuperPaintEngine(self_: *const QWidget) -> *mut QPaintEngine;
    pub fn QWidget_SuperEvent(self_: *mut QWidget, event: *mut QEvent) -> bool;
    pub fn QWidget_SuperMousePressEvent(self_: *mut QWidget, event: *mut QMouseEvent);
    pub fn QWidget_SuperMouseReleaseEvent(self_: *mut QWidget, event: *mut QMouseEvent);
    pub fn QWidget_SuperMouseDoubleClickEvent(
        self_: *mut QWidget,
        event: *mut QMouseEvent,
    );
    pub fn QWidget_SuperMouseMoveEvent(self_: *mut QWidget, event: *mut QMouseEvent);
    pub fn QWidget_SuperWheelEvent(self_: *mut QWidget, event: *mut QWheelEvent);
    pub fn QWidget_SuperKeyPressEvent(self_: *mut QWidget, event: *mut QKeyEvent);
    pub fn QWidget_SuperKeyReleaseEvent(self_: *mut QWidget, event: *mut QKeyEvent);
    pub fn QWidget_SuperFocusInEvent(self_: *mut QWidget, event: *mut QFocusEvent);
    pub fn QWidget_SuperFocusOutEvent(self_: *mut QWidget, event: *mut QFocusEvent);
    pub fn QWidget_SuperEnterEvent(self_: *mut QWidget, event: *mut QEnterEvent);
    pub fn QWidget_SuperLeaveEvent(self_: *mut QWidget, event: *mut QEvent);
    pub fn QWidget_SuperPaintEvent(self_: *mut QWidget, event: *mut QPaintEvent);
    pub fn QWidget_SuperMoveEvent(self_: *mut QWidget, event: *mut QMoveEvent);
    pub fn QWidget_SuperResizeEvent(self_: *mut QWidget, event: *mut QResizeEvent);
    pub fn QWidget_SuperCloseEvent(self_: *mut QWidget, event: *mut QCloseEvent);
    pub fn QWidget_SuperContextMenuEvent(
        self_: *mut QWidget,
        event: *mut QContextMenuEvent,
    );
    pub fn QWidget_SuperTabletEvent(self_: *mut QWidget, event: *mut QTabletEvent);
    pub fn QWidget_SuperActionEvent(self_: *mut QWidget, event: *mut QActionEvent);
    pub fn QWidget_SuperDragEnterEvent(self_: *mut QWidget, event: *mut QDragEnterEvent);
    pub fn QWidget_SuperDragMoveEvent(self_: *mut QWidget, event: *mut QDragMoveEvent);
    pub fn QWidget_SuperDragLeaveEvent(self_: *mut QWidget, event: *mut QDragLeaveEvent);
    pub fn QWidget_SuperDropEvent(self_: *mut QWidget, event: *mut QDropEvent);
    pub fn QWidget_SuperShowEvent(self_: *mut QWidget, event: *mut QShowEvent);
    pub fn QWidget_SuperHideEvent(self_: *mut QWidget, event: *mut QHideEvent);
    pub fn QWidget_SuperNativeEvent(
        self_: *mut QWidget,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QWidget_SuperChangeEvent(self_: *mut QWidget, param1: *mut QEvent);
    pub fn QWidget_SuperMetric(
        self_: *const QWidget,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QWidget_SuperInitPainter(self_: *const QWidget, painter: *mut QPainter);
    pub fn QWidget_SuperRedirected(
        self_: *const QWidget,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QWidget_SuperSharedPainter(self_: *const QWidget) -> *mut QPainter;
    pub fn QWidget_SuperInputMethodEvent(
        self_: *mut QWidget,
        param1: *mut QInputMethodEvent,
    );
    pub fn QWidget_SuperInputMethodQuery(
        self_: *const QWidget,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QWidget_SuperFocusNextPrevChild(self_: *mut QWidget, next: bool) -> bool;
    pub fn QWidget_EventFilter(
        self_: *mut QWidget,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QWidget_SuperEventFilter(
        self_: *mut QWidget,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QWidget_TimerEvent(self_: *mut QWidget, event: *mut QTimerEvent);
    pub fn QWidget_SuperTimerEvent(self_: *mut QWidget, event: *mut QTimerEvent);
    pub fn QWidget_ChildEvent(self_: *mut QWidget, event: *mut QChildEvent);
    pub fn QWidget_SuperChildEvent(self_: *mut QWidget, event: *mut QChildEvent);
    pub fn QWidget_CustomEvent(self_: *mut QWidget, event: *mut QEvent);
    pub fn QWidget_SuperCustomEvent(self_: *mut QWidget, event: *mut QEvent);
    pub fn QWidget_ConnectNotify(self_: *mut QWidget, signal: *const QMetaMethod);
    pub fn QWidget_SuperConnectNotify(self_: *mut QWidget, signal: *const QMetaMethod);
    pub fn QWidget_DisconnectNotify(self_: *mut QWidget, signal: *const QMetaMethod);
    pub fn QWidget_SuperDisconnectNotify(
        self_: *mut QWidget,
        signal: *const QMetaMethod,
    );
    pub fn QWidget_UpdateMicroFocus(self_: *mut QWidget);
    pub fn QWidget_Create(self_: *mut QWidget);
    pub fn QWidget_Destroy(self_: *mut QWidget);
    pub fn QWidget_FocusNextChild(self_: *mut QWidget) -> bool;
    pub fn QWidget_FocusPreviousChild(self_: *mut QWidget) -> bool;
    pub fn QWidget_UpdateMicroFocus1(self_: *mut QWidget, query: ::std::os::raw::c_int);
    pub fn QWidget_Create1(self_: *mut QWidget, param1: ::std::os::raw::c_ulonglong);
    pub fn QWidget_Create2(
        self_: *mut QWidget,
        param1: ::std::os::raw::c_ulonglong,
        initializeWindow: bool,
    );
    pub fn QWidget_Create3(
        self_: *mut QWidget,
        param1: ::std::os::raw::c_ulonglong,
        initializeWindow: bool,
        destroyOldWindow: bool,
    );
    pub fn QWidget_Destroy1(self_: *mut QWidget, destroyWindow: bool);
    pub fn QWidget_Destroy2(
        self_: *mut QWidget,
        destroyWindow: bool,
        destroySubWindows: bool,
    );
    pub fn QWidget_Sender(self_: *const QWidget) -> *mut QObject;
    pub fn QWidget_SenderSignalIndex(self_: *const QWidget) -> ::std::os::raw::c_int;
    pub fn QWidget_Receivers(
        self_: *const QWidget,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QWidget_IsSignalConnected(
        self_: *const QWidget,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QWidget_GetDecodedMetricF(
        self_: *const QWidget,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QWidget_Delete(self_: *mut QWidget);
    pub fn QMainWindow_New(parent: *mut QWidget) -> *mut QMainWindow;
    pub fn QMainWindow_New2() -> *mut QMainWindow;
    pub fn QMainWindow_New3(
        parent: *mut QWidget,
        flags: ::std::os::raw::c_int,
    ) -> *mut QMainWindow;
    pub fn QMainWindow_MetaObject(self_: *const QMainWindow) -> *mut QMetaObject;
    pub fn QMainWindow_Metacast(
        self_: *mut QMainWindow,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QMainWindow_Metacall(
        self_: *mut QMainWindow,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QMainWindow_IconSize(self_: *const QMainWindow) -> *mut QSize;
    pub fn QMainWindow_SetIconSize(self_: *mut QMainWindow, iconSize: *const QSize);
    pub fn QMainWindow_ToolButtonStyle(
        self_: *const QMainWindow,
    ) -> ::std::os::raw::c_int;
    pub fn QMainWindow_SetToolButtonStyle(
        self_: *mut QMainWindow,
        toolButtonStyle: ::std::os::raw::c_int,
    );
    pub fn QMainWindow_IsAnimated(self_: *const QMainWindow) -> bool;
    pub fn QMainWindow_IsDockNestingEnabled(self_: *const QMainWindow) -> bool;
    pub fn QMainWindow_DocumentMode(self_: *const QMainWindow) -> bool;
    pub fn QMainWindow_SetDocumentMode(self_: *mut QMainWindow, enabled: bool);
    pub fn QMainWindow_TabShape(self_: *const QMainWindow) -> ::std::os::raw::c_int;
    pub fn QMainWindow_SetTabShape(
        self_: *mut QMainWindow,
        tabShape: ::std::os::raw::c_int,
    );
    pub fn QMainWindow_TabPosition(
        self_: *const QMainWindow,
        area: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QMainWindow_SetTabPosition(
        self_: *mut QMainWindow,
        areas: ::std::os::raw::c_int,
        tabPosition: ::std::os::raw::c_int,
    );
    pub fn QMainWindow_SetDockOptions(
        self_: *mut QMainWindow,
        options: ::std::os::raw::c_int,
    );
    pub fn QMainWindow_DockOptions(self_: *const QMainWindow) -> ::std::os::raw::c_int;
    pub fn QMainWindow_IsSeparator(
        self_: *const QMainWindow,
        pos: *const QPoint,
    ) -> bool;
    pub fn QMainWindow_MenuBar(self_: *const QMainWindow) -> *mut QMenuBar;
    pub fn QMainWindow_SetMenuBar(self_: *mut QMainWindow, menubar: *mut QMenuBar);
    pub fn QMainWindow_MenuWidget(self_: *const QMainWindow) -> *mut QWidget;
    pub fn QMainWindow_SetMenuWidget(self_: *mut QMainWindow, menubar: *mut QWidget);
    pub fn QMainWindow_StatusBar(self_: *const QMainWindow) -> *mut QStatusBar;
    pub fn QMainWindow_SetStatusBar(self_: *mut QMainWindow, statusbar: *mut QStatusBar);
    pub fn QMainWindow_CentralWidget(self_: *const QMainWindow) -> *mut QWidget;
    pub fn QMainWindow_SetCentralWidget(self_: *mut QMainWindow, widget: *mut QWidget);
    pub fn QMainWindow_TakeCentralWidget(self_: *mut QMainWindow) -> *mut QWidget;
    pub fn QMainWindow_SetCorner(
        self_: *mut QMainWindow,
        corner: ::std::os::raw::c_int,
        area: ::std::os::raw::c_int,
    );
    pub fn QMainWindow_Corner(
        self_: *const QMainWindow,
        corner: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QMainWindow_AddToolBarBreak(self_: *mut QMainWindow);
    pub fn QMainWindow_InsertToolBarBreak(
        self_: *mut QMainWindow,
        before: *mut QToolBar,
    );
    pub fn QMainWindow_AddToolBar(
        self_: *mut QMainWindow,
        area: ::std::os::raw::c_int,
        toolbar: *mut QToolBar,
    );
    pub fn QMainWindow_AddToolBar2(self_: *mut QMainWindow, toolbar: *mut QToolBar);
    pub fn QMainWindow_AddToolBar3(
        self_: *mut QMainWindow,
        title: libqt_string,
    ) -> *mut QToolBar;
    pub fn QMainWindow_InsertToolBar(
        self_: *mut QMainWindow,
        before: *mut QToolBar,
        toolbar: *mut QToolBar,
    );
    pub fn QMainWindow_RemoveToolBar(self_: *mut QMainWindow, toolbar: *mut QToolBar);
    pub fn QMainWindow_RemoveToolBarBreak(
        self_: *mut QMainWindow,
        before: *mut QToolBar,
    );
    pub fn QMainWindow_UnifiedTitleAndToolBarOnMac(self_: *const QMainWindow) -> bool;
    pub fn QMainWindow_ToolBarArea(
        self_: *const QMainWindow,
        toolbar: *const QToolBar,
    ) -> ::std::os::raw::c_int;
    pub fn QMainWindow_ToolBarBreak(
        self_: *const QMainWindow,
        toolbar: *mut QToolBar,
    ) -> bool;
    pub fn QMainWindow_AddDockWidget(
        self_: *mut QMainWindow,
        area: ::std::os::raw::c_int,
        dockwidget: *mut QDockWidget,
    );
    pub fn QMainWindow_AddDockWidget2(
        self_: *mut QMainWindow,
        area: ::std::os::raw::c_int,
        dockwidget: *mut QDockWidget,
        orientation: ::std::os::raw::c_int,
    );
    pub fn QMainWindow_SplitDockWidget(
        self_: *mut QMainWindow,
        after: *mut QDockWidget,
        dockwidget: *mut QDockWidget,
        orientation: ::std::os::raw::c_int,
    );
    pub fn QMainWindow_TabifyDockWidget(
        self_: *mut QMainWindow,
        first: *mut QDockWidget,
        second: *mut QDockWidget,
    );
    pub fn QMainWindow_TabifiedDockWidgets(
        self_: *const QMainWindow,
        dockwidget: *mut QDockWidget,
    ) -> libqt_list;
    pub fn QMainWindow_RemoveDockWidget(
        self_: *mut QMainWindow,
        dockwidget: *mut QDockWidget,
    );
    pub fn QMainWindow_RestoreDockWidget(
        self_: *mut QMainWindow,
        dockwidget: *mut QDockWidget,
    ) -> bool;
    pub fn QMainWindow_DockWidgetArea(
        self_: *const QMainWindow,
        dockwidget: *mut QDockWidget,
    ) -> ::std::os::raw::c_int;
    pub fn QMainWindow_ResizeDocks(
        self_: *mut QMainWindow,
        docks: libqt_list,
        sizes: libqt_list,
        orientation: ::std::os::raw::c_int,
    );
    pub fn QMainWindow_SaveState(self_: *const QMainWindow) -> libqt_string;
    pub fn QMainWindow_RestoreState(
        self_: *mut QMainWindow,
        state: libqt_string,
    ) -> bool;
    pub fn QMainWindow_CreatePopupMenu(self_: *mut QMainWindow) -> *mut QMenu;
    pub fn QMainWindow_SetAnimated(self_: *mut QMainWindow, enabled: bool);
    pub fn QMainWindow_SetDockNestingEnabled(self_: *mut QMainWindow, enabled: bool);
    pub fn QMainWindow_SetUnifiedTitleAndToolBarOnMac(
        self_: *mut QMainWindow,
        set: bool,
    );
    pub fn QMainWindow_IconSizeChanged(self_: *mut QMainWindow, iconSize: *const QSize);
    pub fn QMainWindow_ToolButtonStyleChanged(
        self_: *mut QMainWindow,
        toolButtonStyle: ::std::os::raw::c_int,
    );
    pub fn QMainWindow_TabifiedDockWidgetActivated(
        self_: *mut QMainWindow,
        dockWidget: *mut QDockWidget,
    );
    pub fn QMainWindow_ContextMenuEvent(
        self_: *mut QMainWindow,
        event: *mut QContextMenuEvent,
    );
    pub fn QMainWindow_Event(self_: *mut QMainWindow, event: *mut QEvent) -> bool;
    pub fn QMainWindow_AddToolBarBreak1(
        self_: *mut QMainWindow,
        area: ::std::os::raw::c_int,
    );
    pub fn QMainWindow_SaveState1(
        self_: *const QMainWindow,
        version: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QMainWindow_RestoreState2(
        self_: *mut QMainWindow,
        state: libqt_string,
        version: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QMainWindow_SuperMetaObject(self_: *const QMainWindow) -> *mut QMetaObject;
    pub fn QMainWindow_SuperMetacast(
        self_: *mut QMainWindow,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QMainWindow_SuperMetacall(
        self_: *mut QMainWindow,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QMainWindow_SuperCreatePopupMenu(self_: *mut QMainWindow) -> *mut QMenu;
    pub fn QMainWindow_SuperContextMenuEvent(
        self_: *mut QMainWindow,
        event: *mut QContextMenuEvent,
    );
    pub fn QMainWindow_SuperEvent(self_: *mut QMainWindow, event: *mut QEvent) -> bool;
    pub fn QMainWindow_DevType(self_: *const QMainWindow) -> ::std::os::raw::c_int;
    pub fn QMainWindow_SuperDevType(self_: *const QMainWindow) -> ::std::os::raw::c_int;
    pub fn QMainWindow_SetVisible(self_: *mut QMainWindow, visible: bool);
    pub fn QMainWindow_SuperSetVisible(self_: *mut QMainWindow, visible: bool);
    pub fn QMainWindow_SizeHint(self_: *const QMainWindow) -> *mut QSize;
    pub fn QMainWindow_SuperSizeHint(self_: *const QMainWindow) -> *mut QSize;
    pub fn QMainWindow_MinimumSizeHint(self_: *const QMainWindow) -> *mut QSize;
    pub fn QMainWindow_SuperMinimumSizeHint(self_: *const QMainWindow) -> *mut QSize;
    pub fn QMainWindow_HeightForWidth(
        self_: *const QMainWindow,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QMainWindow_SuperHeightForWidth(
        self_: *const QMainWindow,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QMainWindow_HasHeightForWidth(self_: *const QMainWindow) -> bool;
    pub fn QMainWindow_SuperHasHeightForWidth(self_: *const QMainWindow) -> bool;
    pub fn QMainWindow_PaintEngine(self_: *const QMainWindow) -> *mut QPaintEngine;
    pub fn QMainWindow_SuperPaintEngine(self_: *const QMainWindow) -> *mut QPaintEngine;
    pub fn QMainWindow_MousePressEvent(self_: *mut QMainWindow, event: *mut QMouseEvent);
    pub fn QMainWindow_SuperMousePressEvent(
        self_: *mut QMainWindow,
        event: *mut QMouseEvent,
    );
    pub fn QMainWindow_MouseReleaseEvent(
        self_: *mut QMainWindow,
        event: *mut QMouseEvent,
    );
    pub fn QMainWindow_SuperMouseReleaseEvent(
        self_: *mut QMainWindow,
        event: *mut QMouseEvent,
    );
    pub fn QMainWindow_MouseDoubleClickEvent(
        self_: *mut QMainWindow,
        event: *mut QMouseEvent,
    );
    pub fn QMainWindow_SuperMouseDoubleClickEvent(
        self_: *mut QMainWindow,
        event: *mut QMouseEvent,
    );
    pub fn QMainWindow_MouseMoveEvent(self_: *mut QMainWindow, event: *mut QMouseEvent);
    pub fn QMainWindow_SuperMouseMoveEvent(
        self_: *mut QMainWindow,
        event: *mut QMouseEvent,
    );
    pub fn QMainWindow_WheelEvent(self_: *mut QMainWindow, event: *mut QWheelEvent);
    pub fn QMainWindow_SuperWheelEvent(self_: *mut QMainWindow, event: *mut QWheelEvent);
    pub fn QMainWindow_KeyPressEvent(self_: *mut QMainWindow, event: *mut QKeyEvent);
    pub fn QMainWindow_SuperKeyPressEvent(
        self_: *mut QMainWindow,
        event: *mut QKeyEvent,
    );
    pub fn QMainWindow_KeyReleaseEvent(self_: *mut QMainWindow, event: *mut QKeyEvent);
    pub fn QMainWindow_SuperKeyReleaseEvent(
        self_: *mut QMainWindow,
        event: *mut QKeyEvent,
    );
    pub fn QMainWindow_FocusInEvent(self_: *mut QMainWindow, event: *mut QFocusEvent);
    pub fn QMainWindow_SuperFocusInEvent(
        self_: *mut QMainWindow,
        event: *mut QFocusEvent,
    );
    pub fn QMainWindow_FocusOutEvent(self_: *mut QMainWindow, event: *mut QFocusEvent);
    pub fn QMainWindow_SuperFocusOutEvent(
        self_: *mut QMainWindow,
        event: *mut QFocusEvent,
    );
    pub fn QMainWindow_EnterEvent(self_: *mut QMainWindow, event: *mut QEnterEvent);
    pub fn QMainWindow_SuperEnterEvent(self_: *mut QMainWindow, event: *mut QEnterEvent);
    pub fn QMainWindow_LeaveEvent(self_: *mut QMainWindow, event: *mut QEvent);
    pub fn QMainWindow_SuperLeaveEvent(self_: *mut QMainWindow, event: *mut QEvent);
    pub fn QMainWindow_PaintEvent(self_: *mut QMainWindow, event: *mut QPaintEvent);
    pub fn QMainWindow_SuperPaintEvent(self_: *mut QMainWindow, event: *mut QPaintEvent);
    pub fn QMainWindow_MoveEvent(self_: *mut QMainWindow, event: *mut QMoveEvent);
    pub fn QMainWindow_SuperMoveEvent(self_: *mut QMainWindow, event: *mut QMoveEvent);
    pub fn QMainWindow_ResizeEvent(self_: *mut QMainWindow, event: *mut QResizeEvent);
    pub fn QMainWindow_SuperResizeEvent(
        self_: *mut QMainWindow,
        event: *mut QResizeEvent,
    );
    pub fn QMainWindow_CloseEvent(self_: *mut QMainWindow, event: *mut QCloseEvent);
    pub fn QMainWindow_SuperCloseEvent(self_: *mut QMainWindow, event: *mut QCloseEvent);
    pub fn QMainWindow_TabletEvent(self_: *mut QMainWindow, event: *mut QTabletEvent);
    pub fn QMainWindow_SuperTabletEvent(
        self_: *mut QMainWindow,
        event: *mut QTabletEvent,
    );
    pub fn QMainWindow_ActionEvent(self_: *mut QMainWindow, event: *mut QActionEvent);
    pub fn QMainWindow_SuperActionEvent(
        self_: *mut QMainWindow,
        event: *mut QActionEvent,
    );
    pub fn QMainWindow_DragEnterEvent(
        self_: *mut QMainWindow,
        event: *mut QDragEnterEvent,
    );
    pub fn QMainWindow_SuperDragEnterEvent(
        self_: *mut QMainWindow,
        event: *mut QDragEnterEvent,
    );
    pub fn QMainWindow_DragMoveEvent(
        self_: *mut QMainWindow,
        event: *mut QDragMoveEvent,
    );
    pub fn QMainWindow_SuperDragMoveEvent(
        self_: *mut QMainWindow,
        event: *mut QDragMoveEvent,
    );
    pub fn QMainWindow_DragLeaveEvent(
        self_: *mut QMainWindow,
        event: *mut QDragLeaveEvent,
    );
    pub fn QMainWindow_SuperDragLeaveEvent(
        self_: *mut QMainWindow,
        event: *mut QDragLeaveEvent,
    );
    pub fn QMainWindow_DropEvent(self_: *mut QMainWindow, event: *mut QDropEvent);
    pub fn QMainWindow_SuperDropEvent(self_: *mut QMainWindow, event: *mut QDropEvent);
    pub fn QMainWindow_ShowEvent(self_: *mut QMainWindow, event: *mut QShowEvent);
    pub fn QMainWindow_SuperShowEvent(self_: *mut QMainWindow, event: *mut QShowEvent);
    pub fn QMainWindow_HideEvent(self_: *mut QMainWindow, event: *mut QHideEvent);
    pub fn QMainWindow_SuperHideEvent(self_: *mut QMainWindow, event: *mut QHideEvent);
    pub fn QMainWindow_NativeEvent(
        self_: *mut QMainWindow,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QMainWindow_SuperNativeEvent(
        self_: *mut QMainWindow,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QMainWindow_ChangeEvent(self_: *mut QMainWindow, param1: *mut QEvent);
    pub fn QMainWindow_SuperChangeEvent(self_: *mut QMainWindow, param1: *mut QEvent);
    pub fn QMainWindow_Metric(
        self_: *const QMainWindow,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QMainWindow_SuperMetric(
        self_: *const QMainWindow,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QMainWindow_InitPainter(self_: *const QMainWindow, painter: *mut QPainter);
    pub fn QMainWindow_SuperInitPainter(
        self_: *const QMainWindow,
        painter: *mut QPainter,
    );
    pub fn QMainWindow_Redirected(
        self_: *const QMainWindow,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QMainWindow_SuperRedirected(
        self_: *const QMainWindow,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QMainWindow_SharedPainter(self_: *const QMainWindow) -> *mut QPainter;
    pub fn QMainWindow_SuperSharedPainter(self_: *const QMainWindow) -> *mut QPainter;
    pub fn QMainWindow_InputMethodEvent(
        self_: *mut QMainWindow,
        param1: *mut QInputMethodEvent,
    );
    pub fn QMainWindow_SuperInputMethodEvent(
        self_: *mut QMainWindow,
        param1: *mut QInputMethodEvent,
    );
    pub fn QMainWindow_InputMethodQuery(
        self_: *const QMainWindow,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QMainWindow_SuperInputMethodQuery(
        self_: *const QMainWindow,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QMainWindow_FocusNextPrevChild(self_: *mut QMainWindow, next: bool) -> bool;
    pub fn QMainWindow_SuperFocusNextPrevChild(
        self_: *mut QMainWindow,
        next: bool,
    ) -> bool;
    pub fn QMainWindow_EventFilter(
        self_: *mut QMainWindow,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QMainWindow_SuperEventFilter(
        self_: *mut QMainWindow,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QMainWindow_TimerEvent(self_: *mut QMainWindow, event: *mut QTimerEvent);
    pub fn QMainWindow_SuperTimerEvent(self_: *mut QMainWindow, event: *mut QTimerEvent);
    pub fn QMainWindow_ChildEvent(self_: *mut QMainWindow, event: *mut QChildEvent);
    pub fn QMainWindow_SuperChildEvent(self_: *mut QMainWindow, event: *mut QChildEvent);
    pub fn QMainWindow_CustomEvent(self_: *mut QMainWindow, event: *mut QEvent);
    pub fn QMainWindow_SuperCustomEvent(self_: *mut QMainWindow, event: *mut QEvent);
    pub fn QMainWindow_ConnectNotify(
        self_: *mut QMainWindow,
        signal: *const QMetaMethod,
    );
    pub fn QMainWindow_SuperConnectNotify(
        self_: *mut QMainWindow,
        signal: *const QMetaMethod,
    );
    pub fn QMainWindow_DisconnectNotify(
        self_: *mut QMainWindow,
        signal: *const QMetaMethod,
    );
    pub fn QMainWindow_SuperDisconnectNotify(
        self_: *mut QMainWindow,
        signal: *const QMetaMethod,
    );
    pub fn QMainWindow_UpdateMicroFocus(self_: *mut QMainWindow);
    pub fn QMainWindow_Create(self_: *mut QMainWindow);
    pub fn QMainWindow_Destroy(self_: *mut QMainWindow);
    pub fn QMainWindow_FocusNextChild(self_: *mut QMainWindow) -> bool;
    pub fn QMainWindow_FocusPreviousChild(self_: *mut QMainWindow) -> bool;
    pub fn QMainWindow_Sender(self_: *const QMainWindow) -> *mut QObject;
    pub fn QMainWindow_SenderSignalIndex(
        self_: *const QMainWindow,
    ) -> ::std::os::raw::c_int;
    pub fn QMainWindow_Receivers(
        self_: *const QMainWindow,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QMainWindow_IsSignalConnected(
        self_: *const QMainWindow,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QMainWindow_GetDecodedMetricF(
        self_: *const QMainWindow,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QMainWindow_Delete(self_: *mut QMainWindow);
    pub fn KXmlGuiWindow_New(parent: *mut QWidget) -> *mut KXmlGuiWindow;
    pub fn KXmlGuiWindow_New2() -> *mut KXmlGuiWindow;
    pub fn KXmlGuiWindow_New3(
        parent: *mut QWidget,
        flags: ::std::os::raw::c_int,
    ) -> *mut KXmlGuiWindow;
    pub fn KXmlGuiWindow_AsKXMLGUIBuilder(
        self_: *const KXmlGuiWindow,
    ) -> *mut KXMLGUIBuilder;
    pub fn KXmlGuiWindow_FromKXMLGUIBuilder(
        _kxmlguibuilder: *const KXMLGUIBuilder,
    ) -> *mut KXmlGuiWindow;
    pub fn KXmlGuiWindow_AsKXMLGUIClient(
        self_: *const KXmlGuiWindow,
    ) -> *mut KXMLGUIClient;
    pub fn KXmlGuiWindow_FromKXMLGUIClient(
        _kxmlguiclient: *const KXMLGUIClient,
    ) -> *mut KXmlGuiWindow;
    pub fn KXmlGuiWindow_MetaObject(self_: *const KXmlGuiWindow) -> *mut QMetaObject;
    pub fn KXmlGuiWindow_Metacast(
        self_: *mut KXmlGuiWindow,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KXmlGuiWindow_Metacall(
        self_: *mut KXmlGuiWindow,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KXmlGuiWindow_SetHelpMenuEnabled(self_: *mut KXmlGuiWindow);
    pub fn KXmlGuiWindow_IsHelpMenuEnabled(self_: *const KXmlGuiWindow) -> bool;
    pub fn KXmlGuiWindow_GuiFactory(self_: *mut KXmlGuiWindow) -> *mut KXMLGUIFactory;
    pub fn KXmlGuiWindow_CreateGUI(self_: *mut KXmlGuiWindow);
    pub fn KXmlGuiWindow_SetStandardToolBarMenuEnabled(
        self_: *mut KXmlGuiWindow,
        showToolBarMenu: bool,
    );
    pub fn KXmlGuiWindow_IsStandardToolBarMenuEnabled(
        self_: *const KXmlGuiWindow,
    ) -> bool;
    pub fn KXmlGuiWindow_CreateStandardStatusBarAction(self_: *mut KXmlGuiWindow);
    pub fn KXmlGuiWindow_SetupGUI(self_: *mut KXmlGuiWindow);
    pub fn KXmlGuiWindow_SetupGUI2(self_: *mut KXmlGuiWindow, defaultSize: *const QSize);
    pub fn KXmlGuiWindow_ToolBarMenuAction(self_: *mut KXmlGuiWindow) -> *mut QAction;
    pub fn KXmlGuiWindow_SetupToolbarMenuActions(self_: *mut KXmlGuiWindow);
    pub fn KXmlGuiWindow_ToolBarNames(self_: *const KXmlGuiWindow) -> libqt_list;
    pub fn KXmlGuiWindow_FinalizeGUI(self_: *mut KXmlGuiWindow, force: bool);
    pub fn KXmlGuiWindow_ApplyMainWindowSettings(
        self_: *mut KXmlGuiWindow,
        config: *const KConfigGroup,
    );
    pub fn KXmlGuiWindow_SetCommandBarEnabled(
        self_: *mut KXmlGuiWindow,
        showCommandBar: bool,
    );
    pub fn KXmlGuiWindow_IsCommandBarEnabled(self_: *const KXmlGuiWindow) -> bool;
    pub fn KXmlGuiWindow_ConfigureToolbars(self_: *mut KXmlGuiWindow);
    pub fn KXmlGuiWindow_SlotStateChanged(
        self_: *mut KXmlGuiWindow,
        newstate: libqt_string,
    );
    pub fn KXmlGuiWindow_SlotStateChanged2(
        self_: *mut KXmlGuiWindow,
        newstate: libqt_string,
        reverse: bool,
    );
    pub fn KXmlGuiWindow_IsToolBarVisible(
        self_: *mut KXmlGuiWindow,
        name: libqt_string,
    ) -> bool;
    pub fn KXmlGuiWindow_SetToolBarVisible(
        self_: *mut KXmlGuiWindow,
        name: libqt_string,
        visible: bool,
    );
    pub fn KXmlGuiWindow_Event(self_: *mut KXmlGuiWindow, event: *mut QEvent) -> bool;
    pub fn KXmlGuiWindow_SaveNewToolbarConfig(self_: *mut KXmlGuiWindow);
    pub fn KXmlGuiWindow_SetHelpMenuEnabled1(
        self_: *mut KXmlGuiWindow,
        showHelpMenu: bool,
    );
    pub fn KXmlGuiWindow_CreateGUI1(self_: *mut KXmlGuiWindow, xmlfile: libqt_string);
    pub fn KXmlGuiWindow_SetupGUI1(
        self_: *mut KXmlGuiWindow,
        options: ::std::os::raw::c_int,
    );
    pub fn KXmlGuiWindow_SetupGUI22(
        self_: *mut KXmlGuiWindow,
        options: ::std::os::raw::c_int,
        xmlfile: libqt_string,
    );
    pub fn KXmlGuiWindow_SetupGUI23(
        self_: *mut KXmlGuiWindow,
        defaultSize: *const QSize,
        options: ::std::os::raw::c_int,
    );
    pub fn KXmlGuiWindow_SetupGUI3(
        self_: *mut KXmlGuiWindow,
        defaultSize: *const QSize,
        options: ::std::os::raw::c_int,
        xmlfile: libqt_string,
    );
    pub fn KXmlGuiWindow_SuperMetaObject(
        self_: *const KXmlGuiWindow,
    ) -> *mut QMetaObject;
    pub fn KXmlGuiWindow_SuperMetacast(
        self_: *mut KXmlGuiWindow,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KXmlGuiWindow_SuperMetacall(
        self_: *mut KXmlGuiWindow,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KXmlGuiWindow_SuperGuiFactory(
        self_: *mut KXmlGuiWindow,
    ) -> *mut KXMLGUIFactory;
    pub fn KXmlGuiWindow_SuperApplyMainWindowSettings(
        self_: *mut KXmlGuiWindow,
        config: *const KConfigGroup,
    );
    pub fn KXmlGuiWindow_SuperConfigureToolbars(self_: *mut KXmlGuiWindow);
    pub fn KXmlGuiWindow_SuperSlotStateChanged(
        self_: *mut KXmlGuiWindow,
        newstate: libqt_string,
    );
    pub fn KXmlGuiWindow_SuperEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QEvent,
    ) -> bool;
    pub fn KXmlGuiWindow_SuperSaveNewToolbarConfig(self_: *mut KXmlGuiWindow);
    pub fn KXmlGuiWindow_SetCaption(self_: *mut KXmlGuiWindow, caption: libqt_string);
    pub fn KXmlGuiWindow_SuperSetCaption(
        self_: *mut KXmlGuiWindow,
        caption: libqt_string,
    );
    pub fn KXmlGuiWindow_SetPlainCaption(
        self_: *mut KXmlGuiWindow,
        caption: libqt_string,
    );
    pub fn KXmlGuiWindow_SuperSetPlainCaption(
        self_: *mut KXmlGuiWindow,
        caption: libqt_string,
    );
    pub fn KXmlGuiWindow_KeyPressEvent(
        self_: *mut KXmlGuiWindow,
        keyEvent: *mut QKeyEvent,
    );
    pub fn KXmlGuiWindow_SuperKeyPressEvent(
        self_: *mut KXmlGuiWindow,
        keyEvent: *mut QKeyEvent,
    );
    pub fn KXmlGuiWindow_CloseEvent(self_: *mut KXmlGuiWindow, param1: *mut QCloseEvent);
    pub fn KXmlGuiWindow_SuperCloseEvent(
        self_: *mut KXmlGuiWindow,
        param1: *mut QCloseEvent,
    );
    pub fn KXmlGuiWindow_QueryClose(self_: *mut KXmlGuiWindow) -> bool;
    pub fn KXmlGuiWindow_SuperQueryClose(self_: *mut KXmlGuiWindow) -> bool;
    pub fn KXmlGuiWindow_SaveProperties(
        self_: *mut KXmlGuiWindow,
        param1: *mut KConfigGroup,
    );
    pub fn KXmlGuiWindow_SuperSaveProperties(
        self_: *mut KXmlGuiWindow,
        param1: *mut KConfigGroup,
    );
    pub fn KXmlGuiWindow_ReadProperties(
        self_: *mut KXmlGuiWindow,
        param1: *const KConfigGroup,
    );
    pub fn KXmlGuiWindow_SuperReadProperties(
        self_: *mut KXmlGuiWindow,
        param1: *const KConfigGroup,
    );
    pub fn KXmlGuiWindow_SaveGlobalProperties(
        self_: *mut KXmlGuiWindow,
        sessionConfig: *mut KConfig,
    );
    pub fn KXmlGuiWindow_SuperSaveGlobalProperties(
        self_: *mut KXmlGuiWindow,
        sessionConfig: *mut KConfig,
    );
    pub fn KXmlGuiWindow_ReadGlobalProperties(
        self_: *mut KXmlGuiWindow,
        sessionConfig: *mut KConfig,
    );
    pub fn KXmlGuiWindow_SuperReadGlobalProperties(
        self_: *mut KXmlGuiWindow,
        sessionConfig: *mut KConfig,
    );
    pub fn KXmlGuiWindow_CreatePopupMenu(self_: *mut KXmlGuiWindow) -> *mut QMenu;
    pub fn KXmlGuiWindow_SuperCreatePopupMenu(self_: *mut KXmlGuiWindow) -> *mut QMenu;
    pub fn KXmlGuiWindow_ContextMenuEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QContextMenuEvent,
    );
    pub fn KXmlGuiWindow_SuperContextMenuEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QContextMenuEvent,
    );
    pub fn KXmlGuiWindow_DevType(self_: *const KXmlGuiWindow) -> ::std::os::raw::c_int;
    pub fn KXmlGuiWindow_SuperDevType(
        self_: *const KXmlGuiWindow,
    ) -> ::std::os::raw::c_int;
    pub fn KXmlGuiWindow_SetVisible(self_: *mut KXmlGuiWindow, visible: bool);
    pub fn KXmlGuiWindow_SuperSetVisible(self_: *mut KXmlGuiWindow, visible: bool);
    pub fn KXmlGuiWindow_SizeHint(self_: *const KXmlGuiWindow) -> *mut QSize;
    pub fn KXmlGuiWindow_SuperSizeHint(self_: *const KXmlGuiWindow) -> *mut QSize;
    pub fn KXmlGuiWindow_MinimumSizeHint(self_: *const KXmlGuiWindow) -> *mut QSize;
    pub fn KXmlGuiWindow_SuperMinimumSizeHint(self_: *const KXmlGuiWindow) -> *mut QSize;
    pub fn KXmlGuiWindow_HeightForWidth(
        self_: *const KXmlGuiWindow,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KXmlGuiWindow_SuperHeightForWidth(
        self_: *const KXmlGuiWindow,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KXmlGuiWindow_HasHeightForWidth(self_: *const KXmlGuiWindow) -> bool;
    pub fn KXmlGuiWindow_SuperHasHeightForWidth(self_: *const KXmlGuiWindow) -> bool;
    pub fn KXmlGuiWindow_PaintEngine(self_: *const KXmlGuiWindow) -> *mut QPaintEngine;
    pub fn KXmlGuiWindow_SuperPaintEngine(
        self_: *const KXmlGuiWindow,
    ) -> *mut QPaintEngine;
    pub fn KXmlGuiWindow_MousePressEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QMouseEvent,
    );
    pub fn KXmlGuiWindow_SuperMousePressEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QMouseEvent,
    );
    pub fn KXmlGuiWindow_MouseReleaseEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QMouseEvent,
    );
    pub fn KXmlGuiWindow_SuperMouseReleaseEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QMouseEvent,
    );
    pub fn KXmlGuiWindow_MouseDoubleClickEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QMouseEvent,
    );
    pub fn KXmlGuiWindow_SuperMouseDoubleClickEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QMouseEvent,
    );
    pub fn KXmlGuiWindow_MouseMoveEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QMouseEvent,
    );
    pub fn KXmlGuiWindow_SuperMouseMoveEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QMouseEvent,
    );
    pub fn KXmlGuiWindow_WheelEvent(self_: *mut KXmlGuiWindow, event: *mut QWheelEvent);
    pub fn KXmlGuiWindow_SuperWheelEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QWheelEvent,
    );
    pub fn KXmlGuiWindow_KeyReleaseEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QKeyEvent,
    );
    pub fn KXmlGuiWindow_SuperKeyReleaseEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QKeyEvent,
    );
    pub fn KXmlGuiWindow_FocusInEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QFocusEvent,
    );
    pub fn KXmlGuiWindow_SuperFocusInEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QFocusEvent,
    );
    pub fn KXmlGuiWindow_FocusOutEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QFocusEvent,
    );
    pub fn KXmlGuiWindow_SuperFocusOutEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QFocusEvent,
    );
    pub fn KXmlGuiWindow_EnterEvent(self_: *mut KXmlGuiWindow, event: *mut QEnterEvent);
    pub fn KXmlGuiWindow_SuperEnterEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QEnterEvent,
    );
    pub fn KXmlGuiWindow_LeaveEvent(self_: *mut KXmlGuiWindow, event: *mut QEvent);
    pub fn KXmlGuiWindow_SuperLeaveEvent(self_: *mut KXmlGuiWindow, event: *mut QEvent);
    pub fn KXmlGuiWindow_PaintEvent(self_: *mut KXmlGuiWindow, event: *mut QPaintEvent);
    pub fn KXmlGuiWindow_SuperPaintEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QPaintEvent,
    );
    pub fn KXmlGuiWindow_MoveEvent(self_: *mut KXmlGuiWindow, event: *mut QMoveEvent);
    pub fn KXmlGuiWindow_SuperMoveEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QMoveEvent,
    );
    pub fn KXmlGuiWindow_ResizeEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QResizeEvent,
    );
    pub fn KXmlGuiWindow_SuperResizeEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QResizeEvent,
    );
    pub fn KXmlGuiWindow_TabletEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QTabletEvent,
    );
    pub fn KXmlGuiWindow_SuperTabletEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QTabletEvent,
    );
    pub fn KXmlGuiWindow_ActionEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QActionEvent,
    );
    pub fn KXmlGuiWindow_SuperActionEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QActionEvent,
    );
    pub fn KXmlGuiWindow_DragEnterEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QDragEnterEvent,
    );
    pub fn KXmlGuiWindow_SuperDragEnterEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QDragEnterEvent,
    );
    pub fn KXmlGuiWindow_DragMoveEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QDragMoveEvent,
    );
    pub fn KXmlGuiWindow_SuperDragMoveEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QDragMoveEvent,
    );
    pub fn KXmlGuiWindow_DragLeaveEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QDragLeaveEvent,
    );
    pub fn KXmlGuiWindow_SuperDragLeaveEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QDragLeaveEvent,
    );
    pub fn KXmlGuiWindow_DropEvent(self_: *mut KXmlGuiWindow, event: *mut QDropEvent);
    pub fn KXmlGuiWindow_SuperDropEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QDropEvent,
    );
    pub fn KXmlGuiWindow_ShowEvent(self_: *mut KXmlGuiWindow, event: *mut QShowEvent);
    pub fn KXmlGuiWindow_SuperShowEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QShowEvent,
    );
    pub fn KXmlGuiWindow_HideEvent(self_: *mut KXmlGuiWindow, event: *mut QHideEvent);
    pub fn KXmlGuiWindow_SuperHideEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QHideEvent,
    );
    pub fn KXmlGuiWindow_NativeEvent(
        self_: *mut KXmlGuiWindow,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn KXmlGuiWindow_SuperNativeEvent(
        self_: *mut KXmlGuiWindow,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn KXmlGuiWindow_ChangeEvent(self_: *mut KXmlGuiWindow, param1: *mut QEvent);
    pub fn KXmlGuiWindow_SuperChangeEvent(
        self_: *mut KXmlGuiWindow,
        param1: *mut QEvent,
    );
    pub fn KXmlGuiWindow_Metric(
        self_: *const KXmlGuiWindow,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KXmlGuiWindow_SuperMetric(
        self_: *const KXmlGuiWindow,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KXmlGuiWindow_InitPainter(
        self_: *const KXmlGuiWindow,
        painter: *mut QPainter,
    );
    pub fn KXmlGuiWindow_SuperInitPainter(
        self_: *const KXmlGuiWindow,
        painter: *mut QPainter,
    );
    pub fn KXmlGuiWindow_Redirected(
        self_: *const KXmlGuiWindow,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn KXmlGuiWindow_SuperRedirected(
        self_: *const KXmlGuiWindow,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn KXmlGuiWindow_SharedPainter(self_: *const KXmlGuiWindow) -> *mut QPainter;
    pub fn KXmlGuiWindow_SuperSharedPainter(
        self_: *const KXmlGuiWindow,
    ) -> *mut QPainter;
    pub fn KXmlGuiWindow_InputMethodEvent(
        self_: *mut KXmlGuiWindow,
        param1: *mut QInputMethodEvent,
    );
    pub fn KXmlGuiWindow_SuperInputMethodEvent(
        self_: *mut KXmlGuiWindow,
        param1: *mut QInputMethodEvent,
    );
    pub fn KXmlGuiWindow_InputMethodQuery(
        self_: *const KXmlGuiWindow,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn KXmlGuiWindow_SuperInputMethodQuery(
        self_: *const KXmlGuiWindow,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn KXmlGuiWindow_FocusNextPrevChild(
        self_: *mut KXmlGuiWindow,
        next: bool,
    ) -> bool;
    pub fn KXmlGuiWindow_SuperFocusNextPrevChild(
        self_: *mut KXmlGuiWindow,
        next: bool,
    ) -> bool;
    pub fn KXmlGuiWindow_EventFilter(
        self_: *mut KXmlGuiWindow,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn KXmlGuiWindow_SuperEventFilter(
        self_: *mut KXmlGuiWindow,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn KXmlGuiWindow_TimerEvent(self_: *mut KXmlGuiWindow, event: *mut QTimerEvent);
    pub fn KXmlGuiWindow_SuperTimerEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QTimerEvent,
    );
    pub fn KXmlGuiWindow_ChildEvent(self_: *mut KXmlGuiWindow, event: *mut QChildEvent);
    pub fn KXmlGuiWindow_SuperChildEvent(
        self_: *mut KXmlGuiWindow,
        event: *mut QChildEvent,
    );
    pub fn KXmlGuiWindow_CustomEvent(self_: *mut KXmlGuiWindow, event: *mut QEvent);
    pub fn KXmlGuiWindow_SuperCustomEvent(self_: *mut KXmlGuiWindow, event: *mut QEvent);
    pub fn KXmlGuiWindow_ConnectNotify(
        self_: *mut KXmlGuiWindow,
        signal: *const QMetaMethod,
    );
    pub fn KXmlGuiWindow_SuperConnectNotify(
        self_: *mut KXmlGuiWindow,
        signal: *const QMetaMethod,
    );
    pub fn KXmlGuiWindow_DisconnectNotify(
        self_: *mut KXmlGuiWindow,
        signal: *const QMetaMethod,
    );
    pub fn KXmlGuiWindow_SuperDisconnectNotify(
        self_: *mut KXmlGuiWindow,
        signal: *const QMetaMethod,
    );
    pub fn KXmlGuiWindow_ContainerTags(self_: *const KXmlGuiWindow) -> libqt_list;
    pub fn KXmlGuiWindow_SuperContainerTags(self_: *const KXmlGuiWindow) -> libqt_list;
    pub fn KXmlGuiWindow_CreateContainer(
        self_: *mut KXmlGuiWindow,
        parent: *mut QWidget,
        index: ::std::os::raw::c_int,
        element: *const QDomElement,
        containerAction: *mut *mut QAction,
    ) -> *mut QWidget;
    pub fn KXmlGuiWindow_SuperCreateContainer(
        self_: *mut KXmlGuiWindow,
        parent: *mut QWidget,
        index: ::std::os::raw::c_int,
        element: *const QDomElement,
        containerAction: *mut *mut QAction,
    ) -> *mut QWidget;
    pub fn KXmlGuiWindow_RemoveContainer(
        self_: *mut KXmlGuiWindow,
        container: *mut QWidget,
        parent: *mut QWidget,
        element: *mut QDomElement,
        containerAction: *mut QAction,
    );
    pub fn KXmlGuiWindow_SuperRemoveContainer(
        self_: *mut KXmlGuiWindow,
        container: *mut QWidget,
        parent: *mut QWidget,
        element: *mut QDomElement,
        containerAction: *mut QAction,
    );
    pub fn KXmlGuiWindow_CustomTags(self_: *const KXmlGuiWindow) -> libqt_list;
    pub fn KXmlGuiWindow_SuperCustomTags(self_: *const KXmlGuiWindow) -> libqt_list;
    pub fn KXmlGuiWindow_CreateCustomElement(
        self_: *mut KXmlGuiWindow,
        parent: *mut QWidget,
        index: ::std::os::raw::c_int,
        element: *const QDomElement,
    ) -> *mut QAction;
    pub fn KXmlGuiWindow_SuperCreateCustomElement(
        self_: *mut KXmlGuiWindow,
        parent: *mut QWidget,
        index: ::std::os::raw::c_int,
        element: *const QDomElement,
    ) -> *mut QAction;
    pub fn KXmlGuiWindow_Action2(
        self_: *const KXmlGuiWindow,
        element: *const QDomElement,
    ) -> *mut QAction;
    pub fn KXmlGuiWindow_SuperAction2(
        self_: *const KXmlGuiWindow,
        element: *const QDomElement,
    ) -> *mut QAction;
    pub fn KXmlGuiWindow_ActionCollection(
        self_: *const KXmlGuiWindow,
    ) -> *mut KActionCollection;
    pub fn KXmlGuiWindow_SuperActionCollection(
        self_: *const KXmlGuiWindow,
    ) -> *mut KActionCollection;
    pub fn KXmlGuiWindow_ComponentName(self_: *const KXmlGuiWindow) -> libqt_string;
    pub fn KXmlGuiWindow_SuperComponentName(self_: *const KXmlGuiWindow) -> libqt_string;
    pub fn KXmlGuiWindow_DomDocument(self_: *const KXmlGuiWindow) -> *mut QDomDocument;
    pub fn KXmlGuiWindow_SuperDomDocument(
        self_: *const KXmlGuiWindow,
    ) -> *mut QDomDocument;
    pub fn KXmlGuiWindow_XmlFile(self_: *const KXmlGuiWindow) -> libqt_string;
    pub fn KXmlGuiWindow_SuperXmlFile(self_: *const KXmlGuiWindow) -> libqt_string;
    pub fn KXmlGuiWindow_LocalXMLFile(self_: *const KXmlGuiWindow) -> libqt_string;
    pub fn KXmlGuiWindow_SuperLocalXMLFile(self_: *const KXmlGuiWindow) -> libqt_string;
    pub fn KXmlGuiWindow_SetComponentName(
        self_: *mut KXmlGuiWindow,
        componentName: libqt_string,
        componentDisplayName: libqt_string,
    );
    pub fn KXmlGuiWindow_SuperSetComponentName(
        self_: *mut KXmlGuiWindow,
        componentName: libqt_string,
        componentDisplayName: libqt_string,
    );
    pub fn KXmlGuiWindow_SetXMLFile(
        self_: *mut KXmlGuiWindow,
        file: libqt_string,
        merge: bool,
        setXMLDoc: bool,
    );
    pub fn KXmlGuiWindow_SuperSetXMLFile(
        self_: *mut KXmlGuiWindow,
        file: libqt_string,
        merge: bool,
        setXMLDoc: bool,
    );
    pub fn KXmlGuiWindow_SetLocalXMLFile(self_: *mut KXmlGuiWindow, file: libqt_string);
    pub fn KXmlGuiWindow_SuperSetLocalXMLFile(
        self_: *mut KXmlGuiWindow,
        file: libqt_string,
    );
    pub fn KXmlGuiWindow_SetXML(
        self_: *mut KXmlGuiWindow,
        document: libqt_string,
        merge: bool,
    );
    pub fn KXmlGuiWindow_SuperSetXML(
        self_: *mut KXmlGuiWindow,
        document: libqt_string,
        merge: bool,
    );
    pub fn KXmlGuiWindow_SetDOMDocument(
        self_: *mut KXmlGuiWindow,
        document: *const QDomDocument,
        merge: bool,
    );
    pub fn KXmlGuiWindow_SuperSetDOMDocument(
        self_: *mut KXmlGuiWindow,
        document: *const QDomDocument,
        merge: bool,
    );
    pub fn KXmlGuiWindow_StateChanged(
        self_: *mut KXmlGuiWindow,
        newstate: libqt_string,
        reverse: ::std::os::raw::c_int,
    );
    pub fn KXmlGuiWindow_SuperStateChanged(
        self_: *mut KXmlGuiWindow,
        newstate: libqt_string,
        reverse: ::std::os::raw::c_int,
    );
    pub fn KXmlGuiWindow_CheckAmbiguousShortcuts(self_: *mut KXmlGuiWindow);
    pub fn KXmlGuiWindow_SavePropertiesInternal(
        self_: *mut KXmlGuiWindow,
        param1: *mut KConfig,
        param2: ::std::os::raw::c_int,
    );
    pub fn KXmlGuiWindow_ReadPropertiesInternal(
        self_: *mut KXmlGuiWindow,
        param1: *mut KConfig,
        param2: ::std::os::raw::c_int,
    ) -> bool;
    pub fn KXmlGuiWindow_SettingsDirty(self_: *const KXmlGuiWindow) -> bool;
    pub fn KXmlGuiWindow_SaveAutoSaveSettings(self_: *mut KXmlGuiWindow);
    pub fn KXmlGuiWindow_UpdateMicroFocus(self_: *mut KXmlGuiWindow);
    pub fn KXmlGuiWindow_Create(self_: *mut KXmlGuiWindow);
    pub fn KXmlGuiWindow_Destroy(self_: *mut KXmlGuiWindow);
    pub fn KXmlGuiWindow_FocusNextChild(self_: *mut KXmlGuiWindow) -> bool;
    pub fn KXmlGuiWindow_FocusPreviousChild(self_: *mut KXmlGuiWindow) -> bool;
    pub fn KXmlGuiWindow_Sender(self_: *const KXmlGuiWindow) -> *mut QObject;
    pub fn KXmlGuiWindow_SenderSignalIndex(
        self_: *const KXmlGuiWindow,
    ) -> ::std::os::raw::c_int;
    pub fn KXmlGuiWindow_Receivers(
        self_: *const KXmlGuiWindow,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn KXmlGuiWindow_IsSignalConnected(
        self_: *const KXmlGuiWindow,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn KXmlGuiWindow_GetDecodedMetricF(
        self_: *const KXmlGuiWindow,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn KXmlGuiWindow_StandardsXmlFileLocation(
        self_: *mut KXmlGuiWindow,
    ) -> libqt_string;
    pub fn KXmlGuiWindow_LoadStandardsXmlFile(self_: *mut KXmlGuiWindow);
    pub fn KXmlGuiWindow_Delete(self_: *mut KXmlGuiWindow);
    pub fn KActionCollection_New(parent: *mut QObject) -> *mut KActionCollection;
    pub fn KActionCollection_New2(
        parent: *mut QObject,
        cName: libqt_string,
    ) -> *mut KActionCollection;
    pub fn KActionCollection_MetaObject(
        self_: *const KActionCollection,
    ) -> *mut QMetaObject;
    pub fn KActionCollection_Metacast(
        self_: *mut KActionCollection,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KActionCollection_Metacall(
        self_: *mut KActionCollection,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KActionCollection_AllCollections() -> libqt_list;
    pub fn KActionCollection_Clear(self_: *mut KActionCollection);
    pub fn KActionCollection_AssociateWidget(
        self_: *const KActionCollection,
        widget: *mut QWidget,
    );
    pub fn KActionCollection_AddAssociatedWidget(
        self_: *mut KActionCollection,
        widget: *mut QWidget,
    );
    pub fn KActionCollection_RemoveAssociatedWidget(
        self_: *mut KActionCollection,
        widget: *mut QWidget,
    );
    pub fn KActionCollection_AssociatedWidgets(
        self_: *const KActionCollection,
    ) -> libqt_list;
    pub fn KActionCollection_ClearAssociatedWidgets(self_: *mut KActionCollection);
    pub fn KActionCollection_ConfigGroup(
        self_: *const KActionCollection,
    ) -> libqt_string;
    pub fn KActionCollection_ConfigIsGlobal(self_: *const KActionCollection) -> bool;
    pub fn KActionCollection_SetConfigGroup(
        self_: *mut KActionCollection,
        group: libqt_string,
    );
    pub fn KActionCollection_SetConfigGlobal(
        self_: *mut KActionCollection,
        global: bool,
    );
    pub fn KActionCollection_ReadSettings(self_: *mut KActionCollection);
    pub fn KActionCollection_ImportGlobalShortcuts(
        self_: *mut KActionCollection,
        config: *mut KConfigGroup,
    );
    pub fn KActionCollection_ExportGlobalShortcuts(
        self_: *const KActionCollection,
        config: *mut KConfigGroup,
    );
    pub fn KActionCollection_WriteSettings(self_: *const KActionCollection);
    pub fn KActionCollection_Count(
        self_: *const KActionCollection,
    ) -> ::std::os::raw::c_int;
    pub fn KActionCollection_IsEmpty(self_: *const KActionCollection) -> bool;
    pub fn KActionCollection_Action(
        self_: *const KActionCollection,
        index: ::std::os::raw::c_int,
    ) -> *mut QAction;
    pub fn KActionCollection_Action2(
        self_: *const KActionCollection,
        name: libqt_string,
    ) -> *mut QAction;
    pub fn KActionCollection_Actions(self_: *const KActionCollection) -> libqt_list;
    pub fn KActionCollection_ActionsWithoutGroup(
        self_: *const KActionCollection,
    ) -> libqt_list;
    pub fn KActionCollection_ActionGroups(self_: *const KActionCollection) -> libqt_list;
    pub fn KActionCollection_SetComponentName(
        self_: *mut KActionCollection,
        componentName: libqt_string,
    );
    pub fn KActionCollection_ComponentName(
        self_: *const KActionCollection,
    ) -> libqt_string;
    pub fn KActionCollection_SetComponentDisplayName(
        self_: *mut KActionCollection,
        displayName: libqt_string,
    );
    pub fn KActionCollection_ComponentDisplayName(
        self_: *const KActionCollection,
    ) -> libqt_string;
    pub fn KActionCollection_ParentGUIClient(
        self_: *const KActionCollection,
    ) -> *mut KXMLGUIClient;
    pub fn KActionCollection_Inserted(
        self_: *mut KActionCollection,
        action: *mut QAction,
    );
    pub fn KActionCollection_Changed(self_: *mut KActionCollection);
    pub fn KActionCollection_ActionHovered(
        self_: *mut KActionCollection,
        action: *mut QAction,
    );
    pub fn KActionCollection_ActionTriggered(
        self_: *mut KActionCollection,
        action: *mut QAction,
    );
    pub fn KActionCollection_ConnectNotify(
        self_: *mut KActionCollection,
        signal: *const QMetaMethod,
    );
    pub fn KActionCollection_SlotActionTriggered(self_: *mut KActionCollection);
    pub fn KActionCollection_AddAction(
        self_: *mut KActionCollection,
        name: libqt_string,
        action: *mut QAction,
    ) -> *mut QAction;
    pub fn KActionCollection_AddActions(
        self_: *mut KActionCollection,
        actions: libqt_list,
    );
    pub fn KActionCollection_RemoveAction(
        self_: *mut KActionCollection,
        action: *mut QAction,
    );
    pub fn KActionCollection_TakeAction(
        self_: *mut KActionCollection,
        action: *mut QAction,
    ) -> *mut QAction;
    pub fn KActionCollection_AddAction2(
        self_: *mut KActionCollection,
        actionType: ::std::os::raw::c_int,
    ) -> *mut QAction;
    pub fn KActionCollection_AddAction3(
        self_: *mut KActionCollection,
        actionType: ::std::os::raw::c_int,
        name: libqt_string,
    ) -> *mut QAction;
    pub fn KActionCollection_AddAction4(
        self_: *mut KActionCollection,
        actionType: ::std::os::raw::c_int,
    ) -> *mut QAction;
    pub fn KActionCollection_AddAction5(
        self_: *mut KActionCollection,
        name: libqt_string,
    ) -> *mut QAction;
    pub fn KActionCollection_DefaultShortcut(action: *mut QAction) -> *mut QKeySequence;
    pub fn KActionCollection_DefaultShortcuts(action: *mut QAction) -> libqt_list;
    pub fn KActionCollection_SetDefaultShortcut(
        action: *mut QAction,
        shortcut: *const QKeySequence,
    );
    pub fn KActionCollection_SetDefaultShortcuts(
        action: *mut QAction,
        shortcuts: libqt_list,
    );
    pub fn KActionCollection_IsShortcutsConfigurable(action: *mut QAction) -> bool;
    pub fn KActionCollection_SetShortcutsConfigurable(
        action: *mut QAction,
        configurable: bool,
    );
    pub fn KActionCollection_ReadSettings1(
        self_: *mut KActionCollection,
        config: *mut KConfigGroup,
    );
    pub fn KActionCollection_ExportGlobalShortcuts2(
        self_: *const KActionCollection,
        config: *mut KConfigGroup,
        writeDefaults: bool,
    );
    pub fn KActionCollection_WriteSettings1(
        self_: *const KActionCollection,
        config: *mut KConfigGroup,
    );
    pub fn KActionCollection_WriteSettings2(
        self_: *const KActionCollection,
        config: *mut KConfigGroup,
        writeDefaults: bool,
    );
    pub fn KActionCollection_WriteSettings3(
        self_: *const KActionCollection,
        config: *mut KConfigGroup,
        writeDefaults: bool,
        oneAction: *mut QAction,
    );
    pub fn KActionCollection_AddAction22(
        self_: *mut KActionCollection,
        actionType: ::std::os::raw::c_int,
        receiver: *const QObject,
    ) -> *mut QAction;
    pub fn KActionCollection_AddAction32(
        self_: *mut KActionCollection,
        actionType: ::std::os::raw::c_int,
        receiver: *const QObject,
        member: *const ::std::os::raw::c_char,
    ) -> *mut QAction;
    pub fn KActionCollection_AddAction33(
        self_: *mut KActionCollection,
        actionType: ::std::os::raw::c_int,
        name: libqt_string,
        receiver: *const QObject,
    ) -> *mut QAction;
    pub fn KActionCollection_AddAction42(
        self_: *mut KActionCollection,
        actionType: ::std::os::raw::c_int,
        name: libqt_string,
        receiver: *const QObject,
        member: *const ::std::os::raw::c_char,
    ) -> *mut QAction;
    pub fn KActionCollection_AddAction23(
        self_: *mut KActionCollection,
        name: libqt_string,
        receiver: *const QObject,
    ) -> *mut QAction;
    pub fn KActionCollection_AddAction34(
        self_: *mut KActionCollection,
        name: libqt_string,
        receiver: *const QObject,
        member: *const ::std::os::raw::c_char,
    ) -> *mut QAction;
    pub fn KActionCollection_SuperMetaObject(
        self_: *const KActionCollection,
    ) -> *mut QMetaObject;
    pub fn KActionCollection_SuperMetacast(
        self_: *mut KActionCollection,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KActionCollection_SuperMetacall(
        self_: *mut KActionCollection,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KActionCollection_SuperConnectNotify(
        self_: *mut KActionCollection,
        signal: *const QMetaMethod,
    );
    pub fn KActionCollection_SuperSlotActionTriggered(self_: *mut KActionCollection);
    pub fn KActionCollection_Event(
        self_: *mut KActionCollection,
        event: *mut QEvent,
    ) -> bool;
    pub fn KActionCollection_SuperEvent(
        self_: *mut KActionCollection,
        event: *mut QEvent,
    ) -> bool;
    pub fn KActionCollection_EventFilter(
        self_: *mut KActionCollection,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn KActionCollection_SuperEventFilter(
        self_: *mut KActionCollection,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn KActionCollection_TimerEvent(
        self_: *mut KActionCollection,
        event: *mut QTimerEvent,
    );
    pub fn KActionCollection_SuperTimerEvent(
        self_: *mut KActionCollection,
        event: *mut QTimerEvent,
    );
    pub fn KActionCollection_ChildEvent(
        self_: *mut KActionCollection,
        event: *mut QChildEvent,
    );
    pub fn KActionCollection_SuperChildEvent(
        self_: *mut KActionCollection,
        event: *mut QChildEvent,
    );
    pub fn KActionCollection_CustomEvent(
        self_: *mut KActionCollection,
        event: *mut QEvent,
    );
    pub fn KActionCollection_SuperCustomEvent(
        self_: *mut KActionCollection,
        event: *mut QEvent,
    );
    pub fn KActionCollection_DisconnectNotify(
        self_: *mut KActionCollection,
        signal: *const QMetaMethod,
    );
    pub fn KActionCollection_SuperDisconnectNotify(
        self_: *mut KActionCollection,
        signal: *const QMetaMethod,
    );
    pub fn KActionCollection_Sender(self_: *const KActionCollection) -> *mut QObject;
    pub fn KActionCollection_SenderSignalIndex(
        self_: *const KActionCollection,
    ) -> ::std::os::raw::c_int;
    pub fn KActionCollection_Receivers(
        self_: *const KActionCollection,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn KActionCollection_IsSignalConnected(
        self_: *const KActionCollection,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn KActionCollection_Delete(self_: *mut KActionCollection);
    pub fn KStandardAction_Create(
        id: ::std::os::raw::c_int,
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_KCreateInternal(
        id: ::std::os::raw::c_int,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Name(id: ::std::os::raw::c_int) -> libqt_string;
    pub fn KStandardAction_StdNames() -> libqt_list;
    pub fn KStandardAction_ActionIds() -> libqt_list;
    pub fn KStandardAction_ShortcutForActionId(
        id: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KStandardAction_OpenNew(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Open(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_OpenRecent(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut KRecentFilesAction;
    pub fn KStandardAction_Save(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_SaveAs(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Revert(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Close(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Print(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_PrintPreview(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Mail(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Quit(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Undo(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Redo(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Cut(parent: *mut QObject) -> *mut QAction;
    pub fn KStandardAction_Copy(parent: *mut QObject) -> *mut QAction;
    pub fn KStandardAction_Paste(parent: *mut QObject) -> *mut QAction;
    pub fn KStandardAction_Clear(parent: *mut QObject) -> *mut QAction;
    pub fn KStandardAction_SelectAll(parent: *mut QObject) -> *mut QAction;
    pub fn KStandardAction_Cut2(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Copy2(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Paste2(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Clear2(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_SelectAll2(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Deselect(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Find(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_FindNext(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_FindPrev(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Replace(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_ActualSize(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_FitToPage(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_FitToWidth(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_FitToHeight(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_ZoomIn(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_ZoomOut(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Zoom(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Redisplay(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Up(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Back(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Forward(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Home(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Prior(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Next(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_GoTo(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_GotoPage(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_GotoLine(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_FirstPage(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_LastPage(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_DocumentBack(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_DocumentForward(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_AddBookmark(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_EditBookmarks(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Spelling(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_ShowMenubar(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut KToggleAction;
    pub fn KStandardAction_ShowStatusbar(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut KToggleAction;
    pub fn KStandardAction_FullScreen(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        window: *mut QWidget,
        parent: *mut QObject,
    ) -> *mut KToggleFullScreenAction;
    pub fn KStandardAction_KeyBindings(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Preferences(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_ConfigureToolbars(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_ConfigureNotifications(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_SwitchApplicationLanguage(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_HelpContents(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_WhatsThis(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_ReportBug(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_AboutApp(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_AboutKDE(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_DeleteFile(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_RenameFile(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_MoveToTrash(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_Donate(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn KStandardAction_HamburgerMenu(
        recvr: *const QObject,
        slot: *const ::std::os::raw::c_char,
        parent: *mut QObject,
    ) -> *mut KHamburgerMenu;
    pub fn QAction_New() -> *mut QAction;
    pub fn QAction_New2(text: libqt_string) -> *mut QAction;
    pub fn QAction_New3(icon: *const QIcon, text: libqt_string) -> *mut QAction;
    pub fn QAction_New4(parent: *mut QObject) -> *mut QAction;
    pub fn QAction_New5(text: libqt_string, parent: *mut QObject) -> *mut QAction;
    pub fn QAction_New6(
        icon: *const QIcon,
        text: libqt_string,
        parent: *mut QObject,
    ) -> *mut QAction;
    pub fn QAction_MetaObject(self_: *const QAction) -> *mut QMetaObject;
    pub fn QAction_Metacast(
        self_: *mut QAction,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QAction_Metacall(
        self_: *mut QAction,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QAction_AssociatedObjects(self_: *const QAction) -> libqt_list;
    pub fn QAction_SetActionGroup(self_: *mut QAction, group: *mut QActionGroup);
    pub fn QAction_ActionGroup(self_: *const QAction) -> *mut QActionGroup;
    pub fn QAction_SetIcon(self_: *mut QAction, icon: *const QIcon);
    pub fn QAction_Icon(self_: *const QAction) -> *mut QIcon;
    pub fn QAction_SetText(self_: *mut QAction, text: libqt_string);
    pub fn QAction_Text(self_: *const QAction) -> libqt_string;
    pub fn QAction_SetIconText(self_: *mut QAction, text: libqt_string);
    pub fn QAction_IconText(self_: *const QAction) -> libqt_string;
    pub fn QAction_SetToolTip(self_: *mut QAction, tip: libqt_string);
    pub fn QAction_ToolTip(self_: *const QAction) -> libqt_string;
    pub fn QAction_SetStatusTip(self_: *mut QAction, statusTip: libqt_string);
    pub fn QAction_StatusTip(self_: *const QAction) -> libqt_string;
    pub fn QAction_SetWhatsThis(self_: *mut QAction, what: libqt_string);
    pub fn QAction_WhatsThis(self_: *const QAction) -> libqt_string;
    pub fn QAction_SetPriority(self_: *mut QAction, priority: ::std::os::raw::c_int);
    pub fn QAction_Priority(self_: *const QAction) -> ::std::os::raw::c_int;
    pub fn QAction_SetSeparator(self_: *mut QAction, b: bool);
    pub fn QAction_IsSeparator(self_: *const QAction) -> bool;
    pub fn QAction_SetShortcut(self_: *mut QAction, shortcut: *const QKeySequence);
    pub fn QAction_Shortcut(self_: *const QAction) -> *mut QKeySequence;
    pub fn QAction_SetShortcuts(self_: *mut QAction, shortcuts: libqt_list);
    pub fn QAction_SetShortcuts2(self_: *mut QAction, shortcuts: ::std::os::raw::c_int);
    pub fn QAction_Shortcuts(self_: *const QAction) -> libqt_list;
    pub fn QAction_SetShortcutContext(
        self_: *mut QAction,
        context: ::std::os::raw::c_int,
    );
    pub fn QAction_ShortcutContext(self_: *const QAction) -> ::std::os::raw::c_int;
    pub fn QAction_SetAutoRepeat(self_: *mut QAction, autoRepeat: bool);
    pub fn QAction_AutoRepeat(self_: *const QAction) -> bool;
    pub fn QAction_SetFont(self_: *mut QAction, font: *const QFont);
    pub fn QAction_Font(self_: *const QAction) -> *mut QFont;
    pub fn QAction_SetCheckable(self_: *mut QAction, checkable: bool);
    pub fn QAction_IsCheckable(self_: *const QAction) -> bool;
    pub fn QAction_Data(self_: *const QAction) -> *mut QVariant;
    pub fn QAction_SetData(self_: *mut QAction, var: *const QVariant);
    pub fn QAction_IsChecked(self_: *const QAction) -> bool;
    pub fn QAction_IsEnabled(self_: *const QAction) -> bool;
    pub fn QAction_IsVisible(self_: *const QAction) -> bool;
    pub fn QAction_Activate(self_: *mut QAction, event: ::std::os::raw::c_int);
    pub fn QAction_SetMenuRole(self_: *mut QAction, menuRole: ::std::os::raw::c_int);
    pub fn QAction_MenuRole(self_: *const QAction) -> ::std::os::raw::c_int;
    pub fn QAction_SetIconVisibleInMenu(self_: *mut QAction, visible: bool);
    pub fn QAction_IsIconVisibleInMenu(self_: *const QAction) -> bool;
    pub fn QAction_SetShortcutVisibleInContextMenu(self_: *mut QAction, show: bool);
    pub fn QAction_IsShortcutVisibleInContextMenu(self_: *const QAction) -> bool;
    pub fn QAction_ShowStatusText(self_: *mut QAction) -> bool;
    pub fn QAction_Event(self_: *mut QAction, param1: *mut QEvent) -> bool;
    pub fn QAction_Trigger(self_: *mut QAction);
    pub fn QAction_Hover(self_: *mut QAction);
    pub fn QAction_SetChecked(self_: *mut QAction, checked: bool);
    pub fn QAction_Toggle(self_: *mut QAction);
    pub fn QAction_SetEnabled(self_: *mut QAction, enabled: bool);
    pub fn QAction_ResetEnabled(self_: *mut QAction);
    pub fn QAction_SetDisabled(self_: *mut QAction, b: bool);
    pub fn QAction_SetVisible(self_: *mut QAction, visible: bool);
    pub fn QAction_Changed(self_: *mut QAction);
    pub fn QAction_EnabledChanged(self_: *mut QAction, enabled: bool);
    pub fn QAction_CheckableChanged(self_: *mut QAction, checkable: bool);
    pub fn QAction_VisibleChanged(self_: *mut QAction);
    pub fn QAction_Triggered(self_: *mut QAction);
    pub fn QAction_Hovered(self_: *mut QAction);
    pub fn QAction_Toggled(self_: *mut QAction, param1: bool);
    pub fn QAction_ShowStatusText1(self_: *mut QAction, object: *mut QObject) -> bool;
    pub fn QAction_Triggered1(self_: *mut QAction, checked: bool);
    pub fn QAction_SuperMetaObject(self_: *const QAction) -> *mut QMetaObject;
    pub fn QAction_SuperMetacast(
        self_: *mut QAction,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QAction_SuperMetacall(
        self_: *mut QAction,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QAction_SuperEvent(self_: *mut QAction, param1: *mut QEvent) -> bool;
    pub fn QAction_EventFilter(
        self_: *mut QAction,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAction_SuperEventFilter(
        self_: *mut QAction,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAction_TimerEvent(self_: *mut QAction, event: *mut QTimerEvent);
    pub fn QAction_SuperTimerEvent(self_: *mut QAction, event: *mut QTimerEvent);
    pub fn QAction_ChildEvent(self_: *mut QAction, event: *mut QChildEvent);
    pub fn QAction_SuperChildEvent(self_: *mut QAction, event: *mut QChildEvent);
    pub fn QAction_CustomEvent(self_: *mut QAction, event: *mut QEvent);
    pub fn QAction_SuperCustomEvent(self_: *mut QAction, event: *mut QEvent);
    pub fn QAction_ConnectNotify(self_: *mut QAction, signal: *const QMetaMethod);
    pub fn QAction_SuperConnectNotify(self_: *mut QAction, signal: *const QMetaMethod);
    pub fn QAction_DisconnectNotify(self_: *mut QAction, signal: *const QMetaMethod);
    pub fn QAction_SuperDisconnectNotify(
        self_: *mut QAction,
        signal: *const QMetaMethod,
    );
    pub fn QAction_Sender(self_: *const QAction) -> *mut QObject;
    pub fn QAction_SenderSignalIndex(self_: *const QAction) -> ::std::os::raw::c_int;
    pub fn QAction_Receivers(
        self_: *const QAction,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QAction_IsSignalConnected(
        self_: *const QAction,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QAction_Delete(self_: *mut QAction);
    pub fn QIcon_New() -> *mut QIcon;
    pub fn QIcon_New2(pixmap: *const QPixmap) -> *mut QIcon;
    pub fn QIcon_New3(other: *const QIcon) -> *mut QIcon;
    pub fn QIcon_New4(fileName: libqt_string) -> *mut QIcon;
    pub fn QIcon_New5(engine: *mut QIconEngine) -> *mut QIcon;
    pub fn QIcon_OperatorAssign(self_: *mut QIcon, other: *const QIcon);
    pub fn QIcon_Swap(self_: *mut QIcon, other: *mut QIcon);
    pub fn QIcon_ToQVariant(self_: *const QIcon) -> *mut QVariant;
    pub fn QIcon_Pixmap(self_: *const QIcon, size: *const QSize) -> *mut QPixmap;
    pub fn QIcon_Pixmap2(
        self_: *const QIcon,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QIcon_Pixmap3(
        self_: *const QIcon,
        extent: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QIcon_Pixmap4(
        self_: *const QIcon,
        size: *const QSize,
        devicePixelRatio: f64,
    ) -> *mut QPixmap;
    pub fn QIcon_Pixmap5(
        self_: *const QIcon,
        window: *mut QWindow,
        size: *const QSize,
    ) -> *mut QPixmap;
    pub fn QIcon_ActualSize(self_: *const QIcon, size: *const QSize) -> *mut QSize;
    pub fn QIcon_ActualSize2(
        self_: *const QIcon,
        window: *mut QWindow,
        size: *const QSize,
    ) -> *mut QSize;
    pub fn QIcon_Name(self_: *const QIcon) -> libqt_string;
    pub fn QIcon_Paint(self_: *const QIcon, painter: *mut QPainter, rect: *const QRect);
    pub fn QIcon_Paint2(
        self_: *const QIcon,
        painter: *mut QPainter,
        x: ::std::os::raw::c_int,
        y: ::std::os::raw::c_int,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
    );
    pub fn QIcon_IsNull(self_: *const QIcon) -> bool;
    pub fn QIcon_IsDetached(self_: *const QIcon) -> bool;
    pub fn QIcon_Detach(self_: *mut QIcon);
    pub fn QIcon_CacheKey(self_: *const QIcon) -> ::std::os::raw::c_longlong;
    pub fn QIcon_AddPixmap(self_: *mut QIcon, pixmap: *const QPixmap);
    pub fn QIcon_AddFile(self_: *mut QIcon, fileName: libqt_string);
    pub fn QIcon_AvailableSizes(self_: *const QIcon) -> libqt_list;
    pub fn QIcon_SetIsMask(self_: *mut QIcon, isMask: bool);
    pub fn QIcon_IsMask(self_: *const QIcon) -> bool;
    pub fn QIcon_FromTheme(name: libqt_string) -> *mut QIcon;
    pub fn QIcon_FromTheme2(name: libqt_string, fallback: *const QIcon) -> *mut QIcon;
    pub fn QIcon_HasThemeIcon(name: libqt_string) -> bool;
    pub fn QIcon_FromTheme3(icon: ::std::os::raw::c_int) -> *mut QIcon;
    pub fn QIcon_FromTheme4(
        icon: ::std::os::raw::c_int,
        fallback: *const QIcon,
    ) -> *mut QIcon;
    pub fn QIcon_HasThemeIcon2(icon: ::std::os::raw::c_int) -> bool;
    pub fn QIcon_ThemeSearchPaths() -> libqt_list;
    pub fn QIcon_SetThemeSearchPaths(searchpath: libqt_list);
    pub fn QIcon_FallbackSearchPaths() -> libqt_list;
    pub fn QIcon_SetFallbackSearchPaths(paths: libqt_list);
    pub fn QIcon_ThemeName() -> libqt_string;
    pub fn QIcon_SetThemeName(path: libqt_string);
    pub fn QIcon_FallbackThemeName() -> libqt_string;
    pub fn QIcon_SetFallbackThemeName(name: libqt_string);
    pub fn QIcon_Pixmap22(
        self_: *const QIcon,
        size: *const QSize,
        mode: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QIcon_Pixmap32(
        self_: *const QIcon,
        size: *const QSize,
        mode: ::std::os::raw::c_int,
        state: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QIcon_Pixmap33(
        self_: *const QIcon,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
        mode: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QIcon_Pixmap42(
        self_: *const QIcon,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
        mode: ::std::os::raw::c_int,
        state: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QIcon_Pixmap23(
        self_: *const QIcon,
        extent: ::std::os::raw::c_int,
        mode: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QIcon_Pixmap34(
        self_: *const QIcon,
        extent: ::std::os::raw::c_int,
        mode: ::std::os::raw::c_int,
        state: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QIcon_Pixmap35(
        self_: *const QIcon,
        size: *const QSize,
        devicePixelRatio: f64,
        mode: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QIcon_Pixmap43(
        self_: *const QIcon,
        size: *const QSize,
        devicePixelRatio: f64,
        mode: ::std::os::raw::c_int,
        state: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QIcon_Pixmap36(
        self_: *const QIcon,
        window: *mut QWindow,
        size: *const QSize,
        mode: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QIcon_Pixmap44(
        self_: *const QIcon,
        window: *mut QWindow,
        size: *const QSize,
        mode: ::std::os::raw::c_int,
        state: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QIcon_ActualSize22(
        self_: *const QIcon,
        size: *const QSize,
        mode: ::std::os::raw::c_int,
    ) -> *mut QSize;
    pub fn QIcon_ActualSize3(
        self_: *const QIcon,
        size: *const QSize,
        mode: ::std::os::raw::c_int,
        state: ::std::os::raw::c_int,
    ) -> *mut QSize;
    pub fn QIcon_ActualSize32(
        self_: *const QIcon,
        window: *mut QWindow,
        size: *const QSize,
        mode: ::std::os::raw::c_int,
    ) -> *mut QSize;
    pub fn QIcon_ActualSize4(
        self_: *const QIcon,
        window: *mut QWindow,
        size: *const QSize,
        mode: ::std::os::raw::c_int,
        state: ::std::os::raw::c_int,
    ) -> *mut QSize;
    pub fn QIcon_Paint3(
        self_: *const QIcon,
        painter: *mut QPainter,
        rect: *const QRect,
        alignment: ::std::os::raw::c_int,
    );
    pub fn QIcon_Paint4(
        self_: *const QIcon,
        painter: *mut QPainter,
        rect: *const QRect,
        alignment: ::std::os::raw::c_int,
        mode: ::std::os::raw::c_int,
    );
    pub fn QIcon_Paint5(
        self_: *const QIcon,
        painter: *mut QPainter,
        rect: *const QRect,
        alignment: ::std::os::raw::c_int,
        mode: ::std::os::raw::c_int,
        state: ::std::os::raw::c_int,
    );
    pub fn QIcon_Paint6(
        self_: *const QIcon,
        painter: *mut QPainter,
        x: ::std::os::raw::c_int,
        y: ::std::os::raw::c_int,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
        alignment: ::std::os::raw::c_int,
    );
    pub fn QIcon_Paint7(
        self_: *const QIcon,
        painter: *mut QPainter,
        x: ::std::os::raw::c_int,
        y: ::std::os::raw::c_int,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
        alignment: ::std::os::raw::c_int,
        mode: ::std::os::raw::c_int,
    );
    pub fn QIcon_Paint8(
        self_: *const QIcon,
        painter: *mut QPainter,
        x: ::std::os::raw::c_int,
        y: ::std::os::raw::c_int,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
        alignment: ::std::os::raw::c_int,
        mode: ::std::os::raw::c_int,
        state: ::std::os::raw::c_int,
    );
    pub fn QIcon_AddPixmap2(
        self_: *mut QIcon,
        pixmap: *const QPixmap,
        mode: ::std::os::raw::c_int,
    );
    pub fn QIcon_AddPixmap3(
        self_: *mut QIcon,
        pixmap: *const QPixmap,
        mode: ::std::os::raw::c_int,
        state: ::std::os::raw::c_int,
    );
    pub fn QIcon_AddFile2(self_: *mut QIcon, fileName: libqt_string, size: *const QSize);
    pub fn QIcon_AddFile3(
        self_: *mut QIcon,
        fileName: libqt_string,
        size: *const QSize,
        mode: ::std::os::raw::c_int,
    );
    pub fn QIcon_AddFile4(
        self_: *mut QIcon,
        fileName: libqt_string,
        size: *const QSize,
        mode: ::std::os::raw::c_int,
        state: ::std::os::raw::c_int,
    );
    pub fn QIcon_AvailableSizes1(
        self_: *const QIcon,
        mode: ::std::os::raw::c_int,
    ) -> libqt_list;
    pub fn QIcon_AvailableSizes2(
        self_: *const QIcon,
        mode: ::std::os::raw::c_int,
        state: ::std::os::raw::c_int,
    ) -> libqt_list;
    pub fn QIcon_Delete(self_: *mut QIcon);
    pub fn qicon_h_FindAtNxFile(
        baseFileName: libqt_string,
        targetDevicePixelRatio: f64,
        sourceDevicePixelRatio: *mut f64,
    ) -> libqt_string;
    pub fn qkeysequence_h_QHash(key: *const QKeySequence, seed: usize) -> usize;
    pub fn QKeySequence_New() -> *mut QKeySequence;
    pub fn QKeySequence_New2(key: libqt_string) -> *mut QKeySequence;
    pub fn QKeySequence_New3(k1: ::std::os::raw::c_int) -> *mut QKeySequence;
    pub fn QKeySequence_New4(k1: *mut QKeyCombination) -> *mut QKeySequence;
    pub fn QKeySequence_New5(ks: *const QKeySequence) -> *mut QKeySequence;
    pub fn QKeySequence_New6(key: ::std::os::raw::c_int) -> *mut QKeySequence;
    pub fn QKeySequence_New7(
        key: libqt_string,
        format: ::std::os::raw::c_int,
    ) -> *mut QKeySequence;
    pub fn QKeySequence_New8(
        k1: ::std::os::raw::c_int,
        k2: ::std::os::raw::c_int,
    ) -> *mut QKeySequence;
    pub fn QKeySequence_New9(
        k1: ::std::os::raw::c_int,
        k2: ::std::os::raw::c_int,
        k3: ::std::os::raw::c_int,
    ) -> *mut QKeySequence;
    pub fn QKeySequence_New10(
        k1: ::std::os::raw::c_int,
        k2: ::std::os::raw::c_int,
        k3: ::std::os::raw::c_int,
        k4: ::std::os::raw::c_int,
    ) -> *mut QKeySequence;
    pub fn QKeySequence_New11(
        k1: *mut QKeyCombination,
        k2: *mut QKeyCombination,
    ) -> *mut QKeySequence;
    pub fn QKeySequence_New12(
        k1: *mut QKeyCombination,
        k2: *mut QKeyCombination,
        k3: *mut QKeyCombination,
    ) -> *mut QKeySequence;
    pub fn QKeySequence_New13(
        k1: *mut QKeyCombination,
        k2: *mut QKeyCombination,
        k3: *mut QKeyCombination,
        k4: *mut QKeyCombination,
    ) -> *mut QKeySequence;
    pub fn QKeySequence_Count(self_: *const QKeySequence) -> ::std::os::raw::c_int;
    pub fn QKeySequence_IsEmpty(self_: *const QKeySequence) -> bool;
    pub fn QKeySequence_ToString(self_: *const QKeySequence) -> libqt_string;
    pub fn QKeySequence_FromString(str_: libqt_string) -> *mut QKeySequence;
    pub fn QKeySequence_ListFromString(str_: libqt_string) -> libqt_list;
    pub fn QKeySequence_ListToString(list: libqt_list) -> libqt_string;
    pub fn QKeySequence_Matches(
        self_: *const QKeySequence,
        seq: *const QKeySequence,
    ) -> ::std::os::raw::c_int;
    pub fn QKeySequence_Mnemonic(text: libqt_string) -> *mut QKeySequence;
    pub fn QKeySequence_KeyBindings(key: ::std::os::raw::c_int) -> libqt_list;
    pub fn QKeySequence_ToQVariant(self_: *const QKeySequence) -> *mut QVariant;
    pub fn QKeySequence_OperatorSubscript(
        self_: *const QKeySequence,
        i: ::std::os::raw::c_uint,
    ) -> *mut QKeyCombination;
    pub fn QKeySequence_OperatorAssign(
        self_: *mut QKeySequence,
        other: *const QKeySequence,
    );
    pub fn QKeySequence_Swap(self_: *mut QKeySequence, other: *mut QKeySequence);
    pub fn QKeySequence_OperatorEqual(
        self_: *const QKeySequence,
        other: *const QKeySequence,
    ) -> bool;
    pub fn QKeySequence_OperatorNotEqual(
        self_: *const QKeySequence,
        other: *const QKeySequence,
    ) -> bool;
    pub fn QKeySequence_OperatorLesser(
        self_: *const QKeySequence,
        ks: *const QKeySequence,
    ) -> bool;
    pub fn QKeySequence_OperatorGreater(
        self_: *const QKeySequence,
        other: *const QKeySequence,
    ) -> bool;
    pub fn QKeySequence_OperatorLesserOrEqual(
        self_: *const QKeySequence,
        other: *const QKeySequence,
    ) -> bool;
    pub fn QKeySequence_OperatorGreaterOrEqual(
        self_: *const QKeySequence,
        other: *const QKeySequence,
    ) -> bool;
    pub fn QKeySequence_IsDetached(self_: *const QKeySequence) -> bool;
    pub fn QKeySequence_ToString1(
        self_: *const QKeySequence,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QKeySequence_FromString2(
        str_: libqt_string,
        format: ::std::os::raw::c_int,
    ) -> *mut QKeySequence;
    pub fn QKeySequence_ListFromString2(
        str_: libqt_string,
        format: ::std::os::raw::c_int,
    ) -> libqt_list;
    pub fn QKeySequence_ListToString2(
        list: libqt_list,
        format: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QKeySequence_Delete(self_: *mut QKeySequence);
    pub fn QAbstractItemView_New(parent: *mut QWidget) -> *mut QAbstractItemView;
    pub fn QAbstractItemView_New2() -> *mut QAbstractItemView;
    pub fn QAbstractItemView_MetaObject(
        self_: *const QAbstractItemView,
    ) -> *mut QMetaObject;
    pub fn QAbstractItemView_Metacast(
        self_: *mut QAbstractItemView,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QAbstractItemView_Metacall(
        self_: *mut QAbstractItemView,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_SetModel(
        self_: *mut QAbstractItemView,
        model: *mut QAbstractItemModel,
    );
    pub fn QAbstractItemView_Model(
        self_: *const QAbstractItemView,
    ) -> *mut QAbstractItemModel;
    pub fn QAbstractItemView_SetSelectionModel(
        self_: *mut QAbstractItemView,
        selectionModel: *mut QItemSelectionModel,
    );
    pub fn QAbstractItemView_SelectionModel(
        self_: *const QAbstractItemView,
    ) -> *mut QItemSelectionModel;
    pub fn QAbstractItemView_SetItemDelegate(
        self_: *mut QAbstractItemView,
        delegate: *mut QAbstractItemDelegate,
    );
    pub fn QAbstractItemView_ItemDelegate(
        self_: *const QAbstractItemView,
    ) -> *mut QAbstractItemDelegate;
    pub fn QAbstractItemView_SetSelectionMode(
        self_: *mut QAbstractItemView,
        mode: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_SelectionMode(
        self_: *const QAbstractItemView,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_SetSelectionBehavior(
        self_: *mut QAbstractItemView,
        behavior: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_SelectionBehavior(
        self_: *const QAbstractItemView,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_CurrentIndex(
        self_: *const QAbstractItemView,
    ) -> *mut QModelIndex;
    pub fn QAbstractItemView_RootIndex(
        self_: *const QAbstractItemView,
    ) -> *mut QModelIndex;
    pub fn QAbstractItemView_SetEditTriggers(
        self_: *mut QAbstractItemView,
        triggers: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_EditTriggers(
        self_: *const QAbstractItemView,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_SetVerticalScrollMode(
        self_: *mut QAbstractItemView,
        mode: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_VerticalScrollMode(
        self_: *const QAbstractItemView,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_ResetVerticalScrollMode(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_SetHorizontalScrollMode(
        self_: *mut QAbstractItemView,
        mode: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_HorizontalScrollMode(
        self_: *const QAbstractItemView,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_ResetHorizontalScrollMode(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_SetAutoScroll(self_: *mut QAbstractItemView, enable: bool);
    pub fn QAbstractItemView_HasAutoScroll(self_: *const QAbstractItemView) -> bool;
    pub fn QAbstractItemView_SetAutoScrollMargin(
        self_: *mut QAbstractItemView,
        margin: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_AutoScrollMargin(
        self_: *const QAbstractItemView,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_SetTabKeyNavigation(
        self_: *mut QAbstractItemView,
        enable: bool,
    );
    pub fn QAbstractItemView_TabKeyNavigation(self_: *const QAbstractItemView) -> bool;
    pub fn QAbstractItemView_SetDropIndicatorShown(
        self_: *mut QAbstractItemView,
        enable: bool,
    );
    pub fn QAbstractItemView_ShowDropIndicator(self_: *const QAbstractItemView) -> bool;
    pub fn QAbstractItemView_SetDragEnabled(self_: *mut QAbstractItemView, enable: bool);
    pub fn QAbstractItemView_DragEnabled(self_: *const QAbstractItemView) -> bool;
    pub fn QAbstractItemView_SetDragDropOverwriteMode(
        self_: *mut QAbstractItemView,
        overwrite: bool,
    );
    pub fn QAbstractItemView_DragDropOverwriteMode(
        self_: *const QAbstractItemView,
    ) -> bool;
    pub fn QAbstractItemView_SetDragDropMode(
        self_: *mut QAbstractItemView,
        behavior: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_DragDropMode(
        self_: *const QAbstractItemView,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_SetDefaultDropAction(
        self_: *mut QAbstractItemView,
        dropAction: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_DefaultDropAction(
        self_: *const QAbstractItemView,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_SetAlternatingRowColors(
        self_: *mut QAbstractItemView,
        enable: bool,
    );
    pub fn QAbstractItemView_AlternatingRowColors(
        self_: *const QAbstractItemView,
    ) -> bool;
    pub fn QAbstractItemView_SetIconSize(
        self_: *mut QAbstractItemView,
        size: *const QSize,
    );
    pub fn QAbstractItemView_IconSize(self_: *const QAbstractItemView) -> *mut QSize;
    pub fn QAbstractItemView_SetTextElideMode(
        self_: *mut QAbstractItemView,
        mode: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_TextElideMode(
        self_: *const QAbstractItemView,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_KeyboardSearch(
        self_: *mut QAbstractItemView,
        search: libqt_string,
    );
    pub fn QAbstractItemView_VisualRect(
        self_: *const QAbstractItemView,
        index: *const QModelIndex,
    ) -> *mut QRect;
    pub fn QAbstractItemView_ScrollTo(
        self_: *mut QAbstractItemView,
        index: *const QModelIndex,
        hint: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_IndexAt(
        self_: *const QAbstractItemView,
        point: *const QPoint,
    ) -> *mut QModelIndex;
    pub fn QAbstractItemView_SizeHintForIndex(
        self_: *const QAbstractItemView,
        index: *const QModelIndex,
    ) -> *mut QSize;
    pub fn QAbstractItemView_SizeHintForRow(
        self_: *const QAbstractItemView,
        row: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_SizeHintForColumn(
        self_: *const QAbstractItemView,
        column: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_OpenPersistentEditor(
        self_: *mut QAbstractItemView,
        index: *const QModelIndex,
    );
    pub fn QAbstractItemView_ClosePersistentEditor(
        self_: *mut QAbstractItemView,
        index: *const QModelIndex,
    );
    pub fn QAbstractItemView_IsPersistentEditorOpen(
        self_: *const QAbstractItemView,
        index: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemView_SetIndexWidget(
        self_: *mut QAbstractItemView,
        index: *const QModelIndex,
        widget: *mut QWidget,
    );
    pub fn QAbstractItemView_IndexWidget(
        self_: *const QAbstractItemView,
        index: *const QModelIndex,
    ) -> *mut QWidget;
    pub fn QAbstractItemView_SetItemDelegateForRow(
        self_: *mut QAbstractItemView,
        row: ::std::os::raw::c_int,
        delegate: *mut QAbstractItemDelegate,
    );
    pub fn QAbstractItemView_ItemDelegateForRow(
        self_: *const QAbstractItemView,
        row: ::std::os::raw::c_int,
    ) -> *mut QAbstractItemDelegate;
    pub fn QAbstractItemView_SetItemDelegateForColumn(
        self_: *mut QAbstractItemView,
        column: ::std::os::raw::c_int,
        delegate: *mut QAbstractItemDelegate,
    );
    pub fn QAbstractItemView_ItemDelegateForColumn(
        self_: *const QAbstractItemView,
        column: ::std::os::raw::c_int,
    ) -> *mut QAbstractItemDelegate;
    pub fn QAbstractItemView_ItemDelegate2(
        self_: *const QAbstractItemView,
        index: *const QModelIndex,
    ) -> *mut QAbstractItemDelegate;
    pub fn QAbstractItemView_ItemDelegateForIndex(
        self_: *const QAbstractItemView,
        index: *const QModelIndex,
    ) -> *mut QAbstractItemDelegate;
    pub fn QAbstractItemView_InputMethodQuery(
        self_: *const QAbstractItemView,
        query: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QAbstractItemView_Reset(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_SetRootIndex(
        self_: *mut QAbstractItemView,
        index: *const QModelIndex,
    );
    pub fn QAbstractItemView_DoItemsLayout(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_SelectAll(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_Edit(
        self_: *mut QAbstractItemView,
        index: *const QModelIndex,
    );
    pub fn QAbstractItemView_ClearSelection(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_SetCurrentIndex(
        self_: *mut QAbstractItemView,
        index: *const QModelIndex,
    );
    pub fn QAbstractItemView_ScrollToTop(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_ScrollToBottom(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_Update(
        self_: *mut QAbstractItemView,
        index: *const QModelIndex,
    );
    pub fn QAbstractItemView_DataChanged(
        self_: *mut QAbstractItemView,
        topLeft: *const QModelIndex,
        bottomRight: *const QModelIndex,
        roles: libqt_list,
    );
    pub fn QAbstractItemView_RowsInserted(
        self_: *mut QAbstractItemView,
        parent: *const QModelIndex,
        start: ::std::os::raw::c_int,
        end: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_RowsAboutToBeRemoved(
        self_: *mut QAbstractItemView,
        parent: *const QModelIndex,
        start: ::std::os::raw::c_int,
        end: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_SelectionChanged(
        self_: *mut QAbstractItemView,
        selected: *const QItemSelection,
        deselected: *const QItemSelection,
    );
    pub fn QAbstractItemView_CurrentChanged(
        self_: *mut QAbstractItemView,
        current: *const QModelIndex,
        previous: *const QModelIndex,
    );
    pub fn QAbstractItemView_UpdateEditorData(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_UpdateEditorGeometries(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_UpdateGeometries(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_VerticalScrollbarAction(
        self_: *mut QAbstractItemView,
        action: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_HorizontalScrollbarAction(
        self_: *mut QAbstractItemView,
        action: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_VerticalScrollbarValueChanged(
        self_: *mut QAbstractItemView,
        value: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_HorizontalScrollbarValueChanged(
        self_: *mut QAbstractItemView,
        value: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_CloseEditor(
        self_: *mut QAbstractItemView,
        editor: *mut QWidget,
        hint: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_CommitData(
        self_: *mut QAbstractItemView,
        editor: *mut QWidget,
    );
    pub fn QAbstractItemView_EditorDestroyed(
        self_: *mut QAbstractItemView,
        editor: *mut QObject,
    );
    pub fn QAbstractItemView_Pressed(
        self_: *mut QAbstractItemView,
        index: *const QModelIndex,
    );
    pub fn QAbstractItemView_Clicked(
        self_: *mut QAbstractItemView,
        index: *const QModelIndex,
    );
    pub fn QAbstractItemView_DoubleClicked(
        self_: *mut QAbstractItemView,
        index: *const QModelIndex,
    );
    pub fn QAbstractItemView_Activated(
        self_: *mut QAbstractItemView,
        index: *const QModelIndex,
    );
    pub fn QAbstractItemView_Entered(
        self_: *mut QAbstractItemView,
        index: *const QModelIndex,
    );
    pub fn QAbstractItemView_ViewportEntered(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_IconSizeChanged(
        self_: *mut QAbstractItemView,
        size: *const QSize,
    );
    pub fn QAbstractItemView_MoveCursor(
        self_: *mut QAbstractItemView,
        cursorAction: ::std::os::raw::c_int,
        modifiers: ::std::os::raw::c_int,
    ) -> *mut QModelIndex;
    pub fn QAbstractItemView_HorizontalOffset(
        self_: *const QAbstractItemView,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_VerticalOffset(
        self_: *const QAbstractItemView,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_IsIndexHidden(
        self_: *const QAbstractItemView,
        index: *const QModelIndex,
    ) -> bool;
    pub fn QAbstractItemView_SetSelection(
        self_: *mut QAbstractItemView,
        rect: *const QRect,
        command: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_VisualRegionForSelection(
        self_: *const QAbstractItemView,
        selection: *const QItemSelection,
    ) -> *mut QRegion;
    pub fn QAbstractItemView_SelectedIndexes(
        self_: *const QAbstractItemView,
    ) -> libqt_list;
    pub fn QAbstractItemView_Edit2(
        self_: *mut QAbstractItemView,
        index: *const QModelIndex,
        trigger: ::std::os::raw::c_int,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractItemView_SelectionCommand(
        self_: *const QAbstractItemView,
        index: *const QModelIndex,
        event: *const QEvent,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_StartDrag(
        self_: *mut QAbstractItemView,
        supportedActions: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_InitViewItemOption(
        self_: *const QAbstractItemView,
        option: *mut QStyleOptionViewItem,
    );
    pub fn QAbstractItemView_FocusNextPrevChild(
        self_: *mut QAbstractItemView,
        next: bool,
    ) -> bool;
    pub fn QAbstractItemView_Event(
        self_: *mut QAbstractItemView,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractItemView_ViewportEvent(
        self_: *mut QAbstractItemView,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractItemView_MousePressEvent(
        self_: *mut QAbstractItemView,
        event: *mut QMouseEvent,
    );
    pub fn QAbstractItemView_MouseMoveEvent(
        self_: *mut QAbstractItemView,
        event: *mut QMouseEvent,
    );
    pub fn QAbstractItemView_MouseReleaseEvent(
        self_: *mut QAbstractItemView,
        event: *mut QMouseEvent,
    );
    pub fn QAbstractItemView_MouseDoubleClickEvent(
        self_: *mut QAbstractItemView,
        event: *mut QMouseEvent,
    );
    pub fn QAbstractItemView_DragEnterEvent(
        self_: *mut QAbstractItemView,
        event: *mut QDragEnterEvent,
    );
    pub fn QAbstractItemView_DragMoveEvent(
        self_: *mut QAbstractItemView,
        event: *mut QDragMoveEvent,
    );
    pub fn QAbstractItemView_DragLeaveEvent(
        self_: *mut QAbstractItemView,
        event: *mut QDragLeaveEvent,
    );
    pub fn QAbstractItemView_DropEvent(
        self_: *mut QAbstractItemView,
        event: *mut QDropEvent,
    );
    pub fn QAbstractItemView_FocusInEvent(
        self_: *mut QAbstractItemView,
        event: *mut QFocusEvent,
    );
    pub fn QAbstractItemView_FocusOutEvent(
        self_: *mut QAbstractItemView,
        event: *mut QFocusEvent,
    );
    pub fn QAbstractItemView_KeyPressEvent(
        self_: *mut QAbstractItemView,
        event: *mut QKeyEvent,
    );
    pub fn QAbstractItemView_ResizeEvent(
        self_: *mut QAbstractItemView,
        event: *mut QResizeEvent,
    );
    pub fn QAbstractItemView_TimerEvent(
        self_: *mut QAbstractItemView,
        event: *mut QTimerEvent,
    );
    pub fn QAbstractItemView_InputMethodEvent(
        self_: *mut QAbstractItemView,
        event: *mut QInputMethodEvent,
    );
    pub fn QAbstractItemView_EventFilter(
        self_: *mut QAbstractItemView,
        object: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractItemView_ViewportSizeHint(
        self_: *const QAbstractItemView,
    ) -> *mut QSize;
    pub fn QAbstractItemView_SuperMetaObject(
        self_: *const QAbstractItemView,
    ) -> *mut QMetaObject;
    pub fn QAbstractItemView_SuperMetacast(
        self_: *mut QAbstractItemView,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QAbstractItemView_SuperMetacall(
        self_: *mut QAbstractItemView,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_SuperSetModel(
        self_: *mut QAbstractItemView,
        model: *mut QAbstractItemModel,
    );
    pub fn QAbstractItemView_SuperSetSelectionModel(
        self_: *mut QAbstractItemView,
        selectionModel: *mut QItemSelectionModel,
    );
    pub fn QAbstractItemView_SuperKeyboardSearch(
        self_: *mut QAbstractItemView,
        search: libqt_string,
    );
    pub fn QAbstractItemView_SuperSizeHintForRow(
        self_: *const QAbstractItemView,
        row: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_SuperSizeHintForColumn(
        self_: *const QAbstractItemView,
        column: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_SuperItemDelegateForIndex(
        self_: *const QAbstractItemView,
        index: *const QModelIndex,
    ) -> *mut QAbstractItemDelegate;
    pub fn QAbstractItemView_SuperInputMethodQuery(
        self_: *const QAbstractItemView,
        query: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QAbstractItemView_SuperReset(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_SuperSetRootIndex(
        self_: *mut QAbstractItemView,
        index: *const QModelIndex,
    );
    pub fn QAbstractItemView_SuperDoItemsLayout(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_SuperSelectAll(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_SuperDataChanged(
        self_: *mut QAbstractItemView,
        topLeft: *const QModelIndex,
        bottomRight: *const QModelIndex,
        roles: libqt_list,
    );
    pub fn QAbstractItemView_SuperRowsInserted(
        self_: *mut QAbstractItemView,
        parent: *const QModelIndex,
        start: ::std::os::raw::c_int,
        end: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_SuperRowsAboutToBeRemoved(
        self_: *mut QAbstractItemView,
        parent: *const QModelIndex,
        start: ::std::os::raw::c_int,
        end: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_SuperSelectionChanged(
        self_: *mut QAbstractItemView,
        selected: *const QItemSelection,
        deselected: *const QItemSelection,
    );
    pub fn QAbstractItemView_SuperCurrentChanged(
        self_: *mut QAbstractItemView,
        current: *const QModelIndex,
        previous: *const QModelIndex,
    );
    pub fn QAbstractItemView_SuperUpdateEditorData(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_SuperUpdateEditorGeometries(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_SuperUpdateGeometries(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_SuperVerticalScrollbarAction(
        self_: *mut QAbstractItemView,
        action: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_SuperHorizontalScrollbarAction(
        self_: *mut QAbstractItemView,
        action: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_SuperVerticalScrollbarValueChanged(
        self_: *mut QAbstractItemView,
        value: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_SuperHorizontalScrollbarValueChanged(
        self_: *mut QAbstractItemView,
        value: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_SuperCloseEditor(
        self_: *mut QAbstractItemView,
        editor: *mut QWidget,
        hint: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_SuperCommitData(
        self_: *mut QAbstractItemView,
        editor: *mut QWidget,
    );
    pub fn QAbstractItemView_SuperEditorDestroyed(
        self_: *mut QAbstractItemView,
        editor: *mut QObject,
    );
    pub fn QAbstractItemView_SuperSelectedIndexes(
        self_: *const QAbstractItemView,
    ) -> libqt_list;
    pub fn QAbstractItemView_SuperEdit2(
        self_: *mut QAbstractItemView,
        index: *const QModelIndex,
        trigger: ::std::os::raw::c_int,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractItemView_SuperSelectionCommand(
        self_: *const QAbstractItemView,
        index: *const QModelIndex,
        event: *const QEvent,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_SuperStartDrag(
        self_: *mut QAbstractItemView,
        supportedActions: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_SuperInitViewItemOption(
        self_: *const QAbstractItemView,
        option: *mut QStyleOptionViewItem,
    );
    pub fn QAbstractItemView_SuperFocusNextPrevChild(
        self_: *mut QAbstractItemView,
        next: bool,
    ) -> bool;
    pub fn QAbstractItemView_SuperEvent(
        self_: *mut QAbstractItemView,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractItemView_SuperViewportEvent(
        self_: *mut QAbstractItemView,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractItemView_SuperMousePressEvent(
        self_: *mut QAbstractItemView,
        event: *mut QMouseEvent,
    );
    pub fn QAbstractItemView_SuperMouseMoveEvent(
        self_: *mut QAbstractItemView,
        event: *mut QMouseEvent,
    );
    pub fn QAbstractItemView_SuperMouseReleaseEvent(
        self_: *mut QAbstractItemView,
        event: *mut QMouseEvent,
    );
    pub fn QAbstractItemView_SuperMouseDoubleClickEvent(
        self_: *mut QAbstractItemView,
        event: *mut QMouseEvent,
    );
    pub fn QAbstractItemView_SuperDragEnterEvent(
        self_: *mut QAbstractItemView,
        event: *mut QDragEnterEvent,
    );
    pub fn QAbstractItemView_SuperDragMoveEvent(
        self_: *mut QAbstractItemView,
        event: *mut QDragMoveEvent,
    );
    pub fn QAbstractItemView_SuperDragLeaveEvent(
        self_: *mut QAbstractItemView,
        event: *mut QDragLeaveEvent,
    );
    pub fn QAbstractItemView_SuperDropEvent(
        self_: *mut QAbstractItemView,
        event: *mut QDropEvent,
    );
    pub fn QAbstractItemView_SuperFocusInEvent(
        self_: *mut QAbstractItemView,
        event: *mut QFocusEvent,
    );
    pub fn QAbstractItemView_SuperFocusOutEvent(
        self_: *mut QAbstractItemView,
        event: *mut QFocusEvent,
    );
    pub fn QAbstractItemView_SuperKeyPressEvent(
        self_: *mut QAbstractItemView,
        event: *mut QKeyEvent,
    );
    pub fn QAbstractItemView_SuperResizeEvent(
        self_: *mut QAbstractItemView,
        event: *mut QResizeEvent,
    );
    pub fn QAbstractItemView_SuperTimerEvent(
        self_: *mut QAbstractItemView,
        event: *mut QTimerEvent,
    );
    pub fn QAbstractItemView_SuperInputMethodEvent(
        self_: *mut QAbstractItemView,
        event: *mut QInputMethodEvent,
    );
    pub fn QAbstractItemView_SuperEventFilter(
        self_: *mut QAbstractItemView,
        object: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QAbstractItemView_SuperViewportSizeHint(
        self_: *const QAbstractItemView,
    ) -> *mut QSize;
    pub fn QAbstractItemView_MinimumSizeHint(
        self_: *const QAbstractItemView,
    ) -> *mut QSize;
    pub fn QAbstractItemView_SuperMinimumSizeHint(
        self_: *const QAbstractItemView,
    ) -> *mut QSize;
    pub fn QAbstractItemView_SizeHint(self_: *const QAbstractItemView) -> *mut QSize;
    pub fn QAbstractItemView_SuperSizeHint(
        self_: *const QAbstractItemView,
    ) -> *mut QSize;
    pub fn QAbstractItemView_SetupViewport(
        self_: *mut QAbstractItemView,
        viewport: *mut QWidget,
    );
    pub fn QAbstractItemView_SuperSetupViewport(
        self_: *mut QAbstractItemView,
        viewport: *mut QWidget,
    );
    pub fn QAbstractItemView_PaintEvent(
        self_: *mut QAbstractItemView,
        param1: *mut QPaintEvent,
    );
    pub fn QAbstractItemView_SuperPaintEvent(
        self_: *mut QAbstractItemView,
        param1: *mut QPaintEvent,
    );
    pub fn QAbstractItemView_WheelEvent(
        self_: *mut QAbstractItemView,
        param1: *mut QWheelEvent,
    );
    pub fn QAbstractItemView_SuperWheelEvent(
        self_: *mut QAbstractItemView,
        param1: *mut QWheelEvent,
    );
    pub fn QAbstractItemView_ContextMenuEvent(
        self_: *mut QAbstractItemView,
        param1: *mut QContextMenuEvent,
    );
    pub fn QAbstractItemView_SuperContextMenuEvent(
        self_: *mut QAbstractItemView,
        param1: *mut QContextMenuEvent,
    );
    pub fn QAbstractItemView_ScrollContentsBy(
        self_: *mut QAbstractItemView,
        dx: ::std::os::raw::c_int,
        dy: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_SuperScrollContentsBy(
        self_: *mut QAbstractItemView,
        dx: ::std::os::raw::c_int,
        dy: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_ChangeEvent(
        self_: *mut QAbstractItemView,
        param1: *mut QEvent,
    );
    pub fn QAbstractItemView_SuperChangeEvent(
        self_: *mut QAbstractItemView,
        param1: *mut QEvent,
    );
    pub fn QAbstractItemView_InitStyleOption(
        self_: *const QAbstractItemView,
        option: *mut QStyleOptionFrame,
    );
    pub fn QAbstractItemView_SuperInitStyleOption(
        self_: *const QAbstractItemView,
        option: *mut QStyleOptionFrame,
    );
    pub fn QAbstractItemView_DevType(
        self_: *const QAbstractItemView,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_SuperDevType(
        self_: *const QAbstractItemView,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_SetVisible(self_: *mut QAbstractItemView, visible: bool);
    pub fn QAbstractItemView_SuperSetVisible(
        self_: *mut QAbstractItemView,
        visible: bool,
    );
    pub fn QAbstractItemView_HeightForWidth(
        self_: *const QAbstractItemView,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_SuperHeightForWidth(
        self_: *const QAbstractItemView,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_HasHeightForWidth(self_: *const QAbstractItemView) -> bool;
    pub fn QAbstractItemView_SuperHasHeightForWidth(
        self_: *const QAbstractItemView,
    ) -> bool;
    pub fn QAbstractItemView_PaintEngine(
        self_: *const QAbstractItemView,
    ) -> *mut QPaintEngine;
    pub fn QAbstractItemView_SuperPaintEngine(
        self_: *const QAbstractItemView,
    ) -> *mut QPaintEngine;
    pub fn QAbstractItemView_KeyReleaseEvent(
        self_: *mut QAbstractItemView,
        event: *mut QKeyEvent,
    );
    pub fn QAbstractItemView_SuperKeyReleaseEvent(
        self_: *mut QAbstractItemView,
        event: *mut QKeyEvent,
    );
    pub fn QAbstractItemView_EnterEvent(
        self_: *mut QAbstractItemView,
        event: *mut QEnterEvent,
    );
    pub fn QAbstractItemView_SuperEnterEvent(
        self_: *mut QAbstractItemView,
        event: *mut QEnterEvent,
    );
    pub fn QAbstractItemView_LeaveEvent(
        self_: *mut QAbstractItemView,
        event: *mut QEvent,
    );
    pub fn QAbstractItemView_SuperLeaveEvent(
        self_: *mut QAbstractItemView,
        event: *mut QEvent,
    );
    pub fn QAbstractItemView_MoveEvent(
        self_: *mut QAbstractItemView,
        event: *mut QMoveEvent,
    );
    pub fn QAbstractItemView_SuperMoveEvent(
        self_: *mut QAbstractItemView,
        event: *mut QMoveEvent,
    );
    pub fn QAbstractItemView_CloseEvent(
        self_: *mut QAbstractItemView,
        event: *mut QCloseEvent,
    );
    pub fn QAbstractItemView_SuperCloseEvent(
        self_: *mut QAbstractItemView,
        event: *mut QCloseEvent,
    );
    pub fn QAbstractItemView_TabletEvent(
        self_: *mut QAbstractItemView,
        event: *mut QTabletEvent,
    );
    pub fn QAbstractItemView_SuperTabletEvent(
        self_: *mut QAbstractItemView,
        event: *mut QTabletEvent,
    );
    pub fn QAbstractItemView_ActionEvent(
        self_: *mut QAbstractItemView,
        event: *mut QActionEvent,
    );
    pub fn QAbstractItemView_SuperActionEvent(
        self_: *mut QAbstractItemView,
        event: *mut QActionEvent,
    );
    pub fn QAbstractItemView_ShowEvent(
        self_: *mut QAbstractItemView,
        event: *mut QShowEvent,
    );
    pub fn QAbstractItemView_SuperShowEvent(
        self_: *mut QAbstractItemView,
        event: *mut QShowEvent,
    );
    pub fn QAbstractItemView_HideEvent(
        self_: *mut QAbstractItemView,
        event: *mut QHideEvent,
    );
    pub fn QAbstractItemView_SuperHideEvent(
        self_: *mut QAbstractItemView,
        event: *mut QHideEvent,
    );
    pub fn QAbstractItemView_NativeEvent(
        self_: *mut QAbstractItemView,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QAbstractItemView_SuperNativeEvent(
        self_: *mut QAbstractItemView,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QAbstractItemView_Metric(
        self_: *const QAbstractItemView,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_SuperMetric(
        self_: *const QAbstractItemView,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_InitPainter(
        self_: *const QAbstractItemView,
        painter: *mut QPainter,
    );
    pub fn QAbstractItemView_SuperInitPainter(
        self_: *const QAbstractItemView,
        painter: *mut QPainter,
    );
    pub fn QAbstractItemView_Redirected(
        self_: *const QAbstractItemView,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QAbstractItemView_SuperRedirected(
        self_: *const QAbstractItemView,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QAbstractItemView_SharedPainter(
        self_: *const QAbstractItemView,
    ) -> *mut QPainter;
    pub fn QAbstractItemView_SuperSharedPainter(
        self_: *const QAbstractItemView,
    ) -> *mut QPainter;
    pub fn QAbstractItemView_ChildEvent(
        self_: *mut QAbstractItemView,
        event: *mut QChildEvent,
    );
    pub fn QAbstractItemView_SuperChildEvent(
        self_: *mut QAbstractItemView,
        event: *mut QChildEvent,
    );
    pub fn QAbstractItemView_CustomEvent(
        self_: *mut QAbstractItemView,
        event: *mut QEvent,
    );
    pub fn QAbstractItemView_SuperCustomEvent(
        self_: *mut QAbstractItemView,
        event: *mut QEvent,
    );
    pub fn QAbstractItemView_ConnectNotify(
        self_: *mut QAbstractItemView,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractItemView_SuperConnectNotify(
        self_: *mut QAbstractItemView,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractItemView_DisconnectNotify(
        self_: *mut QAbstractItemView,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractItemView_SuperDisconnectNotify(
        self_: *mut QAbstractItemView,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractItemView_State(
        self_: *const QAbstractItemView,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_SetState(
        self_: *mut QAbstractItemView,
        state: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_ScheduleDelayedItemsLayout(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_ExecuteDelayedItemsLayout(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_SetDirtyRegion(
        self_: *mut QAbstractItemView,
        region: *const QRegion,
    );
    pub fn QAbstractItemView_ScrollDirtyRegion(
        self_: *mut QAbstractItemView,
        dx: ::std::os::raw::c_int,
        dy: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_DirtyRegionOffset(
        self_: *const QAbstractItemView,
    ) -> *mut QPoint;
    pub fn QAbstractItemView_StartAutoScroll(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_StopAutoScroll(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_DoAutoScroll(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_DropIndicatorPosition(
        self_: *const QAbstractItemView,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_SetViewportMargins(
        self_: *mut QAbstractItemView,
        left: ::std::os::raw::c_int,
        top: ::std::os::raw::c_int,
        right: ::std::os::raw::c_int,
        bottom: ::std::os::raw::c_int,
    );
    pub fn QAbstractItemView_ViewportMargins(
        self_: *const QAbstractItemView,
    ) -> *mut QMargins;
    pub fn QAbstractItemView_DrawFrame(
        self_: *mut QAbstractItemView,
        param1: *mut QPainter,
    );
    pub fn QAbstractItemView_UpdateMicroFocus(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_Create(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_Destroy(self_: *mut QAbstractItemView);
    pub fn QAbstractItemView_FocusNextChild(self_: *mut QAbstractItemView) -> bool;
    pub fn QAbstractItemView_FocusPreviousChild(self_: *mut QAbstractItemView) -> bool;
    pub fn QAbstractItemView_Sender(self_: *const QAbstractItemView) -> *mut QObject;
    pub fn QAbstractItemView_SenderSignalIndex(
        self_: *const QAbstractItemView,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_Receivers(
        self_: *const QAbstractItemView,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractItemView_IsSignalConnected(
        self_: *const QAbstractItemView,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QAbstractItemView_GetDecodedMetricF(
        self_: *const QAbstractItemView,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QAbstractItemView_Delete(self_: *mut QAbstractItemView);
    pub fn QTreeView_New(parent: *mut QWidget) -> *mut QTreeView;
    pub fn QTreeView_New2() -> *mut QTreeView;
    pub fn QTreeView_MetaObject(self_: *const QTreeView) -> *mut QMetaObject;
    pub fn QTreeView_Metacast(
        self_: *mut QTreeView,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QTreeView_Metacall(
        self_: *mut QTreeView,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_SetModel(self_: *mut QTreeView, model: *mut QAbstractItemModel);
    pub fn QTreeView_SetRootIndex(self_: *mut QTreeView, index: *const QModelIndex);
    pub fn QTreeView_SetSelectionModel(
        self_: *mut QTreeView,
        selectionModel: *mut QItemSelectionModel,
    );
    pub fn QTreeView_Header(self_: *const QTreeView) -> *mut QHeaderView;
    pub fn QTreeView_SetHeader(self_: *mut QTreeView, header: *mut QHeaderView);
    pub fn QTreeView_AutoExpandDelay(self_: *const QTreeView) -> ::std::os::raw::c_int;
    pub fn QTreeView_SetAutoExpandDelay(
        self_: *mut QTreeView,
        delay: ::std::os::raw::c_int,
    );
    pub fn QTreeView_Indentation(self_: *const QTreeView) -> ::std::os::raw::c_int;
    pub fn QTreeView_SetIndentation(self_: *mut QTreeView, i: ::std::os::raw::c_int);
    pub fn QTreeView_ResetIndentation(self_: *mut QTreeView);
    pub fn QTreeView_RootIsDecorated(self_: *const QTreeView) -> bool;
    pub fn QTreeView_SetRootIsDecorated(self_: *mut QTreeView, show: bool);
    pub fn QTreeView_UniformRowHeights(self_: *const QTreeView) -> bool;
    pub fn QTreeView_SetUniformRowHeights(self_: *mut QTreeView, uniform: bool);
    pub fn QTreeView_ItemsExpandable(self_: *const QTreeView) -> bool;
    pub fn QTreeView_SetItemsExpandable(self_: *mut QTreeView, enable: bool);
    pub fn QTreeView_ExpandsOnDoubleClick(self_: *const QTreeView) -> bool;
    pub fn QTreeView_SetExpandsOnDoubleClick(self_: *mut QTreeView, enable: bool);
    pub fn QTreeView_ColumnViewportPosition(
        self_: *const QTreeView,
        column: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_ColumnWidth(
        self_: *const QTreeView,
        column: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_SetColumnWidth(
        self_: *mut QTreeView,
        column: ::std::os::raw::c_int,
        width: ::std::os::raw::c_int,
    );
    pub fn QTreeView_ColumnAt(
        self_: *const QTreeView,
        x: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_IsColumnHidden(
        self_: *const QTreeView,
        column: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QTreeView_SetColumnHidden(
        self_: *mut QTreeView,
        column: ::std::os::raw::c_int,
        hide: bool,
    );
    pub fn QTreeView_IsHeaderHidden(self_: *const QTreeView) -> bool;
    pub fn QTreeView_SetHeaderHidden(self_: *mut QTreeView, hide: bool);
    pub fn QTreeView_IsRowHidden(
        self_: *const QTreeView,
        row: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QTreeView_SetRowHidden(
        self_: *mut QTreeView,
        row: ::std::os::raw::c_int,
        parent: *const QModelIndex,
        hide: bool,
    );
    pub fn QTreeView_IsFirstColumnSpanned(
        self_: *const QTreeView,
        row: ::std::os::raw::c_int,
        parent: *const QModelIndex,
    ) -> bool;
    pub fn QTreeView_SetFirstColumnSpanned(
        self_: *mut QTreeView,
        row: ::std::os::raw::c_int,
        parent: *const QModelIndex,
        span: bool,
    );
    pub fn QTreeView_IsExpanded(
        self_: *const QTreeView,
        index: *const QModelIndex,
    ) -> bool;
    pub fn QTreeView_SetExpanded(
        self_: *mut QTreeView,
        index: *const QModelIndex,
        expand: bool,
    );
    pub fn QTreeView_SetSortingEnabled(self_: *mut QTreeView, enable: bool);
    pub fn QTreeView_IsSortingEnabled(self_: *const QTreeView) -> bool;
    pub fn QTreeView_SetAnimated(self_: *mut QTreeView, enable: bool);
    pub fn QTreeView_IsAnimated(self_: *const QTreeView) -> bool;
    pub fn QTreeView_SetAllColumnsShowFocus(self_: *mut QTreeView, enable: bool);
    pub fn QTreeView_AllColumnsShowFocus(self_: *const QTreeView) -> bool;
    pub fn QTreeView_SetWordWrap(self_: *mut QTreeView, on: bool);
    pub fn QTreeView_WordWrap(self_: *const QTreeView) -> bool;
    pub fn QTreeView_SetTreePosition(
        self_: *mut QTreeView,
        logicalIndex: ::std::os::raw::c_int,
    );
    pub fn QTreeView_TreePosition(self_: *const QTreeView) -> ::std::os::raw::c_int;
    pub fn QTreeView_KeyboardSearch(self_: *mut QTreeView, search: libqt_string);
    pub fn QTreeView_VisualRect(
        self_: *const QTreeView,
        index: *const QModelIndex,
    ) -> *mut QRect;
    pub fn QTreeView_ScrollTo(
        self_: *mut QTreeView,
        index: *const QModelIndex,
        hint: ::std::os::raw::c_int,
    );
    pub fn QTreeView_IndexAt(
        self_: *const QTreeView,
        p: *const QPoint,
    ) -> *mut QModelIndex;
    pub fn QTreeView_IndexAbove(
        self_: *const QTreeView,
        index: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QTreeView_IndexBelow(
        self_: *const QTreeView,
        index: *const QModelIndex,
    ) -> *mut QModelIndex;
    pub fn QTreeView_DoItemsLayout(self_: *mut QTreeView);
    pub fn QTreeView_Reset(self_: *mut QTreeView);
    pub fn QTreeView_DataChanged(
        self_: *mut QTreeView,
        topLeft: *const QModelIndex,
        bottomRight: *const QModelIndex,
        roles: libqt_list,
    );
    pub fn QTreeView_SelectAll(self_: *mut QTreeView);
    pub fn QTreeView_Expanded(self_: *mut QTreeView, index: *const QModelIndex);
    pub fn QTreeView_Collapsed(self_: *mut QTreeView, index: *const QModelIndex);
    pub fn QTreeView_HideColumn(self_: *mut QTreeView, column: ::std::os::raw::c_int);
    pub fn QTreeView_ShowColumn(self_: *mut QTreeView, column: ::std::os::raw::c_int);
    pub fn QTreeView_Expand(self_: *mut QTreeView, index: *const QModelIndex);
    pub fn QTreeView_Collapse(self_: *mut QTreeView, index: *const QModelIndex);
    pub fn QTreeView_ResizeColumnToContents(
        self_: *mut QTreeView,
        column: ::std::os::raw::c_int,
    );
    pub fn QTreeView_SortByColumn(
        self_: *mut QTreeView,
        column: ::std::os::raw::c_int,
        order: ::std::os::raw::c_int,
    );
    pub fn QTreeView_ExpandAll(self_: *mut QTreeView);
    pub fn QTreeView_ExpandRecursively(self_: *mut QTreeView, index: *const QModelIndex);
    pub fn QTreeView_CollapseAll(self_: *mut QTreeView);
    pub fn QTreeView_ExpandToDepth(self_: *mut QTreeView, depth: ::std::os::raw::c_int);
    pub fn QTreeView_VerticalScrollbarValueChanged(
        self_: *mut QTreeView,
        value: ::std::os::raw::c_int,
    );
    pub fn QTreeView_ScrollContentsBy(
        self_: *mut QTreeView,
        dx: ::std::os::raw::c_int,
        dy: ::std::os::raw::c_int,
    );
    pub fn QTreeView_RowsInserted(
        self_: *mut QTreeView,
        parent: *const QModelIndex,
        start: ::std::os::raw::c_int,
        end: ::std::os::raw::c_int,
    );
    pub fn QTreeView_RowsAboutToBeRemoved(
        self_: *mut QTreeView,
        parent: *const QModelIndex,
        start: ::std::os::raw::c_int,
        end: ::std::os::raw::c_int,
    );
    pub fn QTreeView_MoveCursor(
        self_: *mut QTreeView,
        cursorAction: ::std::os::raw::c_int,
        modifiers: ::std::os::raw::c_int,
    ) -> *mut QModelIndex;
    pub fn QTreeView_HorizontalOffset(self_: *const QTreeView) -> ::std::os::raw::c_int;
    pub fn QTreeView_VerticalOffset(self_: *const QTreeView) -> ::std::os::raw::c_int;
    pub fn QTreeView_SetSelection(
        self_: *mut QTreeView,
        rect: *const QRect,
        command: ::std::os::raw::c_int,
    );
    pub fn QTreeView_VisualRegionForSelection(
        self_: *const QTreeView,
        selection: *const QItemSelection,
    ) -> *mut QRegion;
    pub fn QTreeView_SelectedIndexes(self_: *const QTreeView) -> libqt_list;
    pub fn QTreeView_ChangeEvent(self_: *mut QTreeView, event: *mut QEvent);
    pub fn QTreeView_TimerEvent(self_: *mut QTreeView, event: *mut QTimerEvent);
    pub fn QTreeView_PaintEvent(self_: *mut QTreeView, event: *mut QPaintEvent);
    pub fn QTreeView_DrawRow(
        self_: *const QTreeView,
        painter: *mut QPainter,
        options: *const QStyleOptionViewItem,
        index: *const QModelIndex,
    );
    pub fn QTreeView_DrawBranches(
        self_: *const QTreeView,
        painter: *mut QPainter,
        rect: *const QRect,
        index: *const QModelIndex,
    );
    pub fn QTreeView_MousePressEvent(self_: *mut QTreeView, event: *mut QMouseEvent);
    pub fn QTreeView_MouseReleaseEvent(self_: *mut QTreeView, event: *mut QMouseEvent);
    pub fn QTreeView_MouseDoubleClickEvent(
        self_: *mut QTreeView,
        event: *mut QMouseEvent,
    );
    pub fn QTreeView_MouseMoveEvent(self_: *mut QTreeView, event: *mut QMouseEvent);
    pub fn QTreeView_KeyPressEvent(self_: *mut QTreeView, event: *mut QKeyEvent);
    pub fn QTreeView_DragMoveEvent(self_: *mut QTreeView, event: *mut QDragMoveEvent);
    pub fn QTreeView_ViewportEvent(self_: *mut QTreeView, event: *mut QEvent) -> bool;
    pub fn QTreeView_UpdateGeometries(self_: *mut QTreeView);
    pub fn QTreeView_ViewportSizeHint(self_: *const QTreeView) -> *mut QSize;
    pub fn QTreeView_SizeHintForColumn(
        self_: *const QTreeView,
        column: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_HorizontalScrollbarAction(
        self_: *mut QTreeView,
        action: ::std::os::raw::c_int,
    );
    pub fn QTreeView_IsIndexHidden(
        self_: *const QTreeView,
        index: *const QModelIndex,
    ) -> bool;
    pub fn QTreeView_SelectionChanged(
        self_: *mut QTreeView,
        selected: *const QItemSelection,
        deselected: *const QItemSelection,
    );
    pub fn QTreeView_CurrentChanged(
        self_: *mut QTreeView,
        current: *const QModelIndex,
        previous: *const QModelIndex,
    );
    pub fn QTreeView_ExpandRecursively2(
        self_: *mut QTreeView,
        index: *const QModelIndex,
        depth: ::std::os::raw::c_int,
    );
    pub fn QTreeView_SuperMetaObject(self_: *const QTreeView) -> *mut QMetaObject;
    pub fn QTreeView_SuperMetacast(
        self_: *mut QTreeView,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QTreeView_SuperMetacall(
        self_: *mut QTreeView,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_SuperSetModel(
        self_: *mut QTreeView,
        model: *mut QAbstractItemModel,
    );
    pub fn QTreeView_SuperSetRootIndex(self_: *mut QTreeView, index: *const QModelIndex);
    pub fn QTreeView_SuperSetSelectionModel(
        self_: *mut QTreeView,
        selectionModel: *mut QItemSelectionModel,
    );
    pub fn QTreeView_SuperKeyboardSearch(self_: *mut QTreeView, search: libqt_string);
    pub fn QTreeView_SuperVisualRect(
        self_: *const QTreeView,
        index: *const QModelIndex,
    ) -> *mut QRect;
    pub fn QTreeView_SuperScrollTo(
        self_: *mut QTreeView,
        index: *const QModelIndex,
        hint: ::std::os::raw::c_int,
    );
    pub fn QTreeView_SuperIndexAt(
        self_: *const QTreeView,
        p: *const QPoint,
    ) -> *mut QModelIndex;
    pub fn QTreeView_SuperDoItemsLayout(self_: *mut QTreeView);
    pub fn QTreeView_SuperReset(self_: *mut QTreeView);
    pub fn QTreeView_SuperDataChanged(
        self_: *mut QTreeView,
        topLeft: *const QModelIndex,
        bottomRight: *const QModelIndex,
        roles: libqt_list,
    );
    pub fn QTreeView_SuperSelectAll(self_: *mut QTreeView);
    pub fn QTreeView_SuperVerticalScrollbarValueChanged(
        self_: *mut QTreeView,
        value: ::std::os::raw::c_int,
    );
    pub fn QTreeView_SuperScrollContentsBy(
        self_: *mut QTreeView,
        dx: ::std::os::raw::c_int,
        dy: ::std::os::raw::c_int,
    );
    pub fn QTreeView_SuperRowsInserted(
        self_: *mut QTreeView,
        parent: *const QModelIndex,
        start: ::std::os::raw::c_int,
        end: ::std::os::raw::c_int,
    );
    pub fn QTreeView_SuperRowsAboutToBeRemoved(
        self_: *mut QTreeView,
        parent: *const QModelIndex,
        start: ::std::os::raw::c_int,
        end: ::std::os::raw::c_int,
    );
    pub fn QTreeView_SuperMoveCursor(
        self_: *mut QTreeView,
        cursorAction: ::std::os::raw::c_int,
        modifiers: ::std::os::raw::c_int,
    ) -> *mut QModelIndex;
    pub fn QTreeView_SuperHorizontalOffset(
        self_: *const QTreeView,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_SuperVerticalOffset(
        self_: *const QTreeView,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_SuperSetSelection(
        self_: *mut QTreeView,
        rect: *const QRect,
        command: ::std::os::raw::c_int,
    );
    pub fn QTreeView_SuperVisualRegionForSelection(
        self_: *const QTreeView,
        selection: *const QItemSelection,
    ) -> *mut QRegion;
    pub fn QTreeView_SuperSelectedIndexes(self_: *const QTreeView) -> libqt_list;
    pub fn QTreeView_SuperChangeEvent(self_: *mut QTreeView, event: *mut QEvent);
    pub fn QTreeView_SuperTimerEvent(self_: *mut QTreeView, event: *mut QTimerEvent);
    pub fn QTreeView_SuperPaintEvent(self_: *mut QTreeView, event: *mut QPaintEvent);
    pub fn QTreeView_SuperDrawRow(
        self_: *const QTreeView,
        painter: *mut QPainter,
        options: *const QStyleOptionViewItem,
        index: *const QModelIndex,
    );
    pub fn QTreeView_SuperDrawBranches(
        self_: *const QTreeView,
        painter: *mut QPainter,
        rect: *const QRect,
        index: *const QModelIndex,
    );
    pub fn QTreeView_SuperMousePressEvent(
        self_: *mut QTreeView,
        event: *mut QMouseEvent,
    );
    pub fn QTreeView_SuperMouseReleaseEvent(
        self_: *mut QTreeView,
        event: *mut QMouseEvent,
    );
    pub fn QTreeView_SuperMouseDoubleClickEvent(
        self_: *mut QTreeView,
        event: *mut QMouseEvent,
    );
    pub fn QTreeView_SuperMouseMoveEvent(self_: *mut QTreeView, event: *mut QMouseEvent);
    pub fn QTreeView_SuperKeyPressEvent(self_: *mut QTreeView, event: *mut QKeyEvent);
    pub fn QTreeView_SuperDragMoveEvent(
        self_: *mut QTreeView,
        event: *mut QDragMoveEvent,
    );
    pub fn QTreeView_SuperViewportEvent(
        self_: *mut QTreeView,
        event: *mut QEvent,
    ) -> bool;
    pub fn QTreeView_SuperUpdateGeometries(self_: *mut QTreeView);
    pub fn QTreeView_SuperViewportSizeHint(self_: *const QTreeView) -> *mut QSize;
    pub fn QTreeView_SuperSizeHintForColumn(
        self_: *const QTreeView,
        column: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_SuperHorizontalScrollbarAction(
        self_: *mut QTreeView,
        action: ::std::os::raw::c_int,
    );
    pub fn QTreeView_SuperIsIndexHidden(
        self_: *const QTreeView,
        index: *const QModelIndex,
    ) -> bool;
    pub fn QTreeView_SuperSelectionChanged(
        self_: *mut QTreeView,
        selected: *const QItemSelection,
        deselected: *const QItemSelection,
    );
    pub fn QTreeView_SuperCurrentChanged(
        self_: *mut QTreeView,
        current: *const QModelIndex,
        previous: *const QModelIndex,
    );
    pub fn QTreeView_SizeHintForRow(
        self_: *const QTreeView,
        row: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_SuperSizeHintForRow(
        self_: *const QTreeView,
        row: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_ItemDelegateForIndex(
        self_: *const QTreeView,
        index: *const QModelIndex,
    ) -> *mut QAbstractItemDelegate;
    pub fn QTreeView_SuperItemDelegateForIndex(
        self_: *const QTreeView,
        index: *const QModelIndex,
    ) -> *mut QAbstractItemDelegate;
    pub fn QTreeView_InputMethodQuery(
        self_: *const QTreeView,
        query: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QTreeView_SuperInputMethodQuery(
        self_: *const QTreeView,
        query: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QTreeView_UpdateEditorData(self_: *mut QTreeView);
    pub fn QTreeView_SuperUpdateEditorData(self_: *mut QTreeView);
    pub fn QTreeView_UpdateEditorGeometries(self_: *mut QTreeView);
    pub fn QTreeView_SuperUpdateEditorGeometries(self_: *mut QTreeView);
    pub fn QTreeView_VerticalScrollbarAction(
        self_: *mut QTreeView,
        action: ::std::os::raw::c_int,
    );
    pub fn QTreeView_SuperVerticalScrollbarAction(
        self_: *mut QTreeView,
        action: ::std::os::raw::c_int,
    );
    pub fn QTreeView_HorizontalScrollbarValueChanged(
        self_: *mut QTreeView,
        value: ::std::os::raw::c_int,
    );
    pub fn QTreeView_SuperHorizontalScrollbarValueChanged(
        self_: *mut QTreeView,
        value: ::std::os::raw::c_int,
    );
    pub fn QTreeView_CloseEditor(
        self_: *mut QTreeView,
        editor: *mut QWidget,
        hint: ::std::os::raw::c_int,
    );
    pub fn QTreeView_SuperCloseEditor(
        self_: *mut QTreeView,
        editor: *mut QWidget,
        hint: ::std::os::raw::c_int,
    );
    pub fn QTreeView_CommitData(self_: *mut QTreeView, editor: *mut QWidget);
    pub fn QTreeView_SuperCommitData(self_: *mut QTreeView, editor: *mut QWidget);
    pub fn QTreeView_EditorDestroyed(self_: *mut QTreeView, editor: *mut QObject);
    pub fn QTreeView_SuperEditorDestroyed(self_: *mut QTreeView, editor: *mut QObject);
    pub fn QTreeView_Edit2(
        self_: *mut QTreeView,
        index: *const QModelIndex,
        trigger: ::std::os::raw::c_int,
        event: *mut QEvent,
    ) -> bool;
    pub fn QTreeView_SuperEdit2(
        self_: *mut QTreeView,
        index: *const QModelIndex,
        trigger: ::std::os::raw::c_int,
        event: *mut QEvent,
    ) -> bool;
    pub fn QTreeView_SelectionCommand(
        self_: *const QTreeView,
        index: *const QModelIndex,
        event: *const QEvent,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_SuperSelectionCommand(
        self_: *const QTreeView,
        index: *const QModelIndex,
        event: *const QEvent,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_StartDrag(
        self_: *mut QTreeView,
        supportedActions: ::std::os::raw::c_int,
    );
    pub fn QTreeView_SuperStartDrag(
        self_: *mut QTreeView,
        supportedActions: ::std::os::raw::c_int,
    );
    pub fn QTreeView_InitViewItemOption(
        self_: *const QTreeView,
        option: *mut QStyleOptionViewItem,
    );
    pub fn QTreeView_SuperInitViewItemOption(
        self_: *const QTreeView,
        option: *mut QStyleOptionViewItem,
    );
    pub fn QTreeView_FocusNextPrevChild(self_: *mut QTreeView, next: bool) -> bool;
    pub fn QTreeView_SuperFocusNextPrevChild(self_: *mut QTreeView, next: bool) -> bool;
    pub fn QTreeView_Event(self_: *mut QTreeView, event: *mut QEvent) -> bool;
    pub fn QTreeView_SuperEvent(self_: *mut QTreeView, event: *mut QEvent) -> bool;
    pub fn QTreeView_DragEnterEvent(self_: *mut QTreeView, event: *mut QDragEnterEvent);
    pub fn QTreeView_SuperDragEnterEvent(
        self_: *mut QTreeView,
        event: *mut QDragEnterEvent,
    );
    pub fn QTreeView_DragLeaveEvent(self_: *mut QTreeView, event: *mut QDragLeaveEvent);
    pub fn QTreeView_SuperDragLeaveEvent(
        self_: *mut QTreeView,
        event: *mut QDragLeaveEvent,
    );
    pub fn QTreeView_DropEvent(self_: *mut QTreeView, event: *mut QDropEvent);
    pub fn QTreeView_SuperDropEvent(self_: *mut QTreeView, event: *mut QDropEvent);
    pub fn QTreeView_FocusInEvent(self_: *mut QTreeView, event: *mut QFocusEvent);
    pub fn QTreeView_SuperFocusInEvent(self_: *mut QTreeView, event: *mut QFocusEvent);
    pub fn QTreeView_FocusOutEvent(self_: *mut QTreeView, event: *mut QFocusEvent);
    pub fn QTreeView_SuperFocusOutEvent(self_: *mut QTreeView, event: *mut QFocusEvent);
    pub fn QTreeView_ResizeEvent(self_: *mut QTreeView, event: *mut QResizeEvent);
    pub fn QTreeView_SuperResizeEvent(self_: *mut QTreeView, event: *mut QResizeEvent);
    pub fn QTreeView_InputMethodEvent(
        self_: *mut QTreeView,
        event: *mut QInputMethodEvent,
    );
    pub fn QTreeView_SuperInputMethodEvent(
        self_: *mut QTreeView,
        event: *mut QInputMethodEvent,
    );
    pub fn QTreeView_EventFilter(
        self_: *mut QTreeView,
        object: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QTreeView_SuperEventFilter(
        self_: *mut QTreeView,
        object: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QTreeView_MinimumSizeHint(self_: *const QTreeView) -> *mut QSize;
    pub fn QTreeView_SuperMinimumSizeHint(self_: *const QTreeView) -> *mut QSize;
    pub fn QTreeView_SizeHint(self_: *const QTreeView) -> *mut QSize;
    pub fn QTreeView_SuperSizeHint(self_: *const QTreeView) -> *mut QSize;
    pub fn QTreeView_SetupViewport(self_: *mut QTreeView, viewport: *mut QWidget);
    pub fn QTreeView_SuperSetupViewport(self_: *mut QTreeView, viewport: *mut QWidget);
    pub fn QTreeView_WheelEvent(self_: *mut QTreeView, param1: *mut QWheelEvent);
    pub fn QTreeView_SuperWheelEvent(self_: *mut QTreeView, param1: *mut QWheelEvent);
    pub fn QTreeView_ContextMenuEvent(
        self_: *mut QTreeView,
        param1: *mut QContextMenuEvent,
    );
    pub fn QTreeView_SuperContextMenuEvent(
        self_: *mut QTreeView,
        param1: *mut QContextMenuEvent,
    );
    pub fn QTreeView_InitStyleOption(
        self_: *const QTreeView,
        option: *mut QStyleOptionFrame,
    );
    pub fn QTreeView_SuperInitStyleOption(
        self_: *const QTreeView,
        option: *mut QStyleOptionFrame,
    );
    pub fn QTreeView_DevType(self_: *const QTreeView) -> ::std::os::raw::c_int;
    pub fn QTreeView_SuperDevType(self_: *const QTreeView) -> ::std::os::raw::c_int;
    pub fn QTreeView_SetVisible(self_: *mut QTreeView, visible: bool);
    pub fn QTreeView_SuperSetVisible(self_: *mut QTreeView, visible: bool);
    pub fn QTreeView_HeightForWidth(
        self_: *const QTreeView,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_SuperHeightForWidth(
        self_: *const QTreeView,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_HasHeightForWidth(self_: *const QTreeView) -> bool;
    pub fn QTreeView_SuperHasHeightForWidth(self_: *const QTreeView) -> bool;
    pub fn QTreeView_PaintEngine(self_: *const QTreeView) -> *mut QPaintEngine;
    pub fn QTreeView_SuperPaintEngine(self_: *const QTreeView) -> *mut QPaintEngine;
    pub fn QTreeView_KeyReleaseEvent(self_: *mut QTreeView, event: *mut QKeyEvent);
    pub fn QTreeView_SuperKeyReleaseEvent(self_: *mut QTreeView, event: *mut QKeyEvent);
    pub fn QTreeView_EnterEvent(self_: *mut QTreeView, event: *mut QEnterEvent);
    pub fn QTreeView_SuperEnterEvent(self_: *mut QTreeView, event: *mut QEnterEvent);
    pub fn QTreeView_LeaveEvent(self_: *mut QTreeView, event: *mut QEvent);
    pub fn QTreeView_SuperLeaveEvent(self_: *mut QTreeView, event: *mut QEvent);
    pub fn QTreeView_MoveEvent(self_: *mut QTreeView, event: *mut QMoveEvent);
    pub fn QTreeView_SuperMoveEvent(self_: *mut QTreeView, event: *mut QMoveEvent);
    pub fn QTreeView_CloseEvent(self_: *mut QTreeView, event: *mut QCloseEvent);
    pub fn QTreeView_SuperCloseEvent(self_: *mut QTreeView, event: *mut QCloseEvent);
    pub fn QTreeView_TabletEvent(self_: *mut QTreeView, event: *mut QTabletEvent);
    pub fn QTreeView_SuperTabletEvent(self_: *mut QTreeView, event: *mut QTabletEvent);
    pub fn QTreeView_ActionEvent(self_: *mut QTreeView, event: *mut QActionEvent);
    pub fn QTreeView_SuperActionEvent(self_: *mut QTreeView, event: *mut QActionEvent);
    pub fn QTreeView_ShowEvent(self_: *mut QTreeView, event: *mut QShowEvent);
    pub fn QTreeView_SuperShowEvent(self_: *mut QTreeView, event: *mut QShowEvent);
    pub fn QTreeView_HideEvent(self_: *mut QTreeView, event: *mut QHideEvent);
    pub fn QTreeView_SuperHideEvent(self_: *mut QTreeView, event: *mut QHideEvent);
    pub fn QTreeView_NativeEvent(
        self_: *mut QTreeView,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QTreeView_SuperNativeEvent(
        self_: *mut QTreeView,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QTreeView_Metric(
        self_: *const QTreeView,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_SuperMetric(
        self_: *const QTreeView,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_InitPainter(self_: *const QTreeView, painter: *mut QPainter);
    pub fn QTreeView_SuperInitPainter(self_: *const QTreeView, painter: *mut QPainter);
    pub fn QTreeView_Redirected(
        self_: *const QTreeView,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QTreeView_SuperRedirected(
        self_: *const QTreeView,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QTreeView_SharedPainter(self_: *const QTreeView) -> *mut QPainter;
    pub fn QTreeView_SuperSharedPainter(self_: *const QTreeView) -> *mut QPainter;
    pub fn QTreeView_ChildEvent(self_: *mut QTreeView, event: *mut QChildEvent);
    pub fn QTreeView_SuperChildEvent(self_: *mut QTreeView, event: *mut QChildEvent);
    pub fn QTreeView_CustomEvent(self_: *mut QTreeView, event: *mut QEvent);
    pub fn QTreeView_SuperCustomEvent(self_: *mut QTreeView, event: *mut QEvent);
    pub fn QTreeView_ConnectNotify(self_: *mut QTreeView, signal: *const QMetaMethod);
    pub fn QTreeView_SuperConnectNotify(
        self_: *mut QTreeView,
        signal: *const QMetaMethod,
    );
    pub fn QTreeView_DisconnectNotify(self_: *mut QTreeView, signal: *const QMetaMethod);
    pub fn QTreeView_SuperDisconnectNotify(
        self_: *mut QTreeView,
        signal: *const QMetaMethod,
    );
    pub fn QTreeView_ColumnResized(
        self_: *mut QTreeView,
        column: ::std::os::raw::c_int,
        oldSize: ::std::os::raw::c_int,
        newSize: ::std::os::raw::c_int,
    );
    pub fn QTreeView_ColumnCountChanged(
        self_: *mut QTreeView,
        oldCount: ::std::os::raw::c_int,
        newCount: ::std::os::raw::c_int,
    );
    pub fn QTreeView_ColumnMoved(self_: *mut QTreeView);
    pub fn QTreeView_Reexpand(self_: *mut QTreeView);
    pub fn QTreeView_RowsRemoved(
        self_: *mut QTreeView,
        parent: *const QModelIndex,
        first: ::std::os::raw::c_int,
        last: ::std::os::raw::c_int,
    );
    pub fn QTreeView_DrawTree(
        self_: *const QTreeView,
        painter: *mut QPainter,
        region: *const QRegion,
    );
    pub fn QTreeView_IndexRowSizeHint(
        self_: *const QTreeView,
        index: *const QModelIndex,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_RowHeight(
        self_: *const QTreeView,
        index: *const QModelIndex,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_State(self_: *const QTreeView) -> ::std::os::raw::c_int;
    pub fn QTreeView_SetState(self_: *mut QTreeView, state: ::std::os::raw::c_int);
    pub fn QTreeView_ScheduleDelayedItemsLayout(self_: *mut QTreeView);
    pub fn QTreeView_ExecuteDelayedItemsLayout(self_: *mut QTreeView);
    pub fn QTreeView_SetDirtyRegion(self_: *mut QTreeView, region: *const QRegion);
    pub fn QTreeView_ScrollDirtyRegion(
        self_: *mut QTreeView,
        dx: ::std::os::raw::c_int,
        dy: ::std::os::raw::c_int,
    );
    pub fn QTreeView_DirtyRegionOffset(self_: *const QTreeView) -> *mut QPoint;
    pub fn QTreeView_StartAutoScroll(self_: *mut QTreeView);
    pub fn QTreeView_StopAutoScroll(self_: *mut QTreeView);
    pub fn QTreeView_DoAutoScroll(self_: *mut QTreeView);
    pub fn QTreeView_DropIndicatorPosition(
        self_: *const QTreeView,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_SetViewportMargins(
        self_: *mut QTreeView,
        left: ::std::os::raw::c_int,
        top: ::std::os::raw::c_int,
        right: ::std::os::raw::c_int,
        bottom: ::std::os::raw::c_int,
    );
    pub fn QTreeView_ViewportMargins(self_: *const QTreeView) -> *mut QMargins;
    pub fn QTreeView_DrawFrame(self_: *mut QTreeView, param1: *mut QPainter);
    pub fn QTreeView_UpdateMicroFocus(self_: *mut QTreeView);
    pub fn QTreeView_Create(self_: *mut QTreeView);
    pub fn QTreeView_Destroy(self_: *mut QTreeView);
    pub fn QTreeView_FocusNextChild(self_: *mut QTreeView) -> bool;
    pub fn QTreeView_FocusPreviousChild(self_: *mut QTreeView) -> bool;
    pub fn QTreeView_Sender(self_: *const QTreeView) -> *mut QObject;
    pub fn QTreeView_SenderSignalIndex(self_: *const QTreeView) -> ::std::os::raw::c_int;
    pub fn QTreeView_Receivers(
        self_: *const QTreeView,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QTreeView_IsSignalConnected(
        self_: *const QTreeView,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QTreeView_GetDecodedMetricF(
        self_: *const QTreeView,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QTreeView_Delete(self_: *mut QTreeView);
    pub fn QAbstractScrollArea_New(parent: *mut QWidget) -> *mut QAbstractScrollArea;
    pub fn QAbstractScrollArea_New2() -> *mut QAbstractScrollArea;
    pub fn QAbstractScrollArea_MetaObject(
        self_: *const QAbstractScrollArea,
    ) -> *mut QMetaObject;
    pub fn QAbstractScrollArea_Metacast(
        self_: *mut QAbstractScrollArea,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QAbstractScrollArea_Metacall(
        self_: *mut QAbstractScrollArea,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractScrollArea_VerticalScrollBarPolicy(
        self_: *const QAbstractScrollArea,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractScrollArea_SetVerticalScrollBarPolicy(
        self_: *mut QAbstractScrollArea,
        verticalScrollBarPolicy: ::std::os::raw::c_int,
    );
    pub fn QAbstractScrollArea_VerticalScrollBar(
        self_: *const QAbstractScrollArea,
    ) -> *mut QScrollBar;
    pub fn QAbstractScrollArea_SetVerticalScrollBar(
        self_: *mut QAbstractScrollArea,
        scrollbar: *mut QScrollBar,
    );
    pub fn QAbstractScrollArea_HorizontalScrollBarPolicy(
        self_: *const QAbstractScrollArea,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractScrollArea_SetHorizontalScrollBarPolicy(
        self_: *mut QAbstractScrollArea,
        horizontalScrollBarPolicy: ::std::os::raw::c_int,
    );
    pub fn QAbstractScrollArea_HorizontalScrollBar(
        self_: *const QAbstractScrollArea,
    ) -> *mut QScrollBar;
    pub fn QAbstractScrollArea_SetHorizontalScrollBar(
        self_: *mut QAbstractScrollArea,
        scrollbar: *mut QScrollBar,
    );
    pub fn QAbstractScrollArea_CornerWidget(
        self_: *const QAbstractScrollArea,
    ) -> *mut QWidget;
    pub fn QAbstractScrollArea_SetCornerWidget(
        self_: *mut QAbstractScrollArea,
        widget: *mut QWidget,
    );
    pub fn QAbstractScrollArea_AddScrollBarWidget(
        self_: *mut QAbstractScrollArea,
        widget: *mut QWidget,
        alignment: ::std::os::raw::c_int,
    );
    pub fn QAbstractScrollArea_ScrollBarWidgets(
        self_: *mut QAbstractScrollArea,
        alignment: ::std::os::raw::c_int,
    ) -> libqt_list;
    pub fn QAbstractScrollArea_Viewport(
        self_: *const QAbstractScrollArea,
    ) -> *mut QWidget;
    pub fn QAbstractScrollArea_SetViewport(
        self_: *mut QAbstractScrollArea,
        widget: *mut QWidget,
    );
    pub fn QAbstractScrollArea_MaximumViewportSize(
        self_: *const QAbstractScrollArea,
    ) -> *mut QSize;
    pub fn QAbstractScrollArea_MinimumSizeHint(
        self_: *const QAbstractScrollArea,
    ) -> *mut QSize;
    pub fn QAbstractScrollArea_SizeHint(self_: *const QAbstractScrollArea) -> *mut QSize;
    pub fn QAbstractScrollArea_SetupViewport(
        self_: *mut QAbstractScrollArea,
        viewport: *mut QWidget,
    );
    pub fn QAbstractScrollArea_SizeAdjustPolicy(
        self_: *const QAbstractScrollArea,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractScrollArea_SetSizeAdjustPolicy(
        self_: *mut QAbstractScrollArea,
        policy: ::std::os::raw::c_int,
    );
    pub fn QAbstractScrollArea_EventFilter(
        self_: *mut QAbstractScrollArea,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn QAbstractScrollArea_Event(
        self_: *mut QAbstractScrollArea,
        param1: *mut QEvent,
    ) -> bool;
    pub fn QAbstractScrollArea_ViewportEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QEvent,
    ) -> bool;
    pub fn QAbstractScrollArea_ResizeEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QResizeEvent,
    );
    pub fn QAbstractScrollArea_PaintEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QPaintEvent,
    );
    pub fn QAbstractScrollArea_MousePressEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QMouseEvent,
    );
    pub fn QAbstractScrollArea_MouseReleaseEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QMouseEvent,
    );
    pub fn QAbstractScrollArea_MouseDoubleClickEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QMouseEvent,
    );
    pub fn QAbstractScrollArea_MouseMoveEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QMouseEvent,
    );
    pub fn QAbstractScrollArea_WheelEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QWheelEvent,
    );
    pub fn QAbstractScrollArea_ContextMenuEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QContextMenuEvent,
    );
    pub fn QAbstractScrollArea_DragEnterEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QDragEnterEvent,
    );
    pub fn QAbstractScrollArea_DragMoveEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QDragMoveEvent,
    );
    pub fn QAbstractScrollArea_DragLeaveEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QDragLeaveEvent,
    );
    pub fn QAbstractScrollArea_DropEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QDropEvent,
    );
    pub fn QAbstractScrollArea_KeyPressEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QKeyEvent,
    );
    pub fn QAbstractScrollArea_ScrollContentsBy(
        self_: *mut QAbstractScrollArea,
        dx: ::std::os::raw::c_int,
        dy: ::std::os::raw::c_int,
    );
    pub fn QAbstractScrollArea_ViewportSizeHint(
        self_: *const QAbstractScrollArea,
    ) -> *mut QSize;
    pub fn QAbstractScrollArea_SuperMetaObject(
        self_: *const QAbstractScrollArea,
    ) -> *mut QMetaObject;
    pub fn QAbstractScrollArea_SuperMetacast(
        self_: *mut QAbstractScrollArea,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QAbstractScrollArea_SuperMetacall(
        self_: *mut QAbstractScrollArea,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractScrollArea_SuperMinimumSizeHint(
        self_: *const QAbstractScrollArea,
    ) -> *mut QSize;
    pub fn QAbstractScrollArea_SuperSizeHint(
        self_: *const QAbstractScrollArea,
    ) -> *mut QSize;
    pub fn QAbstractScrollArea_SuperSetupViewport(
        self_: *mut QAbstractScrollArea,
        viewport: *mut QWidget,
    );
    pub fn QAbstractScrollArea_SuperEventFilter(
        self_: *mut QAbstractScrollArea,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn QAbstractScrollArea_SuperEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QEvent,
    ) -> bool;
    pub fn QAbstractScrollArea_SuperViewportEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QEvent,
    ) -> bool;
    pub fn QAbstractScrollArea_SuperResizeEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QResizeEvent,
    );
    pub fn QAbstractScrollArea_SuperPaintEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QPaintEvent,
    );
    pub fn QAbstractScrollArea_SuperMousePressEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QMouseEvent,
    );
    pub fn QAbstractScrollArea_SuperMouseReleaseEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QMouseEvent,
    );
    pub fn QAbstractScrollArea_SuperMouseDoubleClickEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QMouseEvent,
    );
    pub fn QAbstractScrollArea_SuperMouseMoveEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QMouseEvent,
    );
    pub fn QAbstractScrollArea_SuperWheelEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QWheelEvent,
    );
    pub fn QAbstractScrollArea_SuperContextMenuEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QContextMenuEvent,
    );
    pub fn QAbstractScrollArea_SuperDragEnterEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QDragEnterEvent,
    );
    pub fn QAbstractScrollArea_SuperDragMoveEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QDragMoveEvent,
    );
    pub fn QAbstractScrollArea_SuperDragLeaveEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QDragLeaveEvent,
    );
    pub fn QAbstractScrollArea_SuperDropEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QDropEvent,
    );
    pub fn QAbstractScrollArea_SuperKeyPressEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QKeyEvent,
    );
    pub fn QAbstractScrollArea_SuperScrollContentsBy(
        self_: *mut QAbstractScrollArea,
        dx: ::std::os::raw::c_int,
        dy: ::std::os::raw::c_int,
    );
    pub fn QAbstractScrollArea_SuperViewportSizeHint(
        self_: *const QAbstractScrollArea,
    ) -> *mut QSize;
    pub fn QAbstractScrollArea_ChangeEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QEvent,
    );
    pub fn QAbstractScrollArea_SuperChangeEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QEvent,
    );
    pub fn QAbstractScrollArea_InitStyleOption(
        self_: *const QAbstractScrollArea,
        option: *mut QStyleOptionFrame,
    );
    pub fn QAbstractScrollArea_SuperInitStyleOption(
        self_: *const QAbstractScrollArea,
        option: *mut QStyleOptionFrame,
    );
    pub fn QAbstractScrollArea_DevType(
        self_: *const QAbstractScrollArea,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractScrollArea_SuperDevType(
        self_: *const QAbstractScrollArea,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractScrollArea_SetVisible(
        self_: *mut QAbstractScrollArea,
        visible: bool,
    );
    pub fn QAbstractScrollArea_SuperSetVisible(
        self_: *mut QAbstractScrollArea,
        visible: bool,
    );
    pub fn QAbstractScrollArea_HeightForWidth(
        self_: *const QAbstractScrollArea,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractScrollArea_SuperHeightForWidth(
        self_: *const QAbstractScrollArea,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractScrollArea_HasHeightForWidth(
        self_: *const QAbstractScrollArea,
    ) -> bool;
    pub fn QAbstractScrollArea_SuperHasHeightForWidth(
        self_: *const QAbstractScrollArea,
    ) -> bool;
    pub fn QAbstractScrollArea_PaintEngine(
        self_: *const QAbstractScrollArea,
    ) -> *mut QPaintEngine;
    pub fn QAbstractScrollArea_SuperPaintEngine(
        self_: *const QAbstractScrollArea,
    ) -> *mut QPaintEngine;
    pub fn QAbstractScrollArea_KeyReleaseEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QKeyEvent,
    );
    pub fn QAbstractScrollArea_SuperKeyReleaseEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QKeyEvent,
    );
    pub fn QAbstractScrollArea_FocusInEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QFocusEvent,
    );
    pub fn QAbstractScrollArea_SuperFocusInEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QFocusEvent,
    );
    pub fn QAbstractScrollArea_FocusOutEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QFocusEvent,
    );
    pub fn QAbstractScrollArea_SuperFocusOutEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QFocusEvent,
    );
    pub fn QAbstractScrollArea_EnterEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QEnterEvent,
    );
    pub fn QAbstractScrollArea_SuperEnterEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QEnterEvent,
    );
    pub fn QAbstractScrollArea_LeaveEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QEvent,
    );
    pub fn QAbstractScrollArea_SuperLeaveEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QEvent,
    );
    pub fn QAbstractScrollArea_MoveEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QMoveEvent,
    );
    pub fn QAbstractScrollArea_SuperMoveEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QMoveEvent,
    );
    pub fn QAbstractScrollArea_CloseEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QCloseEvent,
    );
    pub fn QAbstractScrollArea_SuperCloseEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QCloseEvent,
    );
    pub fn QAbstractScrollArea_TabletEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QTabletEvent,
    );
    pub fn QAbstractScrollArea_SuperTabletEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QTabletEvent,
    );
    pub fn QAbstractScrollArea_ActionEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QActionEvent,
    );
    pub fn QAbstractScrollArea_SuperActionEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QActionEvent,
    );
    pub fn QAbstractScrollArea_ShowEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QShowEvent,
    );
    pub fn QAbstractScrollArea_SuperShowEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QShowEvent,
    );
    pub fn QAbstractScrollArea_HideEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QHideEvent,
    );
    pub fn QAbstractScrollArea_SuperHideEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QHideEvent,
    );
    pub fn QAbstractScrollArea_NativeEvent(
        self_: *mut QAbstractScrollArea,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QAbstractScrollArea_SuperNativeEvent(
        self_: *mut QAbstractScrollArea,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QAbstractScrollArea_Metric(
        self_: *const QAbstractScrollArea,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractScrollArea_SuperMetric(
        self_: *const QAbstractScrollArea,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractScrollArea_InitPainter(
        self_: *const QAbstractScrollArea,
        painter: *mut QPainter,
    );
    pub fn QAbstractScrollArea_SuperInitPainter(
        self_: *const QAbstractScrollArea,
        painter: *mut QPainter,
    );
    pub fn QAbstractScrollArea_Redirected(
        self_: *const QAbstractScrollArea,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QAbstractScrollArea_SuperRedirected(
        self_: *const QAbstractScrollArea,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QAbstractScrollArea_SharedPainter(
        self_: *const QAbstractScrollArea,
    ) -> *mut QPainter;
    pub fn QAbstractScrollArea_SuperSharedPainter(
        self_: *const QAbstractScrollArea,
    ) -> *mut QPainter;
    pub fn QAbstractScrollArea_InputMethodEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QInputMethodEvent,
    );
    pub fn QAbstractScrollArea_SuperInputMethodEvent(
        self_: *mut QAbstractScrollArea,
        param1: *mut QInputMethodEvent,
    );
    pub fn QAbstractScrollArea_InputMethodQuery(
        self_: *const QAbstractScrollArea,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QAbstractScrollArea_SuperInputMethodQuery(
        self_: *const QAbstractScrollArea,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QAbstractScrollArea_FocusNextPrevChild(
        self_: *mut QAbstractScrollArea,
        next: bool,
    ) -> bool;
    pub fn QAbstractScrollArea_SuperFocusNextPrevChild(
        self_: *mut QAbstractScrollArea,
        next: bool,
    ) -> bool;
    pub fn QAbstractScrollArea_TimerEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QTimerEvent,
    );
    pub fn QAbstractScrollArea_SuperTimerEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QTimerEvent,
    );
    pub fn QAbstractScrollArea_ChildEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QChildEvent,
    );
    pub fn QAbstractScrollArea_SuperChildEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QChildEvent,
    );
    pub fn QAbstractScrollArea_CustomEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QEvent,
    );
    pub fn QAbstractScrollArea_SuperCustomEvent(
        self_: *mut QAbstractScrollArea,
        event: *mut QEvent,
    );
    pub fn QAbstractScrollArea_ConnectNotify(
        self_: *mut QAbstractScrollArea,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractScrollArea_SuperConnectNotify(
        self_: *mut QAbstractScrollArea,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractScrollArea_DisconnectNotify(
        self_: *mut QAbstractScrollArea,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractScrollArea_SuperDisconnectNotify(
        self_: *mut QAbstractScrollArea,
        signal: *const QMetaMethod,
    );
    pub fn QAbstractScrollArea_SetViewportMargins(
        self_: *mut QAbstractScrollArea,
        left: ::std::os::raw::c_int,
        top: ::std::os::raw::c_int,
        right: ::std::os::raw::c_int,
        bottom: ::std::os::raw::c_int,
    );
    pub fn QAbstractScrollArea_SetViewportMargins2(
        self_: *mut QAbstractScrollArea,
        margins: *const QMargins,
    );
    pub fn QAbstractScrollArea_ViewportMargins(
        self_: *const QAbstractScrollArea,
    ) -> *mut QMargins;
    pub fn QAbstractScrollArea_DrawFrame(
        self_: *mut QAbstractScrollArea,
        param1: *mut QPainter,
    );
    pub fn QAbstractScrollArea_UpdateMicroFocus(self_: *mut QAbstractScrollArea);
    pub fn QAbstractScrollArea_Create(self_: *mut QAbstractScrollArea);
    pub fn QAbstractScrollArea_Destroy(self_: *mut QAbstractScrollArea);
    pub fn QAbstractScrollArea_FocusNextChild(self_: *mut QAbstractScrollArea) -> bool;
    pub fn QAbstractScrollArea_FocusPreviousChild(
        self_: *mut QAbstractScrollArea,
    ) -> bool;
    pub fn QAbstractScrollArea_Sender(self_: *const QAbstractScrollArea) -> *mut QObject;
    pub fn QAbstractScrollArea_SenderSignalIndex(
        self_: *const QAbstractScrollArea,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractScrollArea_Receivers(
        self_: *const QAbstractScrollArea,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QAbstractScrollArea_IsSignalConnected(
        self_: *const QAbstractScrollArea,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QAbstractScrollArea_GetDecodedMetricF(
        self_: *const QAbstractScrollArea,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QAbstractScrollArea_Delete(self_: *mut QAbstractScrollArea);
    pub fn QHeaderView_New(orientation: ::std::os::raw::c_int) -> *mut QHeaderView;
    pub fn QHeaderView_New2(
        orientation: ::std::os::raw::c_int,
        parent: *mut QWidget,
    ) -> *mut QHeaderView;
    pub fn QHeaderView_MetaObject(self_: *const QHeaderView) -> *mut QMetaObject;
    pub fn QHeaderView_Metacast(
        self_: *mut QHeaderView,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QHeaderView_Metacall(
        self_: *mut QHeaderView,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SetModel(self_: *mut QHeaderView, model: *mut QAbstractItemModel);
    pub fn QHeaderView_Orientation(self_: *const QHeaderView) -> ::std::os::raw::c_int;
    pub fn QHeaderView_Offset(self_: *const QHeaderView) -> ::std::os::raw::c_int;
    pub fn QHeaderView_Length(self_: *const QHeaderView) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SizeHint(self_: *const QHeaderView) -> *mut QSize;
    pub fn QHeaderView_SetVisible(self_: *mut QHeaderView, v: bool);
    pub fn QHeaderView_SectionSizeHint(
        self_: *const QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_VisualIndexAt(
        self_: *const QHeaderView,
        position: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_LogicalIndexAt(
        self_: *const QHeaderView,
        position: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_LogicalIndexAt2(
        self_: *const QHeaderView,
        x: ::std::os::raw::c_int,
        y: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_LogicalIndexAt3(
        self_: *const QHeaderView,
        pos: *const QPoint,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SectionSize(
        self_: *const QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SectionPosition(
        self_: *const QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SectionViewportPosition(
        self_: *const QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_MoveSection(
        self_: *mut QHeaderView,
        from: ::std::os::raw::c_int,
        to: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SwapSections(
        self_: *mut QHeaderView,
        first: ::std::os::raw::c_int,
        second: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_ResizeSection(
        self_: *mut QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
        size: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_ResizeSections(
        self_: *mut QHeaderView,
        mode: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_IsSectionHidden(
        self_: *const QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QHeaderView_SetSectionHidden(
        self_: *mut QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
        hide: bool,
    );
    pub fn QHeaderView_HiddenSectionCount(
        self_: *const QHeaderView,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_HideSection(
        self_: *mut QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_ShowSection(
        self_: *mut QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_Count(self_: *const QHeaderView) -> ::std::os::raw::c_int;
    pub fn QHeaderView_VisualIndex(
        self_: *const QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_LogicalIndex(
        self_: *const QHeaderView,
        visualIndex: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SetSectionsMovable(self_: *mut QHeaderView, movable: bool);
    pub fn QHeaderView_SectionsMovable(self_: *const QHeaderView) -> bool;
    pub fn QHeaderView_SetFirstSectionMovable(self_: *mut QHeaderView, movable: bool);
    pub fn QHeaderView_IsFirstSectionMovable(self_: *const QHeaderView) -> bool;
    pub fn QHeaderView_SetSectionsClickable(self_: *mut QHeaderView, clickable: bool);
    pub fn QHeaderView_SectionsClickable(self_: *const QHeaderView) -> bool;
    pub fn QHeaderView_SetHighlightSections(self_: *mut QHeaderView, highlight: bool);
    pub fn QHeaderView_HighlightSections(self_: *const QHeaderView) -> bool;
    pub fn QHeaderView_SectionResizeMode(
        self_: *const QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SetSectionResizeMode(
        self_: *mut QHeaderView,
        mode: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SetSectionResizeMode2(
        self_: *mut QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
        mode: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SetResizeContentsPrecision(
        self_: *mut QHeaderView,
        precision: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_ResizeContentsPrecision(
        self_: *const QHeaderView,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_StretchSectionCount(
        self_: *const QHeaderView,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SetSortIndicatorShown(self_: *mut QHeaderView, show: bool);
    pub fn QHeaderView_IsSortIndicatorShown(self_: *const QHeaderView) -> bool;
    pub fn QHeaderView_SetSortIndicator(
        self_: *mut QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
        order: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SortIndicatorSection(
        self_: *const QHeaderView,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SortIndicatorOrder(
        self_: *const QHeaderView,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SetSortIndicatorClearable(
        self_: *mut QHeaderView,
        clearable: bool,
    );
    pub fn QHeaderView_IsSortIndicatorClearable(self_: *const QHeaderView) -> bool;
    pub fn QHeaderView_StretchLastSection(self_: *const QHeaderView) -> bool;
    pub fn QHeaderView_SetStretchLastSection(self_: *mut QHeaderView, stretch: bool);
    pub fn QHeaderView_CascadingSectionResizes(self_: *const QHeaderView) -> bool;
    pub fn QHeaderView_SetCascadingSectionResizes(self_: *mut QHeaderView, enable: bool);
    pub fn QHeaderView_DefaultSectionSize(
        self_: *const QHeaderView,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SetDefaultSectionSize(
        self_: *mut QHeaderView,
        size: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_ResetDefaultSectionSize(self_: *mut QHeaderView);
    pub fn QHeaderView_MinimumSectionSize(
        self_: *const QHeaderView,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SetMinimumSectionSize(
        self_: *mut QHeaderView,
        size: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_MaximumSectionSize(
        self_: *const QHeaderView,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SetMaximumSectionSize(
        self_: *mut QHeaderView,
        size: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_DefaultAlignment(
        self_: *const QHeaderView,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SetDefaultAlignment(
        self_: *mut QHeaderView,
        alignment: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_DoItemsLayout(self_: *mut QHeaderView);
    pub fn QHeaderView_SectionsMoved(self_: *const QHeaderView) -> bool;
    pub fn QHeaderView_SectionsHidden(self_: *const QHeaderView) -> bool;
    pub fn QHeaderView_SaveState(self_: *const QHeaderView) -> libqt_string;
    pub fn QHeaderView_RestoreState(
        self_: *mut QHeaderView,
        state: libqt_string,
    ) -> bool;
    pub fn QHeaderView_Reset(self_: *mut QHeaderView);
    pub fn QHeaderView_SetOffset(self_: *mut QHeaderView, offset: ::std::os::raw::c_int);
    pub fn QHeaderView_SetOffsetToSectionPosition(
        self_: *mut QHeaderView,
        visualIndex: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SetOffsetToLastSection(self_: *mut QHeaderView);
    pub fn QHeaderView_HeaderDataChanged(
        self_: *mut QHeaderView,
        orientation: ::std::os::raw::c_int,
        logicalFirst: ::std::os::raw::c_int,
        logicalLast: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SectionMoved(
        self_: *mut QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
        oldVisualIndex: ::std::os::raw::c_int,
        newVisualIndex: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SectionResized(
        self_: *mut QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
        oldSize: ::std::os::raw::c_int,
        newSize: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SectionPressed(
        self_: *mut QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SectionClicked(
        self_: *mut QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SectionEntered(
        self_: *mut QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SectionDoubleClicked(
        self_: *mut QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SectionCountChanged(
        self_: *mut QHeaderView,
        oldCount: ::std::os::raw::c_int,
        newCount: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SectionHandleDoubleClicked(
        self_: *mut QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_GeometriesChanged(self_: *mut QHeaderView);
    pub fn QHeaderView_SortIndicatorChanged(
        self_: *mut QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
        order: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SortIndicatorClearableChanged(
        self_: *mut QHeaderView,
        clearable: bool,
    );
    pub fn QHeaderView_CurrentChanged(
        self_: *mut QHeaderView,
        current: *const QModelIndex,
        old: *const QModelIndex,
    );
    pub fn QHeaderView_Event(self_: *mut QHeaderView, e: *mut QEvent) -> bool;
    pub fn QHeaderView_PaintEvent(self_: *mut QHeaderView, e: *mut QPaintEvent);
    pub fn QHeaderView_MousePressEvent(self_: *mut QHeaderView, e: *mut QMouseEvent);
    pub fn QHeaderView_MouseMoveEvent(self_: *mut QHeaderView, e: *mut QMouseEvent);
    pub fn QHeaderView_MouseReleaseEvent(self_: *mut QHeaderView, e: *mut QMouseEvent);
    pub fn QHeaderView_MouseDoubleClickEvent(
        self_: *mut QHeaderView,
        e: *mut QMouseEvent,
    );
    pub fn QHeaderView_ViewportEvent(self_: *mut QHeaderView, e: *mut QEvent) -> bool;
    pub fn QHeaderView_PaintSection(
        self_: *const QHeaderView,
        painter: *mut QPainter,
        rect: *const QRect,
        logicalIndex: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SectionSizeFromContents(
        self_: *const QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
    ) -> *mut QSize;
    pub fn QHeaderView_HorizontalOffset(
        self_: *const QHeaderView,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_VerticalOffset(
        self_: *const QHeaderView,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_UpdateGeometries(self_: *mut QHeaderView);
    pub fn QHeaderView_ScrollContentsBy(
        self_: *mut QHeaderView,
        dx: ::std::os::raw::c_int,
        dy: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_DataChanged(
        self_: *mut QHeaderView,
        topLeft: *const QModelIndex,
        bottomRight: *const QModelIndex,
        roles: libqt_list,
    );
    pub fn QHeaderView_RowsInserted(
        self_: *mut QHeaderView,
        parent: *const QModelIndex,
        start: ::std::os::raw::c_int,
        end: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_VisualRect(
        self_: *const QHeaderView,
        index: *const QModelIndex,
    ) -> *mut QRect;
    pub fn QHeaderView_ScrollTo(
        self_: *mut QHeaderView,
        index: *const QModelIndex,
        hint: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_IndexAt(
        self_: *const QHeaderView,
        p: *const QPoint,
    ) -> *mut QModelIndex;
    pub fn QHeaderView_IsIndexHidden(
        self_: *const QHeaderView,
        index: *const QModelIndex,
    ) -> bool;
    pub fn QHeaderView_MoveCursor(
        self_: *mut QHeaderView,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
    ) -> *mut QModelIndex;
    pub fn QHeaderView_SetSelection(
        self_: *mut QHeaderView,
        rect: *const QRect,
        flags: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_VisualRegionForSelection(
        self_: *const QHeaderView,
        selection: *const QItemSelection,
    ) -> *mut QRegion;
    pub fn QHeaderView_InitStyleOptionForIndex(
        self_: *const QHeaderView,
        option: *mut QStyleOptionHeader,
        logicalIndex: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_InitStyleOption(
        self_: *const QHeaderView,
        option: *mut QStyleOptionHeader,
    );
    pub fn QHeaderView_SuperMetaObject(self_: *const QHeaderView) -> *mut QMetaObject;
    pub fn QHeaderView_SuperMetacast(
        self_: *mut QHeaderView,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QHeaderView_SuperMetacall(
        self_: *mut QHeaderView,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SuperSetModel(
        self_: *mut QHeaderView,
        model: *mut QAbstractItemModel,
    );
    pub fn QHeaderView_SuperSizeHint(self_: *const QHeaderView) -> *mut QSize;
    pub fn QHeaderView_SuperSetVisible(self_: *mut QHeaderView, v: bool);
    pub fn QHeaderView_SuperDoItemsLayout(self_: *mut QHeaderView);
    pub fn QHeaderView_SuperReset(self_: *mut QHeaderView);
    pub fn QHeaderView_SuperCurrentChanged(
        self_: *mut QHeaderView,
        current: *const QModelIndex,
        old: *const QModelIndex,
    );
    pub fn QHeaderView_SuperEvent(self_: *mut QHeaderView, e: *mut QEvent) -> bool;
    pub fn QHeaderView_SuperPaintEvent(self_: *mut QHeaderView, e: *mut QPaintEvent);
    pub fn QHeaderView_SuperMousePressEvent(
        self_: *mut QHeaderView,
        e: *mut QMouseEvent,
    );
    pub fn QHeaderView_SuperMouseMoveEvent(self_: *mut QHeaderView, e: *mut QMouseEvent);
    pub fn QHeaderView_SuperMouseReleaseEvent(
        self_: *mut QHeaderView,
        e: *mut QMouseEvent,
    );
    pub fn QHeaderView_SuperMouseDoubleClickEvent(
        self_: *mut QHeaderView,
        e: *mut QMouseEvent,
    );
    pub fn QHeaderView_SuperViewportEvent(
        self_: *mut QHeaderView,
        e: *mut QEvent,
    ) -> bool;
    pub fn QHeaderView_SuperPaintSection(
        self_: *const QHeaderView,
        painter: *mut QPainter,
        rect: *const QRect,
        logicalIndex: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SuperSectionSizeFromContents(
        self_: *const QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
    ) -> *mut QSize;
    pub fn QHeaderView_SuperHorizontalOffset(
        self_: *const QHeaderView,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SuperVerticalOffset(
        self_: *const QHeaderView,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SuperUpdateGeometries(self_: *mut QHeaderView);
    pub fn QHeaderView_SuperScrollContentsBy(
        self_: *mut QHeaderView,
        dx: ::std::os::raw::c_int,
        dy: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SuperDataChanged(
        self_: *mut QHeaderView,
        topLeft: *const QModelIndex,
        bottomRight: *const QModelIndex,
        roles: libqt_list,
    );
    pub fn QHeaderView_SuperRowsInserted(
        self_: *mut QHeaderView,
        parent: *const QModelIndex,
        start: ::std::os::raw::c_int,
        end: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SuperVisualRect(
        self_: *const QHeaderView,
        index: *const QModelIndex,
    ) -> *mut QRect;
    pub fn QHeaderView_SuperScrollTo(
        self_: *mut QHeaderView,
        index: *const QModelIndex,
        hint: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SuperIndexAt(
        self_: *const QHeaderView,
        p: *const QPoint,
    ) -> *mut QModelIndex;
    pub fn QHeaderView_SuperIsIndexHidden(
        self_: *const QHeaderView,
        index: *const QModelIndex,
    ) -> bool;
    pub fn QHeaderView_SuperMoveCursor(
        self_: *mut QHeaderView,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
    ) -> *mut QModelIndex;
    pub fn QHeaderView_SuperSetSelection(
        self_: *mut QHeaderView,
        rect: *const QRect,
        flags: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SuperVisualRegionForSelection(
        self_: *const QHeaderView,
        selection: *const QItemSelection,
    ) -> *mut QRegion;
    pub fn QHeaderView_SuperInitStyleOptionForIndex(
        self_: *const QHeaderView,
        option: *mut QStyleOptionHeader,
        logicalIndex: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SuperInitStyleOption(
        self_: *const QHeaderView,
        option: *mut QStyleOptionHeader,
    );
    pub fn QHeaderView_SetSelectionModel(
        self_: *mut QHeaderView,
        selectionModel: *mut QItemSelectionModel,
    );
    pub fn QHeaderView_SuperSetSelectionModel(
        self_: *mut QHeaderView,
        selectionModel: *mut QItemSelectionModel,
    );
    pub fn QHeaderView_KeyboardSearch(self_: *mut QHeaderView, search: libqt_string);
    pub fn QHeaderView_SuperKeyboardSearch(
        self_: *mut QHeaderView,
        search: libqt_string,
    );
    pub fn QHeaderView_SizeHintForRow(
        self_: *const QHeaderView,
        row: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SuperSizeHintForRow(
        self_: *const QHeaderView,
        row: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SizeHintForColumn(
        self_: *const QHeaderView,
        column: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SuperSizeHintForColumn(
        self_: *const QHeaderView,
        column: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_ItemDelegateForIndex(
        self_: *const QHeaderView,
        index: *const QModelIndex,
    ) -> *mut QAbstractItemDelegate;
    pub fn QHeaderView_SuperItemDelegateForIndex(
        self_: *const QHeaderView,
        index: *const QModelIndex,
    ) -> *mut QAbstractItemDelegate;
    pub fn QHeaderView_InputMethodQuery(
        self_: *const QHeaderView,
        query: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QHeaderView_SuperInputMethodQuery(
        self_: *const QHeaderView,
        query: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QHeaderView_SetRootIndex(self_: *mut QHeaderView, index: *const QModelIndex);
    pub fn QHeaderView_SuperSetRootIndex(
        self_: *mut QHeaderView,
        index: *const QModelIndex,
    );
    pub fn QHeaderView_SelectAll(self_: *mut QHeaderView);
    pub fn QHeaderView_SuperSelectAll(self_: *mut QHeaderView);
    pub fn QHeaderView_RowsAboutToBeRemoved(
        self_: *mut QHeaderView,
        parent: *const QModelIndex,
        start: ::std::os::raw::c_int,
        end: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SuperRowsAboutToBeRemoved(
        self_: *mut QHeaderView,
        parent: *const QModelIndex,
        start: ::std::os::raw::c_int,
        end: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SelectionChanged(
        self_: *mut QHeaderView,
        selected: *const QItemSelection,
        deselected: *const QItemSelection,
    );
    pub fn QHeaderView_SuperSelectionChanged(
        self_: *mut QHeaderView,
        selected: *const QItemSelection,
        deselected: *const QItemSelection,
    );
    pub fn QHeaderView_UpdateEditorData(self_: *mut QHeaderView);
    pub fn QHeaderView_SuperUpdateEditorData(self_: *mut QHeaderView);
    pub fn QHeaderView_UpdateEditorGeometries(self_: *mut QHeaderView);
    pub fn QHeaderView_SuperUpdateEditorGeometries(self_: *mut QHeaderView);
    pub fn QHeaderView_VerticalScrollbarAction(
        self_: *mut QHeaderView,
        action: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SuperVerticalScrollbarAction(
        self_: *mut QHeaderView,
        action: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_HorizontalScrollbarAction(
        self_: *mut QHeaderView,
        action: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SuperHorizontalScrollbarAction(
        self_: *mut QHeaderView,
        action: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_VerticalScrollbarValueChanged(
        self_: *mut QHeaderView,
        value: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SuperVerticalScrollbarValueChanged(
        self_: *mut QHeaderView,
        value: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_HorizontalScrollbarValueChanged(
        self_: *mut QHeaderView,
        value: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SuperHorizontalScrollbarValueChanged(
        self_: *mut QHeaderView,
        value: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_CloseEditor(
        self_: *mut QHeaderView,
        editor: *mut QWidget,
        hint: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SuperCloseEditor(
        self_: *mut QHeaderView,
        editor: *mut QWidget,
        hint: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_CommitData(self_: *mut QHeaderView, editor: *mut QWidget);
    pub fn QHeaderView_SuperCommitData(self_: *mut QHeaderView, editor: *mut QWidget);
    pub fn QHeaderView_EditorDestroyed(self_: *mut QHeaderView, editor: *mut QObject);
    pub fn QHeaderView_SuperEditorDestroyed(
        self_: *mut QHeaderView,
        editor: *mut QObject,
    );
    pub fn QHeaderView_SelectedIndexes(self_: *const QHeaderView) -> libqt_list;
    pub fn QHeaderView_SuperSelectedIndexes(self_: *const QHeaderView) -> libqt_list;
    pub fn QHeaderView_Edit2(
        self_: *mut QHeaderView,
        index: *const QModelIndex,
        trigger: ::std::os::raw::c_int,
        event: *mut QEvent,
    ) -> bool;
    pub fn QHeaderView_SuperEdit2(
        self_: *mut QHeaderView,
        index: *const QModelIndex,
        trigger: ::std::os::raw::c_int,
        event: *mut QEvent,
    ) -> bool;
    pub fn QHeaderView_SelectionCommand(
        self_: *const QHeaderView,
        index: *const QModelIndex,
        event: *const QEvent,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SuperSelectionCommand(
        self_: *const QHeaderView,
        index: *const QModelIndex,
        event: *const QEvent,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_StartDrag(
        self_: *mut QHeaderView,
        supportedActions: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SuperStartDrag(
        self_: *mut QHeaderView,
        supportedActions: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_InitViewItemOption(
        self_: *const QHeaderView,
        option: *mut QStyleOptionViewItem,
    );
    pub fn QHeaderView_SuperInitViewItemOption(
        self_: *const QHeaderView,
        option: *mut QStyleOptionViewItem,
    );
    pub fn QHeaderView_FocusNextPrevChild(self_: *mut QHeaderView, next: bool) -> bool;
    pub fn QHeaderView_SuperFocusNextPrevChild(
        self_: *mut QHeaderView,
        next: bool,
    ) -> bool;
    pub fn QHeaderView_DragEnterEvent(
        self_: *mut QHeaderView,
        event: *mut QDragEnterEvent,
    );
    pub fn QHeaderView_SuperDragEnterEvent(
        self_: *mut QHeaderView,
        event: *mut QDragEnterEvent,
    );
    pub fn QHeaderView_DragMoveEvent(
        self_: *mut QHeaderView,
        event: *mut QDragMoveEvent,
    );
    pub fn QHeaderView_SuperDragMoveEvent(
        self_: *mut QHeaderView,
        event: *mut QDragMoveEvent,
    );
    pub fn QHeaderView_DragLeaveEvent(
        self_: *mut QHeaderView,
        event: *mut QDragLeaveEvent,
    );
    pub fn QHeaderView_SuperDragLeaveEvent(
        self_: *mut QHeaderView,
        event: *mut QDragLeaveEvent,
    );
    pub fn QHeaderView_DropEvent(self_: *mut QHeaderView, event: *mut QDropEvent);
    pub fn QHeaderView_SuperDropEvent(self_: *mut QHeaderView, event: *mut QDropEvent);
    pub fn QHeaderView_FocusInEvent(self_: *mut QHeaderView, event: *mut QFocusEvent);
    pub fn QHeaderView_SuperFocusInEvent(
        self_: *mut QHeaderView,
        event: *mut QFocusEvent,
    );
    pub fn QHeaderView_FocusOutEvent(self_: *mut QHeaderView, event: *mut QFocusEvent);
    pub fn QHeaderView_SuperFocusOutEvent(
        self_: *mut QHeaderView,
        event: *mut QFocusEvent,
    );
    pub fn QHeaderView_KeyPressEvent(self_: *mut QHeaderView, event: *mut QKeyEvent);
    pub fn QHeaderView_SuperKeyPressEvent(
        self_: *mut QHeaderView,
        event: *mut QKeyEvent,
    );
    pub fn QHeaderView_ResizeEvent(self_: *mut QHeaderView, event: *mut QResizeEvent);
    pub fn QHeaderView_SuperResizeEvent(
        self_: *mut QHeaderView,
        event: *mut QResizeEvent,
    );
    pub fn QHeaderView_TimerEvent(self_: *mut QHeaderView, event: *mut QTimerEvent);
    pub fn QHeaderView_SuperTimerEvent(self_: *mut QHeaderView, event: *mut QTimerEvent);
    pub fn QHeaderView_InputMethodEvent(
        self_: *mut QHeaderView,
        event: *mut QInputMethodEvent,
    );
    pub fn QHeaderView_SuperInputMethodEvent(
        self_: *mut QHeaderView,
        event: *mut QInputMethodEvent,
    );
    pub fn QHeaderView_EventFilter(
        self_: *mut QHeaderView,
        object: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QHeaderView_SuperEventFilter(
        self_: *mut QHeaderView,
        object: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QHeaderView_ViewportSizeHint(self_: *const QHeaderView) -> *mut QSize;
    pub fn QHeaderView_SuperViewportSizeHint(self_: *const QHeaderView) -> *mut QSize;
    pub fn QHeaderView_MinimumSizeHint(self_: *const QHeaderView) -> *mut QSize;
    pub fn QHeaderView_SuperMinimumSizeHint(self_: *const QHeaderView) -> *mut QSize;
    pub fn QHeaderView_SetupViewport(self_: *mut QHeaderView, viewport: *mut QWidget);
    pub fn QHeaderView_SuperSetupViewport(
        self_: *mut QHeaderView,
        viewport: *mut QWidget,
    );
    pub fn QHeaderView_WheelEvent(self_: *mut QHeaderView, param1: *mut QWheelEvent);
    pub fn QHeaderView_SuperWheelEvent(
        self_: *mut QHeaderView,
        param1: *mut QWheelEvent,
    );
    pub fn QHeaderView_ContextMenuEvent(
        self_: *mut QHeaderView,
        param1: *mut QContextMenuEvent,
    );
    pub fn QHeaderView_SuperContextMenuEvent(
        self_: *mut QHeaderView,
        param1: *mut QContextMenuEvent,
    );
    pub fn QHeaderView_ChangeEvent(self_: *mut QHeaderView, param1: *mut QEvent);
    pub fn QHeaderView_SuperChangeEvent(self_: *mut QHeaderView, param1: *mut QEvent);
    pub fn QHeaderView_DevType(self_: *const QHeaderView) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SuperDevType(self_: *const QHeaderView) -> ::std::os::raw::c_int;
    pub fn QHeaderView_HeightForWidth(
        self_: *const QHeaderView,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SuperHeightForWidth(
        self_: *const QHeaderView,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_HasHeightForWidth(self_: *const QHeaderView) -> bool;
    pub fn QHeaderView_SuperHasHeightForWidth(self_: *const QHeaderView) -> bool;
    pub fn QHeaderView_PaintEngine(self_: *const QHeaderView) -> *mut QPaintEngine;
    pub fn QHeaderView_SuperPaintEngine(self_: *const QHeaderView) -> *mut QPaintEngine;
    pub fn QHeaderView_KeyReleaseEvent(self_: *mut QHeaderView, event: *mut QKeyEvent);
    pub fn QHeaderView_SuperKeyReleaseEvent(
        self_: *mut QHeaderView,
        event: *mut QKeyEvent,
    );
    pub fn QHeaderView_EnterEvent(self_: *mut QHeaderView, event: *mut QEnterEvent);
    pub fn QHeaderView_SuperEnterEvent(self_: *mut QHeaderView, event: *mut QEnterEvent);
    pub fn QHeaderView_LeaveEvent(self_: *mut QHeaderView, event: *mut QEvent);
    pub fn QHeaderView_SuperLeaveEvent(self_: *mut QHeaderView, event: *mut QEvent);
    pub fn QHeaderView_MoveEvent(self_: *mut QHeaderView, event: *mut QMoveEvent);
    pub fn QHeaderView_SuperMoveEvent(self_: *mut QHeaderView, event: *mut QMoveEvent);
    pub fn QHeaderView_CloseEvent(self_: *mut QHeaderView, event: *mut QCloseEvent);
    pub fn QHeaderView_SuperCloseEvent(self_: *mut QHeaderView, event: *mut QCloseEvent);
    pub fn QHeaderView_TabletEvent(self_: *mut QHeaderView, event: *mut QTabletEvent);
    pub fn QHeaderView_SuperTabletEvent(
        self_: *mut QHeaderView,
        event: *mut QTabletEvent,
    );
    pub fn QHeaderView_ActionEvent(self_: *mut QHeaderView, event: *mut QActionEvent);
    pub fn QHeaderView_SuperActionEvent(
        self_: *mut QHeaderView,
        event: *mut QActionEvent,
    );
    pub fn QHeaderView_ShowEvent(self_: *mut QHeaderView, event: *mut QShowEvent);
    pub fn QHeaderView_SuperShowEvent(self_: *mut QHeaderView, event: *mut QShowEvent);
    pub fn QHeaderView_HideEvent(self_: *mut QHeaderView, event: *mut QHideEvent);
    pub fn QHeaderView_SuperHideEvent(self_: *mut QHeaderView, event: *mut QHideEvent);
    pub fn QHeaderView_NativeEvent(
        self_: *mut QHeaderView,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QHeaderView_SuperNativeEvent(
        self_: *mut QHeaderView,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QHeaderView_Metric(
        self_: *const QHeaderView,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SuperMetric(
        self_: *const QHeaderView,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_InitPainter(self_: *const QHeaderView, painter: *mut QPainter);
    pub fn QHeaderView_SuperInitPainter(
        self_: *const QHeaderView,
        painter: *mut QPainter,
    );
    pub fn QHeaderView_Redirected(
        self_: *const QHeaderView,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QHeaderView_SuperRedirected(
        self_: *const QHeaderView,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QHeaderView_SharedPainter(self_: *const QHeaderView) -> *mut QPainter;
    pub fn QHeaderView_SuperSharedPainter(self_: *const QHeaderView) -> *mut QPainter;
    pub fn QHeaderView_ChildEvent(self_: *mut QHeaderView, event: *mut QChildEvent);
    pub fn QHeaderView_SuperChildEvent(self_: *mut QHeaderView, event: *mut QChildEvent);
    pub fn QHeaderView_CustomEvent(self_: *mut QHeaderView, event: *mut QEvent);
    pub fn QHeaderView_SuperCustomEvent(self_: *mut QHeaderView, event: *mut QEvent);
    pub fn QHeaderView_ConnectNotify(
        self_: *mut QHeaderView,
        signal: *const QMetaMethod,
    );
    pub fn QHeaderView_SuperConnectNotify(
        self_: *mut QHeaderView,
        signal: *const QMetaMethod,
    );
    pub fn QHeaderView_DisconnectNotify(
        self_: *mut QHeaderView,
        signal: *const QMetaMethod,
    );
    pub fn QHeaderView_SuperDisconnectNotify(
        self_: *mut QHeaderView,
        signal: *const QMetaMethod,
    );
    pub fn QHeaderView_UpdateSection(
        self_: *mut QHeaderView,
        logicalIndex: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_ResizeSections2(self_: *mut QHeaderView);
    pub fn QHeaderView_SectionsInserted(
        self_: *mut QHeaderView,
        parent: *const QModelIndex,
        logicalFirst: ::std::os::raw::c_int,
        logicalLast: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_SectionsAboutToBeRemoved(
        self_: *mut QHeaderView,
        parent: *const QModelIndex,
        logicalFirst: ::std::os::raw::c_int,
        logicalLast: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_Initialize(self_: *mut QHeaderView);
    pub fn QHeaderView_InitializeSections(self_: *mut QHeaderView);
    pub fn QHeaderView_InitializeSections2(
        self_: *mut QHeaderView,
        start: ::std::os::raw::c_int,
        end: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_State(self_: *const QHeaderView) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SetState(self_: *mut QHeaderView, state: ::std::os::raw::c_int);
    pub fn QHeaderView_ScheduleDelayedItemsLayout(self_: *mut QHeaderView);
    pub fn QHeaderView_ExecuteDelayedItemsLayout(self_: *mut QHeaderView);
    pub fn QHeaderView_SetDirtyRegion(self_: *mut QHeaderView, region: *const QRegion);
    pub fn QHeaderView_ScrollDirtyRegion(
        self_: *mut QHeaderView,
        dx: ::std::os::raw::c_int,
        dy: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_DirtyRegionOffset(self_: *const QHeaderView) -> *mut QPoint;
    pub fn QHeaderView_StartAutoScroll(self_: *mut QHeaderView);
    pub fn QHeaderView_StopAutoScroll(self_: *mut QHeaderView);
    pub fn QHeaderView_DoAutoScroll(self_: *mut QHeaderView);
    pub fn QHeaderView_DropIndicatorPosition(
        self_: *const QHeaderView,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_SetViewportMargins(
        self_: *mut QHeaderView,
        left: ::std::os::raw::c_int,
        top: ::std::os::raw::c_int,
        right: ::std::os::raw::c_int,
        bottom: ::std::os::raw::c_int,
    );
    pub fn QHeaderView_ViewportMargins(self_: *const QHeaderView) -> *mut QMargins;
    pub fn QHeaderView_DrawFrame(self_: *mut QHeaderView, param1: *mut QPainter);
    pub fn QHeaderView_UpdateMicroFocus(self_: *mut QHeaderView);
    pub fn QHeaderView_Create(self_: *mut QHeaderView);
    pub fn QHeaderView_Destroy(self_: *mut QHeaderView);
    pub fn QHeaderView_FocusNextChild(self_: *mut QHeaderView) -> bool;
    pub fn QHeaderView_FocusPreviousChild(self_: *mut QHeaderView) -> bool;
    pub fn QHeaderView_Sender(self_: *const QHeaderView) -> *mut QObject;
    pub fn QHeaderView_SenderSignalIndex(
        self_: *const QHeaderView,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_Receivers(
        self_: *const QHeaderView,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QHeaderView_IsSignalConnected(
        self_: *const QHeaderView,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QHeaderView_GetDecodedMetricF(
        self_: *const QHeaderView,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QHeaderView_Delete(self_: *mut QHeaderView);
    pub fn KMainWindow_New(parent: *mut QWidget) -> *mut KMainWindow;
    pub fn KMainWindow_New2() -> *mut KMainWindow;
    pub fn KMainWindow_New3(
        parent: *mut QWidget,
        flags: ::std::os::raw::c_int,
    ) -> *mut KMainWindow;
    pub fn KMainWindow_MetaObject(self_: *const KMainWindow) -> *mut QMetaObject;
    pub fn KMainWindow_Metacast(
        self_: *mut KMainWindow,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KMainWindow_Metacall(
        self_: *mut KMainWindow,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KMainWindow_CanBeRestored(numberOfInstances: ::std::os::raw::c_int) -> bool;
    pub fn KMainWindow_ClassNameOfToplevel(
        instanceNumber: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn KMainWindow_Restore(
        self_: *mut KMainWindow,
        numberOfInstances: ::std::os::raw::c_int,
    ) -> bool;
    pub fn KMainWindow_HasMenuBar(self_: *mut KMainWindow) -> bool;
    pub fn KMainWindow_MemberList() -> libqt_list;
    pub fn KMainWindow_ToolBar(self_: *mut KMainWindow) -> *mut KToolBar;
    pub fn KMainWindow_ToolBars(self_: *const KMainWindow) -> libqt_list;
    pub fn KMainWindow_SetAutoSaveSettings(self_: *mut KMainWindow);
    pub fn KMainWindow_SetAutoSaveSettings2(
        self_: *mut KMainWindow,
        group: *const KConfigGroup,
    );
    pub fn KMainWindow_ResetAutoSaveSettings(self_: *mut KMainWindow);
    pub fn KMainWindow_AutoSaveSettings(self_: *const KMainWindow) -> bool;
    pub fn KMainWindow_AutoSaveGroup(self_: *const KMainWindow) -> libqt_string;
    pub fn KMainWindow_AutoSaveConfigGroup(
        self_: *const KMainWindow,
    ) -> *mut KConfigGroup;
    pub fn KMainWindow_SetStateConfigGroup(
        self_: *mut KMainWindow,
        configGroup: libqt_string,
    );
    pub fn KMainWindow_StateConfigGroup(self_: *const KMainWindow) -> *mut KConfigGroup;
    pub fn KMainWindow_ApplyMainWindowSettings(
        self_: *mut KMainWindow,
        config: *const KConfigGroup,
    );
    pub fn KMainWindow_SaveMainWindowSettings(
        self_: *mut KMainWindow,
        config: *mut KConfigGroup,
    );
    pub fn KMainWindow_DbusName(self_: *const KMainWindow) -> libqt_string;
    pub fn KMainWindow_SetCaption(self_: *mut KMainWindow, caption: libqt_string);
    pub fn KMainWindow_SetCaption2(
        self_: *mut KMainWindow,
        caption: libqt_string,
        modified: bool,
    );
    pub fn KMainWindow_SetPlainCaption(self_: *mut KMainWindow, caption: libqt_string);
    pub fn KMainWindow_AppHelpActivated(self_: *mut KMainWindow);
    pub fn KMainWindow_SetSettingsDirty(self_: *mut KMainWindow);
    pub fn KMainWindow_Event(self_: *mut KMainWindow, event: *mut QEvent) -> bool;
    pub fn KMainWindow_KeyPressEvent(self_: *mut KMainWindow, keyEvent: *mut QKeyEvent);
    pub fn KMainWindow_CloseEvent(self_: *mut KMainWindow, param1: *mut QCloseEvent);
    pub fn KMainWindow_QueryClose(self_: *mut KMainWindow) -> bool;
    pub fn KMainWindow_SaveProperties(
        self_: *mut KMainWindow,
        param1: *mut KConfigGroup,
    );
    pub fn KMainWindow_ReadProperties(
        self_: *mut KMainWindow,
        param1: *const KConfigGroup,
    );
    pub fn KMainWindow_SaveGlobalProperties(
        self_: *mut KMainWindow,
        sessionConfig: *mut KConfig,
    );
    pub fn KMainWindow_ReadGlobalProperties(
        self_: *mut KMainWindow,
        sessionConfig: *mut KConfig,
    );
    pub fn KMainWindow_Restore2(
        self_: *mut KMainWindow,
        numberOfInstances: ::std::os::raw::c_int,
        show: bool,
    ) -> bool;
    pub fn KMainWindow_ToolBar1(
        self_: *mut KMainWindow,
        name: libqt_string,
    ) -> *mut KToolBar;
    pub fn KMainWindow_SetAutoSaveSettings1(
        self_: *mut KMainWindow,
        groupName: libqt_string,
    );
    pub fn KMainWindow_SetAutoSaveSettings22(
        self_: *mut KMainWindow,
        groupName: libqt_string,
        saveWindowSize: bool,
    );
    pub fn KMainWindow_SetAutoSaveSettings23(
        self_: *mut KMainWindow,
        group: *const KConfigGroup,
        saveWindowSize: bool,
    );
    pub fn KMainWindow_SuperMetaObject(self_: *const KMainWindow) -> *mut QMetaObject;
    pub fn KMainWindow_SuperMetacast(
        self_: *mut KMainWindow,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KMainWindow_SuperMetacall(
        self_: *mut KMainWindow,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KMainWindow_SuperApplyMainWindowSettings(
        self_: *mut KMainWindow,
        config: *const KConfigGroup,
    );
    pub fn KMainWindow_SuperSetCaption(self_: *mut KMainWindow, caption: libqt_string);
    pub fn KMainWindow_SuperSetCaption2(
        self_: *mut KMainWindow,
        caption: libqt_string,
        modified: bool,
    );
    pub fn KMainWindow_SuperSetPlainCaption(
        self_: *mut KMainWindow,
        caption: libqt_string,
    );
    pub fn KMainWindow_SuperEvent(self_: *mut KMainWindow, event: *mut QEvent) -> bool;
    pub fn KMainWindow_SuperKeyPressEvent(
        self_: *mut KMainWindow,
        keyEvent: *mut QKeyEvent,
    );
    pub fn KMainWindow_SuperCloseEvent(
        self_: *mut KMainWindow,
        param1: *mut QCloseEvent,
    );
    pub fn KMainWindow_SuperQueryClose(self_: *mut KMainWindow) -> bool;
    pub fn KMainWindow_SuperSaveProperties(
        self_: *mut KMainWindow,
        param1: *mut KConfigGroup,
    );
    pub fn KMainWindow_SuperReadProperties(
        self_: *mut KMainWindow,
        param1: *const KConfigGroup,
    );
    pub fn KMainWindow_SuperSaveGlobalProperties(
        self_: *mut KMainWindow,
        sessionConfig: *mut KConfig,
    );
    pub fn KMainWindow_SuperReadGlobalProperties(
        self_: *mut KMainWindow,
        sessionConfig: *mut KConfig,
    );
    pub fn KMainWindow_CreatePopupMenu(self_: *mut KMainWindow) -> *mut QMenu;
    pub fn KMainWindow_SuperCreatePopupMenu(self_: *mut KMainWindow) -> *mut QMenu;
    pub fn KMainWindow_ContextMenuEvent(
        self_: *mut KMainWindow,
        event: *mut QContextMenuEvent,
    );
    pub fn KMainWindow_SuperContextMenuEvent(
        self_: *mut KMainWindow,
        event: *mut QContextMenuEvent,
    );
    pub fn KMainWindow_DevType(self_: *const KMainWindow) -> ::std::os::raw::c_int;
    pub fn KMainWindow_SuperDevType(self_: *const KMainWindow) -> ::std::os::raw::c_int;
    pub fn KMainWindow_SetVisible(self_: *mut KMainWindow, visible: bool);
    pub fn KMainWindow_SuperSetVisible(self_: *mut KMainWindow, visible: bool);
    pub fn KMainWindow_SizeHint(self_: *const KMainWindow) -> *mut QSize;
    pub fn KMainWindow_SuperSizeHint(self_: *const KMainWindow) -> *mut QSize;
    pub fn KMainWindow_MinimumSizeHint(self_: *const KMainWindow) -> *mut QSize;
    pub fn KMainWindow_SuperMinimumSizeHint(self_: *const KMainWindow) -> *mut QSize;
    pub fn KMainWindow_HeightForWidth(
        self_: *const KMainWindow,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMainWindow_SuperHeightForWidth(
        self_: *const KMainWindow,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMainWindow_HasHeightForWidth(self_: *const KMainWindow) -> bool;
    pub fn KMainWindow_SuperHasHeightForWidth(self_: *const KMainWindow) -> bool;
    pub fn KMainWindow_PaintEngine(self_: *const KMainWindow) -> *mut QPaintEngine;
    pub fn KMainWindow_SuperPaintEngine(self_: *const KMainWindow) -> *mut QPaintEngine;
    pub fn KMainWindow_MousePressEvent(self_: *mut KMainWindow, event: *mut QMouseEvent);
    pub fn KMainWindow_SuperMousePressEvent(
        self_: *mut KMainWindow,
        event: *mut QMouseEvent,
    );
    pub fn KMainWindow_MouseReleaseEvent(
        self_: *mut KMainWindow,
        event: *mut QMouseEvent,
    );
    pub fn KMainWindow_SuperMouseReleaseEvent(
        self_: *mut KMainWindow,
        event: *mut QMouseEvent,
    );
    pub fn KMainWindow_MouseDoubleClickEvent(
        self_: *mut KMainWindow,
        event: *mut QMouseEvent,
    );
    pub fn KMainWindow_SuperMouseDoubleClickEvent(
        self_: *mut KMainWindow,
        event: *mut QMouseEvent,
    );
    pub fn KMainWindow_MouseMoveEvent(self_: *mut KMainWindow, event: *mut QMouseEvent);
    pub fn KMainWindow_SuperMouseMoveEvent(
        self_: *mut KMainWindow,
        event: *mut QMouseEvent,
    );
    pub fn KMainWindow_WheelEvent(self_: *mut KMainWindow, event: *mut QWheelEvent);
    pub fn KMainWindow_SuperWheelEvent(self_: *mut KMainWindow, event: *mut QWheelEvent);
    pub fn KMainWindow_KeyReleaseEvent(self_: *mut KMainWindow, event: *mut QKeyEvent);
    pub fn KMainWindow_SuperKeyReleaseEvent(
        self_: *mut KMainWindow,
        event: *mut QKeyEvent,
    );
    pub fn KMainWindow_FocusInEvent(self_: *mut KMainWindow, event: *mut QFocusEvent);
    pub fn KMainWindow_SuperFocusInEvent(
        self_: *mut KMainWindow,
        event: *mut QFocusEvent,
    );
    pub fn KMainWindow_FocusOutEvent(self_: *mut KMainWindow, event: *mut QFocusEvent);
    pub fn KMainWindow_SuperFocusOutEvent(
        self_: *mut KMainWindow,
        event: *mut QFocusEvent,
    );
    pub fn KMainWindow_EnterEvent(self_: *mut KMainWindow, event: *mut QEnterEvent);
    pub fn KMainWindow_SuperEnterEvent(self_: *mut KMainWindow, event: *mut QEnterEvent);
    pub fn KMainWindow_LeaveEvent(self_: *mut KMainWindow, event: *mut QEvent);
    pub fn KMainWindow_SuperLeaveEvent(self_: *mut KMainWindow, event: *mut QEvent);
    pub fn KMainWindow_PaintEvent(self_: *mut KMainWindow, event: *mut QPaintEvent);
    pub fn KMainWindow_SuperPaintEvent(self_: *mut KMainWindow, event: *mut QPaintEvent);
    pub fn KMainWindow_MoveEvent(self_: *mut KMainWindow, event: *mut QMoveEvent);
    pub fn KMainWindow_SuperMoveEvent(self_: *mut KMainWindow, event: *mut QMoveEvent);
    pub fn KMainWindow_ResizeEvent(self_: *mut KMainWindow, event: *mut QResizeEvent);
    pub fn KMainWindow_SuperResizeEvent(
        self_: *mut KMainWindow,
        event: *mut QResizeEvent,
    );
    pub fn KMainWindow_TabletEvent(self_: *mut KMainWindow, event: *mut QTabletEvent);
    pub fn KMainWindow_SuperTabletEvent(
        self_: *mut KMainWindow,
        event: *mut QTabletEvent,
    );
    pub fn KMainWindow_ActionEvent(self_: *mut KMainWindow, event: *mut QActionEvent);
    pub fn KMainWindow_SuperActionEvent(
        self_: *mut KMainWindow,
        event: *mut QActionEvent,
    );
    pub fn KMainWindow_DragEnterEvent(
        self_: *mut KMainWindow,
        event: *mut QDragEnterEvent,
    );
    pub fn KMainWindow_SuperDragEnterEvent(
        self_: *mut KMainWindow,
        event: *mut QDragEnterEvent,
    );
    pub fn KMainWindow_DragMoveEvent(
        self_: *mut KMainWindow,
        event: *mut QDragMoveEvent,
    );
    pub fn KMainWindow_SuperDragMoveEvent(
        self_: *mut KMainWindow,
        event: *mut QDragMoveEvent,
    );
    pub fn KMainWindow_DragLeaveEvent(
        self_: *mut KMainWindow,
        event: *mut QDragLeaveEvent,
    );
    pub fn KMainWindow_SuperDragLeaveEvent(
        self_: *mut KMainWindow,
        event: *mut QDragLeaveEvent,
    );
    pub fn KMainWindow_DropEvent(self_: *mut KMainWindow, event: *mut QDropEvent);
    pub fn KMainWindow_SuperDropEvent(self_: *mut KMainWindow, event: *mut QDropEvent);
    pub fn KMainWindow_ShowEvent(self_: *mut KMainWindow, event: *mut QShowEvent);
    pub fn KMainWindow_SuperShowEvent(self_: *mut KMainWindow, event: *mut QShowEvent);
    pub fn KMainWindow_HideEvent(self_: *mut KMainWindow, event: *mut QHideEvent);
    pub fn KMainWindow_SuperHideEvent(self_: *mut KMainWindow, event: *mut QHideEvent);
    pub fn KMainWindow_NativeEvent(
        self_: *mut KMainWindow,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn KMainWindow_SuperNativeEvent(
        self_: *mut KMainWindow,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn KMainWindow_ChangeEvent(self_: *mut KMainWindow, param1: *mut QEvent);
    pub fn KMainWindow_SuperChangeEvent(self_: *mut KMainWindow, param1: *mut QEvent);
    pub fn KMainWindow_Metric(
        self_: *const KMainWindow,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMainWindow_SuperMetric(
        self_: *const KMainWindow,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMainWindow_InitPainter(self_: *const KMainWindow, painter: *mut QPainter);
    pub fn KMainWindow_SuperInitPainter(
        self_: *const KMainWindow,
        painter: *mut QPainter,
    );
    pub fn KMainWindow_Redirected(
        self_: *const KMainWindow,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn KMainWindow_SuperRedirected(
        self_: *const KMainWindow,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn KMainWindow_SharedPainter(self_: *const KMainWindow) -> *mut QPainter;
    pub fn KMainWindow_SuperSharedPainter(self_: *const KMainWindow) -> *mut QPainter;
    pub fn KMainWindow_InputMethodEvent(
        self_: *mut KMainWindow,
        param1: *mut QInputMethodEvent,
    );
    pub fn KMainWindow_SuperInputMethodEvent(
        self_: *mut KMainWindow,
        param1: *mut QInputMethodEvent,
    );
    pub fn KMainWindow_InputMethodQuery(
        self_: *const KMainWindow,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn KMainWindow_SuperInputMethodQuery(
        self_: *const KMainWindow,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn KMainWindow_FocusNextPrevChild(self_: *mut KMainWindow, next: bool) -> bool;
    pub fn KMainWindow_SuperFocusNextPrevChild(
        self_: *mut KMainWindow,
        next: bool,
    ) -> bool;
    pub fn KMainWindow_EventFilter(
        self_: *mut KMainWindow,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn KMainWindow_SuperEventFilter(
        self_: *mut KMainWindow,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn KMainWindow_TimerEvent(self_: *mut KMainWindow, event: *mut QTimerEvent);
    pub fn KMainWindow_SuperTimerEvent(self_: *mut KMainWindow, event: *mut QTimerEvent);
    pub fn KMainWindow_ChildEvent(self_: *mut KMainWindow, event: *mut QChildEvent);
    pub fn KMainWindow_SuperChildEvent(self_: *mut KMainWindow, event: *mut QChildEvent);
    pub fn KMainWindow_CustomEvent(self_: *mut KMainWindow, event: *mut QEvent);
    pub fn KMainWindow_SuperCustomEvent(self_: *mut KMainWindow, event: *mut QEvent);
    pub fn KMainWindow_ConnectNotify(
        self_: *mut KMainWindow,
        signal: *const QMetaMethod,
    );
    pub fn KMainWindow_SuperConnectNotify(
        self_: *mut KMainWindow,
        signal: *const QMetaMethod,
    );
    pub fn KMainWindow_DisconnectNotify(
        self_: *mut KMainWindow,
        signal: *const QMetaMethod,
    );
    pub fn KMainWindow_SuperDisconnectNotify(
        self_: *mut KMainWindow,
        signal: *const QMetaMethod,
    );
    pub fn KMainWindow_SavePropertiesInternal(
        self_: *mut KMainWindow,
        param1: *mut KConfig,
        param2: ::std::os::raw::c_int,
    );
    pub fn KMainWindow_ReadPropertiesInternal(
        self_: *mut KMainWindow,
        param1: *mut KConfig,
        param2: ::std::os::raw::c_int,
    ) -> bool;
    pub fn KMainWindow_SettingsDirty(self_: *const KMainWindow) -> bool;
    pub fn KMainWindow_SaveAutoSaveSettings(self_: *mut KMainWindow);
    pub fn KMainWindow_UpdateMicroFocus(self_: *mut KMainWindow);
    pub fn KMainWindow_Create(self_: *mut KMainWindow);
    pub fn KMainWindow_Destroy(self_: *mut KMainWindow);
    pub fn KMainWindow_FocusNextChild(self_: *mut KMainWindow) -> bool;
    pub fn KMainWindow_FocusPreviousChild(self_: *mut KMainWindow) -> bool;
    pub fn KMainWindow_Sender(self_: *const KMainWindow) -> *mut QObject;
    pub fn KMainWindow_SenderSignalIndex(
        self_: *const KMainWindow,
    ) -> ::std::os::raw::c_int;
    pub fn KMainWindow_Receivers(
        self_: *const KMainWindow,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn KMainWindow_IsSignalConnected(
        self_: *const KMainWindow,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn KMainWindow_GetDecodedMetricF(
        self_: *const KMainWindow,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn KMainWindow_Delete(self_: *mut KMainWindow);
    pub fn KXMLGUIFactory_New(builder: *mut KXMLGUIBuilder) -> *mut KXMLGUIFactory;
    pub fn KXMLGUIFactory_New2(
        builder: *mut KXMLGUIBuilder,
        parent: *mut QObject,
    ) -> *mut KXMLGUIFactory;
    pub fn KXMLGUIFactory_MetaObject(self_: *const KXMLGUIFactory) -> *mut QMetaObject;
    pub fn KXMLGUIFactory_Metacast(
        self_: *mut KXMLGUIFactory,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KXMLGUIFactory_Metacall(
        self_: *mut KXMLGUIFactory,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KXMLGUIFactory_ReadConfigFile(filename: libqt_string) -> libqt_string;
    pub fn KXMLGUIFactory_SaveConfigFile(
        doc: *const QDomDocument,
        filename: libqt_string,
    ) -> bool;
    pub fn KXMLGUIFactory_ActionPropertiesElement(
        doc: *mut QDomDocument,
    ) -> *mut QDomElement;
    pub fn KXMLGUIFactory_FindActionByName(
        elem: *mut QDomElement,
        sName: libqt_string,
        create: bool,
    ) -> *mut QDomElement;
    pub fn KXMLGUIFactory_AddClient(
        self_: *mut KXMLGUIFactory,
        client: *mut KXMLGUIClient,
    );
    pub fn KXMLGUIFactory_RemoveClient(
        self_: *mut KXMLGUIFactory,
        client: *mut KXMLGUIClient,
    );
    pub fn KXMLGUIFactory_PlugActionList(
        self_: *mut KXMLGUIFactory,
        client: *mut KXMLGUIClient,
        name: libqt_string,
        actionList: libqt_list,
    );
    pub fn KXMLGUIFactory_UnplugActionList(
        self_: *mut KXMLGUIFactory,
        client: *mut KXMLGUIClient,
        name: libqt_string,
    );
    pub fn KXMLGUIFactory_Clients(self_: *const KXMLGUIFactory) -> libqt_list;
    pub fn KXMLGUIFactory_Container(
        self_: *mut KXMLGUIFactory,
        containerName: libqt_string,
        client: *mut KXMLGUIClient,
    ) -> *mut QWidget;
    pub fn KXMLGUIFactory_Containers(
        self_: *mut KXMLGUIFactory,
        tagName: libqt_string,
    ) -> libqt_list;
    pub fn KXMLGUIFactory_Reset(self_: *mut KXMLGUIFactory);
    pub fn KXMLGUIFactory_ResetContainer(
        self_: *mut KXMLGUIFactory,
        containerName: libqt_string,
    );
    pub fn KXMLGUIFactory_RefreshActionProperties(self_: *mut KXMLGUIFactory);
    pub fn KXMLGUIFactory_ShowConfigureShortcutsDialog(self_: *mut KXMLGUIFactory);
    pub fn KXMLGUIFactory_ChangeShortcutScheme(
        self_: *mut KXMLGUIFactory,
        scheme: libqt_string,
    );
    pub fn KXMLGUIFactory_ClientAdded(
        self_: *mut KXMLGUIFactory,
        client: *mut KXMLGUIClient,
    );
    pub fn KXMLGUIFactory_ClientRemoved(
        self_: *mut KXMLGUIFactory,
        client: *mut KXMLGUIClient,
    );
    pub fn KXMLGUIFactory_MakingChanges(self_: *mut KXMLGUIFactory, param1: bool);
    pub fn KXMLGUIFactory_ShortcutsSaved(self_: *mut KXMLGUIFactory);
    pub fn KXMLGUIFactory_ReadConfigFile2(
        filename: libqt_string,
        componentName: libqt_string,
    ) -> libqt_string;
    pub fn KXMLGUIFactory_SaveConfigFile3(
        doc: *const QDomDocument,
        filename: libqt_string,
        componentName: libqt_string,
    ) -> bool;
    pub fn KXMLGUIFactory_Container3(
        self_: *mut KXMLGUIFactory,
        containerName: libqt_string,
        client: *mut KXMLGUIClient,
        useTagName: bool,
    ) -> *mut QWidget;
    pub fn KXMLGUIFactory_ResetContainer2(
        self_: *mut KXMLGUIFactory,
        containerName: libqt_string,
        useTagName: bool,
    );
    pub fn KXMLGUIFactory_SuperMetaObject(
        self_: *const KXMLGUIFactory,
    ) -> *mut QMetaObject;
    pub fn KXMLGUIFactory_SuperMetacast(
        self_: *mut KXMLGUIFactory,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KXMLGUIFactory_SuperMetacall(
        self_: *mut KXMLGUIFactory,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KXMLGUIFactory_Event(self_: *mut KXMLGUIFactory, event: *mut QEvent) -> bool;
    pub fn KXMLGUIFactory_SuperEvent(
        self_: *mut KXMLGUIFactory,
        event: *mut QEvent,
    ) -> bool;
    pub fn KXMLGUIFactory_EventFilter(
        self_: *mut KXMLGUIFactory,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn KXMLGUIFactory_SuperEventFilter(
        self_: *mut KXMLGUIFactory,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn KXMLGUIFactory_TimerEvent(
        self_: *mut KXMLGUIFactory,
        event: *mut QTimerEvent,
    );
    pub fn KXMLGUIFactory_SuperTimerEvent(
        self_: *mut KXMLGUIFactory,
        event: *mut QTimerEvent,
    );
    pub fn KXMLGUIFactory_ChildEvent(
        self_: *mut KXMLGUIFactory,
        event: *mut QChildEvent,
    );
    pub fn KXMLGUIFactory_SuperChildEvent(
        self_: *mut KXMLGUIFactory,
        event: *mut QChildEvent,
    );
    pub fn KXMLGUIFactory_CustomEvent(self_: *mut KXMLGUIFactory, event: *mut QEvent);
    pub fn KXMLGUIFactory_SuperCustomEvent(
        self_: *mut KXMLGUIFactory,
        event: *mut QEvent,
    );
    pub fn KXMLGUIFactory_ConnectNotify(
        self_: *mut KXMLGUIFactory,
        signal: *const QMetaMethod,
    );
    pub fn KXMLGUIFactory_SuperConnectNotify(
        self_: *mut KXMLGUIFactory,
        signal: *const QMetaMethod,
    );
    pub fn KXMLGUIFactory_DisconnectNotify(
        self_: *mut KXMLGUIFactory,
        signal: *const QMetaMethod,
    );
    pub fn KXMLGUIFactory_SuperDisconnectNotify(
        self_: *mut KXMLGUIFactory,
        signal: *const QMetaMethod,
    );
    pub fn KXMLGUIFactory_Sender(self_: *const KXMLGUIFactory) -> *mut QObject;
    pub fn KXMLGUIFactory_SenderSignalIndex(
        self_: *const KXMLGUIFactory,
    ) -> ::std::os::raw::c_int;
    pub fn KXMLGUIFactory_Receivers(
        self_: *const KXMLGUIFactory,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn KXMLGUIFactory_IsSignalConnected(
        self_: *const KXMLGUIFactory,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn KXMLGUIFactory_Delete(self_: *mut KXMLGUIFactory);
    pub fn KHamburgerMenu_New(parent: *mut QObject) -> *mut KHamburgerMenu;
    pub fn KHamburgerMenu_MetaObject(self_: *const KHamburgerMenu) -> *mut QMetaObject;
    pub fn KHamburgerMenu_Metacast(
        self_: *mut KHamburgerMenu,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KHamburgerMenu_Metacall(
        self_: *mut KHamburgerMenu,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KHamburgerMenu_SetMenuBar(self_: *mut KHamburgerMenu, menuBar: *mut QMenuBar);
    pub fn KHamburgerMenu_MenuBar(self_: *const KHamburgerMenu) -> *mut QMenuBar;
    pub fn KHamburgerMenu_SetMenuBarAdvertised(
        self_: *mut KHamburgerMenu,
        advertise: bool,
    );
    pub fn KHamburgerMenu_MenuBarAdvertised(self_: *const KHamburgerMenu) -> bool;
    pub fn KHamburgerMenu_SetShowMenuBarAction(
        self_: *mut KHamburgerMenu,
        showMenuBarAction: *mut QAction,
    );
    pub fn KHamburgerMenu_AddToMenu(self_: *mut KHamburgerMenu, menu: *mut QMenu);
    pub fn KHamburgerMenu_InsertIntoMenuBefore(
        self_: *mut KHamburgerMenu,
        menu: *mut QMenu,
        before: *mut QAction,
    );
    pub fn KHamburgerMenu_HideActionsOf(
        self_: *mut KHamburgerMenu,
        widget: *mut QWidget,
    );
    pub fn KHamburgerMenu_ShowActionsOf(
        self_: *mut KHamburgerMenu,
        widget: *mut QWidget,
    );
    pub fn KHamburgerMenu_AboutToShowMenu(self_: *mut KHamburgerMenu);
    pub fn KHamburgerMenu_CreateWidget(
        self_: *mut KHamburgerMenu,
        parent: *mut QWidget,
    ) -> *mut QWidget;
    pub fn KHamburgerMenu_SuperMetaObject(
        self_: *const KHamburgerMenu,
    ) -> *mut QMetaObject;
    pub fn KHamburgerMenu_SuperMetacast(
        self_: *mut KHamburgerMenu,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KHamburgerMenu_SuperMetacall(
        self_: *mut KHamburgerMenu,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KHamburgerMenu_SuperCreateWidget(
        self_: *mut KHamburgerMenu,
        parent: *mut QWidget,
    ) -> *mut QWidget;
    pub fn KHamburgerMenu_Event(self_: *mut KHamburgerMenu, param1: *mut QEvent) -> bool;
    pub fn KHamburgerMenu_SuperEvent(
        self_: *mut KHamburgerMenu,
        param1: *mut QEvent,
    ) -> bool;
    pub fn KHamburgerMenu_EventFilter(
        self_: *mut KHamburgerMenu,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn KHamburgerMenu_SuperEventFilter(
        self_: *mut KHamburgerMenu,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn KHamburgerMenu_DeleteWidget(self_: *mut KHamburgerMenu, widget: *mut QWidget);
    pub fn KHamburgerMenu_SuperDeleteWidget(
        self_: *mut KHamburgerMenu,
        widget: *mut QWidget,
    );
    pub fn KHamburgerMenu_TimerEvent(
        self_: *mut KHamburgerMenu,
        event: *mut QTimerEvent,
    );
    pub fn KHamburgerMenu_SuperTimerEvent(
        self_: *mut KHamburgerMenu,
        event: *mut QTimerEvent,
    );
    pub fn KHamburgerMenu_ChildEvent(
        self_: *mut KHamburgerMenu,
        event: *mut QChildEvent,
    );
    pub fn KHamburgerMenu_SuperChildEvent(
        self_: *mut KHamburgerMenu,
        event: *mut QChildEvent,
    );
    pub fn KHamburgerMenu_CustomEvent(self_: *mut KHamburgerMenu, event: *mut QEvent);
    pub fn KHamburgerMenu_SuperCustomEvent(
        self_: *mut KHamburgerMenu,
        event: *mut QEvent,
    );
    pub fn KHamburgerMenu_ConnectNotify(
        self_: *mut KHamburgerMenu,
        signal: *const QMetaMethod,
    );
    pub fn KHamburgerMenu_SuperConnectNotify(
        self_: *mut KHamburgerMenu,
        signal: *const QMetaMethod,
    );
    pub fn KHamburgerMenu_DisconnectNotify(
        self_: *mut KHamburgerMenu,
        signal: *const QMetaMethod,
    );
    pub fn KHamburgerMenu_SuperDisconnectNotify(
        self_: *mut KHamburgerMenu,
        signal: *const QMetaMethod,
    );
    pub fn KHamburgerMenu_CreatedWidgets(self_: *const KHamburgerMenu) -> libqt_list;
    pub fn KHamburgerMenu_Sender(self_: *const KHamburgerMenu) -> *mut QObject;
    pub fn KHamburgerMenu_SenderSignalIndex(
        self_: *const KHamburgerMenu,
    ) -> ::std::os::raw::c_int;
    pub fn KHamburgerMenu_Receivers(
        self_: *const KHamburgerMenu,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn KHamburgerMenu_IsSignalConnected(
        self_: *const KHamburgerMenu,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn KHamburgerMenu_Delete(self_: *mut KHamburgerMenu);
    pub fn KTitleWidget_New(parent: *mut QWidget) -> *mut KTitleWidget;
    pub fn KTitleWidget_New2() -> *mut KTitleWidget;
    pub fn KTitleWidget_MetaObject(self_: *const KTitleWidget) -> *mut QMetaObject;
    pub fn KTitleWidget_Metacast(
        self_: *mut KTitleWidget,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KTitleWidget_Metacall(
        self_: *mut KTitleWidget,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KTitleWidget_SetWidget(self_: *mut KTitleWidget, widget: *mut QWidget);
    pub fn KTitleWidget_Text(self_: *const KTitleWidget) -> libqt_string;
    pub fn KTitleWidget_Comment(self_: *const KTitleWidget) -> libqt_string;
    pub fn KTitleWidget_Icon(self_: *const KTitleWidget) -> *mut QIcon;
    pub fn KTitleWidget_IconSize(self_: *const KTitleWidget) -> *mut QSize;
    pub fn KTitleWidget_SetBuddy(self_: *mut KTitleWidget, buddy: *mut QWidget);
    pub fn KTitleWidget_AutoHideTimeout(
        self_: *const KTitleWidget,
    ) -> ::std::os::raw::c_int;
    pub fn KTitleWidget_Level(self_: *mut KTitleWidget) -> ::std::os::raw::c_int;
    pub fn KTitleWidget_SetText(self_: *mut KTitleWidget, text: libqt_string);
    pub fn KTitleWidget_SetText2(
        self_: *mut KTitleWidget,
        text: libqt_string,
        type_: ::std::os::raw::c_int,
    );
    pub fn KTitleWidget_SetComment(self_: *mut KTitleWidget, comment: libqt_string);
    pub fn KTitleWidget_SetIcon(self_: *mut KTitleWidget, icon: *const QIcon);
    pub fn KTitleWidget_SetIcon2(self_: *mut KTitleWidget, type_: ::std::os::raw::c_int);
    pub fn KTitleWidget_SetIconSize(self_: *mut KTitleWidget, iconSize: *const QSize);
    pub fn KTitleWidget_SetAutoHideTimeout(
        self_: *mut KTitleWidget,
        msecs: ::std::os::raw::c_int,
    );
    pub fn KTitleWidget_SetLevel(self_: *mut KTitleWidget, level: ::std::os::raw::c_int);
    pub fn KTitleWidget_ChangeEvent(self_: *mut KTitleWidget, e: *mut QEvent);
    pub fn KTitleWidget_ShowEvent(self_: *mut KTitleWidget, event: *mut QShowEvent);
    pub fn KTitleWidget_EventFilter(
        self_: *mut KTitleWidget,
        object: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn KTitleWidget_SetText22(
        self_: *mut KTitleWidget,
        text: libqt_string,
        alignment: ::std::os::raw::c_int,
    );
    pub fn KTitleWidget_SetComment2(
        self_: *mut KTitleWidget,
        comment: libqt_string,
        type_: ::std::os::raw::c_int,
    );
    pub fn KTitleWidget_SetIcon22(
        self_: *mut KTitleWidget,
        icon: *const QIcon,
        alignment: ::std::os::raw::c_int,
    );
    pub fn KTitleWidget_SetIcon23(
        self_: *mut KTitleWidget,
        type_: ::std::os::raw::c_int,
        alignment: ::std::os::raw::c_int,
    );
    pub fn KTitleWidget_SuperMetaObject(self_: *const KTitleWidget) -> *mut QMetaObject;
    pub fn KTitleWidget_SuperMetacast(
        self_: *mut KTitleWidget,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KTitleWidget_SuperMetacall(
        self_: *mut KTitleWidget,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KTitleWidget_SuperChangeEvent(self_: *mut KTitleWidget, e: *mut QEvent);
    pub fn KTitleWidget_SuperShowEvent(self_: *mut KTitleWidget, event: *mut QShowEvent);
    pub fn KTitleWidget_SuperEventFilter(
        self_: *mut KTitleWidget,
        object: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn KTitleWidget_DevType(self_: *const KTitleWidget) -> ::std::os::raw::c_int;
    pub fn KTitleWidget_SuperDevType(
        self_: *const KTitleWidget,
    ) -> ::std::os::raw::c_int;
    pub fn KTitleWidget_SetVisible(self_: *mut KTitleWidget, visible: bool);
    pub fn KTitleWidget_SuperSetVisible(self_: *mut KTitleWidget, visible: bool);
    pub fn KTitleWidget_SizeHint(self_: *const KTitleWidget) -> *mut QSize;
    pub fn KTitleWidget_SuperSizeHint(self_: *const KTitleWidget) -> *mut QSize;
    pub fn KTitleWidget_MinimumSizeHint(self_: *const KTitleWidget) -> *mut QSize;
    pub fn KTitleWidget_SuperMinimumSizeHint(self_: *const KTitleWidget) -> *mut QSize;
    pub fn KTitleWidget_HeightForWidth(
        self_: *const KTitleWidget,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KTitleWidget_SuperHeightForWidth(
        self_: *const KTitleWidget,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KTitleWidget_HasHeightForWidth(self_: *const KTitleWidget) -> bool;
    pub fn KTitleWidget_SuperHasHeightForWidth(self_: *const KTitleWidget) -> bool;
    pub fn KTitleWidget_PaintEngine(self_: *const KTitleWidget) -> *mut QPaintEngine;
    pub fn KTitleWidget_SuperPaintEngine(
        self_: *const KTitleWidget,
    ) -> *mut QPaintEngine;
    pub fn KTitleWidget_Event(self_: *mut KTitleWidget, event: *mut QEvent) -> bool;
    pub fn KTitleWidget_SuperEvent(self_: *mut KTitleWidget, event: *mut QEvent) -> bool;
    pub fn KTitleWidget_MousePressEvent(
        self_: *mut KTitleWidget,
        event: *mut QMouseEvent,
    );
    pub fn KTitleWidget_SuperMousePressEvent(
        self_: *mut KTitleWidget,
        event: *mut QMouseEvent,
    );
    pub fn KTitleWidget_MouseReleaseEvent(
        self_: *mut KTitleWidget,
        event: *mut QMouseEvent,
    );
    pub fn KTitleWidget_SuperMouseReleaseEvent(
        self_: *mut KTitleWidget,
        event: *mut QMouseEvent,
    );
    pub fn KTitleWidget_MouseDoubleClickEvent(
        self_: *mut KTitleWidget,
        event: *mut QMouseEvent,
    );
    pub fn KTitleWidget_SuperMouseDoubleClickEvent(
        self_: *mut KTitleWidget,
        event: *mut QMouseEvent,
    );
    pub fn KTitleWidget_MouseMoveEvent(
        self_: *mut KTitleWidget,
        event: *mut QMouseEvent,
    );
    pub fn KTitleWidget_SuperMouseMoveEvent(
        self_: *mut KTitleWidget,
        event: *mut QMouseEvent,
    );
    pub fn KTitleWidget_WheelEvent(self_: *mut KTitleWidget, event: *mut QWheelEvent);
    pub fn KTitleWidget_SuperWheelEvent(
        self_: *mut KTitleWidget,
        event: *mut QWheelEvent,
    );
    pub fn KTitleWidget_KeyPressEvent(self_: *mut KTitleWidget, event: *mut QKeyEvent);
    pub fn KTitleWidget_SuperKeyPressEvent(
        self_: *mut KTitleWidget,
        event: *mut QKeyEvent,
    );
    pub fn KTitleWidget_KeyReleaseEvent(self_: *mut KTitleWidget, event: *mut QKeyEvent);
    pub fn KTitleWidget_SuperKeyReleaseEvent(
        self_: *mut KTitleWidget,
        event: *mut QKeyEvent,
    );
    pub fn KTitleWidget_FocusInEvent(self_: *mut KTitleWidget, event: *mut QFocusEvent);
    pub fn KTitleWidget_SuperFocusInEvent(
        self_: *mut KTitleWidget,
        event: *mut QFocusEvent,
    );
    pub fn KTitleWidget_FocusOutEvent(self_: *mut KTitleWidget, event: *mut QFocusEvent);
    pub fn KTitleWidget_SuperFocusOutEvent(
        self_: *mut KTitleWidget,
        event: *mut QFocusEvent,
    );
    pub fn KTitleWidget_EnterEvent(self_: *mut KTitleWidget, event: *mut QEnterEvent);
    pub fn KTitleWidget_SuperEnterEvent(
        self_: *mut KTitleWidget,
        event: *mut QEnterEvent,
    );
    pub fn KTitleWidget_LeaveEvent(self_: *mut KTitleWidget, event: *mut QEvent);
    pub fn KTitleWidget_SuperLeaveEvent(self_: *mut KTitleWidget, event: *mut QEvent);
    pub fn KTitleWidget_PaintEvent(self_: *mut KTitleWidget, event: *mut QPaintEvent);
    pub fn KTitleWidget_SuperPaintEvent(
        self_: *mut KTitleWidget,
        event: *mut QPaintEvent,
    );
    pub fn KTitleWidget_MoveEvent(self_: *mut KTitleWidget, event: *mut QMoveEvent);
    pub fn KTitleWidget_SuperMoveEvent(self_: *mut KTitleWidget, event: *mut QMoveEvent);
    pub fn KTitleWidget_ResizeEvent(self_: *mut KTitleWidget, event: *mut QResizeEvent);
    pub fn KTitleWidget_SuperResizeEvent(
        self_: *mut KTitleWidget,
        event: *mut QResizeEvent,
    );
    pub fn KTitleWidget_CloseEvent(self_: *mut KTitleWidget, event: *mut QCloseEvent);
    pub fn KTitleWidget_SuperCloseEvent(
        self_: *mut KTitleWidget,
        event: *mut QCloseEvent,
    );
    pub fn KTitleWidget_ContextMenuEvent(
        self_: *mut KTitleWidget,
        event: *mut QContextMenuEvent,
    );
    pub fn KTitleWidget_SuperContextMenuEvent(
        self_: *mut KTitleWidget,
        event: *mut QContextMenuEvent,
    );
    pub fn KTitleWidget_TabletEvent(self_: *mut KTitleWidget, event: *mut QTabletEvent);
    pub fn KTitleWidget_SuperTabletEvent(
        self_: *mut KTitleWidget,
        event: *mut QTabletEvent,
    );
    pub fn KTitleWidget_ActionEvent(self_: *mut KTitleWidget, event: *mut QActionEvent);
    pub fn KTitleWidget_SuperActionEvent(
        self_: *mut KTitleWidget,
        event: *mut QActionEvent,
    );
    pub fn KTitleWidget_DragEnterEvent(
        self_: *mut KTitleWidget,
        event: *mut QDragEnterEvent,
    );
    pub fn KTitleWidget_SuperDragEnterEvent(
        self_: *mut KTitleWidget,
        event: *mut QDragEnterEvent,
    );
    pub fn KTitleWidget_DragMoveEvent(
        self_: *mut KTitleWidget,
        event: *mut QDragMoveEvent,
    );
    pub fn KTitleWidget_SuperDragMoveEvent(
        self_: *mut KTitleWidget,
        event: *mut QDragMoveEvent,
    );
    pub fn KTitleWidget_DragLeaveEvent(
        self_: *mut KTitleWidget,
        event: *mut QDragLeaveEvent,
    );
    pub fn KTitleWidget_SuperDragLeaveEvent(
        self_: *mut KTitleWidget,
        event: *mut QDragLeaveEvent,
    );
    pub fn KTitleWidget_DropEvent(self_: *mut KTitleWidget, event: *mut QDropEvent);
    pub fn KTitleWidget_SuperDropEvent(self_: *mut KTitleWidget, event: *mut QDropEvent);
    pub fn KTitleWidget_HideEvent(self_: *mut KTitleWidget, event: *mut QHideEvent);
    pub fn KTitleWidget_SuperHideEvent(self_: *mut KTitleWidget, event: *mut QHideEvent);
    pub fn KTitleWidget_NativeEvent(
        self_: *mut KTitleWidget,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn KTitleWidget_SuperNativeEvent(
        self_: *mut KTitleWidget,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn KTitleWidget_Metric(
        self_: *const KTitleWidget,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KTitleWidget_SuperMetric(
        self_: *const KTitleWidget,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KTitleWidget_InitPainter(self_: *const KTitleWidget, painter: *mut QPainter);
    pub fn KTitleWidget_SuperInitPainter(
        self_: *const KTitleWidget,
        painter: *mut QPainter,
    );
    pub fn KTitleWidget_Redirected(
        self_: *const KTitleWidget,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn KTitleWidget_SuperRedirected(
        self_: *const KTitleWidget,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn KTitleWidget_SharedPainter(self_: *const KTitleWidget) -> *mut QPainter;
    pub fn KTitleWidget_SuperSharedPainter(self_: *const KTitleWidget) -> *mut QPainter;
    pub fn KTitleWidget_InputMethodEvent(
        self_: *mut KTitleWidget,
        param1: *mut QInputMethodEvent,
    );
    pub fn KTitleWidget_SuperInputMethodEvent(
        self_: *mut KTitleWidget,
        param1: *mut QInputMethodEvent,
    );
    pub fn KTitleWidget_InputMethodQuery(
        self_: *const KTitleWidget,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn KTitleWidget_SuperInputMethodQuery(
        self_: *const KTitleWidget,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn KTitleWidget_FocusNextPrevChild(self_: *mut KTitleWidget, next: bool) -> bool;
    pub fn KTitleWidget_SuperFocusNextPrevChild(
        self_: *mut KTitleWidget,
        next: bool,
    ) -> bool;
    pub fn KTitleWidget_TimerEvent(self_: *mut KTitleWidget, event: *mut QTimerEvent);
    pub fn KTitleWidget_SuperTimerEvent(
        self_: *mut KTitleWidget,
        event: *mut QTimerEvent,
    );
    pub fn KTitleWidget_ChildEvent(self_: *mut KTitleWidget, event: *mut QChildEvent);
    pub fn KTitleWidget_SuperChildEvent(
        self_: *mut KTitleWidget,
        event: *mut QChildEvent,
    );
    pub fn KTitleWidget_CustomEvent(self_: *mut KTitleWidget, event: *mut QEvent);
    pub fn KTitleWidget_SuperCustomEvent(self_: *mut KTitleWidget, event: *mut QEvent);
    pub fn KTitleWidget_ConnectNotify(
        self_: *mut KTitleWidget,
        signal: *const QMetaMethod,
    );
    pub fn KTitleWidget_SuperConnectNotify(
        self_: *mut KTitleWidget,
        signal: *const QMetaMethod,
    );
    pub fn KTitleWidget_DisconnectNotify(
        self_: *mut KTitleWidget,
        signal: *const QMetaMethod,
    );
    pub fn KTitleWidget_SuperDisconnectNotify(
        self_: *mut KTitleWidget,
        signal: *const QMetaMethod,
    );
    pub fn KTitleWidget_UpdateMicroFocus(self_: *mut KTitleWidget);
    pub fn KTitleWidget_Create(self_: *mut KTitleWidget);
    pub fn KTitleWidget_Destroy(self_: *mut KTitleWidget);
    pub fn KTitleWidget_FocusNextChild(self_: *mut KTitleWidget) -> bool;
    pub fn KTitleWidget_FocusPreviousChild(self_: *mut KTitleWidget) -> bool;
    pub fn KTitleWidget_Sender(self_: *const KTitleWidget) -> *mut QObject;
    pub fn KTitleWidget_SenderSignalIndex(
        self_: *const KTitleWidget,
    ) -> ::std::os::raw::c_int;
    pub fn KTitleWidget_Receivers(
        self_: *const KTitleWidget,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn KTitleWidget_IsSignalConnected(
        self_: *const KTitleWidget,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn KTitleWidget_GetDecodedMetricF(
        self_: *const KTitleWidget,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn KTitleWidget_Delete(self_: *mut KTitleWidget);
    pub fn KMessageWidget_New(parent: *mut QWidget) -> *mut KMessageWidget;
    pub fn KMessageWidget_New2() -> *mut KMessageWidget;
    pub fn KMessageWidget_New3(text: libqt_string) -> *mut KMessageWidget;
    pub fn KMessageWidget_New4(
        text: libqt_string,
        parent: *mut QWidget,
    ) -> *mut KMessageWidget;
    pub fn KMessageWidget_MetaObject(self_: *const KMessageWidget) -> *mut QMetaObject;
    pub fn KMessageWidget_Metacast(
        self_: *mut KMessageWidget,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KMessageWidget_Metacall(
        self_: *mut KMessageWidget,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageWidget_Position(
        self_: *const KMessageWidget,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageWidget_Text(self_: *const KMessageWidget) -> libqt_string;
    pub fn KMessageWidget_TextFormat(
        self_: *const KMessageWidget,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageWidget_SetTextFormat(
        self_: *mut KMessageWidget,
        textFormat: ::std::os::raw::c_int,
    );
    pub fn KMessageWidget_WordWrap(self_: *const KMessageWidget) -> bool;
    pub fn KMessageWidget_IsCloseButtonVisible(self_: *const KMessageWidget) -> bool;
    pub fn KMessageWidget_MessageType(
        self_: *const KMessageWidget,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageWidget_AddAction(self_: *mut KMessageWidget, action: *mut QAction);
    pub fn KMessageWidget_RemoveAction(self_: *mut KMessageWidget, action: *mut QAction);
    pub fn KMessageWidget_ClearActions(self_: *mut KMessageWidget);
    pub fn KMessageWidget_SizeHint(self_: *const KMessageWidget) -> *mut QSize;
    pub fn KMessageWidget_MinimumSizeHint(self_: *const KMessageWidget) -> *mut QSize;
    pub fn KMessageWidget_HeightForWidth(
        self_: *const KMessageWidget,
        width: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageWidget_Icon(self_: *const KMessageWidget) -> *mut QIcon;
    pub fn KMessageWidget_IsHideAnimationRunning(self_: *const KMessageWidget) -> bool;
    pub fn KMessageWidget_IsShowAnimationRunning(self_: *const KMessageWidget) -> bool;
    pub fn KMessageWidget_SetText(self_: *mut KMessageWidget, text: libqt_string);
    pub fn KMessageWidget_SetPosition(
        self_: *mut KMessageWidget,
        position: ::std::os::raw::c_int,
    );
    pub fn KMessageWidget_SetWordWrap(self_: *mut KMessageWidget, wordWrap: bool);
    pub fn KMessageWidget_SetCloseButtonVisible(
        self_: *mut KMessageWidget,
        visible: bool,
    );
    pub fn KMessageWidget_SetMessageType(
        self_: *mut KMessageWidget,
        type_: ::std::os::raw::c_int,
    );
    pub fn KMessageWidget_AnimatedShow(self_: *mut KMessageWidget);
    pub fn KMessageWidget_AnimatedHide(self_: *mut KMessageWidget);
    pub fn KMessageWidget_SetIcon(self_: *mut KMessageWidget, icon: *const QIcon);
    pub fn KMessageWidget_LinkActivated(
        self_: *mut KMessageWidget,
        contents: libqt_string,
    );
    pub fn KMessageWidget_LinkHovered(
        self_: *mut KMessageWidget,
        contents: libqt_string,
    );
    pub fn KMessageWidget_HideAnimationFinished(self_: *mut KMessageWidget);
    pub fn KMessageWidget_ShowAnimationFinished(self_: *mut KMessageWidget);
    pub fn KMessageWidget_PaintEvent(
        self_: *mut KMessageWidget,
        event: *mut QPaintEvent,
    );
    pub fn KMessageWidget_Event(self_: *mut KMessageWidget, event: *mut QEvent) -> bool;
    pub fn KMessageWidget_ResizeEvent(
        self_: *mut KMessageWidget,
        event: *mut QResizeEvent,
    );
    pub fn KMessageWidget_SuperMetaObject(
        self_: *const KMessageWidget,
    ) -> *mut QMetaObject;
    pub fn KMessageWidget_SuperMetacast(
        self_: *mut KMessageWidget,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KMessageWidget_SuperMetacall(
        self_: *mut KMessageWidget,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageWidget_SuperSizeHint(self_: *const KMessageWidget) -> *mut QSize;
    pub fn KMessageWidget_SuperMinimumSizeHint(
        self_: *const KMessageWidget,
    ) -> *mut QSize;
    pub fn KMessageWidget_SuperHeightForWidth(
        self_: *const KMessageWidget,
        width: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageWidget_SuperPaintEvent(
        self_: *mut KMessageWidget,
        event: *mut QPaintEvent,
    );
    pub fn KMessageWidget_SuperEvent(
        self_: *mut KMessageWidget,
        event: *mut QEvent,
    ) -> bool;
    pub fn KMessageWidget_SuperResizeEvent(
        self_: *mut KMessageWidget,
        event: *mut QResizeEvent,
    );
    pub fn KMessageWidget_ChangeEvent(self_: *mut KMessageWidget, param1: *mut QEvent);
    pub fn KMessageWidget_SuperChangeEvent(
        self_: *mut KMessageWidget,
        param1: *mut QEvent,
    );
    pub fn KMessageWidget_InitStyleOption(
        self_: *const KMessageWidget,
        option: *mut QStyleOptionFrame,
    );
    pub fn KMessageWidget_SuperInitStyleOption(
        self_: *const KMessageWidget,
        option: *mut QStyleOptionFrame,
    );
    pub fn KMessageWidget_DevType(self_: *const KMessageWidget) -> ::std::os::raw::c_int;
    pub fn KMessageWidget_SuperDevType(
        self_: *const KMessageWidget,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageWidget_SetVisible(self_: *mut KMessageWidget, visible: bool);
    pub fn KMessageWidget_SuperSetVisible(self_: *mut KMessageWidget, visible: bool);
    pub fn KMessageWidget_HasHeightForWidth(self_: *const KMessageWidget) -> bool;
    pub fn KMessageWidget_SuperHasHeightForWidth(self_: *const KMessageWidget) -> bool;
    pub fn KMessageWidget_PaintEngine(self_: *const KMessageWidget) -> *mut QPaintEngine;
    pub fn KMessageWidget_SuperPaintEngine(
        self_: *const KMessageWidget,
    ) -> *mut QPaintEngine;
    pub fn KMessageWidget_MousePressEvent(
        self_: *mut KMessageWidget,
        event: *mut QMouseEvent,
    );
    pub fn KMessageWidget_SuperMousePressEvent(
        self_: *mut KMessageWidget,
        event: *mut QMouseEvent,
    );
    pub fn KMessageWidget_MouseReleaseEvent(
        self_: *mut KMessageWidget,
        event: *mut QMouseEvent,
    );
    pub fn KMessageWidget_SuperMouseReleaseEvent(
        self_: *mut KMessageWidget,
        event: *mut QMouseEvent,
    );
    pub fn KMessageWidget_MouseDoubleClickEvent(
        self_: *mut KMessageWidget,
        event: *mut QMouseEvent,
    );
    pub fn KMessageWidget_SuperMouseDoubleClickEvent(
        self_: *mut KMessageWidget,
        event: *mut QMouseEvent,
    );
    pub fn KMessageWidget_MouseMoveEvent(
        self_: *mut KMessageWidget,
        event: *mut QMouseEvent,
    );
    pub fn KMessageWidget_SuperMouseMoveEvent(
        self_: *mut KMessageWidget,
        event: *mut QMouseEvent,
    );
    pub fn KMessageWidget_WheelEvent(
        self_: *mut KMessageWidget,
        event: *mut QWheelEvent,
    );
    pub fn KMessageWidget_SuperWheelEvent(
        self_: *mut KMessageWidget,
        event: *mut QWheelEvent,
    );
    pub fn KMessageWidget_KeyPressEvent(
        self_: *mut KMessageWidget,
        event: *mut QKeyEvent,
    );
    pub fn KMessageWidget_SuperKeyPressEvent(
        self_: *mut KMessageWidget,
        event: *mut QKeyEvent,
    );
    pub fn KMessageWidget_KeyReleaseEvent(
        self_: *mut KMessageWidget,
        event: *mut QKeyEvent,
    );
    pub fn KMessageWidget_SuperKeyReleaseEvent(
        self_: *mut KMessageWidget,
        event: *mut QKeyEvent,
    );
    pub fn KMessageWidget_FocusInEvent(
        self_: *mut KMessageWidget,
        event: *mut QFocusEvent,
    );
    pub fn KMessageWidget_SuperFocusInEvent(
        self_: *mut KMessageWidget,
        event: *mut QFocusEvent,
    );
    pub fn KMessageWidget_FocusOutEvent(
        self_: *mut KMessageWidget,
        event: *mut QFocusEvent,
    );
    pub fn KMessageWidget_SuperFocusOutEvent(
        self_: *mut KMessageWidget,
        event: *mut QFocusEvent,
    );
    pub fn KMessageWidget_EnterEvent(
        self_: *mut KMessageWidget,
        event: *mut QEnterEvent,
    );
    pub fn KMessageWidget_SuperEnterEvent(
        self_: *mut KMessageWidget,
        event: *mut QEnterEvent,
    );
    pub fn KMessageWidget_LeaveEvent(self_: *mut KMessageWidget, event: *mut QEvent);
    pub fn KMessageWidget_SuperLeaveEvent(
        self_: *mut KMessageWidget,
        event: *mut QEvent,
    );
    pub fn KMessageWidget_MoveEvent(self_: *mut KMessageWidget, event: *mut QMoveEvent);
    pub fn KMessageWidget_SuperMoveEvent(
        self_: *mut KMessageWidget,
        event: *mut QMoveEvent,
    );
    pub fn KMessageWidget_CloseEvent(
        self_: *mut KMessageWidget,
        event: *mut QCloseEvent,
    );
    pub fn KMessageWidget_SuperCloseEvent(
        self_: *mut KMessageWidget,
        event: *mut QCloseEvent,
    );
    pub fn KMessageWidget_ContextMenuEvent(
        self_: *mut KMessageWidget,
        event: *mut QContextMenuEvent,
    );
    pub fn KMessageWidget_SuperContextMenuEvent(
        self_: *mut KMessageWidget,
        event: *mut QContextMenuEvent,
    );
    pub fn KMessageWidget_TabletEvent(
        self_: *mut KMessageWidget,
        event: *mut QTabletEvent,
    );
    pub fn KMessageWidget_SuperTabletEvent(
        self_: *mut KMessageWidget,
        event: *mut QTabletEvent,
    );
    pub fn KMessageWidget_ActionEvent(
        self_: *mut KMessageWidget,
        event: *mut QActionEvent,
    );
    pub fn KMessageWidget_SuperActionEvent(
        self_: *mut KMessageWidget,
        event: *mut QActionEvent,
    );
    pub fn KMessageWidget_DragEnterEvent(
        self_: *mut KMessageWidget,
        event: *mut QDragEnterEvent,
    );
    pub fn KMessageWidget_SuperDragEnterEvent(
        self_: *mut KMessageWidget,
        event: *mut QDragEnterEvent,
    );
    pub fn KMessageWidget_DragMoveEvent(
        self_: *mut KMessageWidget,
        event: *mut QDragMoveEvent,
    );
    pub fn KMessageWidget_SuperDragMoveEvent(
        self_: *mut KMessageWidget,
        event: *mut QDragMoveEvent,
    );
    pub fn KMessageWidget_DragLeaveEvent(
        self_: *mut KMessageWidget,
        event: *mut QDragLeaveEvent,
    );
    pub fn KMessageWidget_SuperDragLeaveEvent(
        self_: *mut KMessageWidget,
        event: *mut QDragLeaveEvent,
    );
    pub fn KMessageWidget_DropEvent(self_: *mut KMessageWidget, event: *mut QDropEvent);
    pub fn KMessageWidget_SuperDropEvent(
        self_: *mut KMessageWidget,
        event: *mut QDropEvent,
    );
    pub fn KMessageWidget_ShowEvent(self_: *mut KMessageWidget, event: *mut QShowEvent);
    pub fn KMessageWidget_SuperShowEvent(
        self_: *mut KMessageWidget,
        event: *mut QShowEvent,
    );
    pub fn KMessageWidget_HideEvent(self_: *mut KMessageWidget, event: *mut QHideEvent);
    pub fn KMessageWidget_SuperHideEvent(
        self_: *mut KMessageWidget,
        event: *mut QHideEvent,
    );
    pub fn KMessageWidget_NativeEvent(
        self_: *mut KMessageWidget,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn KMessageWidget_SuperNativeEvent(
        self_: *mut KMessageWidget,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn KMessageWidget_Metric(
        self_: *const KMessageWidget,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageWidget_SuperMetric(
        self_: *const KMessageWidget,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageWidget_InitPainter(
        self_: *const KMessageWidget,
        painter: *mut QPainter,
    );
    pub fn KMessageWidget_SuperInitPainter(
        self_: *const KMessageWidget,
        painter: *mut QPainter,
    );
    pub fn KMessageWidget_Redirected(
        self_: *const KMessageWidget,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn KMessageWidget_SuperRedirected(
        self_: *const KMessageWidget,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn KMessageWidget_SharedPainter(self_: *const KMessageWidget) -> *mut QPainter;
    pub fn KMessageWidget_SuperSharedPainter(
        self_: *const KMessageWidget,
    ) -> *mut QPainter;
    pub fn KMessageWidget_InputMethodEvent(
        self_: *mut KMessageWidget,
        param1: *mut QInputMethodEvent,
    );
    pub fn KMessageWidget_SuperInputMethodEvent(
        self_: *mut KMessageWidget,
        param1: *mut QInputMethodEvent,
    );
    pub fn KMessageWidget_InputMethodQuery(
        self_: *const KMessageWidget,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn KMessageWidget_SuperInputMethodQuery(
        self_: *const KMessageWidget,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn KMessageWidget_FocusNextPrevChild(
        self_: *mut KMessageWidget,
        next: bool,
    ) -> bool;
    pub fn KMessageWidget_SuperFocusNextPrevChild(
        self_: *mut KMessageWidget,
        next: bool,
    ) -> bool;
    pub fn KMessageWidget_EventFilter(
        self_: *mut KMessageWidget,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn KMessageWidget_SuperEventFilter(
        self_: *mut KMessageWidget,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn KMessageWidget_TimerEvent(
        self_: *mut KMessageWidget,
        event: *mut QTimerEvent,
    );
    pub fn KMessageWidget_SuperTimerEvent(
        self_: *mut KMessageWidget,
        event: *mut QTimerEvent,
    );
    pub fn KMessageWidget_ChildEvent(
        self_: *mut KMessageWidget,
        event: *mut QChildEvent,
    );
    pub fn KMessageWidget_SuperChildEvent(
        self_: *mut KMessageWidget,
        event: *mut QChildEvent,
    );
    pub fn KMessageWidget_CustomEvent(self_: *mut KMessageWidget, event: *mut QEvent);
    pub fn KMessageWidget_SuperCustomEvent(
        self_: *mut KMessageWidget,
        event: *mut QEvent,
    );
    pub fn KMessageWidget_ConnectNotify(
        self_: *mut KMessageWidget,
        signal: *const QMetaMethod,
    );
    pub fn KMessageWidget_SuperConnectNotify(
        self_: *mut KMessageWidget,
        signal: *const QMetaMethod,
    );
    pub fn KMessageWidget_DisconnectNotify(
        self_: *mut KMessageWidget,
        signal: *const QMetaMethod,
    );
    pub fn KMessageWidget_SuperDisconnectNotify(
        self_: *mut KMessageWidget,
        signal: *const QMetaMethod,
    );
    pub fn KMessageWidget_DrawFrame(self_: *mut KMessageWidget, param1: *mut QPainter);
    pub fn KMessageWidget_UpdateMicroFocus(self_: *mut KMessageWidget);
    pub fn KMessageWidget_Create(self_: *mut KMessageWidget);
    pub fn KMessageWidget_Destroy(self_: *mut KMessageWidget);
    pub fn KMessageWidget_FocusNextChild(self_: *mut KMessageWidget) -> bool;
    pub fn KMessageWidget_FocusPreviousChild(self_: *mut KMessageWidget) -> bool;
    pub fn KMessageWidget_Sender(self_: *const KMessageWidget) -> *mut QObject;
    pub fn KMessageWidget_SenderSignalIndex(
        self_: *const KMessageWidget,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageWidget_Receivers(
        self_: *const KMessageWidget,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageWidget_IsSignalConnected(
        self_: *const KMessageWidget,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn KMessageWidget_GetDecodedMetricF(
        self_: *const KMessageWidget,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn KMessageWidget_Delete(self_: *mut KMessageWidget);
    pub fn QMenuBar_New(parent: *mut QWidget) -> *mut QMenuBar;
    pub fn QMenuBar_New2() -> *mut QMenuBar;
    pub fn QMenuBar_MetaObject(self_: *const QMenuBar) -> *mut QMetaObject;
    pub fn QMenuBar_Metacast(
        self_: *mut QMenuBar,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QMenuBar_Metacall(
        self_: *mut QMenuBar,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QMenuBar_AddMenu(self_: *mut QMenuBar, menu: *mut QMenu) -> *mut QAction;
    pub fn QMenuBar_AddMenu2(self_: *mut QMenuBar, title: libqt_string) -> *mut QMenu;
    pub fn QMenuBar_AddMenu3(
        self_: *mut QMenuBar,
        icon: *const QIcon,
        title: libqt_string,
    ) -> *mut QMenu;
    pub fn QMenuBar_AddSeparator(self_: *mut QMenuBar) -> *mut QAction;
    pub fn QMenuBar_InsertSeparator(
        self_: *mut QMenuBar,
        before: *mut QAction,
    ) -> *mut QAction;
    pub fn QMenuBar_InsertMenu(
        self_: *mut QMenuBar,
        before: *mut QAction,
        menu: *mut QMenu,
    ) -> *mut QAction;
    pub fn QMenuBar_Clear(self_: *mut QMenuBar);
    pub fn QMenuBar_ActiveAction(self_: *const QMenuBar) -> *mut QAction;
    pub fn QMenuBar_SetActiveAction(self_: *mut QMenuBar, action: *mut QAction);
    pub fn QMenuBar_SetDefaultUp(self_: *mut QMenuBar, defaultUp: bool);
    pub fn QMenuBar_IsDefaultUp(self_: *const QMenuBar) -> bool;
    pub fn QMenuBar_SizeHint(self_: *const QMenuBar) -> *mut QSize;
    pub fn QMenuBar_MinimumSizeHint(self_: *const QMenuBar) -> *mut QSize;
    pub fn QMenuBar_HeightForWidth(
        self_: *const QMenuBar,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QMenuBar_ActionGeometry(
        self_: *const QMenuBar,
        param1: *mut QAction,
    ) -> *mut QRect;
    pub fn QMenuBar_ActionAt(
        self_: *const QMenuBar,
        param1: *const QPoint,
    ) -> *mut QAction;
    pub fn QMenuBar_SetCornerWidget(self_: *mut QMenuBar, w: *mut QWidget);
    pub fn QMenuBar_CornerWidget(self_: *const QMenuBar) -> *mut QWidget;
    pub fn QMenuBar_IsNativeMenuBar(self_: *const QMenuBar) -> bool;
    pub fn QMenuBar_SetNativeMenuBar(self_: *mut QMenuBar, nativeMenuBar: bool);
    pub fn QMenuBar_SetVisible(self_: *mut QMenuBar, visible: bool);
    pub fn QMenuBar_Triggered(self_: *mut QMenuBar, action: *mut QAction);
    pub fn QMenuBar_Hovered(self_: *mut QMenuBar, action: *mut QAction);
    pub fn QMenuBar_ChangeEvent(self_: *mut QMenuBar, param1: *mut QEvent);
    pub fn QMenuBar_KeyPressEvent(self_: *mut QMenuBar, param1: *mut QKeyEvent);
    pub fn QMenuBar_MouseReleaseEvent(self_: *mut QMenuBar, param1: *mut QMouseEvent);
    pub fn QMenuBar_MousePressEvent(self_: *mut QMenuBar, param1: *mut QMouseEvent);
    pub fn QMenuBar_MouseMoveEvent(self_: *mut QMenuBar, param1: *mut QMouseEvent);
    pub fn QMenuBar_LeaveEvent(self_: *mut QMenuBar, param1: *mut QEvent);
    pub fn QMenuBar_PaintEvent(self_: *mut QMenuBar, param1: *mut QPaintEvent);
    pub fn QMenuBar_ResizeEvent(self_: *mut QMenuBar, param1: *mut QResizeEvent);
    pub fn QMenuBar_ActionEvent(self_: *mut QMenuBar, param1: *mut QActionEvent);
    pub fn QMenuBar_FocusOutEvent(self_: *mut QMenuBar, param1: *mut QFocusEvent);
    pub fn QMenuBar_FocusInEvent(self_: *mut QMenuBar, param1: *mut QFocusEvent);
    pub fn QMenuBar_TimerEvent(self_: *mut QMenuBar, param1: *mut QTimerEvent);
    pub fn QMenuBar_EventFilter(
        self_: *mut QMenuBar,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn QMenuBar_Event(self_: *mut QMenuBar, param1: *mut QEvent) -> bool;
    pub fn QMenuBar_InitStyleOption(
        self_: *const QMenuBar,
        option: *mut QStyleOptionMenuItem,
        action: *const QAction,
    );
    pub fn QMenuBar_SetCornerWidget2(
        self_: *mut QMenuBar,
        w: *mut QWidget,
        corner: ::std::os::raw::c_int,
    );
    pub fn QMenuBar_CornerWidget1(
        self_: *const QMenuBar,
        corner: ::std::os::raw::c_int,
    ) -> *mut QWidget;
    pub fn QMenuBar_SuperMetaObject(self_: *const QMenuBar) -> *mut QMetaObject;
    pub fn QMenuBar_SuperMetacast(
        self_: *mut QMenuBar,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QMenuBar_SuperMetacall(
        self_: *mut QMenuBar,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QMenuBar_SuperSizeHint(self_: *const QMenuBar) -> *mut QSize;
    pub fn QMenuBar_SuperMinimumSizeHint(self_: *const QMenuBar) -> *mut QSize;
    pub fn QMenuBar_SuperHeightForWidth(
        self_: *const QMenuBar,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QMenuBar_SuperSetVisible(self_: *mut QMenuBar, visible: bool);
    pub fn QMenuBar_SuperChangeEvent(self_: *mut QMenuBar, param1: *mut QEvent);
    pub fn QMenuBar_SuperKeyPressEvent(self_: *mut QMenuBar, param1: *mut QKeyEvent);
    pub fn QMenuBar_SuperMouseReleaseEvent(
        self_: *mut QMenuBar,
        param1: *mut QMouseEvent,
    );
    pub fn QMenuBar_SuperMousePressEvent(self_: *mut QMenuBar, param1: *mut QMouseEvent);
    pub fn QMenuBar_SuperMouseMoveEvent(self_: *mut QMenuBar, param1: *mut QMouseEvent);
    pub fn QMenuBar_SuperLeaveEvent(self_: *mut QMenuBar, param1: *mut QEvent);
    pub fn QMenuBar_SuperPaintEvent(self_: *mut QMenuBar, param1: *mut QPaintEvent);
    pub fn QMenuBar_SuperResizeEvent(self_: *mut QMenuBar, param1: *mut QResizeEvent);
    pub fn QMenuBar_SuperActionEvent(self_: *mut QMenuBar, param1: *mut QActionEvent);
    pub fn QMenuBar_SuperFocusOutEvent(self_: *mut QMenuBar, param1: *mut QFocusEvent);
    pub fn QMenuBar_SuperFocusInEvent(self_: *mut QMenuBar, param1: *mut QFocusEvent);
    pub fn QMenuBar_SuperTimerEvent(self_: *mut QMenuBar, param1: *mut QTimerEvent);
    pub fn QMenuBar_SuperEventFilter(
        self_: *mut QMenuBar,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn QMenuBar_SuperEvent(self_: *mut QMenuBar, param1: *mut QEvent) -> bool;
    pub fn QMenuBar_SuperInitStyleOption(
        self_: *const QMenuBar,
        option: *mut QStyleOptionMenuItem,
        action: *const QAction,
    );
    pub fn QMenuBar_DevType(self_: *const QMenuBar) -> ::std::os::raw::c_int;
    pub fn QMenuBar_SuperDevType(self_: *const QMenuBar) -> ::std::os::raw::c_int;
    pub fn QMenuBar_HasHeightForWidth(self_: *const QMenuBar) -> bool;
    pub fn QMenuBar_SuperHasHeightForWidth(self_: *const QMenuBar) -> bool;
    pub fn QMenuBar_PaintEngine(self_: *const QMenuBar) -> *mut QPaintEngine;
    pub fn QMenuBar_SuperPaintEngine(self_: *const QMenuBar) -> *mut QPaintEngine;
    pub fn QMenuBar_MouseDoubleClickEvent(self_: *mut QMenuBar, event: *mut QMouseEvent);
    pub fn QMenuBar_SuperMouseDoubleClickEvent(
        self_: *mut QMenuBar,
        event: *mut QMouseEvent,
    );
    pub fn QMenuBar_WheelEvent(self_: *mut QMenuBar, event: *mut QWheelEvent);
    pub fn QMenuBar_SuperWheelEvent(self_: *mut QMenuBar, event: *mut QWheelEvent);
    pub fn QMenuBar_KeyReleaseEvent(self_: *mut QMenuBar, event: *mut QKeyEvent);
    pub fn QMenuBar_SuperKeyReleaseEvent(self_: *mut QMenuBar, event: *mut QKeyEvent);
    pub fn QMenuBar_EnterEvent(self_: *mut QMenuBar, event: *mut QEnterEvent);
    pub fn QMenuBar_SuperEnterEvent(self_: *mut QMenuBar, event: *mut QEnterEvent);
    pub fn QMenuBar_MoveEvent(self_: *mut QMenuBar, event: *mut QMoveEvent);
    pub fn QMenuBar_SuperMoveEvent(self_: *mut QMenuBar, event: *mut QMoveEvent);
    pub fn QMenuBar_CloseEvent(self_: *mut QMenuBar, event: *mut QCloseEvent);
    pub fn QMenuBar_SuperCloseEvent(self_: *mut QMenuBar, event: *mut QCloseEvent);
    pub fn QMenuBar_ContextMenuEvent(
        self_: *mut QMenuBar,
        event: *mut QContextMenuEvent,
    );
    pub fn QMenuBar_SuperContextMenuEvent(
        self_: *mut QMenuBar,
        event: *mut QContextMenuEvent,
    );
    pub fn QMenuBar_TabletEvent(self_: *mut QMenuBar, event: *mut QTabletEvent);
    pub fn QMenuBar_SuperTabletEvent(self_: *mut QMenuBar, event: *mut QTabletEvent);
    pub fn QMenuBar_DragEnterEvent(self_: *mut QMenuBar, event: *mut QDragEnterEvent);
    pub fn QMenuBar_SuperDragEnterEvent(
        self_: *mut QMenuBar,
        event: *mut QDragEnterEvent,
    );
    pub fn QMenuBar_DragMoveEvent(self_: *mut QMenuBar, event: *mut QDragMoveEvent);
    pub fn QMenuBar_SuperDragMoveEvent(self_: *mut QMenuBar, event: *mut QDragMoveEvent);
    pub fn QMenuBar_DragLeaveEvent(self_: *mut QMenuBar, event: *mut QDragLeaveEvent);
    pub fn QMenuBar_SuperDragLeaveEvent(
        self_: *mut QMenuBar,
        event: *mut QDragLeaveEvent,
    );
    pub fn QMenuBar_DropEvent(self_: *mut QMenuBar, event: *mut QDropEvent);
    pub fn QMenuBar_SuperDropEvent(self_: *mut QMenuBar, event: *mut QDropEvent);
    pub fn QMenuBar_ShowEvent(self_: *mut QMenuBar, event: *mut QShowEvent);
    pub fn QMenuBar_SuperShowEvent(self_: *mut QMenuBar, event: *mut QShowEvent);
    pub fn QMenuBar_HideEvent(self_: *mut QMenuBar, event: *mut QHideEvent);
    pub fn QMenuBar_SuperHideEvent(self_: *mut QMenuBar, event: *mut QHideEvent);
    pub fn QMenuBar_NativeEvent(
        self_: *mut QMenuBar,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QMenuBar_SuperNativeEvent(
        self_: *mut QMenuBar,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QMenuBar_Metric(
        self_: *const QMenuBar,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QMenuBar_SuperMetric(
        self_: *const QMenuBar,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QMenuBar_InitPainter(self_: *const QMenuBar, painter: *mut QPainter);
    pub fn QMenuBar_SuperInitPainter(self_: *const QMenuBar, painter: *mut QPainter);
    pub fn QMenuBar_Redirected(
        self_: *const QMenuBar,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QMenuBar_SuperRedirected(
        self_: *const QMenuBar,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QMenuBar_SharedPainter(self_: *const QMenuBar) -> *mut QPainter;
    pub fn QMenuBar_SuperSharedPainter(self_: *const QMenuBar) -> *mut QPainter;
    pub fn QMenuBar_InputMethodEvent(
        self_: *mut QMenuBar,
        param1: *mut QInputMethodEvent,
    );
    pub fn QMenuBar_SuperInputMethodEvent(
        self_: *mut QMenuBar,
        param1: *mut QInputMethodEvent,
    );
    pub fn QMenuBar_InputMethodQuery(
        self_: *const QMenuBar,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QMenuBar_SuperInputMethodQuery(
        self_: *const QMenuBar,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QMenuBar_FocusNextPrevChild(self_: *mut QMenuBar, next: bool) -> bool;
    pub fn QMenuBar_SuperFocusNextPrevChild(self_: *mut QMenuBar, next: bool) -> bool;
    pub fn QMenuBar_ChildEvent(self_: *mut QMenuBar, event: *mut QChildEvent);
    pub fn QMenuBar_SuperChildEvent(self_: *mut QMenuBar, event: *mut QChildEvent);
    pub fn QMenuBar_CustomEvent(self_: *mut QMenuBar, event: *mut QEvent);
    pub fn QMenuBar_SuperCustomEvent(self_: *mut QMenuBar, event: *mut QEvent);
    pub fn QMenuBar_ConnectNotify(self_: *mut QMenuBar, signal: *const QMetaMethod);
    pub fn QMenuBar_SuperConnectNotify(self_: *mut QMenuBar, signal: *const QMetaMethod);
    pub fn QMenuBar_DisconnectNotify(self_: *mut QMenuBar, signal: *const QMetaMethod);
    pub fn QMenuBar_SuperDisconnectNotify(
        self_: *mut QMenuBar,
        signal: *const QMetaMethod,
    );
    pub fn QMenuBar_UpdateMicroFocus(self_: *mut QMenuBar);
    pub fn QMenuBar_Create(self_: *mut QMenuBar);
    pub fn QMenuBar_Destroy(self_: *mut QMenuBar);
    pub fn QMenuBar_FocusNextChild(self_: *mut QMenuBar) -> bool;
    pub fn QMenuBar_FocusPreviousChild(self_: *mut QMenuBar) -> bool;
    pub fn QMenuBar_Sender(self_: *const QMenuBar) -> *mut QObject;
    pub fn QMenuBar_SenderSignalIndex(self_: *const QMenuBar) -> ::std::os::raw::c_int;
    pub fn QMenuBar_Receivers(
        self_: *const QMenuBar,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QMenuBar_IsSignalConnected(
        self_: *const QMenuBar,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QMenuBar_GetDecodedMetricF(
        self_: *const QMenuBar,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QMenuBar_Delete(self_: *mut QMenuBar);
    pub fn QMenu_New(parent: *mut QWidget) -> *mut QMenu;
    pub fn QMenu_New2() -> *mut QMenu;
    pub fn QMenu_New3(title: libqt_string) -> *mut QMenu;
    pub fn QMenu_New4(title: libqt_string, parent: *mut QWidget) -> *mut QMenu;
    pub fn QMenu_MetaObject(self_: *const QMenu) -> *mut QMetaObject;
    pub fn QMenu_Metacast(
        self_: *mut QMenu,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QMenu_Metacall(
        self_: *mut QMenu,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QMenu_AddMenu(self_: *mut QMenu, menu: *mut QMenu) -> *mut QAction;
    pub fn QMenu_AddMenu2(self_: *mut QMenu, title: libqt_string) -> *mut QMenu;
    pub fn QMenu_AddMenu3(
        self_: *mut QMenu,
        icon: *const QIcon,
        title: libqt_string,
    ) -> *mut QMenu;
    pub fn QMenu_AddSeparator(self_: *mut QMenu) -> *mut QAction;
    pub fn QMenu_AddSection(self_: *mut QMenu, text: libqt_string) -> *mut QAction;
    pub fn QMenu_AddSection2(
        self_: *mut QMenu,
        icon: *const QIcon,
        text: libqt_string,
    ) -> *mut QAction;
    pub fn QMenu_InsertMenu(
        self_: *mut QMenu,
        before: *mut QAction,
        menu: *mut QMenu,
    ) -> *mut QAction;
    pub fn QMenu_InsertSeparator(
        self_: *mut QMenu,
        before: *mut QAction,
    ) -> *mut QAction;
    pub fn QMenu_InsertSection(
        self_: *mut QMenu,
        before: *mut QAction,
        text: libqt_string,
    ) -> *mut QAction;
    pub fn QMenu_InsertSection2(
        self_: *mut QMenu,
        before: *mut QAction,
        icon: *const QIcon,
        text: libqt_string,
    ) -> *mut QAction;
    pub fn QMenu_IsEmpty(self_: *const QMenu) -> bool;
    pub fn QMenu_Clear(self_: *mut QMenu);
    pub fn QMenu_SetTearOffEnabled(self_: *mut QMenu, tearOffEnabled: bool);
    pub fn QMenu_IsTearOffEnabled(self_: *const QMenu) -> bool;
    pub fn QMenu_IsTearOffMenuVisible(self_: *const QMenu) -> bool;
    pub fn QMenu_ShowTearOffMenu(self_: *mut QMenu);
    pub fn QMenu_ShowTearOffMenu2(self_: *mut QMenu, pos: *const QPoint);
    pub fn QMenu_HideTearOffMenu(self_: *mut QMenu);
    pub fn QMenu_SetDefaultAction(self_: *mut QMenu, defaultAction: *mut QAction);
    pub fn QMenu_DefaultAction(self_: *const QMenu) -> *mut QAction;
    pub fn QMenu_SetActiveAction(self_: *mut QMenu, act: *mut QAction);
    pub fn QMenu_ActiveAction(self_: *const QMenu) -> *mut QAction;
    pub fn QMenu_Popup(self_: *mut QMenu, pos: *const QPoint);
    pub fn QMenu_Exec(self_: *mut QMenu) -> *mut QAction;
    pub fn QMenu_Exec2(self_: *mut QMenu, pos: *const QPoint) -> *mut QAction;
    pub fn QMenu_Exec3(actions: libqt_list, pos: *const QPoint) -> *mut QAction;
    pub fn QMenu_SizeHint(self_: *const QMenu) -> *mut QSize;
    pub fn QMenu_ActionGeometry(self_: *const QMenu, param1: *mut QAction) -> *mut QRect;
    pub fn QMenu_ActionAt(self_: *const QMenu, param1: *const QPoint) -> *mut QAction;
    pub fn QMenu_MenuAction(self_: *const QMenu) -> *mut QAction;
    pub fn QMenu_MenuInAction(action: *const QAction) -> *mut QMenu;
    pub fn QMenu_Title(self_: *const QMenu) -> libqt_string;
    pub fn QMenu_SetTitle(self_: *mut QMenu, title: libqt_string);
    pub fn QMenu_Icon(self_: *const QMenu) -> *mut QIcon;
    pub fn QMenu_SetIcon(self_: *mut QMenu, icon: *const QIcon);
    pub fn QMenu_SetNoReplayFor(self_: *mut QMenu, widget: *mut QWidget);
    pub fn QMenu_SeparatorsCollapsible(self_: *const QMenu) -> bool;
    pub fn QMenu_SetSeparatorsCollapsible(self_: *mut QMenu, collapse: bool);
    pub fn QMenu_ToolTipsVisible(self_: *const QMenu) -> bool;
    pub fn QMenu_SetToolTipsVisible(self_: *mut QMenu, visible: bool);
    pub fn QMenu_AboutToShow(self_: *mut QMenu);
    pub fn QMenu_AboutToHide(self_: *mut QMenu);
    pub fn QMenu_Triggered(self_: *mut QMenu, action: *mut QAction);
    pub fn QMenu_Hovered(self_: *mut QMenu, action: *mut QAction);
    pub fn QMenu_ChangeEvent(self_: *mut QMenu, param1: *mut QEvent);
    pub fn QMenu_KeyPressEvent(self_: *mut QMenu, param1: *mut QKeyEvent);
    pub fn QMenu_MouseReleaseEvent(self_: *mut QMenu, param1: *mut QMouseEvent);
    pub fn QMenu_MousePressEvent(self_: *mut QMenu, param1: *mut QMouseEvent);
    pub fn QMenu_MouseMoveEvent(self_: *mut QMenu, param1: *mut QMouseEvent);
    pub fn QMenu_WheelEvent(self_: *mut QMenu, param1: *mut QWheelEvent);
    pub fn QMenu_EnterEvent(self_: *mut QMenu, param1: *mut QEnterEvent);
    pub fn QMenu_LeaveEvent(self_: *mut QMenu, param1: *mut QEvent);
    pub fn QMenu_HideEvent(self_: *mut QMenu, param1: *mut QHideEvent);
    pub fn QMenu_PaintEvent(self_: *mut QMenu, param1: *mut QPaintEvent);
    pub fn QMenu_ActionEvent(self_: *mut QMenu, param1: *mut QActionEvent);
    pub fn QMenu_TimerEvent(self_: *mut QMenu, param1: *mut QTimerEvent);
    pub fn QMenu_Event(self_: *mut QMenu, param1: *mut QEvent) -> bool;
    pub fn QMenu_FocusNextPrevChild(self_: *mut QMenu, next: bool) -> bool;
    pub fn QMenu_InitStyleOption(
        self_: *const QMenu,
        option: *mut QStyleOptionMenuItem,
        action: *const QAction,
    );
    pub fn QMenu_Popup2(self_: *mut QMenu, pos: *const QPoint, at: *mut QAction);
    pub fn QMenu_Exec22(
        self_: *mut QMenu,
        pos: *const QPoint,
        at: *mut QAction,
    ) -> *mut QAction;
    pub fn QMenu_Exec32(
        actions: libqt_list,
        pos: *const QPoint,
        at: *mut QAction,
    ) -> *mut QAction;
    pub fn QMenu_Exec4(
        actions: libqt_list,
        pos: *const QPoint,
        at: *mut QAction,
        parent: *mut QWidget,
    ) -> *mut QAction;
    pub fn QMenu_SuperMetaObject(self_: *const QMenu) -> *mut QMetaObject;
    pub fn QMenu_SuperMetacast(
        self_: *mut QMenu,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QMenu_SuperMetacall(
        self_: *mut QMenu,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QMenu_SuperSizeHint(self_: *const QMenu) -> *mut QSize;
    pub fn QMenu_SuperChangeEvent(self_: *mut QMenu, param1: *mut QEvent);
    pub fn QMenu_SuperKeyPressEvent(self_: *mut QMenu, param1: *mut QKeyEvent);
    pub fn QMenu_SuperMouseReleaseEvent(self_: *mut QMenu, param1: *mut QMouseEvent);
    pub fn QMenu_SuperMousePressEvent(self_: *mut QMenu, param1: *mut QMouseEvent);
    pub fn QMenu_SuperMouseMoveEvent(self_: *mut QMenu, param1: *mut QMouseEvent);
    pub fn QMenu_SuperWheelEvent(self_: *mut QMenu, param1: *mut QWheelEvent);
    pub fn QMenu_SuperEnterEvent(self_: *mut QMenu, param1: *mut QEnterEvent);
    pub fn QMenu_SuperLeaveEvent(self_: *mut QMenu, param1: *mut QEvent);
    pub fn QMenu_SuperHideEvent(self_: *mut QMenu, param1: *mut QHideEvent);
    pub fn QMenu_SuperPaintEvent(self_: *mut QMenu, param1: *mut QPaintEvent);
    pub fn QMenu_SuperActionEvent(self_: *mut QMenu, param1: *mut QActionEvent);
    pub fn QMenu_SuperTimerEvent(self_: *mut QMenu, param1: *mut QTimerEvent);
    pub fn QMenu_SuperEvent(self_: *mut QMenu, param1: *mut QEvent) -> bool;
    pub fn QMenu_SuperFocusNextPrevChild(self_: *mut QMenu, next: bool) -> bool;
    pub fn QMenu_SuperInitStyleOption(
        self_: *const QMenu,
        option: *mut QStyleOptionMenuItem,
        action: *const QAction,
    );
    pub fn QMenu_DevType(self_: *const QMenu) -> ::std::os::raw::c_int;
    pub fn QMenu_SuperDevType(self_: *const QMenu) -> ::std::os::raw::c_int;
    pub fn QMenu_SetVisible(self_: *mut QMenu, visible: bool);
    pub fn QMenu_SuperSetVisible(self_: *mut QMenu, visible: bool);
    pub fn QMenu_MinimumSizeHint(self_: *const QMenu) -> *mut QSize;
    pub fn QMenu_SuperMinimumSizeHint(self_: *const QMenu) -> *mut QSize;
    pub fn QMenu_HeightForWidth(
        self_: *const QMenu,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QMenu_SuperHeightForWidth(
        self_: *const QMenu,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QMenu_HasHeightForWidth(self_: *const QMenu) -> bool;
    pub fn QMenu_SuperHasHeightForWidth(self_: *const QMenu) -> bool;
    pub fn QMenu_PaintEngine(self_: *const QMenu) -> *mut QPaintEngine;
    pub fn QMenu_SuperPaintEngine(self_: *const QMenu) -> *mut QPaintEngine;
    pub fn QMenu_MouseDoubleClickEvent(self_: *mut QMenu, event: *mut QMouseEvent);
    pub fn QMenu_SuperMouseDoubleClickEvent(self_: *mut QMenu, event: *mut QMouseEvent);
    pub fn QMenu_KeyReleaseEvent(self_: *mut QMenu, event: *mut QKeyEvent);
    pub fn QMenu_SuperKeyReleaseEvent(self_: *mut QMenu, event: *mut QKeyEvent);
    pub fn QMenu_FocusInEvent(self_: *mut QMenu, event: *mut QFocusEvent);
    pub fn QMenu_SuperFocusInEvent(self_: *mut QMenu, event: *mut QFocusEvent);
    pub fn QMenu_FocusOutEvent(self_: *mut QMenu, event: *mut QFocusEvent);
    pub fn QMenu_SuperFocusOutEvent(self_: *mut QMenu, event: *mut QFocusEvent);
    pub fn QMenu_MoveEvent(self_: *mut QMenu, event: *mut QMoveEvent);
    pub fn QMenu_SuperMoveEvent(self_: *mut QMenu, event: *mut QMoveEvent);
    pub fn QMenu_ResizeEvent(self_: *mut QMenu, event: *mut QResizeEvent);
    pub fn QMenu_SuperResizeEvent(self_: *mut QMenu, event: *mut QResizeEvent);
    pub fn QMenu_CloseEvent(self_: *mut QMenu, event: *mut QCloseEvent);
    pub fn QMenu_SuperCloseEvent(self_: *mut QMenu, event: *mut QCloseEvent);
    pub fn QMenu_ContextMenuEvent(self_: *mut QMenu, event: *mut QContextMenuEvent);
    pub fn QMenu_SuperContextMenuEvent(self_: *mut QMenu, event: *mut QContextMenuEvent);
    pub fn QMenu_TabletEvent(self_: *mut QMenu, event: *mut QTabletEvent);
    pub fn QMenu_SuperTabletEvent(self_: *mut QMenu, event: *mut QTabletEvent);
    pub fn QMenu_DragEnterEvent(self_: *mut QMenu, event: *mut QDragEnterEvent);
    pub fn QMenu_SuperDragEnterEvent(self_: *mut QMenu, event: *mut QDragEnterEvent);
    pub fn QMenu_DragMoveEvent(self_: *mut QMenu, event: *mut QDragMoveEvent);
    pub fn QMenu_SuperDragMoveEvent(self_: *mut QMenu, event: *mut QDragMoveEvent);
    pub fn QMenu_DragLeaveEvent(self_: *mut QMenu, event: *mut QDragLeaveEvent);
    pub fn QMenu_SuperDragLeaveEvent(self_: *mut QMenu, event: *mut QDragLeaveEvent);
    pub fn QMenu_DropEvent(self_: *mut QMenu, event: *mut QDropEvent);
    pub fn QMenu_SuperDropEvent(self_: *mut QMenu, event: *mut QDropEvent);
    pub fn QMenu_ShowEvent(self_: *mut QMenu, event: *mut QShowEvent);
    pub fn QMenu_SuperShowEvent(self_: *mut QMenu, event: *mut QShowEvent);
    pub fn QMenu_NativeEvent(
        self_: *mut QMenu,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QMenu_SuperNativeEvent(
        self_: *mut QMenu,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QMenu_Metric(
        self_: *const QMenu,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QMenu_SuperMetric(
        self_: *const QMenu,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QMenu_InitPainter(self_: *const QMenu, painter: *mut QPainter);
    pub fn QMenu_SuperInitPainter(self_: *const QMenu, painter: *mut QPainter);
    pub fn QMenu_Redirected(
        self_: *const QMenu,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QMenu_SuperRedirected(
        self_: *const QMenu,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QMenu_SharedPainter(self_: *const QMenu) -> *mut QPainter;
    pub fn QMenu_SuperSharedPainter(self_: *const QMenu) -> *mut QPainter;
    pub fn QMenu_InputMethodEvent(self_: *mut QMenu, param1: *mut QInputMethodEvent);
    pub fn QMenu_SuperInputMethodEvent(
        self_: *mut QMenu,
        param1: *mut QInputMethodEvent,
    );
    pub fn QMenu_InputMethodQuery(
        self_: *const QMenu,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QMenu_SuperInputMethodQuery(
        self_: *const QMenu,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QMenu_EventFilter(
        self_: *mut QMenu,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QMenu_SuperEventFilter(
        self_: *mut QMenu,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QMenu_ChildEvent(self_: *mut QMenu, event: *mut QChildEvent);
    pub fn QMenu_SuperChildEvent(self_: *mut QMenu, event: *mut QChildEvent);
    pub fn QMenu_CustomEvent(self_: *mut QMenu, event: *mut QEvent);
    pub fn QMenu_SuperCustomEvent(self_: *mut QMenu, event: *mut QEvent);
    pub fn QMenu_ConnectNotify(self_: *mut QMenu, signal: *const QMetaMethod);
    pub fn QMenu_SuperConnectNotify(self_: *mut QMenu, signal: *const QMetaMethod);
    pub fn QMenu_DisconnectNotify(self_: *mut QMenu, signal: *const QMetaMethod);
    pub fn QMenu_SuperDisconnectNotify(self_: *mut QMenu, signal: *const QMetaMethod);
    pub fn QMenu_ColumnCount(self_: *const QMenu) -> ::std::os::raw::c_int;
    pub fn QMenu_UpdateMicroFocus(self_: *mut QMenu);
    pub fn QMenu_Create(self_: *mut QMenu);
    pub fn QMenu_Destroy(self_: *mut QMenu);
    pub fn QMenu_FocusNextChild(self_: *mut QMenu) -> bool;
    pub fn QMenu_FocusPreviousChild(self_: *mut QMenu) -> bool;
    pub fn QMenu_Sender(self_: *const QMenu) -> *mut QObject;
    pub fn QMenu_SenderSignalIndex(self_: *const QMenu) -> ::std::os::raw::c_int;
    pub fn QMenu_Receivers(
        self_: *const QMenu,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QMenu_IsSignalConnected(
        self_: *const QMenu,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QMenu_GetDecodedMetricF(
        self_: *const QMenu,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QMenu_Delete(self_: *mut QMenu);
    pub fn QDialog_New(parent: *mut QWidget) -> *mut QDialog;
    pub fn QDialog_New2() -> *mut QDialog;
    pub fn QDialog_New3(parent: *mut QWidget, f: ::std::os::raw::c_int) -> *mut QDialog;
    pub fn QDialog_MetaObject(self_: *const QDialog) -> *mut QMetaObject;
    pub fn QDialog_Metacast(
        self_: *mut QDialog,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QDialog_Metacall(
        self_: *mut QDialog,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QDialog_Result(self_: *const QDialog) -> ::std::os::raw::c_int;
    pub fn QDialog_SetVisible(self_: *mut QDialog, visible: bool);
    pub fn QDialog_SizeHint(self_: *const QDialog) -> *mut QSize;
    pub fn QDialog_MinimumSizeHint(self_: *const QDialog) -> *mut QSize;
    pub fn QDialog_SetSizeGripEnabled(self_: *mut QDialog, sizeGripEnabled: bool);
    pub fn QDialog_IsSizeGripEnabled(self_: *const QDialog) -> bool;
    pub fn QDialog_SetModal(self_: *mut QDialog, modal: bool);
    pub fn QDialog_SetResult(self_: *mut QDialog, r: ::std::os::raw::c_int);
    pub fn QDialog_Finished(self_: *mut QDialog, result: ::std::os::raw::c_int);
    pub fn QDialog_Accepted(self_: *mut QDialog);
    pub fn QDialog_Rejected(self_: *mut QDialog);
    pub fn QDialog_Open(self_: *mut QDialog);
    pub fn QDialog_Exec(self_: *mut QDialog) -> ::std::os::raw::c_int;
    pub fn QDialog_Done(self_: *mut QDialog, param1: ::std::os::raw::c_int);
    pub fn QDialog_Accept(self_: *mut QDialog);
    pub fn QDialog_Reject(self_: *mut QDialog);
    pub fn QDialog_KeyPressEvent(self_: *mut QDialog, param1: *mut QKeyEvent);
    pub fn QDialog_CloseEvent(self_: *mut QDialog, param1: *mut QCloseEvent);
    pub fn QDialog_ShowEvent(self_: *mut QDialog, param1: *mut QShowEvent);
    pub fn QDialog_ResizeEvent(self_: *mut QDialog, param1: *mut QResizeEvent);
    pub fn QDialog_ContextMenuEvent(self_: *mut QDialog, param1: *mut QContextMenuEvent);
    pub fn QDialog_EventFilter(
        self_: *mut QDialog,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn QDialog_SuperMetaObject(self_: *const QDialog) -> *mut QMetaObject;
    pub fn QDialog_SuperMetacast(
        self_: *mut QDialog,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QDialog_SuperMetacall(
        self_: *mut QDialog,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QDialog_SuperSetVisible(self_: *mut QDialog, visible: bool);
    pub fn QDialog_SuperSizeHint(self_: *const QDialog) -> *mut QSize;
    pub fn QDialog_SuperMinimumSizeHint(self_: *const QDialog) -> *mut QSize;
    pub fn QDialog_SuperOpen(self_: *mut QDialog);
    pub fn QDialog_SuperExec(self_: *mut QDialog) -> ::std::os::raw::c_int;
    pub fn QDialog_SuperDone(self_: *mut QDialog, param1: ::std::os::raw::c_int);
    pub fn QDialog_SuperAccept(self_: *mut QDialog);
    pub fn QDialog_SuperReject(self_: *mut QDialog);
    pub fn QDialog_SuperKeyPressEvent(self_: *mut QDialog, param1: *mut QKeyEvent);
    pub fn QDialog_SuperCloseEvent(self_: *mut QDialog, param1: *mut QCloseEvent);
    pub fn QDialog_SuperShowEvent(self_: *mut QDialog, param1: *mut QShowEvent);
    pub fn QDialog_SuperResizeEvent(self_: *mut QDialog, param1: *mut QResizeEvent);
    pub fn QDialog_SuperContextMenuEvent(
        self_: *mut QDialog,
        param1: *mut QContextMenuEvent,
    );
    pub fn QDialog_SuperEventFilter(
        self_: *mut QDialog,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn QDialog_DevType(self_: *const QDialog) -> ::std::os::raw::c_int;
    pub fn QDialog_SuperDevType(self_: *const QDialog) -> ::std::os::raw::c_int;
    pub fn QDialog_HeightForWidth(
        self_: *const QDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QDialog_SuperHeightForWidth(
        self_: *const QDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QDialog_HasHeightForWidth(self_: *const QDialog) -> bool;
    pub fn QDialog_SuperHasHeightForWidth(self_: *const QDialog) -> bool;
    pub fn QDialog_PaintEngine(self_: *const QDialog) -> *mut QPaintEngine;
    pub fn QDialog_SuperPaintEngine(self_: *const QDialog) -> *mut QPaintEngine;
    pub fn QDialog_Event(self_: *mut QDialog, event: *mut QEvent) -> bool;
    pub fn QDialog_SuperEvent(self_: *mut QDialog, event: *mut QEvent) -> bool;
    pub fn QDialog_MousePressEvent(self_: *mut QDialog, event: *mut QMouseEvent);
    pub fn QDialog_SuperMousePressEvent(self_: *mut QDialog, event: *mut QMouseEvent);
    pub fn QDialog_MouseReleaseEvent(self_: *mut QDialog, event: *mut QMouseEvent);
    pub fn QDialog_SuperMouseReleaseEvent(self_: *mut QDialog, event: *mut QMouseEvent);
    pub fn QDialog_MouseDoubleClickEvent(self_: *mut QDialog, event: *mut QMouseEvent);
    pub fn QDialog_SuperMouseDoubleClickEvent(
        self_: *mut QDialog,
        event: *mut QMouseEvent,
    );
    pub fn QDialog_MouseMoveEvent(self_: *mut QDialog, event: *mut QMouseEvent);
    pub fn QDialog_SuperMouseMoveEvent(self_: *mut QDialog, event: *mut QMouseEvent);
    pub fn QDialog_WheelEvent(self_: *mut QDialog, event: *mut QWheelEvent);
    pub fn QDialog_SuperWheelEvent(self_: *mut QDialog, event: *mut QWheelEvent);
    pub fn QDialog_KeyReleaseEvent(self_: *mut QDialog, event: *mut QKeyEvent);
    pub fn QDialog_SuperKeyReleaseEvent(self_: *mut QDialog, event: *mut QKeyEvent);
    pub fn QDialog_FocusInEvent(self_: *mut QDialog, event: *mut QFocusEvent);
    pub fn QDialog_SuperFocusInEvent(self_: *mut QDialog, event: *mut QFocusEvent);
    pub fn QDialog_FocusOutEvent(self_: *mut QDialog, event: *mut QFocusEvent);
    pub fn QDialog_SuperFocusOutEvent(self_: *mut QDialog, event: *mut QFocusEvent);
    pub fn QDialog_EnterEvent(self_: *mut QDialog, event: *mut QEnterEvent);
    pub fn QDialog_SuperEnterEvent(self_: *mut QDialog, event: *mut QEnterEvent);
    pub fn QDialog_LeaveEvent(self_: *mut QDialog, event: *mut QEvent);
    pub fn QDialog_SuperLeaveEvent(self_: *mut QDialog, event: *mut QEvent);
    pub fn QDialog_PaintEvent(self_: *mut QDialog, event: *mut QPaintEvent);
    pub fn QDialog_SuperPaintEvent(self_: *mut QDialog, event: *mut QPaintEvent);
    pub fn QDialog_MoveEvent(self_: *mut QDialog, event: *mut QMoveEvent);
    pub fn QDialog_SuperMoveEvent(self_: *mut QDialog, event: *mut QMoveEvent);
    pub fn QDialog_TabletEvent(self_: *mut QDialog, event: *mut QTabletEvent);
    pub fn QDialog_SuperTabletEvent(self_: *mut QDialog, event: *mut QTabletEvent);
    pub fn QDialog_ActionEvent(self_: *mut QDialog, event: *mut QActionEvent);
    pub fn QDialog_SuperActionEvent(self_: *mut QDialog, event: *mut QActionEvent);
    pub fn QDialog_DragEnterEvent(self_: *mut QDialog, event: *mut QDragEnterEvent);
    pub fn QDialog_SuperDragEnterEvent(self_: *mut QDialog, event: *mut QDragEnterEvent);
    pub fn QDialog_DragMoveEvent(self_: *mut QDialog, event: *mut QDragMoveEvent);
    pub fn QDialog_SuperDragMoveEvent(self_: *mut QDialog, event: *mut QDragMoveEvent);
    pub fn QDialog_DragLeaveEvent(self_: *mut QDialog, event: *mut QDragLeaveEvent);
    pub fn QDialog_SuperDragLeaveEvent(self_: *mut QDialog, event: *mut QDragLeaveEvent);
    pub fn QDialog_DropEvent(self_: *mut QDialog, event: *mut QDropEvent);
    pub fn QDialog_SuperDropEvent(self_: *mut QDialog, event: *mut QDropEvent);
    pub fn QDialog_HideEvent(self_: *mut QDialog, event: *mut QHideEvent);
    pub fn QDialog_SuperHideEvent(self_: *mut QDialog, event: *mut QHideEvent);
    pub fn QDialog_NativeEvent(
        self_: *mut QDialog,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QDialog_SuperNativeEvent(
        self_: *mut QDialog,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QDialog_ChangeEvent(self_: *mut QDialog, param1: *mut QEvent);
    pub fn QDialog_SuperChangeEvent(self_: *mut QDialog, param1: *mut QEvent);
    pub fn QDialog_Metric(
        self_: *const QDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QDialog_SuperMetric(
        self_: *const QDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QDialog_InitPainter(self_: *const QDialog, painter: *mut QPainter);
    pub fn QDialog_SuperInitPainter(self_: *const QDialog, painter: *mut QPainter);
    pub fn QDialog_Redirected(
        self_: *const QDialog,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QDialog_SuperRedirected(
        self_: *const QDialog,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QDialog_SharedPainter(self_: *const QDialog) -> *mut QPainter;
    pub fn QDialog_SuperSharedPainter(self_: *const QDialog) -> *mut QPainter;
    pub fn QDialog_InputMethodEvent(self_: *mut QDialog, param1: *mut QInputMethodEvent);
    pub fn QDialog_SuperInputMethodEvent(
        self_: *mut QDialog,
        param1: *mut QInputMethodEvent,
    );
    pub fn QDialog_InputMethodQuery(
        self_: *const QDialog,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QDialog_SuperInputMethodQuery(
        self_: *const QDialog,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QDialog_FocusNextPrevChild(self_: *mut QDialog, next: bool) -> bool;
    pub fn QDialog_SuperFocusNextPrevChild(self_: *mut QDialog, next: bool) -> bool;
    pub fn QDialog_TimerEvent(self_: *mut QDialog, event: *mut QTimerEvent);
    pub fn QDialog_SuperTimerEvent(self_: *mut QDialog, event: *mut QTimerEvent);
    pub fn QDialog_ChildEvent(self_: *mut QDialog, event: *mut QChildEvent);
    pub fn QDialog_SuperChildEvent(self_: *mut QDialog, event: *mut QChildEvent);
    pub fn QDialog_CustomEvent(self_: *mut QDialog, event: *mut QEvent);
    pub fn QDialog_SuperCustomEvent(self_: *mut QDialog, event: *mut QEvent);
    pub fn QDialog_ConnectNotify(self_: *mut QDialog, signal: *const QMetaMethod);
    pub fn QDialog_SuperConnectNotify(self_: *mut QDialog, signal: *const QMetaMethod);
    pub fn QDialog_DisconnectNotify(self_: *mut QDialog, signal: *const QMetaMethod);
    pub fn QDialog_SuperDisconnectNotify(
        self_: *mut QDialog,
        signal: *const QMetaMethod,
    );
    pub fn QDialog_AdjustPosition(self_: *mut QDialog, param1: *mut QWidget);
    pub fn QDialog_UpdateMicroFocus(self_: *mut QDialog);
    pub fn QDialog_Create(self_: *mut QDialog);
    pub fn QDialog_Destroy(self_: *mut QDialog);
    pub fn QDialog_FocusNextChild(self_: *mut QDialog) -> bool;
    pub fn QDialog_FocusPreviousChild(self_: *mut QDialog) -> bool;
    pub fn QDialog_Sender(self_: *const QDialog) -> *mut QObject;
    pub fn QDialog_SenderSignalIndex(self_: *const QDialog) -> ::std::os::raw::c_int;
    pub fn QDialog_Receivers(
        self_: *const QDialog,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QDialog_IsSignalConnected(
        self_: *const QDialog,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QDialog_GetDecodedMetricF(
        self_: *const QDialog,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QDialog_Delete(self_: *mut QDialog);
    pub fn QFileDialog_New(parent: *mut QWidget) -> *mut QFileDialog;
    pub fn QFileDialog_New2(
        parent: *mut QWidget,
        f: ::std::os::raw::c_int,
    ) -> *mut QFileDialog;
    pub fn QFileDialog_New3() -> *mut QFileDialog;
    pub fn QFileDialog_New4(
        parent: *mut QWidget,
        caption: libqt_string,
    ) -> *mut QFileDialog;
    pub fn QFileDialog_New5(
        parent: *mut QWidget,
        caption: libqt_string,
        directory: libqt_string,
    ) -> *mut QFileDialog;
    pub fn QFileDialog_New6(
        parent: *mut QWidget,
        caption: libqt_string,
        directory: libqt_string,
        filter: libqt_string,
    ) -> *mut QFileDialog;
    pub fn QFileDialog_MetaObject(self_: *const QFileDialog) -> *mut QMetaObject;
    pub fn QFileDialog_Metacast(
        self_: *mut QFileDialog,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QFileDialog_Metacall(
        self_: *mut QFileDialog,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QFileDialog_SetDirectory(self_: *mut QFileDialog, directory: libqt_string);
    pub fn QFileDialog_SetDirectory2(self_: *mut QFileDialog, directory: *const QDir);
    pub fn QFileDialog_Directory(self_: *const QFileDialog) -> *mut QDir;
    pub fn QFileDialog_SetDirectoryUrl(self_: *mut QFileDialog, directory: *const QUrl);
    pub fn QFileDialog_DirectoryUrl(self_: *const QFileDialog) -> *mut QUrl;
    pub fn QFileDialog_SelectFile(self_: *mut QFileDialog, filename: libqt_string);
    pub fn QFileDialog_SelectedFiles(self_: *const QFileDialog) -> libqt_list;
    pub fn QFileDialog_SelectUrl(self_: *mut QFileDialog, url: *const QUrl);
    pub fn QFileDialog_SelectedUrls(self_: *const QFileDialog) -> libqt_list;
    pub fn QFileDialog_SetNameFilter(self_: *mut QFileDialog, filter: libqt_string);
    pub fn QFileDialog_SetNameFilters(self_: *mut QFileDialog, filters: libqt_list);
    pub fn QFileDialog_NameFilters(self_: *const QFileDialog) -> libqt_list;
    pub fn QFileDialog_SelectNameFilter(self_: *mut QFileDialog, filter: libqt_string);
    pub fn QFileDialog_SelectedMimeTypeFilter(self_: *const QFileDialog) -> libqt_string;
    pub fn QFileDialog_SelectedNameFilter(self_: *const QFileDialog) -> libqt_string;
    pub fn QFileDialog_SetMimeTypeFilters(self_: *mut QFileDialog, filters: libqt_list);
    pub fn QFileDialog_MimeTypeFilters(self_: *const QFileDialog) -> libqt_list;
    pub fn QFileDialog_SelectMimeTypeFilter(
        self_: *mut QFileDialog,
        filter: libqt_string,
    );
    pub fn QFileDialog_Filter(self_: *const QFileDialog) -> ::std::os::raw::c_int;
    pub fn QFileDialog_SetFilter(
        self_: *mut QFileDialog,
        filters: ::std::os::raw::c_int,
    );
    pub fn QFileDialog_SetViewMode(self_: *mut QFileDialog, mode: ::std::os::raw::c_int);
    pub fn QFileDialog_ViewMode(self_: *const QFileDialog) -> ::std::os::raw::c_int;
    pub fn QFileDialog_SetFileMode(self_: *mut QFileDialog, mode: ::std::os::raw::c_int);
    pub fn QFileDialog_FileMode(self_: *const QFileDialog) -> ::std::os::raw::c_int;
    pub fn QFileDialog_SetAcceptMode(
        self_: *mut QFileDialog,
        mode: ::std::os::raw::c_int,
    );
    pub fn QFileDialog_AcceptMode(self_: *const QFileDialog) -> ::std::os::raw::c_int;
    pub fn QFileDialog_SetSidebarUrls(self_: *mut QFileDialog, urls: libqt_list);
    pub fn QFileDialog_SidebarUrls(self_: *const QFileDialog) -> libqt_list;
    pub fn QFileDialog_SaveState(self_: *const QFileDialog) -> libqt_string;
    pub fn QFileDialog_RestoreState(
        self_: *mut QFileDialog,
        state: libqt_string,
    ) -> bool;
    pub fn QFileDialog_SetDefaultSuffix(self_: *mut QFileDialog, suffix: libqt_string);
    pub fn QFileDialog_DefaultSuffix(self_: *const QFileDialog) -> libqt_string;
    pub fn QFileDialog_SetHistory(self_: *mut QFileDialog, paths: libqt_list);
    pub fn QFileDialog_History(self_: *const QFileDialog) -> libqt_list;
    pub fn QFileDialog_SetItemDelegate(
        self_: *mut QFileDialog,
        delegate: *mut QAbstractItemDelegate,
    );
    pub fn QFileDialog_ItemDelegate(
        self_: *const QFileDialog,
    ) -> *mut QAbstractItemDelegate;
    pub fn QFileDialog_SetIconProvider(
        self_: *mut QFileDialog,
        provider: *mut QAbstractFileIconProvider,
    );
    pub fn QFileDialog_IconProvider(
        self_: *const QFileDialog,
    ) -> *mut QAbstractFileIconProvider;
    pub fn QFileDialog_SetLabelText(
        self_: *mut QFileDialog,
        label: ::std::os::raw::c_int,
        text: libqt_string,
    );
    pub fn QFileDialog_LabelText(
        self_: *const QFileDialog,
        label: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QFileDialog_SetSupportedSchemes(self_: *mut QFileDialog, schemes: libqt_list);
    pub fn QFileDialog_SupportedSchemes(self_: *const QFileDialog) -> libqt_list;
    pub fn QFileDialog_SetProxyModel(
        self_: *mut QFileDialog,
        model: *mut QAbstractProxyModel,
    );
    pub fn QFileDialog_ProxyModel(self_: *const QFileDialog) -> *mut QAbstractProxyModel;
    pub fn QFileDialog_SetOption(self_: *mut QFileDialog, option: ::std::os::raw::c_int);
    pub fn QFileDialog_TestOption(
        self_: *const QFileDialog,
        option: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QFileDialog_SetOptions(
        self_: *mut QFileDialog,
        options: ::std::os::raw::c_int,
    );
    pub fn QFileDialog_Options(self_: *const QFileDialog) -> ::std::os::raw::c_int;
    pub fn QFileDialog_SetVisible(self_: *mut QFileDialog, visible: bool);
    pub fn QFileDialog_FileSelected(self_: *mut QFileDialog, file: libqt_string);
    pub fn QFileDialog_FilesSelected(self_: *mut QFileDialog, files: libqt_list);
    pub fn QFileDialog_CurrentChanged(self_: *mut QFileDialog, path: libqt_string);
    pub fn QFileDialog_DirectoryEntered(
        self_: *mut QFileDialog,
        directory: libqt_string,
    );
    pub fn QFileDialog_UrlSelected(self_: *mut QFileDialog, url: *const QUrl);
    pub fn QFileDialog_UrlsSelected(self_: *mut QFileDialog, urls: libqt_list);
    pub fn QFileDialog_CurrentUrlChanged(self_: *mut QFileDialog, url: *const QUrl);
    pub fn QFileDialog_DirectoryUrlEntered(
        self_: *mut QFileDialog,
        directory: *const QUrl,
    );
    pub fn QFileDialog_FilterSelected(self_: *mut QFileDialog, filter: libqt_string);
    pub fn QFileDialog_GetOpenFileName() -> libqt_string;
    pub fn QFileDialog_GetOpenFileUrl() -> *mut QUrl;
    pub fn QFileDialog_GetSaveFileName() -> libqt_string;
    pub fn QFileDialog_GetSaveFileUrl() -> *mut QUrl;
    pub fn QFileDialog_GetExistingDirectory() -> libqt_string;
    pub fn QFileDialog_GetExistingDirectoryUrl() -> *mut QUrl;
    pub fn QFileDialog_GetOpenFileNames() -> libqt_list;
    pub fn QFileDialog_GetOpenFileUrls() -> libqt_list;
    pub fn QFileDialog_GetOpenFileContent(
        nameFilter: libqt_string,
        fileContentsReady: isize,
    );
    pub fn QFileDialog_SaveFileContent(
        fileContent: libqt_string,
        fileNameHint: libqt_string,
    );
    pub fn QFileDialog_Done(self_: *mut QFileDialog, result: ::std::os::raw::c_int);
    pub fn QFileDialog_Accept(self_: *mut QFileDialog);
    pub fn QFileDialog_ChangeEvent(self_: *mut QFileDialog, e: *mut QEvent);
    pub fn QFileDialog_SetOption2(
        self_: *mut QFileDialog,
        option: ::std::os::raw::c_int,
        on: bool,
    );
    pub fn QFileDialog_GetOpenFileName1(parent: *mut QWidget) -> libqt_string;
    pub fn QFileDialog_GetOpenFileName2(
        parent: *mut QWidget,
        caption: libqt_string,
    ) -> libqt_string;
    pub fn QFileDialog_GetOpenFileName3(
        parent: *mut QWidget,
        caption: libqt_string,
        dir: libqt_string,
    ) -> libqt_string;
    pub fn QFileDialog_GetOpenFileName4(
        parent: *mut QWidget,
        caption: libqt_string,
        dir: libqt_string,
        filter: libqt_string,
    ) -> libqt_string;
    pub fn QFileDialog_GetOpenFileUrl1(parent: *mut QWidget) -> *mut QUrl;
    pub fn QFileDialog_GetOpenFileUrl2(
        parent: *mut QWidget,
        caption: libqt_string,
    ) -> *mut QUrl;
    pub fn QFileDialog_GetOpenFileUrl3(
        parent: *mut QWidget,
        caption: libqt_string,
        dir: *const QUrl,
    ) -> *mut QUrl;
    pub fn QFileDialog_GetOpenFileUrl4(
        parent: *mut QWidget,
        caption: libqt_string,
        dir: *const QUrl,
        filter: libqt_string,
    ) -> *mut QUrl;
    pub fn QFileDialog_GetSaveFileName1(parent: *mut QWidget) -> libqt_string;
    pub fn QFileDialog_GetSaveFileName2(
        parent: *mut QWidget,
        caption: libqt_string,
    ) -> libqt_string;
    pub fn QFileDialog_GetSaveFileName3(
        parent: *mut QWidget,
        caption: libqt_string,
        dir: libqt_string,
    ) -> libqt_string;
    pub fn QFileDialog_GetSaveFileName4(
        parent: *mut QWidget,
        caption: libqt_string,
        dir: libqt_string,
        filter: libqt_string,
    ) -> libqt_string;
    pub fn QFileDialog_GetSaveFileUrl1(parent: *mut QWidget) -> *mut QUrl;
    pub fn QFileDialog_GetSaveFileUrl2(
        parent: *mut QWidget,
        caption: libqt_string,
    ) -> *mut QUrl;
    pub fn QFileDialog_GetSaveFileUrl3(
        parent: *mut QWidget,
        caption: libqt_string,
        dir: *const QUrl,
    ) -> *mut QUrl;
    pub fn QFileDialog_GetSaveFileUrl4(
        parent: *mut QWidget,
        caption: libqt_string,
        dir: *const QUrl,
        filter: libqt_string,
    ) -> *mut QUrl;
    pub fn QFileDialog_GetExistingDirectory1(parent: *mut QWidget) -> libqt_string;
    pub fn QFileDialog_GetExistingDirectory2(
        parent: *mut QWidget,
        caption: libqt_string,
    ) -> libqt_string;
    pub fn QFileDialog_GetExistingDirectory3(
        parent: *mut QWidget,
        caption: libqt_string,
        dir: libqt_string,
    ) -> libqt_string;
    pub fn QFileDialog_GetExistingDirectory4(
        parent: *mut QWidget,
        caption: libqt_string,
        dir: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QFileDialog_GetExistingDirectoryUrl1(parent: *mut QWidget) -> *mut QUrl;
    pub fn QFileDialog_GetExistingDirectoryUrl2(
        parent: *mut QWidget,
        caption: libqt_string,
    ) -> *mut QUrl;
    pub fn QFileDialog_GetExistingDirectoryUrl3(
        parent: *mut QWidget,
        caption: libqt_string,
        dir: *const QUrl,
    ) -> *mut QUrl;
    pub fn QFileDialog_GetExistingDirectoryUrl4(
        parent: *mut QWidget,
        caption: libqt_string,
        dir: *const QUrl,
        options: ::std::os::raw::c_int,
    ) -> *mut QUrl;
    pub fn QFileDialog_GetExistingDirectoryUrl5(
        parent: *mut QWidget,
        caption: libqt_string,
        dir: *const QUrl,
        options: ::std::os::raw::c_int,
        supportedSchemes: libqt_list,
    ) -> *mut QUrl;
    pub fn QFileDialog_GetOpenFileNames1(parent: *mut QWidget) -> libqt_list;
    pub fn QFileDialog_GetOpenFileNames2(
        parent: *mut QWidget,
        caption: libqt_string,
    ) -> libqt_list;
    pub fn QFileDialog_GetOpenFileNames3(
        parent: *mut QWidget,
        caption: libqt_string,
        dir: libqt_string,
    ) -> libqt_list;
    pub fn QFileDialog_GetOpenFileNames4(
        parent: *mut QWidget,
        caption: libqt_string,
        dir: libqt_string,
        filter: libqt_string,
    ) -> libqt_list;
    pub fn QFileDialog_GetOpenFileUrls1(parent: *mut QWidget) -> libqt_list;
    pub fn QFileDialog_GetOpenFileUrls2(
        parent: *mut QWidget,
        caption: libqt_string,
    ) -> libqt_list;
    pub fn QFileDialog_GetOpenFileUrls3(
        parent: *mut QWidget,
        caption: libqt_string,
        dir: *const QUrl,
    ) -> libqt_list;
    pub fn QFileDialog_GetOpenFileUrls4(
        parent: *mut QWidget,
        caption: libqt_string,
        dir: *const QUrl,
        filter: libqt_string,
    ) -> libqt_list;
    pub fn QFileDialog_GetOpenFileContent3(
        nameFilter: libqt_string,
        fileContentsReady: isize,
        parent: *mut QWidget,
    );
    pub fn QFileDialog_SaveFileContent3(
        fileContent: libqt_string,
        fileNameHint: libqt_string,
        parent: *mut QWidget,
    );
    pub fn QFileDialog_SuperMetaObject(self_: *const QFileDialog) -> *mut QMetaObject;
    pub fn QFileDialog_SuperMetacast(
        self_: *mut QFileDialog,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QFileDialog_SuperMetacall(
        self_: *mut QFileDialog,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QFileDialog_SuperSetVisible(self_: *mut QFileDialog, visible: bool);
    pub fn QFileDialog_SuperDone(self_: *mut QFileDialog, result: ::std::os::raw::c_int);
    pub fn QFileDialog_SuperAccept(self_: *mut QFileDialog);
    pub fn QFileDialog_SuperChangeEvent(self_: *mut QFileDialog, e: *mut QEvent);
    pub fn QFileDialog_SizeHint(self_: *const QFileDialog) -> *mut QSize;
    pub fn QFileDialog_SuperSizeHint(self_: *const QFileDialog) -> *mut QSize;
    pub fn QFileDialog_MinimumSizeHint(self_: *const QFileDialog) -> *mut QSize;
    pub fn QFileDialog_SuperMinimumSizeHint(self_: *const QFileDialog) -> *mut QSize;
    pub fn QFileDialog_Open(self_: *mut QFileDialog);
    pub fn QFileDialog_SuperOpen(self_: *mut QFileDialog);
    pub fn QFileDialog_Exec(self_: *mut QFileDialog) -> ::std::os::raw::c_int;
    pub fn QFileDialog_SuperExec(self_: *mut QFileDialog) -> ::std::os::raw::c_int;
    pub fn QFileDialog_Reject(self_: *mut QFileDialog);
    pub fn QFileDialog_SuperReject(self_: *mut QFileDialog);
    pub fn QFileDialog_KeyPressEvent(self_: *mut QFileDialog, param1: *mut QKeyEvent);
    pub fn QFileDialog_SuperKeyPressEvent(
        self_: *mut QFileDialog,
        param1: *mut QKeyEvent,
    );
    pub fn QFileDialog_CloseEvent(self_: *mut QFileDialog, param1: *mut QCloseEvent);
    pub fn QFileDialog_SuperCloseEvent(
        self_: *mut QFileDialog,
        param1: *mut QCloseEvent,
    );
    pub fn QFileDialog_ShowEvent(self_: *mut QFileDialog, param1: *mut QShowEvent);
    pub fn QFileDialog_SuperShowEvent(self_: *mut QFileDialog, param1: *mut QShowEvent);
    pub fn QFileDialog_ResizeEvent(self_: *mut QFileDialog, param1: *mut QResizeEvent);
    pub fn QFileDialog_SuperResizeEvent(
        self_: *mut QFileDialog,
        param1: *mut QResizeEvent,
    );
    pub fn QFileDialog_ContextMenuEvent(
        self_: *mut QFileDialog,
        param1: *mut QContextMenuEvent,
    );
    pub fn QFileDialog_SuperContextMenuEvent(
        self_: *mut QFileDialog,
        param1: *mut QContextMenuEvent,
    );
    pub fn QFileDialog_EventFilter(
        self_: *mut QFileDialog,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn QFileDialog_SuperEventFilter(
        self_: *mut QFileDialog,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn QFileDialog_DevType(self_: *const QFileDialog) -> ::std::os::raw::c_int;
    pub fn QFileDialog_SuperDevType(self_: *const QFileDialog) -> ::std::os::raw::c_int;
    pub fn QFileDialog_HeightForWidth(
        self_: *const QFileDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QFileDialog_SuperHeightForWidth(
        self_: *const QFileDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QFileDialog_HasHeightForWidth(self_: *const QFileDialog) -> bool;
    pub fn QFileDialog_SuperHasHeightForWidth(self_: *const QFileDialog) -> bool;
    pub fn QFileDialog_PaintEngine(self_: *const QFileDialog) -> *mut QPaintEngine;
    pub fn QFileDialog_SuperPaintEngine(self_: *const QFileDialog) -> *mut QPaintEngine;
    pub fn QFileDialog_Event(self_: *mut QFileDialog, event: *mut QEvent) -> bool;
    pub fn QFileDialog_SuperEvent(self_: *mut QFileDialog, event: *mut QEvent) -> bool;
    pub fn QFileDialog_MousePressEvent(self_: *mut QFileDialog, event: *mut QMouseEvent);
    pub fn QFileDialog_SuperMousePressEvent(
        self_: *mut QFileDialog,
        event: *mut QMouseEvent,
    );
    pub fn QFileDialog_MouseReleaseEvent(
        self_: *mut QFileDialog,
        event: *mut QMouseEvent,
    );
    pub fn QFileDialog_SuperMouseReleaseEvent(
        self_: *mut QFileDialog,
        event: *mut QMouseEvent,
    );
    pub fn QFileDialog_MouseDoubleClickEvent(
        self_: *mut QFileDialog,
        event: *mut QMouseEvent,
    );
    pub fn QFileDialog_SuperMouseDoubleClickEvent(
        self_: *mut QFileDialog,
        event: *mut QMouseEvent,
    );
    pub fn QFileDialog_MouseMoveEvent(self_: *mut QFileDialog, event: *mut QMouseEvent);
    pub fn QFileDialog_SuperMouseMoveEvent(
        self_: *mut QFileDialog,
        event: *mut QMouseEvent,
    );
    pub fn QFileDialog_WheelEvent(self_: *mut QFileDialog, event: *mut QWheelEvent);
    pub fn QFileDialog_SuperWheelEvent(self_: *mut QFileDialog, event: *mut QWheelEvent);
    pub fn QFileDialog_KeyReleaseEvent(self_: *mut QFileDialog, event: *mut QKeyEvent);
    pub fn QFileDialog_SuperKeyReleaseEvent(
        self_: *mut QFileDialog,
        event: *mut QKeyEvent,
    );
    pub fn QFileDialog_FocusInEvent(self_: *mut QFileDialog, event: *mut QFocusEvent);
    pub fn QFileDialog_SuperFocusInEvent(
        self_: *mut QFileDialog,
        event: *mut QFocusEvent,
    );
    pub fn QFileDialog_FocusOutEvent(self_: *mut QFileDialog, event: *mut QFocusEvent);
    pub fn QFileDialog_SuperFocusOutEvent(
        self_: *mut QFileDialog,
        event: *mut QFocusEvent,
    );
    pub fn QFileDialog_EnterEvent(self_: *mut QFileDialog, event: *mut QEnterEvent);
    pub fn QFileDialog_SuperEnterEvent(self_: *mut QFileDialog, event: *mut QEnterEvent);
    pub fn QFileDialog_LeaveEvent(self_: *mut QFileDialog, event: *mut QEvent);
    pub fn QFileDialog_SuperLeaveEvent(self_: *mut QFileDialog, event: *mut QEvent);
    pub fn QFileDialog_PaintEvent(self_: *mut QFileDialog, event: *mut QPaintEvent);
    pub fn QFileDialog_SuperPaintEvent(self_: *mut QFileDialog, event: *mut QPaintEvent);
    pub fn QFileDialog_MoveEvent(self_: *mut QFileDialog, event: *mut QMoveEvent);
    pub fn QFileDialog_SuperMoveEvent(self_: *mut QFileDialog, event: *mut QMoveEvent);
    pub fn QFileDialog_TabletEvent(self_: *mut QFileDialog, event: *mut QTabletEvent);
    pub fn QFileDialog_SuperTabletEvent(
        self_: *mut QFileDialog,
        event: *mut QTabletEvent,
    );
    pub fn QFileDialog_ActionEvent(self_: *mut QFileDialog, event: *mut QActionEvent);
    pub fn QFileDialog_SuperActionEvent(
        self_: *mut QFileDialog,
        event: *mut QActionEvent,
    );
    pub fn QFileDialog_DragEnterEvent(
        self_: *mut QFileDialog,
        event: *mut QDragEnterEvent,
    );
    pub fn QFileDialog_SuperDragEnterEvent(
        self_: *mut QFileDialog,
        event: *mut QDragEnterEvent,
    );
    pub fn QFileDialog_DragMoveEvent(
        self_: *mut QFileDialog,
        event: *mut QDragMoveEvent,
    );
    pub fn QFileDialog_SuperDragMoveEvent(
        self_: *mut QFileDialog,
        event: *mut QDragMoveEvent,
    );
    pub fn QFileDialog_DragLeaveEvent(
        self_: *mut QFileDialog,
        event: *mut QDragLeaveEvent,
    );
    pub fn QFileDialog_SuperDragLeaveEvent(
        self_: *mut QFileDialog,
        event: *mut QDragLeaveEvent,
    );
    pub fn QFileDialog_DropEvent(self_: *mut QFileDialog, event: *mut QDropEvent);
    pub fn QFileDialog_SuperDropEvent(self_: *mut QFileDialog, event: *mut QDropEvent);
    pub fn QFileDialog_HideEvent(self_: *mut QFileDialog, event: *mut QHideEvent);
    pub fn QFileDialog_SuperHideEvent(self_: *mut QFileDialog, event: *mut QHideEvent);
    pub fn QFileDialog_NativeEvent(
        self_: *mut QFileDialog,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QFileDialog_SuperNativeEvent(
        self_: *mut QFileDialog,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QFileDialog_Metric(
        self_: *const QFileDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QFileDialog_SuperMetric(
        self_: *const QFileDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QFileDialog_InitPainter(self_: *const QFileDialog, painter: *mut QPainter);
    pub fn QFileDialog_SuperInitPainter(
        self_: *const QFileDialog,
        painter: *mut QPainter,
    );
    pub fn QFileDialog_Redirected(
        self_: *const QFileDialog,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QFileDialog_SuperRedirected(
        self_: *const QFileDialog,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QFileDialog_SharedPainter(self_: *const QFileDialog) -> *mut QPainter;
    pub fn QFileDialog_SuperSharedPainter(self_: *const QFileDialog) -> *mut QPainter;
    pub fn QFileDialog_InputMethodEvent(
        self_: *mut QFileDialog,
        param1: *mut QInputMethodEvent,
    );
    pub fn QFileDialog_SuperInputMethodEvent(
        self_: *mut QFileDialog,
        param1: *mut QInputMethodEvent,
    );
    pub fn QFileDialog_InputMethodQuery(
        self_: *const QFileDialog,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QFileDialog_SuperInputMethodQuery(
        self_: *const QFileDialog,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QFileDialog_FocusNextPrevChild(self_: *mut QFileDialog, next: bool) -> bool;
    pub fn QFileDialog_SuperFocusNextPrevChild(
        self_: *mut QFileDialog,
        next: bool,
    ) -> bool;
    pub fn QFileDialog_TimerEvent(self_: *mut QFileDialog, event: *mut QTimerEvent);
    pub fn QFileDialog_SuperTimerEvent(self_: *mut QFileDialog, event: *mut QTimerEvent);
    pub fn QFileDialog_ChildEvent(self_: *mut QFileDialog, event: *mut QChildEvent);
    pub fn QFileDialog_SuperChildEvent(self_: *mut QFileDialog, event: *mut QChildEvent);
    pub fn QFileDialog_CustomEvent(self_: *mut QFileDialog, event: *mut QEvent);
    pub fn QFileDialog_SuperCustomEvent(self_: *mut QFileDialog, event: *mut QEvent);
    pub fn QFileDialog_ConnectNotify(
        self_: *mut QFileDialog,
        signal: *const QMetaMethod,
    );
    pub fn QFileDialog_SuperConnectNotify(
        self_: *mut QFileDialog,
        signal: *const QMetaMethod,
    );
    pub fn QFileDialog_DisconnectNotify(
        self_: *mut QFileDialog,
        signal: *const QMetaMethod,
    );
    pub fn QFileDialog_SuperDisconnectNotify(
        self_: *mut QFileDialog,
        signal: *const QMetaMethod,
    );
    pub fn QFileDialog_AdjustPosition(self_: *mut QFileDialog, param1: *mut QWidget);
    pub fn QFileDialog_UpdateMicroFocus(self_: *mut QFileDialog);
    pub fn QFileDialog_Create(self_: *mut QFileDialog);
    pub fn QFileDialog_Destroy(self_: *mut QFileDialog);
    pub fn QFileDialog_FocusNextChild(self_: *mut QFileDialog) -> bool;
    pub fn QFileDialog_FocusPreviousChild(self_: *mut QFileDialog) -> bool;
    pub fn QFileDialog_Sender(self_: *const QFileDialog) -> *mut QObject;
    pub fn QFileDialog_SenderSignalIndex(
        self_: *const QFileDialog,
    ) -> ::std::os::raw::c_int;
    pub fn QFileDialog_Receivers(
        self_: *const QFileDialog,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QFileDialog_IsSignalConnected(
        self_: *const QFileDialog,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QFileDialog_GetDecodedMetricF(
        self_: *const QFileDialog,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QFileDialog_Delete(self_: *mut QFileDialog);
    pub fn QStackedWidget_New(parent: *mut QWidget) -> *mut QStackedWidget;
    pub fn QStackedWidget_New2() -> *mut QStackedWidget;
    pub fn QStackedWidget_MetaObject(self_: *const QStackedWidget) -> *mut QMetaObject;
    pub fn QStackedWidget_Metacast(
        self_: *mut QStackedWidget,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QStackedWidget_Metacall(
        self_: *mut QStackedWidget,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QStackedWidget_AddWidget(
        self_: *mut QStackedWidget,
        w: *mut QWidget,
    ) -> ::std::os::raw::c_int;
    pub fn QStackedWidget_InsertWidget(
        self_: *mut QStackedWidget,
        index: ::std::os::raw::c_int,
        w: *mut QWidget,
    ) -> ::std::os::raw::c_int;
    pub fn QStackedWidget_RemoveWidget(self_: *mut QStackedWidget, w: *mut QWidget);
    pub fn QStackedWidget_CurrentWidget(self_: *const QStackedWidget) -> *mut QWidget;
    pub fn QStackedWidget_CurrentIndex(
        self_: *const QStackedWidget,
    ) -> ::std::os::raw::c_int;
    pub fn QStackedWidget_IndexOf(
        self_: *const QStackedWidget,
        param1: *const QWidget,
    ) -> ::std::os::raw::c_int;
    pub fn QStackedWidget_Widget(
        self_: *const QStackedWidget,
        param1: ::std::os::raw::c_int,
    ) -> *mut QWidget;
    pub fn QStackedWidget_Count(self_: *const QStackedWidget) -> ::std::os::raw::c_int;
    pub fn QStackedWidget_SetCurrentIndex(
        self_: *mut QStackedWidget,
        index: ::std::os::raw::c_int,
    );
    pub fn QStackedWidget_SetCurrentWidget(self_: *mut QStackedWidget, w: *mut QWidget);
    pub fn QStackedWidget_CurrentChanged(
        self_: *mut QStackedWidget,
        param1: ::std::os::raw::c_int,
    );
    pub fn QStackedWidget_WidgetRemoved(
        self_: *mut QStackedWidget,
        index: ::std::os::raw::c_int,
    );
    pub fn QStackedWidget_Event(self_: *mut QStackedWidget, e: *mut QEvent) -> bool;
    pub fn QStackedWidget_SuperMetaObject(
        self_: *const QStackedWidget,
    ) -> *mut QMetaObject;
    pub fn QStackedWidget_SuperMetacast(
        self_: *mut QStackedWidget,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QStackedWidget_SuperMetacall(
        self_: *mut QStackedWidget,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QStackedWidget_SuperEvent(self_: *mut QStackedWidget, e: *mut QEvent) -> bool;
    pub fn QStackedWidget_SizeHint(self_: *const QStackedWidget) -> *mut QSize;
    pub fn QStackedWidget_SuperSizeHint(self_: *const QStackedWidget) -> *mut QSize;
    pub fn QStackedWidget_PaintEvent(
        self_: *mut QStackedWidget,
        param1: *mut QPaintEvent,
    );
    pub fn QStackedWidget_SuperPaintEvent(
        self_: *mut QStackedWidget,
        param1: *mut QPaintEvent,
    );
    pub fn QStackedWidget_ChangeEvent(self_: *mut QStackedWidget, param1: *mut QEvent);
    pub fn QStackedWidget_SuperChangeEvent(
        self_: *mut QStackedWidget,
        param1: *mut QEvent,
    );
    pub fn QStackedWidget_InitStyleOption(
        self_: *const QStackedWidget,
        option: *mut QStyleOptionFrame,
    );
    pub fn QStackedWidget_SuperInitStyleOption(
        self_: *const QStackedWidget,
        option: *mut QStyleOptionFrame,
    );
    pub fn QStackedWidget_DevType(self_: *const QStackedWidget) -> ::std::os::raw::c_int;
    pub fn QStackedWidget_SuperDevType(
        self_: *const QStackedWidget,
    ) -> ::std::os::raw::c_int;
    pub fn QStackedWidget_SetVisible(self_: *mut QStackedWidget, visible: bool);
    pub fn QStackedWidget_SuperSetVisible(self_: *mut QStackedWidget, visible: bool);
    pub fn QStackedWidget_MinimumSizeHint(self_: *const QStackedWidget) -> *mut QSize;
    pub fn QStackedWidget_SuperMinimumSizeHint(
        self_: *const QStackedWidget,
    ) -> *mut QSize;
    pub fn QStackedWidget_HeightForWidth(
        self_: *const QStackedWidget,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QStackedWidget_SuperHeightForWidth(
        self_: *const QStackedWidget,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QStackedWidget_HasHeightForWidth(self_: *const QStackedWidget) -> bool;
    pub fn QStackedWidget_SuperHasHeightForWidth(self_: *const QStackedWidget) -> bool;
    pub fn QStackedWidget_PaintEngine(self_: *const QStackedWidget) -> *mut QPaintEngine;
    pub fn QStackedWidget_SuperPaintEngine(
        self_: *const QStackedWidget,
    ) -> *mut QPaintEngine;
    pub fn QStackedWidget_MousePressEvent(
        self_: *mut QStackedWidget,
        event: *mut QMouseEvent,
    );
    pub fn QStackedWidget_SuperMousePressEvent(
        self_: *mut QStackedWidget,
        event: *mut QMouseEvent,
    );
    pub fn QStackedWidget_MouseReleaseEvent(
        self_: *mut QStackedWidget,
        event: *mut QMouseEvent,
    );
    pub fn QStackedWidget_SuperMouseReleaseEvent(
        self_: *mut QStackedWidget,
        event: *mut QMouseEvent,
    );
    pub fn QStackedWidget_MouseDoubleClickEvent(
        self_: *mut QStackedWidget,
        event: *mut QMouseEvent,
    );
    pub fn QStackedWidget_SuperMouseDoubleClickEvent(
        self_: *mut QStackedWidget,
        event: *mut QMouseEvent,
    );
    pub fn QStackedWidget_MouseMoveEvent(
        self_: *mut QStackedWidget,
        event: *mut QMouseEvent,
    );
    pub fn QStackedWidget_SuperMouseMoveEvent(
        self_: *mut QStackedWidget,
        event: *mut QMouseEvent,
    );
    pub fn QStackedWidget_WheelEvent(
        self_: *mut QStackedWidget,
        event: *mut QWheelEvent,
    );
    pub fn QStackedWidget_SuperWheelEvent(
        self_: *mut QStackedWidget,
        event: *mut QWheelEvent,
    );
    pub fn QStackedWidget_KeyPressEvent(
        self_: *mut QStackedWidget,
        event: *mut QKeyEvent,
    );
    pub fn QStackedWidget_SuperKeyPressEvent(
        self_: *mut QStackedWidget,
        event: *mut QKeyEvent,
    );
    pub fn QStackedWidget_KeyReleaseEvent(
        self_: *mut QStackedWidget,
        event: *mut QKeyEvent,
    );
    pub fn QStackedWidget_SuperKeyReleaseEvent(
        self_: *mut QStackedWidget,
        event: *mut QKeyEvent,
    );
    pub fn QStackedWidget_FocusInEvent(
        self_: *mut QStackedWidget,
        event: *mut QFocusEvent,
    );
    pub fn QStackedWidget_SuperFocusInEvent(
        self_: *mut QStackedWidget,
        event: *mut QFocusEvent,
    );
    pub fn QStackedWidget_FocusOutEvent(
        self_: *mut QStackedWidget,
        event: *mut QFocusEvent,
    );
    pub fn QStackedWidget_SuperFocusOutEvent(
        self_: *mut QStackedWidget,
        event: *mut QFocusEvent,
    );
    pub fn QStackedWidget_EnterEvent(
        self_: *mut QStackedWidget,
        event: *mut QEnterEvent,
    );
    pub fn QStackedWidget_SuperEnterEvent(
        self_: *mut QStackedWidget,
        event: *mut QEnterEvent,
    );
    pub fn QStackedWidget_LeaveEvent(self_: *mut QStackedWidget, event: *mut QEvent);
    pub fn QStackedWidget_SuperLeaveEvent(
        self_: *mut QStackedWidget,
        event: *mut QEvent,
    );
    pub fn QStackedWidget_MoveEvent(self_: *mut QStackedWidget, event: *mut QMoveEvent);
    pub fn QStackedWidget_SuperMoveEvent(
        self_: *mut QStackedWidget,
        event: *mut QMoveEvent,
    );
    pub fn QStackedWidget_ResizeEvent(
        self_: *mut QStackedWidget,
        event: *mut QResizeEvent,
    );
    pub fn QStackedWidget_SuperResizeEvent(
        self_: *mut QStackedWidget,
        event: *mut QResizeEvent,
    );
    pub fn QStackedWidget_CloseEvent(
        self_: *mut QStackedWidget,
        event: *mut QCloseEvent,
    );
    pub fn QStackedWidget_SuperCloseEvent(
        self_: *mut QStackedWidget,
        event: *mut QCloseEvent,
    );
    pub fn QStackedWidget_ContextMenuEvent(
        self_: *mut QStackedWidget,
        event: *mut QContextMenuEvent,
    );
    pub fn QStackedWidget_SuperContextMenuEvent(
        self_: *mut QStackedWidget,
        event: *mut QContextMenuEvent,
    );
    pub fn QStackedWidget_TabletEvent(
        self_: *mut QStackedWidget,
        event: *mut QTabletEvent,
    );
    pub fn QStackedWidget_SuperTabletEvent(
        self_: *mut QStackedWidget,
        event: *mut QTabletEvent,
    );
    pub fn QStackedWidget_ActionEvent(
        self_: *mut QStackedWidget,
        event: *mut QActionEvent,
    );
    pub fn QStackedWidget_SuperActionEvent(
        self_: *mut QStackedWidget,
        event: *mut QActionEvent,
    );
    pub fn QStackedWidget_DragEnterEvent(
        self_: *mut QStackedWidget,
        event: *mut QDragEnterEvent,
    );
    pub fn QStackedWidget_SuperDragEnterEvent(
        self_: *mut QStackedWidget,
        event: *mut QDragEnterEvent,
    );
    pub fn QStackedWidget_DragMoveEvent(
        self_: *mut QStackedWidget,
        event: *mut QDragMoveEvent,
    );
    pub fn QStackedWidget_SuperDragMoveEvent(
        self_: *mut QStackedWidget,
        event: *mut QDragMoveEvent,
    );
    pub fn QStackedWidget_DragLeaveEvent(
        self_: *mut QStackedWidget,
        event: *mut QDragLeaveEvent,
    );
    pub fn QStackedWidget_SuperDragLeaveEvent(
        self_: *mut QStackedWidget,
        event: *mut QDragLeaveEvent,
    );
    pub fn QStackedWidget_DropEvent(self_: *mut QStackedWidget, event: *mut QDropEvent);
    pub fn QStackedWidget_SuperDropEvent(
        self_: *mut QStackedWidget,
        event: *mut QDropEvent,
    );
    pub fn QStackedWidget_ShowEvent(self_: *mut QStackedWidget, event: *mut QShowEvent);
    pub fn QStackedWidget_SuperShowEvent(
        self_: *mut QStackedWidget,
        event: *mut QShowEvent,
    );
    pub fn QStackedWidget_HideEvent(self_: *mut QStackedWidget, event: *mut QHideEvent);
    pub fn QStackedWidget_SuperHideEvent(
        self_: *mut QStackedWidget,
        event: *mut QHideEvent,
    );
    pub fn QStackedWidget_NativeEvent(
        self_: *mut QStackedWidget,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QStackedWidget_SuperNativeEvent(
        self_: *mut QStackedWidget,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QStackedWidget_Metric(
        self_: *const QStackedWidget,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QStackedWidget_SuperMetric(
        self_: *const QStackedWidget,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QStackedWidget_InitPainter(
        self_: *const QStackedWidget,
        painter: *mut QPainter,
    );
    pub fn QStackedWidget_SuperInitPainter(
        self_: *const QStackedWidget,
        painter: *mut QPainter,
    );
    pub fn QStackedWidget_Redirected(
        self_: *const QStackedWidget,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QStackedWidget_SuperRedirected(
        self_: *const QStackedWidget,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QStackedWidget_SharedPainter(self_: *const QStackedWidget) -> *mut QPainter;
    pub fn QStackedWidget_SuperSharedPainter(
        self_: *const QStackedWidget,
    ) -> *mut QPainter;
    pub fn QStackedWidget_InputMethodEvent(
        self_: *mut QStackedWidget,
        param1: *mut QInputMethodEvent,
    );
    pub fn QStackedWidget_SuperInputMethodEvent(
        self_: *mut QStackedWidget,
        param1: *mut QInputMethodEvent,
    );
    pub fn QStackedWidget_InputMethodQuery(
        self_: *const QStackedWidget,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QStackedWidget_SuperInputMethodQuery(
        self_: *const QStackedWidget,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QStackedWidget_FocusNextPrevChild(
        self_: *mut QStackedWidget,
        next: bool,
    ) -> bool;
    pub fn QStackedWidget_SuperFocusNextPrevChild(
        self_: *mut QStackedWidget,
        next: bool,
    ) -> bool;
    pub fn QStackedWidget_EventFilter(
        self_: *mut QStackedWidget,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QStackedWidget_SuperEventFilter(
        self_: *mut QStackedWidget,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QStackedWidget_TimerEvent(
        self_: *mut QStackedWidget,
        event: *mut QTimerEvent,
    );
    pub fn QStackedWidget_SuperTimerEvent(
        self_: *mut QStackedWidget,
        event: *mut QTimerEvent,
    );
    pub fn QStackedWidget_ChildEvent(
        self_: *mut QStackedWidget,
        event: *mut QChildEvent,
    );
    pub fn QStackedWidget_SuperChildEvent(
        self_: *mut QStackedWidget,
        event: *mut QChildEvent,
    );
    pub fn QStackedWidget_CustomEvent(self_: *mut QStackedWidget, event: *mut QEvent);
    pub fn QStackedWidget_SuperCustomEvent(
        self_: *mut QStackedWidget,
        event: *mut QEvent,
    );
    pub fn QStackedWidget_ConnectNotify(
        self_: *mut QStackedWidget,
        signal: *const QMetaMethod,
    );
    pub fn QStackedWidget_SuperConnectNotify(
        self_: *mut QStackedWidget,
        signal: *const QMetaMethod,
    );
    pub fn QStackedWidget_DisconnectNotify(
        self_: *mut QStackedWidget,
        signal: *const QMetaMethod,
    );
    pub fn QStackedWidget_SuperDisconnectNotify(
        self_: *mut QStackedWidget,
        signal: *const QMetaMethod,
    );
    pub fn QStackedWidget_DrawFrame(self_: *mut QStackedWidget, param1: *mut QPainter);
    pub fn QStackedWidget_UpdateMicroFocus(self_: *mut QStackedWidget);
    pub fn QStackedWidget_Create(self_: *mut QStackedWidget);
    pub fn QStackedWidget_Destroy(self_: *mut QStackedWidget);
    pub fn QStackedWidget_FocusNextChild(self_: *mut QStackedWidget) -> bool;
    pub fn QStackedWidget_FocusPreviousChild(self_: *mut QStackedWidget) -> bool;
    pub fn QStackedWidget_Sender(self_: *const QStackedWidget) -> *mut QObject;
    pub fn QStackedWidget_SenderSignalIndex(
        self_: *const QStackedWidget,
    ) -> ::std::os::raw::c_int;
    pub fn QStackedWidget_Receivers(
        self_: *const QStackedWidget,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QStackedWidget_IsSignalConnected(
        self_: *const QStackedWidget,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QStackedWidget_GetDecodedMetricF(
        self_: *const QStackedWidget,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QStackedWidget_Delete(self_: *mut QStackedWidget);
    pub fn QLayout_New(parent: *mut QWidget) -> *mut QLayout;
    pub fn QLayout_New2() -> *mut QLayout;
    pub fn QLayout_AsQLayoutItem(self_: *const QLayout) -> *mut QLayoutItem;
    pub fn QLayout_FromQLayoutItem(_qlayoutitem: *const QLayoutItem) -> *mut QLayout;
    pub fn QLayout_MetaObject(self_: *const QLayout) -> *mut QMetaObject;
    pub fn QLayout_Metacast(
        self_: *mut QLayout,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QLayout_Metacall(
        self_: *mut QLayout,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QLayout_Spacing(self_: *const QLayout) -> ::std::os::raw::c_int;
    pub fn QLayout_SetSpacing(self_: *mut QLayout, spacing: ::std::os::raw::c_int);
    pub fn QLayout_SetContentsMargins(
        self_: *mut QLayout,
        left: ::std::os::raw::c_int,
        top: ::std::os::raw::c_int,
        right: ::std::os::raw::c_int,
        bottom: ::std::os::raw::c_int,
    );
    pub fn QLayout_SetContentsMargins2(self_: *mut QLayout, margins: *const QMargins);
    pub fn QLayout_UnsetContentsMargins(self_: *mut QLayout);
    pub fn QLayout_GetContentsMargins(
        self_: *const QLayout,
        left: *mut ::std::os::raw::c_int,
        top: *mut ::std::os::raw::c_int,
        right: *mut ::std::os::raw::c_int,
        bottom: *mut ::std::os::raw::c_int,
    );
    pub fn QLayout_ContentsMargins(self_: *const QLayout) -> *mut QMargins;
    pub fn QLayout_ContentsRect(self_: *const QLayout) -> *mut QRect;
    pub fn QLayout_SetAlignment(
        self_: *mut QLayout,
        w: *mut QWidget,
        alignment: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QLayout_SetAlignment2(
        self_: *mut QLayout,
        l: *mut QLayout,
        alignment: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QLayout_SetSizeConstraint(
        self_: *mut QLayout,
        sizeConstraint: ::std::os::raw::c_int,
    );
    pub fn QLayout_SizeConstraint(self_: *const QLayout) -> ::std::os::raw::c_int;
    pub fn QLayout_SetMenuBar(self_: *mut QLayout, w: *mut QWidget);
    pub fn QLayout_MenuBar(self_: *const QLayout) -> *mut QWidget;
    pub fn QLayout_ParentWidget(self_: *const QLayout) -> *mut QWidget;
    pub fn QLayout_Invalidate(self_: *mut QLayout);
    pub fn QLayout_Geometry(self_: *const QLayout) -> *mut QRect;
    pub fn QLayout_Activate(self_: *mut QLayout) -> bool;
    pub fn QLayout_Update(self_: *mut QLayout);
    pub fn QLayout_AddWidget(self_: *mut QLayout, w: *mut QWidget);
    pub fn QLayout_AddItem(self_: *mut QLayout, param1: *mut QLayoutItem);
    pub fn QLayout_RemoveWidget(self_: *mut QLayout, w: *mut QWidget);
    pub fn QLayout_RemoveItem(self_: *mut QLayout, param1: *mut QLayoutItem);
    pub fn QLayout_ExpandingDirections(self_: *const QLayout) -> ::std::os::raw::c_int;
    pub fn QLayout_MinimumSize(self_: *const QLayout) -> *mut QSize;
    pub fn QLayout_MaximumSize(self_: *const QLayout) -> *mut QSize;
    pub fn QLayout_SetGeometry(self_: *mut QLayout, geometry: *const QRect);
    pub fn QLayout_ItemAt(
        self_: *const QLayout,
        index: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QLayout_TakeAt(
        self_: *mut QLayout,
        index: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QLayout_IndexOf(
        self_: *const QLayout,
        param1: *const QWidget,
    ) -> ::std::os::raw::c_int;
    pub fn QLayout_IndexOf2(
        self_: *const QLayout,
        param1: *const QLayoutItem,
    ) -> ::std::os::raw::c_int;
    pub fn QLayout_Count(self_: *const QLayout) -> ::std::os::raw::c_int;
    pub fn QLayout_IsEmpty(self_: *const QLayout) -> bool;
    pub fn QLayout_ControlTypes(self_: *const QLayout) -> ::std::os::raw::c_int;
    pub fn QLayout_ReplaceWidget(
        self_: *mut QLayout,
        from: *mut QWidget,
        to: *mut QWidget,
        options: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QLayout_TotalMinimumHeightForWidth(
        self_: *const QLayout,
        w: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QLayout_TotalHeightForWidth(
        self_: *const QLayout,
        w: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QLayout_TotalMinimumSize(self_: *const QLayout) -> *mut QSize;
    pub fn QLayout_TotalMaximumSize(self_: *const QLayout) -> *mut QSize;
    pub fn QLayout_TotalSizeHint(self_: *const QLayout) -> *mut QSize;
    pub fn QLayout_Layout(self_: *mut QLayout) -> *mut QLayout;
    pub fn QLayout_SetEnabled(self_: *mut QLayout, enabled: bool);
    pub fn QLayout_IsEnabled(self_: *const QLayout) -> bool;
    pub fn QLayout_ClosestAcceptableSize(
        w: *const QWidget,
        s: *const QSize,
    ) -> *mut QSize;
    pub fn QLayout_ChildEvent(self_: *mut QLayout, e: *mut QChildEvent);
    pub fn QLayout_SuperMetaObject(self_: *const QLayout) -> *mut QMetaObject;
    pub fn QLayout_SuperMetacast(
        self_: *mut QLayout,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QLayout_SuperMetacall(
        self_: *mut QLayout,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QLayout_SuperSpacing(self_: *const QLayout) -> ::std::os::raw::c_int;
    pub fn QLayout_SuperSetSpacing(self_: *mut QLayout, spacing: ::std::os::raw::c_int);
    pub fn QLayout_SuperInvalidate(self_: *mut QLayout);
    pub fn QLayout_SuperGeometry(self_: *const QLayout) -> *mut QRect;
    pub fn QLayout_SuperExpandingDirections(
        self_: *const QLayout,
    ) -> ::std::os::raw::c_int;
    pub fn QLayout_SuperMinimumSize(self_: *const QLayout) -> *mut QSize;
    pub fn QLayout_SuperMaximumSize(self_: *const QLayout) -> *mut QSize;
    pub fn QLayout_SuperSetGeometry(self_: *mut QLayout, geometry: *const QRect);
    pub fn QLayout_SuperIndexOf(
        self_: *const QLayout,
        param1: *const QWidget,
    ) -> ::std::os::raw::c_int;
    pub fn QLayout_SuperIndexOf2(
        self_: *const QLayout,
        param1: *const QLayoutItem,
    ) -> ::std::os::raw::c_int;
    pub fn QLayout_SuperIsEmpty(self_: *const QLayout) -> bool;
    pub fn QLayout_SuperControlTypes(self_: *const QLayout) -> ::std::os::raw::c_int;
    pub fn QLayout_SuperReplaceWidget(
        self_: *mut QLayout,
        from: *mut QWidget,
        to: *mut QWidget,
        options: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QLayout_SuperLayout(self_: *mut QLayout) -> *mut QLayout;
    pub fn QLayout_SuperChildEvent(self_: *mut QLayout, e: *mut QChildEvent);
    pub fn QLayout_Event(self_: *mut QLayout, event: *mut QEvent) -> bool;
    pub fn QLayout_SuperEvent(self_: *mut QLayout, event: *mut QEvent) -> bool;
    pub fn QLayout_EventFilter(
        self_: *mut QLayout,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QLayout_SuperEventFilter(
        self_: *mut QLayout,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QLayout_TimerEvent(self_: *mut QLayout, event: *mut QTimerEvent);
    pub fn QLayout_SuperTimerEvent(self_: *mut QLayout, event: *mut QTimerEvent);
    pub fn QLayout_CustomEvent(self_: *mut QLayout, event: *mut QEvent);
    pub fn QLayout_SuperCustomEvent(self_: *mut QLayout, event: *mut QEvent);
    pub fn QLayout_ConnectNotify(self_: *mut QLayout, signal: *const QMetaMethod);
    pub fn QLayout_SuperConnectNotify(self_: *mut QLayout, signal: *const QMetaMethod);
    pub fn QLayout_DisconnectNotify(self_: *mut QLayout, signal: *const QMetaMethod);
    pub fn QLayout_SuperDisconnectNotify(
        self_: *mut QLayout,
        signal: *const QMetaMethod,
    );
    pub fn QLayout_SizeHint(self_: *const QLayout) -> *mut QSize;
    pub fn QLayout_HasHeightForWidth(self_: *const QLayout) -> bool;
    pub fn QLayout_SuperHasHeightForWidth(self_: *const QLayout) -> bool;
    pub fn QLayout_HeightForWidth(
        self_: *const QLayout,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QLayout_SuperHeightForWidth(
        self_: *const QLayout,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QLayout_MinimumHeightForWidth(
        self_: *const QLayout,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QLayout_SuperMinimumHeightForWidth(
        self_: *const QLayout,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QLayout_Widget(self_: *const QLayout) -> *mut QWidget;
    pub fn QLayout_SuperWidget(self_: *const QLayout) -> *mut QWidget;
    pub fn QLayout_SpacerItem(self_: *mut QLayout) -> *mut QSpacerItem;
    pub fn QLayout_SuperSpacerItem(self_: *mut QLayout) -> *mut QSpacerItem;
    pub fn QLayout_WidgetEvent(self_: *mut QLayout, param1: *mut QEvent);
    pub fn QLayout_AddChildLayout(self_: *mut QLayout, l: *mut QLayout);
    pub fn QLayout_AddChildWidget(self_: *mut QLayout, w: *mut QWidget);
    pub fn QLayout_AdoptLayout(self_: *mut QLayout, layout: *mut QLayout) -> bool;
    pub fn QLayout_AlignmentRect(
        self_: *const QLayout,
        param1: *const QRect,
    ) -> *mut QRect;
    pub fn QLayout_Sender(self_: *const QLayout) -> *mut QObject;
    pub fn QLayout_SenderSignalIndex(self_: *const QLayout) -> ::std::os::raw::c_int;
    pub fn QLayout_Receivers(
        self_: *const QLayout,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QLayout_IsSignalConnected(
        self_: *const QLayout,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QLayout_Delete(self_: *mut QLayout);
    pub fn QBoxLayout_New(param1: ::std::os::raw::c_int) -> *mut QBoxLayout;
    pub fn QBoxLayout_New2(
        param1: ::std::os::raw::c_int,
        parent: *mut QWidget,
    ) -> *mut QBoxLayout;
    pub fn QBoxLayout_MetaObject(self_: *const QBoxLayout) -> *mut QMetaObject;
    pub fn QBoxLayout_Metacast(
        self_: *mut QBoxLayout,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QBoxLayout_Metacall(
        self_: *mut QBoxLayout,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_Direction(self_: *const QBoxLayout) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_SetDirection(
        self_: *mut QBoxLayout,
        direction: ::std::os::raw::c_int,
    );
    pub fn QBoxLayout_AddSpacing(self_: *mut QBoxLayout, size: ::std::os::raw::c_int);
    pub fn QBoxLayout_AddStretch(self_: *mut QBoxLayout);
    pub fn QBoxLayout_AddSpacerItem(
        self_: *mut QBoxLayout,
        spacerItem: *mut QSpacerItem,
    );
    pub fn QBoxLayout_AddWidget(self_: *mut QBoxLayout, param1: *mut QWidget);
    pub fn QBoxLayout_AddLayout(self_: *mut QBoxLayout, layout: *mut QLayout);
    pub fn QBoxLayout_AddStrut(self_: *mut QBoxLayout, param1: ::std::os::raw::c_int);
    pub fn QBoxLayout_AddItem(self_: *mut QBoxLayout, param1: *mut QLayoutItem);
    pub fn QBoxLayout_InsertSpacing(
        self_: *mut QBoxLayout,
        index: ::std::os::raw::c_int,
        size: ::std::os::raw::c_int,
    );
    pub fn QBoxLayout_InsertStretch(
        self_: *mut QBoxLayout,
        index: ::std::os::raw::c_int,
    );
    pub fn QBoxLayout_InsertSpacerItem(
        self_: *mut QBoxLayout,
        index: ::std::os::raw::c_int,
        spacerItem: *mut QSpacerItem,
    );
    pub fn QBoxLayout_InsertWidget(
        self_: *mut QBoxLayout,
        index: ::std::os::raw::c_int,
        widget: *mut QWidget,
    );
    pub fn QBoxLayout_InsertLayout(
        self_: *mut QBoxLayout,
        index: ::std::os::raw::c_int,
        layout: *mut QLayout,
    );
    pub fn QBoxLayout_InsertItem(
        self_: *mut QBoxLayout,
        index: ::std::os::raw::c_int,
        param2: *mut QLayoutItem,
    );
    pub fn QBoxLayout_Spacing(self_: *const QBoxLayout) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_SetSpacing(self_: *mut QBoxLayout, spacing: ::std::os::raw::c_int);
    pub fn QBoxLayout_SetStretchFactor(
        self_: *mut QBoxLayout,
        w: *mut QWidget,
        stretch: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QBoxLayout_SetStretchFactor2(
        self_: *mut QBoxLayout,
        l: *mut QLayout,
        stretch: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QBoxLayout_SetStretch(
        self_: *mut QBoxLayout,
        index: ::std::os::raw::c_int,
        stretch: ::std::os::raw::c_int,
    );
    pub fn QBoxLayout_Stretch(
        self_: *const QBoxLayout,
        index: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_SizeHint(self_: *const QBoxLayout) -> *mut QSize;
    pub fn QBoxLayout_MinimumSize(self_: *const QBoxLayout) -> *mut QSize;
    pub fn QBoxLayout_MaximumSize(self_: *const QBoxLayout) -> *mut QSize;
    pub fn QBoxLayout_HasHeightForWidth(self_: *const QBoxLayout) -> bool;
    pub fn QBoxLayout_HeightForWidth(
        self_: *const QBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_MinimumHeightForWidth(
        self_: *const QBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_ExpandingDirections(
        self_: *const QBoxLayout,
    ) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_Invalidate(self_: *mut QBoxLayout);
    pub fn QBoxLayout_ItemAt(
        self_: *const QBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QBoxLayout_TakeAt(
        self_: *mut QBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QBoxLayout_Count(self_: *const QBoxLayout) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_SetGeometry(self_: *mut QBoxLayout, geometry: *const QRect);
    pub fn QBoxLayout_AddStretch1(
        self_: *mut QBoxLayout,
        stretch: ::std::os::raw::c_int,
    );
    pub fn QBoxLayout_AddWidget2(
        self_: *mut QBoxLayout,
        param1: *mut QWidget,
        stretch: ::std::os::raw::c_int,
    );
    pub fn QBoxLayout_AddWidget3(
        self_: *mut QBoxLayout,
        param1: *mut QWidget,
        stretch: ::std::os::raw::c_int,
        alignment: ::std::os::raw::c_int,
    );
    pub fn QBoxLayout_AddLayout2(
        self_: *mut QBoxLayout,
        layout: *mut QLayout,
        stretch: ::std::os::raw::c_int,
    );
    pub fn QBoxLayout_InsertStretch2(
        self_: *mut QBoxLayout,
        index: ::std::os::raw::c_int,
        stretch: ::std::os::raw::c_int,
    );
    pub fn QBoxLayout_InsertWidget3(
        self_: *mut QBoxLayout,
        index: ::std::os::raw::c_int,
        widget: *mut QWidget,
        stretch: ::std::os::raw::c_int,
    );
    pub fn QBoxLayout_InsertWidget4(
        self_: *mut QBoxLayout,
        index: ::std::os::raw::c_int,
        widget: *mut QWidget,
        stretch: ::std::os::raw::c_int,
        alignment: ::std::os::raw::c_int,
    );
    pub fn QBoxLayout_InsertLayout3(
        self_: *mut QBoxLayout,
        index: ::std::os::raw::c_int,
        layout: *mut QLayout,
        stretch: ::std::os::raw::c_int,
    );
    pub fn QBoxLayout_SuperMetaObject(self_: *const QBoxLayout) -> *mut QMetaObject;
    pub fn QBoxLayout_SuperMetacast(
        self_: *mut QBoxLayout,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QBoxLayout_SuperMetacall(
        self_: *mut QBoxLayout,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_SuperAddItem(self_: *mut QBoxLayout, param1: *mut QLayoutItem);
    pub fn QBoxLayout_SuperSpacing(self_: *const QBoxLayout) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_SuperSetSpacing(
        self_: *mut QBoxLayout,
        spacing: ::std::os::raw::c_int,
    );
    pub fn QBoxLayout_SuperSizeHint(self_: *const QBoxLayout) -> *mut QSize;
    pub fn QBoxLayout_SuperMinimumSize(self_: *const QBoxLayout) -> *mut QSize;
    pub fn QBoxLayout_SuperMaximumSize(self_: *const QBoxLayout) -> *mut QSize;
    pub fn QBoxLayout_SuperHasHeightForWidth(self_: *const QBoxLayout) -> bool;
    pub fn QBoxLayout_SuperHeightForWidth(
        self_: *const QBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_SuperMinimumHeightForWidth(
        self_: *const QBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_SuperExpandingDirections(
        self_: *const QBoxLayout,
    ) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_SuperInvalidate(self_: *mut QBoxLayout);
    pub fn QBoxLayout_SuperItemAt(
        self_: *const QBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QBoxLayout_SuperTakeAt(
        self_: *mut QBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QBoxLayout_SuperCount(self_: *const QBoxLayout) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_SuperSetGeometry(self_: *mut QBoxLayout, geometry: *const QRect);
    pub fn QBoxLayout_Geometry(self_: *const QBoxLayout) -> *mut QRect;
    pub fn QBoxLayout_SuperGeometry(self_: *const QBoxLayout) -> *mut QRect;
    pub fn QBoxLayout_IndexOf(
        self_: *const QBoxLayout,
        param1: *const QWidget,
    ) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_SuperIndexOf(
        self_: *const QBoxLayout,
        param1: *const QWidget,
    ) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_IsEmpty(self_: *const QBoxLayout) -> bool;
    pub fn QBoxLayout_SuperIsEmpty(self_: *const QBoxLayout) -> bool;
    pub fn QBoxLayout_ControlTypes(self_: *const QBoxLayout) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_SuperControlTypes(
        self_: *const QBoxLayout,
    ) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_ReplaceWidget(
        self_: *mut QBoxLayout,
        from: *mut QWidget,
        to: *mut QWidget,
        options: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QBoxLayout_SuperReplaceWidget(
        self_: *mut QBoxLayout,
        from: *mut QWidget,
        to: *mut QWidget,
        options: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QBoxLayout_Layout(self_: *mut QBoxLayout) -> *mut QLayout;
    pub fn QBoxLayout_SuperLayout(self_: *mut QBoxLayout) -> *mut QLayout;
    pub fn QBoxLayout_ChildEvent(self_: *mut QBoxLayout, e: *mut QChildEvent);
    pub fn QBoxLayout_SuperChildEvent(self_: *mut QBoxLayout, e: *mut QChildEvent);
    pub fn QBoxLayout_Event(self_: *mut QBoxLayout, event: *mut QEvent) -> bool;
    pub fn QBoxLayout_SuperEvent(self_: *mut QBoxLayout, event: *mut QEvent) -> bool;
    pub fn QBoxLayout_EventFilter(
        self_: *mut QBoxLayout,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QBoxLayout_SuperEventFilter(
        self_: *mut QBoxLayout,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QBoxLayout_TimerEvent(self_: *mut QBoxLayout, event: *mut QTimerEvent);
    pub fn QBoxLayout_SuperTimerEvent(self_: *mut QBoxLayout, event: *mut QTimerEvent);
    pub fn QBoxLayout_CustomEvent(self_: *mut QBoxLayout, event: *mut QEvent);
    pub fn QBoxLayout_SuperCustomEvent(self_: *mut QBoxLayout, event: *mut QEvent);
    pub fn QBoxLayout_ConnectNotify(self_: *mut QBoxLayout, signal: *const QMetaMethod);
    pub fn QBoxLayout_SuperConnectNotify(
        self_: *mut QBoxLayout,
        signal: *const QMetaMethod,
    );
    pub fn QBoxLayout_DisconnectNotify(
        self_: *mut QBoxLayout,
        signal: *const QMetaMethod,
    );
    pub fn QBoxLayout_SuperDisconnectNotify(
        self_: *mut QBoxLayout,
        signal: *const QMetaMethod,
    );
    pub fn QBoxLayout_Widget(self_: *const QBoxLayout) -> *mut QWidget;
    pub fn QBoxLayout_SuperWidget(self_: *const QBoxLayout) -> *mut QWidget;
    pub fn QBoxLayout_SpacerItem(self_: *mut QBoxLayout) -> *mut QSpacerItem;
    pub fn QBoxLayout_SuperSpacerItem(self_: *mut QBoxLayout) -> *mut QSpacerItem;
    pub fn QBoxLayout_WidgetEvent(self_: *mut QBoxLayout, param1: *mut QEvent);
    pub fn QBoxLayout_AddChildLayout(self_: *mut QBoxLayout, l: *mut QLayout);
    pub fn QBoxLayout_AddChildWidget(self_: *mut QBoxLayout, w: *mut QWidget);
    pub fn QBoxLayout_AdoptLayout(self_: *mut QBoxLayout, layout: *mut QLayout) -> bool;
    pub fn QBoxLayout_AlignmentRect(
        self_: *const QBoxLayout,
        param1: *const QRect,
    ) -> *mut QRect;
    pub fn QBoxLayout_Sender(self_: *const QBoxLayout) -> *mut QObject;
    pub fn QBoxLayout_SenderSignalIndex(
        self_: *const QBoxLayout,
    ) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_Receivers(
        self_: *const QBoxLayout,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QBoxLayout_IsSignalConnected(
        self_: *const QBoxLayout,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QBoxLayout_Delete(self_: *mut QBoxLayout);
    pub fn QHBoxLayout_New(parent: *mut QWidget) -> *mut QHBoxLayout;
    pub fn QHBoxLayout_New2() -> *mut QHBoxLayout;
    pub fn QHBoxLayout_MetaObject(self_: *const QHBoxLayout) -> *mut QMetaObject;
    pub fn QHBoxLayout_Metacast(
        self_: *mut QHBoxLayout,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QHBoxLayout_Metacall(
        self_: *mut QHBoxLayout,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_SuperMetaObject(self_: *const QHBoxLayout) -> *mut QMetaObject;
    pub fn QHBoxLayout_SuperMetacast(
        self_: *mut QHBoxLayout,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QHBoxLayout_SuperMetacall(
        self_: *mut QHBoxLayout,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_AddItem(self_: *mut QHBoxLayout, param1: *mut QLayoutItem);
    pub fn QHBoxLayout_SuperAddItem(self_: *mut QHBoxLayout, param1: *mut QLayoutItem);
    pub fn QHBoxLayout_Spacing(self_: *const QHBoxLayout) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_SuperSpacing(self_: *const QHBoxLayout) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_SetSpacing(
        self_: *mut QHBoxLayout,
        spacing: ::std::os::raw::c_int,
    );
    pub fn QHBoxLayout_SuperSetSpacing(
        self_: *mut QHBoxLayout,
        spacing: ::std::os::raw::c_int,
    );
    pub fn QHBoxLayout_SizeHint(self_: *const QHBoxLayout) -> *mut QSize;
    pub fn QHBoxLayout_SuperSizeHint(self_: *const QHBoxLayout) -> *mut QSize;
    pub fn QHBoxLayout_MinimumSize(self_: *const QHBoxLayout) -> *mut QSize;
    pub fn QHBoxLayout_SuperMinimumSize(self_: *const QHBoxLayout) -> *mut QSize;
    pub fn QHBoxLayout_MaximumSize(self_: *const QHBoxLayout) -> *mut QSize;
    pub fn QHBoxLayout_SuperMaximumSize(self_: *const QHBoxLayout) -> *mut QSize;
    pub fn QHBoxLayout_HasHeightForWidth(self_: *const QHBoxLayout) -> bool;
    pub fn QHBoxLayout_SuperHasHeightForWidth(self_: *const QHBoxLayout) -> bool;
    pub fn QHBoxLayout_HeightForWidth(
        self_: *const QHBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_SuperHeightForWidth(
        self_: *const QHBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_MinimumHeightForWidth(
        self_: *const QHBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_SuperMinimumHeightForWidth(
        self_: *const QHBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_ExpandingDirections(
        self_: *const QHBoxLayout,
    ) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_SuperExpandingDirections(
        self_: *const QHBoxLayout,
    ) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_Invalidate(self_: *mut QHBoxLayout);
    pub fn QHBoxLayout_SuperInvalidate(self_: *mut QHBoxLayout);
    pub fn QHBoxLayout_ItemAt(
        self_: *const QHBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QHBoxLayout_SuperItemAt(
        self_: *const QHBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QHBoxLayout_TakeAt(
        self_: *mut QHBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QHBoxLayout_SuperTakeAt(
        self_: *mut QHBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QHBoxLayout_Count(self_: *const QHBoxLayout) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_SuperCount(self_: *const QHBoxLayout) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_SetGeometry(self_: *mut QHBoxLayout, geometry: *const QRect);
    pub fn QHBoxLayout_SuperSetGeometry(self_: *mut QHBoxLayout, geometry: *const QRect);
    pub fn QHBoxLayout_Geometry(self_: *const QHBoxLayout) -> *mut QRect;
    pub fn QHBoxLayout_SuperGeometry(self_: *const QHBoxLayout) -> *mut QRect;
    pub fn QHBoxLayout_IndexOf(
        self_: *const QHBoxLayout,
        param1: *const QWidget,
    ) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_SuperIndexOf(
        self_: *const QHBoxLayout,
        param1: *const QWidget,
    ) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_IsEmpty(self_: *const QHBoxLayout) -> bool;
    pub fn QHBoxLayout_SuperIsEmpty(self_: *const QHBoxLayout) -> bool;
    pub fn QHBoxLayout_ControlTypes(self_: *const QHBoxLayout) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_SuperControlTypes(
        self_: *const QHBoxLayout,
    ) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_ReplaceWidget(
        self_: *mut QHBoxLayout,
        from: *mut QWidget,
        to: *mut QWidget,
        options: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QHBoxLayout_SuperReplaceWidget(
        self_: *mut QHBoxLayout,
        from: *mut QWidget,
        to: *mut QWidget,
        options: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QHBoxLayout_Layout(self_: *mut QHBoxLayout) -> *mut QLayout;
    pub fn QHBoxLayout_SuperLayout(self_: *mut QHBoxLayout) -> *mut QLayout;
    pub fn QHBoxLayout_ChildEvent(self_: *mut QHBoxLayout, e: *mut QChildEvent);
    pub fn QHBoxLayout_SuperChildEvent(self_: *mut QHBoxLayout, e: *mut QChildEvent);
    pub fn QHBoxLayout_Event(self_: *mut QHBoxLayout, event: *mut QEvent) -> bool;
    pub fn QHBoxLayout_SuperEvent(self_: *mut QHBoxLayout, event: *mut QEvent) -> bool;
    pub fn QHBoxLayout_EventFilter(
        self_: *mut QHBoxLayout,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QHBoxLayout_SuperEventFilter(
        self_: *mut QHBoxLayout,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QHBoxLayout_TimerEvent(self_: *mut QHBoxLayout, event: *mut QTimerEvent);
    pub fn QHBoxLayout_SuperTimerEvent(self_: *mut QHBoxLayout, event: *mut QTimerEvent);
    pub fn QHBoxLayout_CustomEvent(self_: *mut QHBoxLayout, event: *mut QEvent);
    pub fn QHBoxLayout_SuperCustomEvent(self_: *mut QHBoxLayout, event: *mut QEvent);
    pub fn QHBoxLayout_ConnectNotify(
        self_: *mut QHBoxLayout,
        signal: *const QMetaMethod,
    );
    pub fn QHBoxLayout_SuperConnectNotify(
        self_: *mut QHBoxLayout,
        signal: *const QMetaMethod,
    );
    pub fn QHBoxLayout_DisconnectNotify(
        self_: *mut QHBoxLayout,
        signal: *const QMetaMethod,
    );
    pub fn QHBoxLayout_SuperDisconnectNotify(
        self_: *mut QHBoxLayout,
        signal: *const QMetaMethod,
    );
    pub fn QHBoxLayout_Widget(self_: *const QHBoxLayout) -> *mut QWidget;
    pub fn QHBoxLayout_SuperWidget(self_: *const QHBoxLayout) -> *mut QWidget;
    pub fn QHBoxLayout_SpacerItem(self_: *mut QHBoxLayout) -> *mut QSpacerItem;
    pub fn QHBoxLayout_SuperSpacerItem(self_: *mut QHBoxLayout) -> *mut QSpacerItem;
    pub fn QHBoxLayout_WidgetEvent(self_: *mut QHBoxLayout, param1: *mut QEvent);
    pub fn QHBoxLayout_AddChildLayout(self_: *mut QHBoxLayout, l: *mut QLayout);
    pub fn QHBoxLayout_AddChildWidget(self_: *mut QHBoxLayout, w: *mut QWidget);
    pub fn QHBoxLayout_AdoptLayout(
        self_: *mut QHBoxLayout,
        layout: *mut QLayout,
    ) -> bool;
    pub fn QHBoxLayout_AlignmentRect(
        self_: *const QHBoxLayout,
        param1: *const QRect,
    ) -> *mut QRect;
    pub fn QHBoxLayout_Sender(self_: *const QHBoxLayout) -> *mut QObject;
    pub fn QHBoxLayout_SenderSignalIndex(
        self_: *const QHBoxLayout,
    ) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_Receivers(
        self_: *const QHBoxLayout,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QHBoxLayout_IsSignalConnected(
        self_: *const QHBoxLayout,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QHBoxLayout_Delete(self_: *mut QHBoxLayout);
    pub fn QVBoxLayout_New(parent: *mut QWidget) -> *mut QVBoxLayout;
    pub fn QVBoxLayout_New2() -> *mut QVBoxLayout;
    pub fn QVBoxLayout_MetaObject(self_: *const QVBoxLayout) -> *mut QMetaObject;
    pub fn QVBoxLayout_Metacast(
        self_: *mut QVBoxLayout,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QVBoxLayout_Metacall(
        self_: *mut QVBoxLayout,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_SuperMetaObject(self_: *const QVBoxLayout) -> *mut QMetaObject;
    pub fn QVBoxLayout_SuperMetacast(
        self_: *mut QVBoxLayout,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QVBoxLayout_SuperMetacall(
        self_: *mut QVBoxLayout,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_AddItem(self_: *mut QVBoxLayout, param1: *mut QLayoutItem);
    pub fn QVBoxLayout_SuperAddItem(self_: *mut QVBoxLayout, param1: *mut QLayoutItem);
    pub fn QVBoxLayout_Spacing(self_: *const QVBoxLayout) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_SuperSpacing(self_: *const QVBoxLayout) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_SetSpacing(
        self_: *mut QVBoxLayout,
        spacing: ::std::os::raw::c_int,
    );
    pub fn QVBoxLayout_SuperSetSpacing(
        self_: *mut QVBoxLayout,
        spacing: ::std::os::raw::c_int,
    );
    pub fn QVBoxLayout_SizeHint(self_: *const QVBoxLayout) -> *mut QSize;
    pub fn QVBoxLayout_SuperSizeHint(self_: *const QVBoxLayout) -> *mut QSize;
    pub fn QVBoxLayout_MinimumSize(self_: *const QVBoxLayout) -> *mut QSize;
    pub fn QVBoxLayout_SuperMinimumSize(self_: *const QVBoxLayout) -> *mut QSize;
    pub fn QVBoxLayout_MaximumSize(self_: *const QVBoxLayout) -> *mut QSize;
    pub fn QVBoxLayout_SuperMaximumSize(self_: *const QVBoxLayout) -> *mut QSize;
    pub fn QVBoxLayout_HasHeightForWidth(self_: *const QVBoxLayout) -> bool;
    pub fn QVBoxLayout_SuperHasHeightForWidth(self_: *const QVBoxLayout) -> bool;
    pub fn QVBoxLayout_HeightForWidth(
        self_: *const QVBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_SuperHeightForWidth(
        self_: *const QVBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_MinimumHeightForWidth(
        self_: *const QVBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_SuperMinimumHeightForWidth(
        self_: *const QVBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_ExpandingDirections(
        self_: *const QVBoxLayout,
    ) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_SuperExpandingDirections(
        self_: *const QVBoxLayout,
    ) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_Invalidate(self_: *mut QVBoxLayout);
    pub fn QVBoxLayout_SuperInvalidate(self_: *mut QVBoxLayout);
    pub fn QVBoxLayout_ItemAt(
        self_: *const QVBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QVBoxLayout_SuperItemAt(
        self_: *const QVBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QVBoxLayout_TakeAt(
        self_: *mut QVBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QVBoxLayout_SuperTakeAt(
        self_: *mut QVBoxLayout,
        param1: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QVBoxLayout_Count(self_: *const QVBoxLayout) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_SuperCount(self_: *const QVBoxLayout) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_SetGeometry(self_: *mut QVBoxLayout, geometry: *const QRect);
    pub fn QVBoxLayout_SuperSetGeometry(self_: *mut QVBoxLayout, geometry: *const QRect);
    pub fn QVBoxLayout_Geometry(self_: *const QVBoxLayout) -> *mut QRect;
    pub fn QVBoxLayout_SuperGeometry(self_: *const QVBoxLayout) -> *mut QRect;
    pub fn QVBoxLayout_IndexOf(
        self_: *const QVBoxLayout,
        param1: *const QWidget,
    ) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_SuperIndexOf(
        self_: *const QVBoxLayout,
        param1: *const QWidget,
    ) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_IsEmpty(self_: *const QVBoxLayout) -> bool;
    pub fn QVBoxLayout_SuperIsEmpty(self_: *const QVBoxLayout) -> bool;
    pub fn QVBoxLayout_ControlTypes(self_: *const QVBoxLayout) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_SuperControlTypes(
        self_: *const QVBoxLayout,
    ) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_ReplaceWidget(
        self_: *mut QVBoxLayout,
        from: *mut QWidget,
        to: *mut QWidget,
        options: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QVBoxLayout_SuperReplaceWidget(
        self_: *mut QVBoxLayout,
        from: *mut QWidget,
        to: *mut QWidget,
        options: ::std::os::raw::c_int,
    ) -> *mut QLayoutItem;
    pub fn QVBoxLayout_Layout(self_: *mut QVBoxLayout) -> *mut QLayout;
    pub fn QVBoxLayout_SuperLayout(self_: *mut QVBoxLayout) -> *mut QLayout;
    pub fn QVBoxLayout_ChildEvent(self_: *mut QVBoxLayout, e: *mut QChildEvent);
    pub fn QVBoxLayout_SuperChildEvent(self_: *mut QVBoxLayout, e: *mut QChildEvent);
    pub fn QVBoxLayout_Event(self_: *mut QVBoxLayout, event: *mut QEvent) -> bool;
    pub fn QVBoxLayout_SuperEvent(self_: *mut QVBoxLayout, event: *mut QEvent) -> bool;
    pub fn QVBoxLayout_EventFilter(
        self_: *mut QVBoxLayout,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QVBoxLayout_SuperEventFilter(
        self_: *mut QVBoxLayout,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QVBoxLayout_TimerEvent(self_: *mut QVBoxLayout, event: *mut QTimerEvent);
    pub fn QVBoxLayout_SuperTimerEvent(self_: *mut QVBoxLayout, event: *mut QTimerEvent);
    pub fn QVBoxLayout_CustomEvent(self_: *mut QVBoxLayout, event: *mut QEvent);
    pub fn QVBoxLayout_SuperCustomEvent(self_: *mut QVBoxLayout, event: *mut QEvent);
    pub fn QVBoxLayout_ConnectNotify(
        self_: *mut QVBoxLayout,
        signal: *const QMetaMethod,
    );
    pub fn QVBoxLayout_SuperConnectNotify(
        self_: *mut QVBoxLayout,
        signal: *const QMetaMethod,
    );
    pub fn QVBoxLayout_DisconnectNotify(
        self_: *mut QVBoxLayout,
        signal: *const QMetaMethod,
    );
    pub fn QVBoxLayout_SuperDisconnectNotify(
        self_: *mut QVBoxLayout,
        signal: *const QMetaMethod,
    );
    pub fn QVBoxLayout_Widget(self_: *const QVBoxLayout) -> *mut QWidget;
    pub fn QVBoxLayout_SuperWidget(self_: *const QVBoxLayout) -> *mut QWidget;
    pub fn QVBoxLayout_SpacerItem(self_: *mut QVBoxLayout) -> *mut QSpacerItem;
    pub fn QVBoxLayout_SuperSpacerItem(self_: *mut QVBoxLayout) -> *mut QSpacerItem;
    pub fn QVBoxLayout_WidgetEvent(self_: *mut QVBoxLayout, param1: *mut QEvent);
    pub fn QVBoxLayout_AddChildLayout(self_: *mut QVBoxLayout, l: *mut QLayout);
    pub fn QVBoxLayout_AddChildWidget(self_: *mut QVBoxLayout, w: *mut QWidget);
    pub fn QVBoxLayout_AdoptLayout(
        self_: *mut QVBoxLayout,
        layout: *mut QLayout,
    ) -> bool;
    pub fn QVBoxLayout_AlignmentRect(
        self_: *const QVBoxLayout,
        param1: *const QRect,
    ) -> *mut QRect;
    pub fn QVBoxLayout_Sender(self_: *const QVBoxLayout) -> *mut QObject;
    pub fn QVBoxLayout_SenderSignalIndex(
        self_: *const QVBoxLayout,
    ) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_Receivers(
        self_: *const QVBoxLayout,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QVBoxLayout_IsSignalConnected(
        self_: *const QVBoxLayout,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QVBoxLayout_Delete(self_: *mut QVBoxLayout);
    pub fn QLabel_New(parent: *mut QWidget) -> *mut QLabel;
    pub fn QLabel_New2() -> *mut QLabel;
    pub fn QLabel_New3(text: libqt_string) -> *mut QLabel;
    pub fn QLabel_New4(parent: *mut QWidget, f: ::std::os::raw::c_int) -> *mut QLabel;
    pub fn QLabel_New5(text: libqt_string, parent: *mut QWidget) -> *mut QLabel;
    pub fn QLabel_New6(
        text: libqt_string,
        parent: *mut QWidget,
        f: ::std::os::raw::c_int,
    ) -> *mut QLabel;
    pub fn QLabel_MetaObject(self_: *const QLabel) -> *mut QMetaObject;
    pub fn QLabel_Metacast(
        self_: *mut QLabel,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QLabel_Metacall(
        self_: *mut QLabel,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QLabel_Text(self_: *const QLabel) -> libqt_string;
    pub fn QLabel_Pixmap(
        self_: *const QLabel,
        param1: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QLabel_Pixmap2(self_: *const QLabel) -> *mut QPixmap;
    pub fn QLabel_Picture(
        self_: *const QLabel,
        param1: ::std::os::raw::c_int,
    ) -> *mut QPicture;
    pub fn QLabel_Picture2(self_: *const QLabel) -> *mut QPicture;
    pub fn QLabel_Movie(self_: *const QLabel) -> *mut QMovie;
    pub fn QLabel_TextFormat(self_: *const QLabel) -> ::std::os::raw::c_int;
    pub fn QLabel_SetTextFormat(self_: *mut QLabel, textFormat: ::std::os::raw::c_int);
    pub fn QLabel_SetResourceProvider(self_: *mut QLabel, provider: isize);
    pub fn QLabel_Alignment(self_: *const QLabel) -> ::std::os::raw::c_int;
    pub fn QLabel_SetAlignment(self_: *mut QLabel, alignment: ::std::os::raw::c_int);
    pub fn QLabel_SetWordWrap(self_: *mut QLabel, on: bool);
    pub fn QLabel_WordWrap(self_: *const QLabel) -> bool;
    pub fn QLabel_Indent(self_: *const QLabel) -> ::std::os::raw::c_int;
    pub fn QLabel_SetIndent(self_: *mut QLabel, indent: ::std::os::raw::c_int);
    pub fn QLabel_Margin(self_: *const QLabel) -> ::std::os::raw::c_int;
    pub fn QLabel_SetMargin(self_: *mut QLabel, margin: ::std::os::raw::c_int);
    pub fn QLabel_HasScaledContents(self_: *const QLabel) -> bool;
    pub fn QLabel_SetScaledContents(self_: *mut QLabel, scaledContents: bool);
    pub fn QLabel_SizeHint(self_: *const QLabel) -> *mut QSize;
    pub fn QLabel_MinimumSizeHint(self_: *const QLabel) -> *mut QSize;
    pub fn QLabel_SetBuddy(self_: *mut QLabel, buddy: *mut QWidget);
    pub fn QLabel_Buddy(self_: *const QLabel) -> *mut QWidget;
    pub fn QLabel_HeightForWidth(
        self_: *const QLabel,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QLabel_OpenExternalLinks(self_: *const QLabel) -> bool;
    pub fn QLabel_SetOpenExternalLinks(self_: *mut QLabel, open: bool);
    pub fn QLabel_SetTextInteractionFlags(
        self_: *mut QLabel,
        flags: ::std::os::raw::c_int,
    );
    pub fn QLabel_TextInteractionFlags(self_: *const QLabel) -> ::std::os::raw::c_int;
    pub fn QLabel_SetSelection(
        self_: *mut QLabel,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
    );
    pub fn QLabel_HasSelectedText(self_: *const QLabel) -> bool;
    pub fn QLabel_SelectedText(self_: *const QLabel) -> libqt_string;
    pub fn QLabel_SelectionStart(self_: *const QLabel) -> ::std::os::raw::c_int;
    pub fn QLabel_SetText(self_: *mut QLabel, text: libqt_string);
    pub fn QLabel_SetPixmap(self_: *mut QLabel, pixmap: *const QPixmap);
    pub fn QLabel_SetPicture(self_: *mut QLabel, picture: *const QPicture);
    pub fn QLabel_SetMovie(self_: *mut QLabel, movie: *mut QMovie);
    pub fn QLabel_SetNum(self_: *mut QLabel, num: ::std::os::raw::c_int);
    pub fn QLabel_SetNum2(self_: *mut QLabel, num: f64);
    pub fn QLabel_Clear(self_: *mut QLabel);
    pub fn QLabel_LinkActivated(self_: *mut QLabel, link: libqt_string);
    pub fn QLabel_LinkHovered(self_: *mut QLabel, link: libqt_string);
    pub fn QLabel_Event(self_: *mut QLabel, e: *mut QEvent) -> bool;
    pub fn QLabel_KeyPressEvent(self_: *mut QLabel, ev: *mut QKeyEvent);
    pub fn QLabel_PaintEvent(self_: *mut QLabel, param1: *mut QPaintEvent);
    pub fn QLabel_ChangeEvent(self_: *mut QLabel, param1: *mut QEvent);
    pub fn QLabel_MousePressEvent(self_: *mut QLabel, ev: *mut QMouseEvent);
    pub fn QLabel_MouseMoveEvent(self_: *mut QLabel, ev: *mut QMouseEvent);
    pub fn QLabel_MouseReleaseEvent(self_: *mut QLabel, ev: *mut QMouseEvent);
    pub fn QLabel_ContextMenuEvent(self_: *mut QLabel, ev: *mut QContextMenuEvent);
    pub fn QLabel_FocusInEvent(self_: *mut QLabel, ev: *mut QFocusEvent);
    pub fn QLabel_FocusOutEvent(self_: *mut QLabel, ev: *mut QFocusEvent);
    pub fn QLabel_FocusNextPrevChild(self_: *mut QLabel, next: bool) -> bool;
    pub fn QLabel_SuperMetaObject(self_: *const QLabel) -> *mut QMetaObject;
    pub fn QLabel_SuperMetacast(
        self_: *mut QLabel,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QLabel_SuperMetacall(
        self_: *mut QLabel,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QLabel_SuperSizeHint(self_: *const QLabel) -> *mut QSize;
    pub fn QLabel_SuperMinimumSizeHint(self_: *const QLabel) -> *mut QSize;
    pub fn QLabel_SuperHeightForWidth(
        self_: *const QLabel,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QLabel_SuperEvent(self_: *mut QLabel, e: *mut QEvent) -> bool;
    pub fn QLabel_SuperKeyPressEvent(self_: *mut QLabel, ev: *mut QKeyEvent);
    pub fn QLabel_SuperPaintEvent(self_: *mut QLabel, param1: *mut QPaintEvent);
    pub fn QLabel_SuperChangeEvent(self_: *mut QLabel, param1: *mut QEvent);
    pub fn QLabel_SuperMousePressEvent(self_: *mut QLabel, ev: *mut QMouseEvent);
    pub fn QLabel_SuperMouseMoveEvent(self_: *mut QLabel, ev: *mut QMouseEvent);
    pub fn QLabel_SuperMouseReleaseEvent(self_: *mut QLabel, ev: *mut QMouseEvent);
    pub fn QLabel_SuperContextMenuEvent(self_: *mut QLabel, ev: *mut QContextMenuEvent);
    pub fn QLabel_SuperFocusInEvent(self_: *mut QLabel, ev: *mut QFocusEvent);
    pub fn QLabel_SuperFocusOutEvent(self_: *mut QLabel, ev: *mut QFocusEvent);
    pub fn QLabel_SuperFocusNextPrevChild(self_: *mut QLabel, next: bool) -> bool;
    pub fn QLabel_InitStyleOption(self_: *const QLabel, option: *mut QStyleOptionFrame);
    pub fn QLabel_SuperInitStyleOption(
        self_: *const QLabel,
        option: *mut QStyleOptionFrame,
    );
    pub fn QLabel_DevType(self_: *const QLabel) -> ::std::os::raw::c_int;
    pub fn QLabel_SuperDevType(self_: *const QLabel) -> ::std::os::raw::c_int;
    pub fn QLabel_SetVisible(self_: *mut QLabel, visible: bool);
    pub fn QLabel_SuperSetVisible(self_: *mut QLabel, visible: bool);
    pub fn QLabel_HasHeightForWidth(self_: *const QLabel) -> bool;
    pub fn QLabel_SuperHasHeightForWidth(self_: *const QLabel) -> bool;
    pub fn QLabel_PaintEngine(self_: *const QLabel) -> *mut QPaintEngine;
    pub fn QLabel_SuperPaintEngine(self_: *const QLabel) -> *mut QPaintEngine;
    pub fn QLabel_MouseDoubleClickEvent(self_: *mut QLabel, event: *mut QMouseEvent);
    pub fn QLabel_SuperMouseDoubleClickEvent(
        self_: *mut QLabel,
        event: *mut QMouseEvent,
    );
    pub fn QLabel_WheelEvent(self_: *mut QLabel, event: *mut QWheelEvent);
    pub fn QLabel_SuperWheelEvent(self_: *mut QLabel, event: *mut QWheelEvent);
    pub fn QLabel_KeyReleaseEvent(self_: *mut QLabel, event: *mut QKeyEvent);
    pub fn QLabel_SuperKeyReleaseEvent(self_: *mut QLabel, event: *mut QKeyEvent);
    pub fn QLabel_EnterEvent(self_: *mut QLabel, event: *mut QEnterEvent);
    pub fn QLabel_SuperEnterEvent(self_: *mut QLabel, event: *mut QEnterEvent);
    pub fn QLabel_LeaveEvent(self_: *mut QLabel, event: *mut QEvent);
    pub fn QLabel_SuperLeaveEvent(self_: *mut QLabel, event: *mut QEvent);
    pub fn QLabel_MoveEvent(self_: *mut QLabel, event: *mut QMoveEvent);
    pub fn QLabel_SuperMoveEvent(self_: *mut QLabel, event: *mut QMoveEvent);
    pub fn QLabel_ResizeEvent(self_: *mut QLabel, event: *mut QResizeEvent);
    pub fn QLabel_SuperResizeEvent(self_: *mut QLabel, event: *mut QResizeEvent);
    pub fn QLabel_CloseEvent(self_: *mut QLabel, event: *mut QCloseEvent);
    pub fn QLabel_SuperCloseEvent(self_: *mut QLabel, event: *mut QCloseEvent);
    pub fn QLabel_TabletEvent(self_: *mut QLabel, event: *mut QTabletEvent);
    pub fn QLabel_SuperTabletEvent(self_: *mut QLabel, event: *mut QTabletEvent);
    pub fn QLabel_ActionEvent(self_: *mut QLabel, event: *mut QActionEvent);
    pub fn QLabel_SuperActionEvent(self_: *mut QLabel, event: *mut QActionEvent);
    pub fn QLabel_DragEnterEvent(self_: *mut QLabel, event: *mut QDragEnterEvent);
    pub fn QLabel_SuperDragEnterEvent(self_: *mut QLabel, event: *mut QDragEnterEvent);
    pub fn QLabel_DragMoveEvent(self_: *mut QLabel, event: *mut QDragMoveEvent);
    pub fn QLabel_SuperDragMoveEvent(self_: *mut QLabel, event: *mut QDragMoveEvent);
    pub fn QLabel_DragLeaveEvent(self_: *mut QLabel, event: *mut QDragLeaveEvent);
    pub fn QLabel_SuperDragLeaveEvent(self_: *mut QLabel, event: *mut QDragLeaveEvent);
    pub fn QLabel_DropEvent(self_: *mut QLabel, event: *mut QDropEvent);
    pub fn QLabel_SuperDropEvent(self_: *mut QLabel, event: *mut QDropEvent);
    pub fn QLabel_ShowEvent(self_: *mut QLabel, event: *mut QShowEvent);
    pub fn QLabel_SuperShowEvent(self_: *mut QLabel, event: *mut QShowEvent);
    pub fn QLabel_HideEvent(self_: *mut QLabel, event: *mut QHideEvent);
    pub fn QLabel_SuperHideEvent(self_: *mut QLabel, event: *mut QHideEvent);
    pub fn QLabel_NativeEvent(
        self_: *mut QLabel,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QLabel_SuperNativeEvent(
        self_: *mut QLabel,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QLabel_Metric(
        self_: *const QLabel,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QLabel_SuperMetric(
        self_: *const QLabel,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QLabel_InitPainter(self_: *const QLabel, painter: *mut QPainter);
    pub fn QLabel_SuperInitPainter(self_: *const QLabel, painter: *mut QPainter);
    pub fn QLabel_Redirected(
        self_: *const QLabel,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QLabel_SuperRedirected(
        self_: *const QLabel,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QLabel_SharedPainter(self_: *const QLabel) -> *mut QPainter;
    pub fn QLabel_SuperSharedPainter(self_: *const QLabel) -> *mut QPainter;
    pub fn QLabel_InputMethodEvent(self_: *mut QLabel, param1: *mut QInputMethodEvent);
    pub fn QLabel_SuperInputMethodEvent(
        self_: *mut QLabel,
        param1: *mut QInputMethodEvent,
    );
    pub fn QLabel_InputMethodQuery(
        self_: *const QLabel,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QLabel_SuperInputMethodQuery(
        self_: *const QLabel,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QLabel_EventFilter(
        self_: *mut QLabel,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QLabel_SuperEventFilter(
        self_: *mut QLabel,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QLabel_TimerEvent(self_: *mut QLabel, event: *mut QTimerEvent);
    pub fn QLabel_SuperTimerEvent(self_: *mut QLabel, event: *mut QTimerEvent);
    pub fn QLabel_ChildEvent(self_: *mut QLabel, event: *mut QChildEvent);
    pub fn QLabel_SuperChildEvent(self_: *mut QLabel, event: *mut QChildEvent);
    pub fn QLabel_CustomEvent(self_: *mut QLabel, event: *mut QEvent);
    pub fn QLabel_SuperCustomEvent(self_: *mut QLabel, event: *mut QEvent);
    pub fn QLabel_ConnectNotify(self_: *mut QLabel, signal: *const QMetaMethod);
    pub fn QLabel_SuperConnectNotify(self_: *mut QLabel, signal: *const QMetaMethod);
    pub fn QLabel_DisconnectNotify(self_: *mut QLabel, signal: *const QMetaMethod);
    pub fn QLabel_SuperDisconnectNotify(self_: *mut QLabel, signal: *const QMetaMethod);
    pub fn QLabel_DrawFrame(self_: *mut QLabel, param1: *mut QPainter);
    pub fn QLabel_UpdateMicroFocus(self_: *mut QLabel);
    pub fn QLabel_Create(self_: *mut QLabel);
    pub fn QLabel_Destroy(self_: *mut QLabel);
    pub fn QLabel_FocusNextChild(self_: *mut QLabel) -> bool;
    pub fn QLabel_FocusPreviousChild(self_: *mut QLabel) -> bool;
    pub fn QLabel_Sender(self_: *const QLabel) -> *mut QObject;
    pub fn QLabel_SenderSignalIndex(self_: *const QLabel) -> ::std::os::raw::c_int;
    pub fn QLabel_Receivers(
        self_: *const QLabel,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QLabel_IsSignalConnected(
        self_: *const QLabel,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QLabel_GetDecodedMetricF(
        self_: *const QLabel,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QLabel_Delete(self_: *mut QLabel);
    pub fn QPixmap_New() -> *mut QPixmap;
    pub fn QPixmap_New2(
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QPixmap_New3(param1: *const QSize) -> *mut QPixmap;
    pub fn QPixmap_New4(fileName: libqt_string) -> *mut QPixmap;
    pub fn QPixmap_New5(xpm: *mut *const ::std::os::raw::c_char) -> *mut QPixmap;
    pub fn QPixmap_New6(param1: *const QPixmap) -> *mut QPixmap;
    pub fn QPixmap_New7(
        fileName: libqt_string,
        format: *const ::std::os::raw::c_char,
    ) -> *mut QPixmap;
    pub fn QPixmap_New8(
        fileName: libqt_string,
        format: *const ::std::os::raw::c_char,
        flags: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QPixmap_Swap(self_: *mut QPixmap, other: *mut QPixmap);
    pub fn QPixmap_ToQVariant(self_: *const QPixmap) -> *mut QVariant;
    pub fn QPixmap_IsNull(self_: *const QPixmap) -> bool;
    pub fn QPixmap_DevType(self_: *const QPixmap) -> ::std::os::raw::c_int;
    pub fn QPixmap_Width(self_: *const QPixmap) -> ::std::os::raw::c_int;
    pub fn QPixmap_Height(self_: *const QPixmap) -> ::std::os::raw::c_int;
    pub fn QPixmap_Size(self_: *const QPixmap) -> *mut QSize;
    pub fn QPixmap_Rect(self_: *const QPixmap) -> *mut QRect;
    pub fn QPixmap_Depth(self_: *const QPixmap) -> ::std::os::raw::c_int;
    pub fn QPixmap_DefaultDepth() -> ::std::os::raw::c_int;
    pub fn QPixmap_Fill(self_: *mut QPixmap);
    pub fn QPixmap_Mask(self_: *const QPixmap) -> *mut QBitmap;
    pub fn QPixmap_SetMask(self_: *mut QPixmap, mask: *const QBitmap);
    pub fn QPixmap_DevicePixelRatio(self_: *const QPixmap) -> f64;
    pub fn QPixmap_SetDevicePixelRatio(self_: *mut QPixmap, scaleFactor: f64);
    pub fn QPixmap_DeviceIndependentSize(self_: *const QPixmap) -> *mut QSizeF;
    pub fn QPixmap_HasAlpha(self_: *const QPixmap) -> bool;
    pub fn QPixmap_HasAlphaChannel(self_: *const QPixmap) -> bool;
    pub fn QPixmap_CreateHeuristicMask(self_: *const QPixmap) -> *mut QBitmap;
    pub fn QPixmap_CreateMaskFromColor(
        self_: *const QPixmap,
        maskColor: *const QColor,
    ) -> *mut QBitmap;
    pub fn QPixmap_Scaled(
        self_: *const QPixmap,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QPixmap_Scaled2(self_: *const QPixmap, s: *const QSize) -> *mut QPixmap;
    pub fn QPixmap_ScaledToWidth(
        self_: *const QPixmap,
        w: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QPixmap_ScaledToHeight(
        self_: *const QPixmap,
        h: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QPixmap_Transformed(
        self_: *const QPixmap,
        param1: *const QTransform,
    ) -> *mut QPixmap;
    pub fn QPixmap_TrueMatrix(
        m: *const QTransform,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
    ) -> *mut QTransform;
    pub fn QPixmap_ToImage(self_: *const QPixmap) -> *mut QImage;
    pub fn QPixmap_FromImage(image: *const QImage) -> *mut QPixmap;
    pub fn QPixmap_FromImageReader(imageReader: *mut QImageReader) -> *mut QPixmap;
    pub fn QPixmap_Load(self_: *mut QPixmap, fileName: libqt_string) -> bool;
    pub fn QPixmap_LoadFromData(
        self_: *mut QPixmap,
        buf: *const ::std::os::raw::c_uchar,
        len: ::std::os::raw::c_uint,
    ) -> bool;
    pub fn QPixmap_LoadFromData2(self_: *mut QPixmap, data: libqt_string) -> bool;
    pub fn QPixmap_Save(self_: *const QPixmap, fileName: libqt_string) -> bool;
    pub fn QPixmap_Save2(self_: *const QPixmap, device: *mut QIODevice) -> bool;
    pub fn QPixmap_ConvertFromImage(self_: *mut QPixmap, img: *const QImage) -> bool;
    pub fn QPixmap_Copy(
        self_: *const QPixmap,
        x: ::std::os::raw::c_int,
        y: ::std::os::raw::c_int,
        width: ::std::os::raw::c_int,
        height: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QPixmap_Copy2(self_: *const QPixmap) -> *mut QPixmap;
    pub fn QPixmap_Scroll(
        self_: *mut QPixmap,
        dx: ::std::os::raw::c_int,
        dy: ::std::os::raw::c_int,
        x: ::std::os::raw::c_int,
        y: ::std::os::raw::c_int,
        width: ::std::os::raw::c_int,
        height: ::std::os::raw::c_int,
    );
    pub fn QPixmap_Scroll2(
        self_: *mut QPixmap,
        dx: ::std::os::raw::c_int,
        dy: ::std::os::raw::c_int,
        rect: *const QRect,
    );
    pub fn QPixmap_CacheKey(self_: *const QPixmap) -> ::std::os::raw::c_longlong;
    pub fn QPixmap_IsDetached(self_: *const QPixmap) -> bool;
    pub fn QPixmap_Detach(self_: *mut QPixmap);
    pub fn QPixmap_IsQBitmap(self_: *const QPixmap) -> bool;
    pub fn QPixmap_PaintEngine(self_: *const QPixmap) -> *mut QPaintEngine;
    pub fn QPixmap_OperatorNot(self_: *const QPixmap) -> bool;
    pub fn QPixmap_Metric(
        self_: *const QPixmap,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QPixmap_Fill1(self_: *mut QPixmap, fillColor: *const QColor);
    pub fn QPixmap_CreateHeuristicMask1(
        self_: *const QPixmap,
        clipTight: bool,
    ) -> *mut QBitmap;
    pub fn QPixmap_CreateMaskFromColor2(
        self_: *const QPixmap,
        maskColor: *const QColor,
        mode: ::std::os::raw::c_int,
    ) -> *mut QBitmap;
    pub fn QPixmap_Scaled3(
        self_: *const QPixmap,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
        aspectMode: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QPixmap_Scaled4(
        self_: *const QPixmap,
        w: ::std::os::raw::c_int,
        h: ::std::os::raw::c_int,
        aspectMode: ::std::os::raw::c_int,
        mode: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QPixmap_Scaled22(
        self_: *const QPixmap,
        s: *const QSize,
        aspectMode: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QPixmap_Scaled32(
        self_: *const QPixmap,
        s: *const QSize,
        aspectMode: ::std::os::raw::c_int,
        mode: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QPixmap_ScaledToWidth2(
        self_: *const QPixmap,
        w: ::std::os::raw::c_int,
        mode: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QPixmap_ScaledToHeight2(
        self_: *const QPixmap,
        h: ::std::os::raw::c_int,
        mode: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QPixmap_Transformed2(
        self_: *const QPixmap,
        param1: *const QTransform,
        mode: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QPixmap_FromImage2(
        image: *const QImage,
        flags: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QPixmap_FromImageReader2(
        imageReader: *mut QImageReader,
        flags: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QPixmap_Load2(
        self_: *mut QPixmap,
        fileName: libqt_string,
        format: *const ::std::os::raw::c_char,
    ) -> bool;
    pub fn QPixmap_Load3(
        self_: *mut QPixmap,
        fileName: libqt_string,
        format: *const ::std::os::raw::c_char,
        flags: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QPixmap_LoadFromData3(
        self_: *mut QPixmap,
        buf: *const ::std::os::raw::c_uchar,
        len: ::std::os::raw::c_uint,
        format: *const ::std::os::raw::c_char,
    ) -> bool;
    pub fn QPixmap_LoadFromData4(
        self_: *mut QPixmap,
        buf: *const ::std::os::raw::c_uchar,
        len: ::std::os::raw::c_uint,
        format: *const ::std::os::raw::c_char,
        flags: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QPixmap_LoadFromData22(
        self_: *mut QPixmap,
        data: libqt_string,
        format: *const ::std::os::raw::c_char,
    ) -> bool;
    pub fn QPixmap_LoadFromData32(
        self_: *mut QPixmap,
        data: libqt_string,
        format: *const ::std::os::raw::c_char,
        flags: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QPixmap_Save22(
        self_: *const QPixmap,
        fileName: libqt_string,
        format: *const ::std::os::raw::c_char,
    ) -> bool;
    pub fn QPixmap_Save3(
        self_: *const QPixmap,
        fileName: libqt_string,
        format: *const ::std::os::raw::c_char,
        quality: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QPixmap_Save23(
        self_: *const QPixmap,
        device: *mut QIODevice,
        format: *const ::std::os::raw::c_char,
    ) -> bool;
    pub fn QPixmap_Save32(
        self_: *const QPixmap,
        device: *mut QIODevice,
        format: *const ::std::os::raw::c_char,
        quality: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QPixmap_ConvertFromImage2(
        self_: *mut QPixmap,
        img: *const QImage,
        flags: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QPixmap_Copy1(self_: *const QPixmap, rect: *const QRect) -> *mut QPixmap;
    pub fn QPixmap_Scroll7(
        self_: *mut QPixmap,
        dx: ::std::os::raw::c_int,
        dy: ::std::os::raw::c_int,
        x: ::std::os::raw::c_int,
        y: ::std::os::raw::c_int,
        width: ::std::os::raw::c_int,
        height: ::std::os::raw::c_int,
        exposed: *mut QRegion,
    );
    pub fn QPixmap_Scroll4(
        self_: *mut QPixmap,
        dx: ::std::os::raw::c_int,
        dy: ::std::os::raw::c_int,
        rect: *const QRect,
        exposed: *mut QRegion,
    );
    pub fn QPixmap_SuperDevType(self_: *const QPixmap) -> ::std::os::raw::c_int;
    pub fn QPixmap_SuperPaintEngine(self_: *const QPixmap) -> *mut QPaintEngine;
    pub fn QPixmap_SuperMetric(
        self_: *const QPixmap,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QPixmap_InitPainter(self_: *const QPixmap, painter: *mut QPainter);
    pub fn QPixmap_SuperInitPainter(self_: *const QPixmap, painter: *mut QPainter);
    pub fn QPixmap_Redirected(
        self_: *const QPixmap,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QPixmap_SuperRedirected(
        self_: *const QPixmap,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QPixmap_SharedPainter(self_: *const QPixmap) -> *mut QPainter;
    pub fn QPixmap_SuperSharedPainter(self_: *const QPixmap) -> *mut QPainter;
    pub fn QPixmap_FromImageInPlace(
        self_: *mut QPixmap,
        image: *mut QImage,
    ) -> *mut QPixmap;
    pub fn QPixmap_FromImageInPlace2(
        self_: *mut QPixmap,
        image: *mut QImage,
        flags: ::std::os::raw::c_int,
    ) -> *mut QPixmap;
    pub fn QPixmap_GetDecodedMetricF(
        self_: *const QPixmap,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QPixmap_Delete(self_: *mut QPixmap);
    pub fn QToolButton_New(parent: *mut QWidget) -> *mut QToolButton;
    pub fn QToolButton_New2() -> *mut QToolButton;
    pub fn QToolButton_MetaObject(self_: *const QToolButton) -> *mut QMetaObject;
    pub fn QToolButton_Metacast(
        self_: *mut QToolButton,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QToolButton_Metacall(
        self_: *mut QToolButton,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QToolButton_SizeHint(self_: *const QToolButton) -> *mut QSize;
    pub fn QToolButton_MinimumSizeHint(self_: *const QToolButton) -> *mut QSize;
    pub fn QToolButton_ToolButtonStyle(
        self_: *const QToolButton,
    ) -> ::std::os::raw::c_int;
    pub fn QToolButton_ArrowType(self_: *const QToolButton) -> ::std::os::raw::c_int;
    pub fn QToolButton_SetArrowType(
        self_: *mut QToolButton,
        type_: ::std::os::raw::c_int,
    );
    pub fn QToolButton_SetMenu(self_: *mut QToolButton, menu: *mut QMenu);
    pub fn QToolButton_Menu(self_: *const QToolButton) -> *mut QMenu;
    pub fn QToolButton_SetPopupMode(
        self_: *mut QToolButton,
        mode: ::std::os::raw::c_int,
    );
    pub fn QToolButton_PopupMode(self_: *const QToolButton) -> ::std::os::raw::c_int;
    pub fn QToolButton_DefaultAction(self_: *const QToolButton) -> *mut QAction;
    pub fn QToolButton_SetAutoRaise(self_: *mut QToolButton, enable: bool);
    pub fn QToolButton_AutoRaise(self_: *const QToolButton) -> bool;
    pub fn QToolButton_ShowMenu(self_: *mut QToolButton);
    pub fn QToolButton_SetToolButtonStyle(
        self_: *mut QToolButton,
        style: ::std::os::raw::c_int,
    );
    pub fn QToolButton_SetDefaultAction(
        self_: *mut QToolButton,
        defaultAction: *mut QAction,
    );
    pub fn QToolButton_Triggered(self_: *mut QToolButton, param1: *mut QAction);
    pub fn QToolButton_Event(self_: *mut QToolButton, e: *mut QEvent) -> bool;
    pub fn QToolButton_MousePressEvent(
        self_: *mut QToolButton,
        param1: *mut QMouseEvent,
    );
    pub fn QToolButton_MouseReleaseEvent(
        self_: *mut QToolButton,
        param1: *mut QMouseEvent,
    );
    pub fn QToolButton_PaintEvent(self_: *mut QToolButton, param1: *mut QPaintEvent);
    pub fn QToolButton_ActionEvent(self_: *mut QToolButton, param1: *mut QActionEvent);
    pub fn QToolButton_EnterEvent(self_: *mut QToolButton, param1: *mut QEnterEvent);
    pub fn QToolButton_LeaveEvent(self_: *mut QToolButton, param1: *mut QEvent);
    pub fn QToolButton_TimerEvent(self_: *mut QToolButton, param1: *mut QTimerEvent);
    pub fn QToolButton_ChangeEvent(self_: *mut QToolButton, param1: *mut QEvent);
    pub fn QToolButton_HitButton(self_: *const QToolButton, pos: *const QPoint) -> bool;
    pub fn QToolButton_CheckStateSet(self_: *mut QToolButton);
    pub fn QToolButton_NextCheckState(self_: *mut QToolButton);
    pub fn QToolButton_InitStyleOption(
        self_: *const QToolButton,
        option: *mut QStyleOptionToolButton,
    );
    pub fn QToolButton_SuperMetaObject(self_: *const QToolButton) -> *mut QMetaObject;
    pub fn QToolButton_SuperMetacast(
        self_: *mut QToolButton,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QToolButton_SuperMetacall(
        self_: *mut QToolButton,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QToolButton_SuperSizeHint(self_: *const QToolButton) -> *mut QSize;
    pub fn QToolButton_SuperMinimumSizeHint(self_: *const QToolButton) -> *mut QSize;
    pub fn QToolButton_SuperEvent(self_: *mut QToolButton, e: *mut QEvent) -> bool;
    pub fn QToolButton_SuperMousePressEvent(
        self_: *mut QToolButton,
        param1: *mut QMouseEvent,
    );
    pub fn QToolButton_SuperMouseReleaseEvent(
        self_: *mut QToolButton,
        param1: *mut QMouseEvent,
    );
    pub fn QToolButton_SuperPaintEvent(
        self_: *mut QToolButton,
        param1: *mut QPaintEvent,
    );
    pub fn QToolButton_SuperActionEvent(
        self_: *mut QToolButton,
        param1: *mut QActionEvent,
    );
    pub fn QToolButton_SuperEnterEvent(
        self_: *mut QToolButton,
        param1: *mut QEnterEvent,
    );
    pub fn QToolButton_SuperLeaveEvent(self_: *mut QToolButton, param1: *mut QEvent);
    pub fn QToolButton_SuperTimerEvent(
        self_: *mut QToolButton,
        param1: *mut QTimerEvent,
    );
    pub fn QToolButton_SuperChangeEvent(self_: *mut QToolButton, param1: *mut QEvent);
    pub fn QToolButton_SuperHitButton(
        self_: *const QToolButton,
        pos: *const QPoint,
    ) -> bool;
    pub fn QToolButton_SuperCheckStateSet(self_: *mut QToolButton);
    pub fn QToolButton_SuperNextCheckState(self_: *mut QToolButton);
    pub fn QToolButton_SuperInitStyleOption(
        self_: *const QToolButton,
        option: *mut QStyleOptionToolButton,
    );
    pub fn QToolButton_KeyPressEvent(self_: *mut QToolButton, e: *mut QKeyEvent);
    pub fn QToolButton_SuperKeyPressEvent(self_: *mut QToolButton, e: *mut QKeyEvent);
    pub fn QToolButton_KeyReleaseEvent(self_: *mut QToolButton, e: *mut QKeyEvent);
    pub fn QToolButton_SuperKeyReleaseEvent(self_: *mut QToolButton, e: *mut QKeyEvent);
    pub fn QToolButton_MouseMoveEvent(self_: *mut QToolButton, e: *mut QMouseEvent);
    pub fn QToolButton_SuperMouseMoveEvent(self_: *mut QToolButton, e: *mut QMouseEvent);
    pub fn QToolButton_FocusInEvent(self_: *mut QToolButton, e: *mut QFocusEvent);
    pub fn QToolButton_SuperFocusInEvent(self_: *mut QToolButton, e: *mut QFocusEvent);
    pub fn QToolButton_FocusOutEvent(self_: *mut QToolButton, e: *mut QFocusEvent);
    pub fn QToolButton_SuperFocusOutEvent(self_: *mut QToolButton, e: *mut QFocusEvent);
    pub fn QToolButton_DevType(self_: *const QToolButton) -> ::std::os::raw::c_int;
    pub fn QToolButton_SuperDevType(self_: *const QToolButton) -> ::std::os::raw::c_int;
    pub fn QToolButton_SetVisible(self_: *mut QToolButton, visible: bool);
    pub fn QToolButton_SuperSetVisible(self_: *mut QToolButton, visible: bool);
    pub fn QToolButton_HeightForWidth(
        self_: *const QToolButton,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QToolButton_SuperHeightForWidth(
        self_: *const QToolButton,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QToolButton_HasHeightForWidth(self_: *const QToolButton) -> bool;
    pub fn QToolButton_SuperHasHeightForWidth(self_: *const QToolButton) -> bool;
    pub fn QToolButton_PaintEngine(self_: *const QToolButton) -> *mut QPaintEngine;
    pub fn QToolButton_SuperPaintEngine(self_: *const QToolButton) -> *mut QPaintEngine;
    pub fn QToolButton_MouseDoubleClickEvent(
        self_: *mut QToolButton,
        event: *mut QMouseEvent,
    );
    pub fn QToolButton_SuperMouseDoubleClickEvent(
        self_: *mut QToolButton,
        event: *mut QMouseEvent,
    );
    pub fn QToolButton_WheelEvent(self_: *mut QToolButton, event: *mut QWheelEvent);
    pub fn QToolButton_SuperWheelEvent(self_: *mut QToolButton, event: *mut QWheelEvent);
    pub fn QToolButton_MoveEvent(self_: *mut QToolButton, event: *mut QMoveEvent);
    pub fn QToolButton_SuperMoveEvent(self_: *mut QToolButton, event: *mut QMoveEvent);
    pub fn QToolButton_ResizeEvent(self_: *mut QToolButton, event: *mut QResizeEvent);
    pub fn QToolButton_SuperResizeEvent(
        self_: *mut QToolButton,
        event: *mut QResizeEvent,
    );
    pub fn QToolButton_CloseEvent(self_: *mut QToolButton, event: *mut QCloseEvent);
    pub fn QToolButton_SuperCloseEvent(self_: *mut QToolButton, event: *mut QCloseEvent);
    pub fn QToolButton_ContextMenuEvent(
        self_: *mut QToolButton,
        event: *mut QContextMenuEvent,
    );
    pub fn QToolButton_SuperContextMenuEvent(
        self_: *mut QToolButton,
        event: *mut QContextMenuEvent,
    );
    pub fn QToolButton_TabletEvent(self_: *mut QToolButton, event: *mut QTabletEvent);
    pub fn QToolButton_SuperTabletEvent(
        self_: *mut QToolButton,
        event: *mut QTabletEvent,
    );
    pub fn QToolButton_DragEnterEvent(
        self_: *mut QToolButton,
        event: *mut QDragEnterEvent,
    );
    pub fn QToolButton_SuperDragEnterEvent(
        self_: *mut QToolButton,
        event: *mut QDragEnterEvent,
    );
    pub fn QToolButton_DragMoveEvent(
        self_: *mut QToolButton,
        event: *mut QDragMoveEvent,
    );
    pub fn QToolButton_SuperDragMoveEvent(
        self_: *mut QToolButton,
        event: *mut QDragMoveEvent,
    );
    pub fn QToolButton_DragLeaveEvent(
        self_: *mut QToolButton,
        event: *mut QDragLeaveEvent,
    );
    pub fn QToolButton_SuperDragLeaveEvent(
        self_: *mut QToolButton,
        event: *mut QDragLeaveEvent,
    );
    pub fn QToolButton_DropEvent(self_: *mut QToolButton, event: *mut QDropEvent);
    pub fn QToolButton_SuperDropEvent(self_: *mut QToolButton, event: *mut QDropEvent);
    pub fn QToolButton_ShowEvent(self_: *mut QToolButton, event: *mut QShowEvent);
    pub fn QToolButton_SuperShowEvent(self_: *mut QToolButton, event: *mut QShowEvent);
    pub fn QToolButton_HideEvent(self_: *mut QToolButton, event: *mut QHideEvent);
    pub fn QToolButton_SuperHideEvent(self_: *mut QToolButton, event: *mut QHideEvent);
    pub fn QToolButton_NativeEvent(
        self_: *mut QToolButton,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QToolButton_SuperNativeEvent(
        self_: *mut QToolButton,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QToolButton_Metric(
        self_: *const QToolButton,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QToolButton_SuperMetric(
        self_: *const QToolButton,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QToolButton_InitPainter(self_: *const QToolButton, painter: *mut QPainter);
    pub fn QToolButton_SuperInitPainter(
        self_: *const QToolButton,
        painter: *mut QPainter,
    );
    pub fn QToolButton_Redirected(
        self_: *const QToolButton,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QToolButton_SuperRedirected(
        self_: *const QToolButton,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QToolButton_SharedPainter(self_: *const QToolButton) -> *mut QPainter;
    pub fn QToolButton_SuperSharedPainter(self_: *const QToolButton) -> *mut QPainter;
    pub fn QToolButton_InputMethodEvent(
        self_: *mut QToolButton,
        param1: *mut QInputMethodEvent,
    );
    pub fn QToolButton_SuperInputMethodEvent(
        self_: *mut QToolButton,
        param1: *mut QInputMethodEvent,
    );
    pub fn QToolButton_InputMethodQuery(
        self_: *const QToolButton,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QToolButton_SuperInputMethodQuery(
        self_: *const QToolButton,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QToolButton_FocusNextPrevChild(self_: *mut QToolButton, next: bool) -> bool;
    pub fn QToolButton_SuperFocusNextPrevChild(
        self_: *mut QToolButton,
        next: bool,
    ) -> bool;
    pub fn QToolButton_EventFilter(
        self_: *mut QToolButton,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QToolButton_SuperEventFilter(
        self_: *mut QToolButton,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QToolButton_ChildEvent(self_: *mut QToolButton, event: *mut QChildEvent);
    pub fn QToolButton_SuperChildEvent(self_: *mut QToolButton, event: *mut QChildEvent);
    pub fn QToolButton_CustomEvent(self_: *mut QToolButton, event: *mut QEvent);
    pub fn QToolButton_SuperCustomEvent(self_: *mut QToolButton, event: *mut QEvent);
    pub fn QToolButton_ConnectNotify(
        self_: *mut QToolButton,
        signal: *const QMetaMethod,
    );
    pub fn QToolButton_SuperConnectNotify(
        self_: *mut QToolButton,
        signal: *const QMetaMethod,
    );
    pub fn QToolButton_DisconnectNotify(
        self_: *mut QToolButton,
        signal: *const QMetaMethod,
    );
    pub fn QToolButton_SuperDisconnectNotify(
        self_: *mut QToolButton,
        signal: *const QMetaMethod,
    );
    pub fn QToolButton_UpdateMicroFocus(self_: *mut QToolButton);
    pub fn QToolButton_Create(self_: *mut QToolButton);
    pub fn QToolButton_Destroy(self_: *mut QToolButton);
    pub fn QToolButton_FocusNextChild(self_: *mut QToolButton) -> bool;
    pub fn QToolButton_FocusPreviousChild(self_: *mut QToolButton) -> bool;
    pub fn QToolButton_Sender(self_: *const QToolButton) -> *mut QObject;
    pub fn QToolButton_SenderSignalIndex(
        self_: *const QToolButton,
    ) -> ::std::os::raw::c_int;
    pub fn QToolButton_Receivers(
        self_: *const QToolButton,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QToolButton_IsSignalConnected(
        self_: *const QToolButton,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QToolButton_GetDecodedMetricF(
        self_: *const QToolButton,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QToolButton_Delete(self_: *mut QToolButton);
    pub fn QTabWidget_New(parent: *mut QWidget) -> *mut QTabWidget;
    pub fn QTabWidget_New2() -> *mut QTabWidget;
    pub fn QTabWidget_MetaObject(self_: *const QTabWidget) -> *mut QMetaObject;
    pub fn QTabWidget_Metacast(
        self_: *mut QTabWidget,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QTabWidget_Metacall(
        self_: *mut QTabWidget,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QTabWidget_AddTab(
        self_: *mut QTabWidget,
        widget: *mut QWidget,
        param2: libqt_string,
    ) -> ::std::os::raw::c_int;
    pub fn QTabWidget_AddTab2(
        self_: *mut QTabWidget,
        widget: *mut QWidget,
        icon: *const QIcon,
        label: libqt_string,
    ) -> ::std::os::raw::c_int;
    pub fn QTabWidget_InsertTab(
        self_: *mut QTabWidget,
        index: ::std::os::raw::c_int,
        widget: *mut QWidget,
        param3: libqt_string,
    ) -> ::std::os::raw::c_int;
    pub fn QTabWidget_InsertTab2(
        self_: *mut QTabWidget,
        index: ::std::os::raw::c_int,
        widget: *mut QWidget,
        icon: *const QIcon,
        label: libqt_string,
    ) -> ::std::os::raw::c_int;
    pub fn QTabWidget_RemoveTab(self_: *mut QTabWidget, index: ::std::os::raw::c_int);
    pub fn QTabWidget_IsTabEnabled(
        self_: *const QTabWidget,
        index: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QTabWidget_SetTabEnabled(
        self_: *mut QTabWidget,
        index: ::std::os::raw::c_int,
        enabled: bool,
    );
    pub fn QTabWidget_IsTabVisible(
        self_: *const QTabWidget,
        index: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QTabWidget_SetTabVisible(
        self_: *mut QTabWidget,
        index: ::std::os::raw::c_int,
        visible: bool,
    );
    pub fn QTabWidget_TabText(
        self_: *const QTabWidget,
        index: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QTabWidget_SetTabText(
        self_: *mut QTabWidget,
        index: ::std::os::raw::c_int,
        text: libqt_string,
    );
    pub fn QTabWidget_TabIcon(
        self_: *const QTabWidget,
        index: ::std::os::raw::c_int,
    ) -> *mut QIcon;
    pub fn QTabWidget_SetTabIcon(
        self_: *mut QTabWidget,
        index: ::std::os::raw::c_int,
        icon: *const QIcon,
    );
    pub fn QTabWidget_SetTabToolTip(
        self_: *mut QTabWidget,
        index: ::std::os::raw::c_int,
        tip: libqt_string,
    );
    pub fn QTabWidget_TabToolTip(
        self_: *const QTabWidget,
        index: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QTabWidget_SetTabWhatsThis(
        self_: *mut QTabWidget,
        index: ::std::os::raw::c_int,
        text: libqt_string,
    );
    pub fn QTabWidget_TabWhatsThis(
        self_: *const QTabWidget,
        index: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QTabWidget_CurrentIndex(self_: *const QTabWidget) -> ::std::os::raw::c_int;
    pub fn QTabWidget_CurrentWidget(self_: *const QTabWidget) -> *mut QWidget;
    pub fn QTabWidget_Widget(
        self_: *const QTabWidget,
        index: ::std::os::raw::c_int,
    ) -> *mut QWidget;
    pub fn QTabWidget_IndexOf(
        self_: *const QTabWidget,
        widget: *const QWidget,
    ) -> ::std::os::raw::c_int;
    pub fn QTabWidget_Count(self_: *const QTabWidget) -> ::std::os::raw::c_int;
    pub fn QTabWidget_TabPosition(self_: *const QTabWidget) -> ::std::os::raw::c_int;
    pub fn QTabWidget_SetTabPosition(
        self_: *mut QTabWidget,
        position: ::std::os::raw::c_int,
    );
    pub fn QTabWidget_TabsClosable(self_: *const QTabWidget) -> bool;
    pub fn QTabWidget_SetTabsClosable(self_: *mut QTabWidget, closeable: bool);
    pub fn QTabWidget_IsMovable(self_: *const QTabWidget) -> bool;
    pub fn QTabWidget_SetMovable(self_: *mut QTabWidget, movable: bool);
    pub fn QTabWidget_TabShape(self_: *const QTabWidget) -> ::std::os::raw::c_int;
    pub fn QTabWidget_SetTabShape(self_: *mut QTabWidget, s: ::std::os::raw::c_int);
    pub fn QTabWidget_SizeHint(self_: *const QTabWidget) -> *mut QSize;
    pub fn QTabWidget_MinimumSizeHint(self_: *const QTabWidget) -> *mut QSize;
    pub fn QTabWidget_HeightForWidth(
        self_: *const QTabWidget,
        width: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTabWidget_HasHeightForWidth(self_: *const QTabWidget) -> bool;
    pub fn QTabWidget_SetCornerWidget(self_: *mut QTabWidget, w: *mut QWidget);
    pub fn QTabWidget_CornerWidget(self_: *const QTabWidget) -> *mut QWidget;
    pub fn QTabWidget_ElideMode(self_: *const QTabWidget) -> ::std::os::raw::c_int;
    pub fn QTabWidget_SetElideMode(self_: *mut QTabWidget, mode: ::std::os::raw::c_int);
    pub fn QTabWidget_IconSize(self_: *const QTabWidget) -> *mut QSize;
    pub fn QTabWidget_SetIconSize(self_: *mut QTabWidget, size: *const QSize);
    pub fn QTabWidget_UsesScrollButtons(self_: *const QTabWidget) -> bool;
    pub fn QTabWidget_SetUsesScrollButtons(self_: *mut QTabWidget, useButtons: bool);
    pub fn QTabWidget_DocumentMode(self_: *const QTabWidget) -> bool;
    pub fn QTabWidget_SetDocumentMode(self_: *mut QTabWidget, set: bool);
    pub fn QTabWidget_TabBarAutoHide(self_: *const QTabWidget) -> bool;
    pub fn QTabWidget_SetTabBarAutoHide(self_: *mut QTabWidget, enabled: bool);
    pub fn QTabWidget_Clear(self_: *mut QTabWidget);
    pub fn QTabWidget_TabBar(self_: *const QTabWidget) -> *mut QTabBar;
    pub fn QTabWidget_SetCurrentIndex(
        self_: *mut QTabWidget,
        index: ::std::os::raw::c_int,
    );
    pub fn QTabWidget_SetCurrentWidget(self_: *mut QTabWidget, widget: *mut QWidget);
    pub fn QTabWidget_CurrentChanged(
        self_: *mut QTabWidget,
        index: ::std::os::raw::c_int,
    );
    pub fn QTabWidget_TabCloseRequested(
        self_: *mut QTabWidget,
        index: ::std::os::raw::c_int,
    );
    pub fn QTabWidget_TabBarClicked(
        self_: *mut QTabWidget,
        index: ::std::os::raw::c_int,
    );
    pub fn QTabWidget_TabBarDoubleClicked(
        self_: *mut QTabWidget,
        index: ::std::os::raw::c_int,
    );
    pub fn QTabWidget_TabInserted(self_: *mut QTabWidget, index: ::std::os::raw::c_int);
    pub fn QTabWidget_TabRemoved(self_: *mut QTabWidget, index: ::std::os::raw::c_int);
    pub fn QTabWidget_ShowEvent(self_: *mut QTabWidget, param1: *mut QShowEvent);
    pub fn QTabWidget_ResizeEvent(self_: *mut QTabWidget, param1: *mut QResizeEvent);
    pub fn QTabWidget_KeyPressEvent(self_: *mut QTabWidget, param1: *mut QKeyEvent);
    pub fn QTabWidget_PaintEvent(self_: *mut QTabWidget, param1: *mut QPaintEvent);
    pub fn QTabWidget_ChangeEvent(self_: *mut QTabWidget, param1: *mut QEvent);
    pub fn QTabWidget_Event(self_: *mut QTabWidget, param1: *mut QEvent) -> bool;
    pub fn QTabWidget_InitStyleOption(
        self_: *const QTabWidget,
        option: *mut QStyleOptionTabWidgetFrame,
    );
    pub fn QTabWidget_SetCornerWidget2(
        self_: *mut QTabWidget,
        w: *mut QWidget,
        corner: ::std::os::raw::c_int,
    );
    pub fn QTabWidget_CornerWidget1(
        self_: *const QTabWidget,
        corner: ::std::os::raw::c_int,
    ) -> *mut QWidget;
    pub fn QTabWidget_SuperMetaObject(self_: *const QTabWidget) -> *mut QMetaObject;
    pub fn QTabWidget_SuperMetacast(
        self_: *mut QTabWidget,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QTabWidget_SuperMetacall(
        self_: *mut QTabWidget,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QTabWidget_SuperSizeHint(self_: *const QTabWidget) -> *mut QSize;
    pub fn QTabWidget_SuperMinimumSizeHint(self_: *const QTabWidget) -> *mut QSize;
    pub fn QTabWidget_SuperHeightForWidth(
        self_: *const QTabWidget,
        width: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTabWidget_SuperHasHeightForWidth(self_: *const QTabWidget) -> bool;
    pub fn QTabWidget_SuperTabInserted(
        self_: *mut QTabWidget,
        index: ::std::os::raw::c_int,
    );
    pub fn QTabWidget_SuperTabRemoved(
        self_: *mut QTabWidget,
        index: ::std::os::raw::c_int,
    );
    pub fn QTabWidget_SuperShowEvent(self_: *mut QTabWidget, param1: *mut QShowEvent);
    pub fn QTabWidget_SuperResizeEvent(
        self_: *mut QTabWidget,
        param1: *mut QResizeEvent,
    );
    pub fn QTabWidget_SuperKeyPressEvent(self_: *mut QTabWidget, param1: *mut QKeyEvent);
    pub fn QTabWidget_SuperPaintEvent(self_: *mut QTabWidget, param1: *mut QPaintEvent);
    pub fn QTabWidget_SuperChangeEvent(self_: *mut QTabWidget, param1: *mut QEvent);
    pub fn QTabWidget_SuperEvent(self_: *mut QTabWidget, param1: *mut QEvent) -> bool;
    pub fn QTabWidget_SuperInitStyleOption(
        self_: *const QTabWidget,
        option: *mut QStyleOptionTabWidgetFrame,
    );
    pub fn QTabWidget_DevType(self_: *const QTabWidget) -> ::std::os::raw::c_int;
    pub fn QTabWidget_SuperDevType(self_: *const QTabWidget) -> ::std::os::raw::c_int;
    pub fn QTabWidget_SetVisible(self_: *mut QTabWidget, visible: bool);
    pub fn QTabWidget_SuperSetVisible(self_: *mut QTabWidget, visible: bool);
    pub fn QTabWidget_PaintEngine(self_: *const QTabWidget) -> *mut QPaintEngine;
    pub fn QTabWidget_SuperPaintEngine(self_: *const QTabWidget) -> *mut QPaintEngine;
    pub fn QTabWidget_MousePressEvent(self_: *mut QTabWidget, event: *mut QMouseEvent);
    pub fn QTabWidget_SuperMousePressEvent(
        self_: *mut QTabWidget,
        event: *mut QMouseEvent,
    );
    pub fn QTabWidget_MouseReleaseEvent(self_: *mut QTabWidget, event: *mut QMouseEvent);
    pub fn QTabWidget_SuperMouseReleaseEvent(
        self_: *mut QTabWidget,
        event: *mut QMouseEvent,
    );
    pub fn QTabWidget_MouseDoubleClickEvent(
        self_: *mut QTabWidget,
        event: *mut QMouseEvent,
    );
    pub fn QTabWidget_SuperMouseDoubleClickEvent(
        self_: *mut QTabWidget,
        event: *mut QMouseEvent,
    );
    pub fn QTabWidget_MouseMoveEvent(self_: *mut QTabWidget, event: *mut QMouseEvent);
    pub fn QTabWidget_SuperMouseMoveEvent(
        self_: *mut QTabWidget,
        event: *mut QMouseEvent,
    );
    pub fn QTabWidget_WheelEvent(self_: *mut QTabWidget, event: *mut QWheelEvent);
    pub fn QTabWidget_SuperWheelEvent(self_: *mut QTabWidget, event: *mut QWheelEvent);
    pub fn QTabWidget_KeyReleaseEvent(self_: *mut QTabWidget, event: *mut QKeyEvent);
    pub fn QTabWidget_SuperKeyReleaseEvent(
        self_: *mut QTabWidget,
        event: *mut QKeyEvent,
    );
    pub fn QTabWidget_FocusInEvent(self_: *mut QTabWidget, event: *mut QFocusEvent);
    pub fn QTabWidget_SuperFocusInEvent(self_: *mut QTabWidget, event: *mut QFocusEvent);
    pub fn QTabWidget_FocusOutEvent(self_: *mut QTabWidget, event: *mut QFocusEvent);
    pub fn QTabWidget_SuperFocusOutEvent(
        self_: *mut QTabWidget,
        event: *mut QFocusEvent,
    );
    pub fn QTabWidget_EnterEvent(self_: *mut QTabWidget, event: *mut QEnterEvent);
    pub fn QTabWidget_SuperEnterEvent(self_: *mut QTabWidget, event: *mut QEnterEvent);
    pub fn QTabWidget_LeaveEvent(self_: *mut QTabWidget, event: *mut QEvent);
    pub fn QTabWidget_SuperLeaveEvent(self_: *mut QTabWidget, event: *mut QEvent);
    pub fn QTabWidget_MoveEvent(self_: *mut QTabWidget, event: *mut QMoveEvent);
    pub fn QTabWidget_SuperMoveEvent(self_: *mut QTabWidget, event: *mut QMoveEvent);
    pub fn QTabWidget_CloseEvent(self_: *mut QTabWidget, event: *mut QCloseEvent);
    pub fn QTabWidget_SuperCloseEvent(self_: *mut QTabWidget, event: *mut QCloseEvent);
    pub fn QTabWidget_ContextMenuEvent(
        self_: *mut QTabWidget,
        event: *mut QContextMenuEvent,
    );
    pub fn QTabWidget_SuperContextMenuEvent(
        self_: *mut QTabWidget,
        event: *mut QContextMenuEvent,
    );
    pub fn QTabWidget_TabletEvent(self_: *mut QTabWidget, event: *mut QTabletEvent);
    pub fn QTabWidget_SuperTabletEvent(self_: *mut QTabWidget, event: *mut QTabletEvent);
    pub fn QTabWidget_ActionEvent(self_: *mut QTabWidget, event: *mut QActionEvent);
    pub fn QTabWidget_SuperActionEvent(self_: *mut QTabWidget, event: *mut QActionEvent);
    pub fn QTabWidget_DragEnterEvent(
        self_: *mut QTabWidget,
        event: *mut QDragEnterEvent,
    );
    pub fn QTabWidget_SuperDragEnterEvent(
        self_: *mut QTabWidget,
        event: *mut QDragEnterEvent,
    );
    pub fn QTabWidget_DragMoveEvent(self_: *mut QTabWidget, event: *mut QDragMoveEvent);
    pub fn QTabWidget_SuperDragMoveEvent(
        self_: *mut QTabWidget,
        event: *mut QDragMoveEvent,
    );
    pub fn QTabWidget_DragLeaveEvent(
        self_: *mut QTabWidget,
        event: *mut QDragLeaveEvent,
    );
    pub fn QTabWidget_SuperDragLeaveEvent(
        self_: *mut QTabWidget,
        event: *mut QDragLeaveEvent,
    );
    pub fn QTabWidget_DropEvent(self_: *mut QTabWidget, event: *mut QDropEvent);
    pub fn QTabWidget_SuperDropEvent(self_: *mut QTabWidget, event: *mut QDropEvent);
    pub fn QTabWidget_HideEvent(self_: *mut QTabWidget, event: *mut QHideEvent);
    pub fn QTabWidget_SuperHideEvent(self_: *mut QTabWidget, event: *mut QHideEvent);
    pub fn QTabWidget_NativeEvent(
        self_: *mut QTabWidget,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QTabWidget_SuperNativeEvent(
        self_: *mut QTabWidget,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QTabWidget_Metric(
        self_: *const QTabWidget,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTabWidget_SuperMetric(
        self_: *const QTabWidget,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTabWidget_InitPainter(self_: *const QTabWidget, painter: *mut QPainter);
    pub fn QTabWidget_SuperInitPainter(self_: *const QTabWidget, painter: *mut QPainter);
    pub fn QTabWidget_Redirected(
        self_: *const QTabWidget,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QTabWidget_SuperRedirected(
        self_: *const QTabWidget,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QTabWidget_SharedPainter(self_: *const QTabWidget) -> *mut QPainter;
    pub fn QTabWidget_SuperSharedPainter(self_: *const QTabWidget) -> *mut QPainter;
    pub fn QTabWidget_InputMethodEvent(
        self_: *mut QTabWidget,
        param1: *mut QInputMethodEvent,
    );
    pub fn QTabWidget_SuperInputMethodEvent(
        self_: *mut QTabWidget,
        param1: *mut QInputMethodEvent,
    );
    pub fn QTabWidget_InputMethodQuery(
        self_: *const QTabWidget,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QTabWidget_SuperInputMethodQuery(
        self_: *const QTabWidget,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QTabWidget_FocusNextPrevChild(self_: *mut QTabWidget, next: bool) -> bool;
    pub fn QTabWidget_SuperFocusNextPrevChild(
        self_: *mut QTabWidget,
        next: bool,
    ) -> bool;
    pub fn QTabWidget_EventFilter(
        self_: *mut QTabWidget,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QTabWidget_SuperEventFilter(
        self_: *mut QTabWidget,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QTabWidget_TimerEvent(self_: *mut QTabWidget, event: *mut QTimerEvent);
    pub fn QTabWidget_SuperTimerEvent(self_: *mut QTabWidget, event: *mut QTimerEvent);
    pub fn QTabWidget_ChildEvent(self_: *mut QTabWidget, event: *mut QChildEvent);
    pub fn QTabWidget_SuperChildEvent(self_: *mut QTabWidget, event: *mut QChildEvent);
    pub fn QTabWidget_CustomEvent(self_: *mut QTabWidget, event: *mut QEvent);
    pub fn QTabWidget_SuperCustomEvent(self_: *mut QTabWidget, event: *mut QEvent);
    pub fn QTabWidget_ConnectNotify(self_: *mut QTabWidget, signal: *const QMetaMethod);
    pub fn QTabWidget_SuperConnectNotify(
        self_: *mut QTabWidget,
        signal: *const QMetaMethod,
    );
    pub fn QTabWidget_DisconnectNotify(
        self_: *mut QTabWidget,
        signal: *const QMetaMethod,
    );
    pub fn QTabWidget_SuperDisconnectNotify(
        self_: *mut QTabWidget,
        signal: *const QMetaMethod,
    );
    pub fn QTabWidget_SetTabBar(self_: *mut QTabWidget, tabBar: *mut QTabBar);
    pub fn QTabWidget_UpdateMicroFocus(self_: *mut QTabWidget);
    pub fn QTabWidget_Create(self_: *mut QTabWidget);
    pub fn QTabWidget_Destroy(self_: *mut QTabWidget);
    pub fn QTabWidget_FocusNextChild(self_: *mut QTabWidget) -> bool;
    pub fn QTabWidget_FocusPreviousChild(self_: *mut QTabWidget) -> bool;
    pub fn QTabWidget_Sender(self_: *const QTabWidget) -> *mut QObject;
    pub fn QTabWidget_SenderSignalIndex(
        self_: *const QTabWidget,
    ) -> ::std::os::raw::c_int;
    pub fn QTabWidget_Receivers(
        self_: *const QTabWidget,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QTabWidget_IsSignalConnected(
        self_: *const QTabWidget,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QTabWidget_GetDecodedMetricF(
        self_: *const QTabWidget,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QTabWidget_Delete(self_: *mut QTabWidget);
    pub fn QTabBar_New(parent: *mut QWidget) -> *mut QTabBar;
    pub fn QTabBar_New2() -> *mut QTabBar;
    pub fn QTabBar_MetaObject(self_: *const QTabBar) -> *mut QMetaObject;
    pub fn QTabBar_Metacast(
        self_: *mut QTabBar,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QTabBar_Metacall(
        self_: *mut QTabBar,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QTabBar_Shape(self_: *const QTabBar) -> ::std::os::raw::c_int;
    pub fn QTabBar_SetShape(self_: *mut QTabBar, shape: ::std::os::raw::c_int);
    pub fn QTabBar_AddTab(
        self_: *mut QTabBar,
        text: libqt_string,
    ) -> ::std::os::raw::c_int;
    pub fn QTabBar_AddTab2(
        self_: *mut QTabBar,
        icon: *const QIcon,
        text: libqt_string,
    ) -> ::std::os::raw::c_int;
    pub fn QTabBar_InsertTab(
        self_: *mut QTabBar,
        index: ::std::os::raw::c_int,
        text: libqt_string,
    ) -> ::std::os::raw::c_int;
    pub fn QTabBar_InsertTab2(
        self_: *mut QTabBar,
        index: ::std::os::raw::c_int,
        icon: *const QIcon,
        text: libqt_string,
    ) -> ::std::os::raw::c_int;
    pub fn QTabBar_RemoveTab(self_: *mut QTabBar, index: ::std::os::raw::c_int);
    pub fn QTabBar_MoveTab(
        self_: *mut QTabBar,
        from: ::std::os::raw::c_int,
        to: ::std::os::raw::c_int,
    );
    pub fn QTabBar_IsTabEnabled(
        self_: *const QTabBar,
        index: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QTabBar_SetTabEnabled(
        self_: *mut QTabBar,
        index: ::std::os::raw::c_int,
        enabled: bool,
    );
    pub fn QTabBar_IsTabVisible(
        self_: *const QTabBar,
        index: ::std::os::raw::c_int,
    ) -> bool;
    pub fn QTabBar_SetTabVisible(
        self_: *mut QTabBar,
        index: ::std::os::raw::c_int,
        visible: bool,
    );
    pub fn QTabBar_TabText(
        self_: *const QTabBar,
        index: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QTabBar_SetTabText(
        self_: *mut QTabBar,
        index: ::std::os::raw::c_int,
        text: libqt_string,
    );
    pub fn QTabBar_TabTextColor(
        self_: *const QTabBar,
        index: ::std::os::raw::c_int,
    ) -> *mut QColor;
    pub fn QTabBar_SetTabTextColor(
        self_: *mut QTabBar,
        index: ::std::os::raw::c_int,
        color: *const QColor,
    );
    pub fn QTabBar_TabIcon(
        self_: *const QTabBar,
        index: ::std::os::raw::c_int,
    ) -> *mut QIcon;
    pub fn QTabBar_SetTabIcon(
        self_: *mut QTabBar,
        index: ::std::os::raw::c_int,
        icon: *const QIcon,
    );
    pub fn QTabBar_ElideMode(self_: *const QTabBar) -> ::std::os::raw::c_int;
    pub fn QTabBar_SetElideMode(self_: *mut QTabBar, mode: ::std::os::raw::c_int);
    pub fn QTabBar_SetTabToolTip(
        self_: *mut QTabBar,
        index: ::std::os::raw::c_int,
        tip: libqt_string,
    );
    pub fn QTabBar_TabToolTip(
        self_: *const QTabBar,
        index: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QTabBar_SetTabWhatsThis(
        self_: *mut QTabBar,
        index: ::std::os::raw::c_int,
        text: libqt_string,
    );
    pub fn QTabBar_TabWhatsThis(
        self_: *const QTabBar,
        index: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QTabBar_SetTabData(
        self_: *mut QTabBar,
        index: ::std::os::raw::c_int,
        data: *const QVariant,
    );
    pub fn QTabBar_TabData(
        self_: *const QTabBar,
        index: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QTabBar_TabRect(
        self_: *const QTabBar,
        index: ::std::os::raw::c_int,
    ) -> *mut QRect;
    pub fn QTabBar_TabAt(
        self_: *const QTabBar,
        pos: *const QPoint,
    ) -> ::std::os::raw::c_int;
    pub fn QTabBar_CurrentIndex(self_: *const QTabBar) -> ::std::os::raw::c_int;
    pub fn QTabBar_Count(self_: *const QTabBar) -> ::std::os::raw::c_int;
    pub fn QTabBar_SizeHint(self_: *const QTabBar) -> *mut QSize;
    pub fn QTabBar_MinimumSizeHint(self_: *const QTabBar) -> *mut QSize;
    pub fn QTabBar_SetDrawBase(self_: *mut QTabBar, drawTheBase: bool);
    pub fn QTabBar_DrawBase(self_: *const QTabBar) -> bool;
    pub fn QTabBar_IconSize(self_: *const QTabBar) -> *mut QSize;
    pub fn QTabBar_SetIconSize(self_: *mut QTabBar, size: *const QSize);
    pub fn QTabBar_UsesScrollButtons(self_: *const QTabBar) -> bool;
    pub fn QTabBar_SetUsesScrollButtons(self_: *mut QTabBar, useButtons: bool);
    pub fn QTabBar_TabsClosable(self_: *const QTabBar) -> bool;
    pub fn QTabBar_SetTabsClosable(self_: *mut QTabBar, closable: bool);
    pub fn QTabBar_SetTabButton(
        self_: *mut QTabBar,
        index: ::std::os::raw::c_int,
        position: ::std::os::raw::c_int,
        widget: *mut QWidget,
    );
    pub fn QTabBar_TabButton(
        self_: *const QTabBar,
        index: ::std::os::raw::c_int,
        position: ::std::os::raw::c_int,
    ) -> *mut QWidget;
    pub fn QTabBar_SelectionBehaviorOnRemove(
        self_: *const QTabBar,
    ) -> ::std::os::raw::c_int;
    pub fn QTabBar_SetSelectionBehaviorOnRemove(
        self_: *mut QTabBar,
        behavior: ::std::os::raw::c_int,
    );
    pub fn QTabBar_Expanding(self_: *const QTabBar) -> bool;
    pub fn QTabBar_SetExpanding(self_: *mut QTabBar, enabled: bool);
    pub fn QTabBar_IsMovable(self_: *const QTabBar) -> bool;
    pub fn QTabBar_SetMovable(self_: *mut QTabBar, movable: bool);
    pub fn QTabBar_DocumentMode(self_: *const QTabBar) -> bool;
    pub fn QTabBar_SetDocumentMode(self_: *mut QTabBar, set: bool);
    pub fn QTabBar_AutoHide(self_: *const QTabBar) -> bool;
    pub fn QTabBar_SetAutoHide(self_: *mut QTabBar, hide: bool);
    pub fn QTabBar_ChangeCurrentOnDrag(self_: *const QTabBar) -> bool;
    pub fn QTabBar_SetChangeCurrentOnDrag(self_: *mut QTabBar, change: bool);
    pub fn QTabBar_AccessibleTabName(
        self_: *const QTabBar,
        index: ::std::os::raw::c_int,
    ) -> libqt_string;
    pub fn QTabBar_SetAccessibleTabName(
        self_: *mut QTabBar,
        index: ::std::os::raw::c_int,
        name: libqt_string,
    );
    pub fn QTabBar_SetCurrentIndex(self_: *mut QTabBar, index: ::std::os::raw::c_int);
    pub fn QTabBar_CurrentChanged(self_: *mut QTabBar, index: ::std::os::raw::c_int);
    pub fn QTabBar_TabCloseRequested(self_: *mut QTabBar, index: ::std::os::raw::c_int);
    pub fn QTabBar_TabMoved(
        self_: *mut QTabBar,
        from: ::std::os::raw::c_int,
        to: ::std::os::raw::c_int,
    );
    pub fn QTabBar_TabBarClicked(self_: *mut QTabBar, index: ::std::os::raw::c_int);
    pub fn QTabBar_TabBarDoubleClicked(
        self_: *mut QTabBar,
        index: ::std::os::raw::c_int,
    );
    pub fn QTabBar_TabSizeHint(
        self_: *const QTabBar,
        index: ::std::os::raw::c_int,
    ) -> *mut QSize;
    pub fn QTabBar_MinimumTabSizeHint(
        self_: *const QTabBar,
        index: ::std::os::raw::c_int,
    ) -> *mut QSize;
    pub fn QTabBar_TabInserted(self_: *mut QTabBar, index: ::std::os::raw::c_int);
    pub fn QTabBar_TabRemoved(self_: *mut QTabBar, index: ::std::os::raw::c_int);
    pub fn QTabBar_TabLayoutChange(self_: *mut QTabBar);
    pub fn QTabBar_Event(self_: *mut QTabBar, param1: *mut QEvent) -> bool;
    pub fn QTabBar_ResizeEvent(self_: *mut QTabBar, param1: *mut QResizeEvent);
    pub fn QTabBar_ShowEvent(self_: *mut QTabBar, param1: *mut QShowEvent);
    pub fn QTabBar_HideEvent(self_: *mut QTabBar, param1: *mut QHideEvent);
    pub fn QTabBar_PaintEvent(self_: *mut QTabBar, param1: *mut QPaintEvent);
    pub fn QTabBar_MousePressEvent(self_: *mut QTabBar, param1: *mut QMouseEvent);
    pub fn QTabBar_MouseMoveEvent(self_: *mut QTabBar, param1: *mut QMouseEvent);
    pub fn QTabBar_MouseReleaseEvent(self_: *mut QTabBar, param1: *mut QMouseEvent);
    pub fn QTabBar_MouseDoubleClickEvent(self_: *mut QTabBar, param1: *mut QMouseEvent);
    pub fn QTabBar_WheelEvent(self_: *mut QTabBar, event: *mut QWheelEvent);
    pub fn QTabBar_KeyPressEvent(self_: *mut QTabBar, param1: *mut QKeyEvent);
    pub fn QTabBar_ChangeEvent(self_: *mut QTabBar, param1: *mut QEvent);
    pub fn QTabBar_TimerEvent(self_: *mut QTabBar, event: *mut QTimerEvent);
    pub fn QTabBar_InitStyleOption(
        self_: *const QTabBar,
        option: *mut QStyleOptionTab,
        tabIndex: ::std::os::raw::c_int,
    );
    pub fn QTabBar_SuperMetaObject(self_: *const QTabBar) -> *mut QMetaObject;
    pub fn QTabBar_SuperMetacast(
        self_: *mut QTabBar,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QTabBar_SuperMetacall(
        self_: *mut QTabBar,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QTabBar_SuperSizeHint(self_: *const QTabBar) -> *mut QSize;
    pub fn QTabBar_SuperMinimumSizeHint(self_: *const QTabBar) -> *mut QSize;
    pub fn QTabBar_SuperTabSizeHint(
        self_: *const QTabBar,
        index: ::std::os::raw::c_int,
    ) -> *mut QSize;
    pub fn QTabBar_SuperMinimumTabSizeHint(
        self_: *const QTabBar,
        index: ::std::os::raw::c_int,
    ) -> *mut QSize;
    pub fn QTabBar_SuperTabInserted(self_: *mut QTabBar, index: ::std::os::raw::c_int);
    pub fn QTabBar_SuperTabRemoved(self_: *mut QTabBar, index: ::std::os::raw::c_int);
    pub fn QTabBar_SuperTabLayoutChange(self_: *mut QTabBar);
    pub fn QTabBar_SuperEvent(self_: *mut QTabBar, param1: *mut QEvent) -> bool;
    pub fn QTabBar_SuperResizeEvent(self_: *mut QTabBar, param1: *mut QResizeEvent);
    pub fn QTabBar_SuperShowEvent(self_: *mut QTabBar, param1: *mut QShowEvent);
    pub fn QTabBar_SuperHideEvent(self_: *mut QTabBar, param1: *mut QHideEvent);
    pub fn QTabBar_SuperPaintEvent(self_: *mut QTabBar, param1: *mut QPaintEvent);
    pub fn QTabBar_SuperMousePressEvent(self_: *mut QTabBar, param1: *mut QMouseEvent);
    pub fn QTabBar_SuperMouseMoveEvent(self_: *mut QTabBar, param1: *mut QMouseEvent);
    pub fn QTabBar_SuperMouseReleaseEvent(self_: *mut QTabBar, param1: *mut QMouseEvent);
    pub fn QTabBar_SuperMouseDoubleClickEvent(
        self_: *mut QTabBar,
        param1: *mut QMouseEvent,
    );
    pub fn QTabBar_SuperWheelEvent(self_: *mut QTabBar, event: *mut QWheelEvent);
    pub fn QTabBar_SuperKeyPressEvent(self_: *mut QTabBar, param1: *mut QKeyEvent);
    pub fn QTabBar_SuperChangeEvent(self_: *mut QTabBar, param1: *mut QEvent);
    pub fn QTabBar_SuperTimerEvent(self_: *mut QTabBar, event: *mut QTimerEvent);
    pub fn QTabBar_SuperInitStyleOption(
        self_: *const QTabBar,
        option: *mut QStyleOptionTab,
        tabIndex: ::std::os::raw::c_int,
    );
    pub fn QTabBar_DevType(self_: *const QTabBar) -> ::std::os::raw::c_int;
    pub fn QTabBar_SuperDevType(self_: *const QTabBar) -> ::std::os::raw::c_int;
    pub fn QTabBar_SetVisible(self_: *mut QTabBar, visible: bool);
    pub fn QTabBar_SuperSetVisible(self_: *mut QTabBar, visible: bool);
    pub fn QTabBar_HeightForWidth(
        self_: *const QTabBar,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTabBar_SuperHeightForWidth(
        self_: *const QTabBar,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTabBar_HasHeightForWidth(self_: *const QTabBar) -> bool;
    pub fn QTabBar_SuperHasHeightForWidth(self_: *const QTabBar) -> bool;
    pub fn QTabBar_PaintEngine(self_: *const QTabBar) -> *mut QPaintEngine;
    pub fn QTabBar_SuperPaintEngine(self_: *const QTabBar) -> *mut QPaintEngine;
    pub fn QTabBar_KeyReleaseEvent(self_: *mut QTabBar, event: *mut QKeyEvent);
    pub fn QTabBar_SuperKeyReleaseEvent(self_: *mut QTabBar, event: *mut QKeyEvent);
    pub fn QTabBar_FocusInEvent(self_: *mut QTabBar, event: *mut QFocusEvent);
    pub fn QTabBar_SuperFocusInEvent(self_: *mut QTabBar, event: *mut QFocusEvent);
    pub fn QTabBar_FocusOutEvent(self_: *mut QTabBar, event: *mut QFocusEvent);
    pub fn QTabBar_SuperFocusOutEvent(self_: *mut QTabBar, event: *mut QFocusEvent);
    pub fn QTabBar_EnterEvent(self_: *mut QTabBar, event: *mut QEnterEvent);
    pub fn QTabBar_SuperEnterEvent(self_: *mut QTabBar, event: *mut QEnterEvent);
    pub fn QTabBar_LeaveEvent(self_: *mut QTabBar, event: *mut QEvent);
    pub fn QTabBar_SuperLeaveEvent(self_: *mut QTabBar, event: *mut QEvent);
    pub fn QTabBar_MoveEvent(self_: *mut QTabBar, event: *mut QMoveEvent);
    pub fn QTabBar_SuperMoveEvent(self_: *mut QTabBar, event: *mut QMoveEvent);
    pub fn QTabBar_CloseEvent(self_: *mut QTabBar, event: *mut QCloseEvent);
    pub fn QTabBar_SuperCloseEvent(self_: *mut QTabBar, event: *mut QCloseEvent);
    pub fn QTabBar_ContextMenuEvent(self_: *mut QTabBar, event: *mut QContextMenuEvent);
    pub fn QTabBar_SuperContextMenuEvent(
        self_: *mut QTabBar,
        event: *mut QContextMenuEvent,
    );
    pub fn QTabBar_TabletEvent(self_: *mut QTabBar, event: *mut QTabletEvent);
    pub fn QTabBar_SuperTabletEvent(self_: *mut QTabBar, event: *mut QTabletEvent);
    pub fn QTabBar_ActionEvent(self_: *mut QTabBar, event: *mut QActionEvent);
    pub fn QTabBar_SuperActionEvent(self_: *mut QTabBar, event: *mut QActionEvent);
    pub fn QTabBar_DragEnterEvent(self_: *mut QTabBar, event: *mut QDragEnterEvent);
    pub fn QTabBar_SuperDragEnterEvent(self_: *mut QTabBar, event: *mut QDragEnterEvent);
    pub fn QTabBar_DragMoveEvent(self_: *mut QTabBar, event: *mut QDragMoveEvent);
    pub fn QTabBar_SuperDragMoveEvent(self_: *mut QTabBar, event: *mut QDragMoveEvent);
    pub fn QTabBar_DragLeaveEvent(self_: *mut QTabBar, event: *mut QDragLeaveEvent);
    pub fn QTabBar_SuperDragLeaveEvent(self_: *mut QTabBar, event: *mut QDragLeaveEvent);
    pub fn QTabBar_DropEvent(self_: *mut QTabBar, event: *mut QDropEvent);
    pub fn QTabBar_SuperDropEvent(self_: *mut QTabBar, event: *mut QDropEvent);
    pub fn QTabBar_NativeEvent(
        self_: *mut QTabBar,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QTabBar_SuperNativeEvent(
        self_: *mut QTabBar,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QTabBar_Metric(
        self_: *const QTabBar,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTabBar_SuperMetric(
        self_: *const QTabBar,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QTabBar_InitPainter(self_: *const QTabBar, painter: *mut QPainter);
    pub fn QTabBar_SuperInitPainter(self_: *const QTabBar, painter: *mut QPainter);
    pub fn QTabBar_Redirected(
        self_: *const QTabBar,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QTabBar_SuperRedirected(
        self_: *const QTabBar,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QTabBar_SharedPainter(self_: *const QTabBar) -> *mut QPainter;
    pub fn QTabBar_SuperSharedPainter(self_: *const QTabBar) -> *mut QPainter;
    pub fn QTabBar_InputMethodEvent(self_: *mut QTabBar, param1: *mut QInputMethodEvent);
    pub fn QTabBar_SuperInputMethodEvent(
        self_: *mut QTabBar,
        param1: *mut QInputMethodEvent,
    );
    pub fn QTabBar_InputMethodQuery(
        self_: *const QTabBar,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QTabBar_SuperInputMethodQuery(
        self_: *const QTabBar,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QTabBar_FocusNextPrevChild(self_: *mut QTabBar, next: bool) -> bool;
    pub fn QTabBar_SuperFocusNextPrevChild(self_: *mut QTabBar, next: bool) -> bool;
    pub fn QTabBar_EventFilter(
        self_: *mut QTabBar,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QTabBar_SuperEventFilter(
        self_: *mut QTabBar,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QTabBar_ChildEvent(self_: *mut QTabBar, event: *mut QChildEvent);
    pub fn QTabBar_SuperChildEvent(self_: *mut QTabBar, event: *mut QChildEvent);
    pub fn QTabBar_CustomEvent(self_: *mut QTabBar, event: *mut QEvent);
    pub fn QTabBar_SuperCustomEvent(self_: *mut QTabBar, event: *mut QEvent);
    pub fn QTabBar_ConnectNotify(self_: *mut QTabBar, signal: *const QMetaMethod);
    pub fn QTabBar_SuperConnectNotify(self_: *mut QTabBar, signal: *const QMetaMethod);
    pub fn QTabBar_DisconnectNotify(self_: *mut QTabBar, signal: *const QMetaMethod);
    pub fn QTabBar_SuperDisconnectNotify(
        self_: *mut QTabBar,
        signal: *const QMetaMethod,
    );
    pub fn QTabBar_UpdateMicroFocus(self_: *mut QTabBar);
    pub fn QTabBar_Create(self_: *mut QTabBar);
    pub fn QTabBar_Destroy(self_: *mut QTabBar);
    pub fn QTabBar_FocusNextChild(self_: *mut QTabBar) -> bool;
    pub fn QTabBar_FocusPreviousChild(self_: *mut QTabBar) -> bool;
    pub fn QTabBar_Sender(self_: *const QTabBar) -> *mut QObject;
    pub fn QTabBar_SenderSignalIndex(self_: *const QTabBar) -> ::std::os::raw::c_int;
    pub fn QTabBar_Receivers(
        self_: *const QTabBar,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QTabBar_IsSignalConnected(
        self_: *const QTabBar,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QTabBar_GetDecodedMetricF(
        self_: *const QTabBar,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QTabBar_Delete(self_: *mut QTabBar);
    pub fn KMessageDialog_New(
        type_: ::std::os::raw::c_int,
        text: libqt_string,
    ) -> *mut KMessageDialog;
    pub fn KMessageDialog_New2(
        type_: ::std::os::raw::c_int,
        text: libqt_string,
        parent_id: usize,
    ) -> *mut KMessageDialog;
    pub fn KMessageDialog_New3(
        type_: ::std::os::raw::c_int,
        text: libqt_string,
        parent: *mut QWidget,
    ) -> *mut KMessageDialog;
    pub fn KMessageDialog_MetaObject(self_: *const KMessageDialog) -> *mut QMetaObject;
    pub fn KMessageDialog_Metacast(
        self_: *mut KMessageDialog,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KMessageDialog_Metacall(
        self_: *mut KMessageDialog,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageDialog_SetCaption(self_: *mut KMessageDialog, caption: libqt_string);
    pub fn KMessageDialog_SetIcon(self_: *mut KMessageDialog, icon: *const QIcon);
    pub fn KMessageDialog_SetListWidgetItems(
        self_: *mut KMessageDialog,
        strlist: libqt_list,
    );
    pub fn KMessageDialog_SetDetails(self_: *mut KMessageDialog, details: libqt_string);
    pub fn KMessageDialog_SetDontAskAgainText(
        self_: *mut KMessageDialog,
        dontAskAgainText: libqt_string,
    );
    pub fn KMessageDialog_SetDontAskAgainChecked(
        self_: *mut KMessageDialog,
        isChecked: bool,
    );
    pub fn KMessageDialog_IsDontAskAgainChecked(self_: *const KMessageDialog) -> bool;
    pub fn KMessageDialog_SetOpenExternalLinks(
        self_: *mut KMessageDialog,
        isAllowed: bool,
    );
    pub fn KMessageDialog_IsNotifyEnabled(self_: *const KMessageDialog) -> bool;
    pub fn KMessageDialog_SetNotifyEnabled(self_: *mut KMessageDialog, enable: bool);
    pub fn KMessageDialog_SetButtons(self_: *mut KMessageDialog);
    pub fn KMessageDialog_Beep(type_: ::std::os::raw::c_int);
    pub fn KMessageDialog_ShowEvent(self_: *mut KMessageDialog, event: *mut QShowEvent);
    pub fn KMessageDialog_SetButtons1(
        self_: *mut KMessageDialog,
        primaryAction: *const KGuiItem,
    );
    pub fn KMessageDialog_SetButtons2(
        self_: *mut KMessageDialog,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
    );
    pub fn KMessageDialog_SetButtons3(
        self_: *mut KMessageDialog,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
        cancelAction: *const KGuiItem,
    );
    pub fn KMessageDialog_Beep2(type_: ::std::os::raw::c_int, text: libqt_string);
    pub fn KMessageDialog_Beep3(
        type_: ::std::os::raw::c_int,
        text: libqt_string,
        dialog: *mut QWidget,
    );
    pub fn KMessageDialog_SuperMetaObject(
        self_: *const KMessageDialog,
    ) -> *mut QMetaObject;
    pub fn KMessageDialog_SuperMetacast(
        self_: *mut KMessageDialog,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KMessageDialog_SuperMetacall(
        self_: *mut KMessageDialog,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageDialog_SuperShowEvent(
        self_: *mut KMessageDialog,
        event: *mut QShowEvent,
    );
    pub fn KMessageDialog_SetVisible(self_: *mut KMessageDialog, visible: bool);
    pub fn KMessageDialog_SuperSetVisible(self_: *mut KMessageDialog, visible: bool);
    pub fn KMessageDialog_SizeHint(self_: *const KMessageDialog) -> *mut QSize;
    pub fn KMessageDialog_SuperSizeHint(self_: *const KMessageDialog) -> *mut QSize;
    pub fn KMessageDialog_MinimumSizeHint(self_: *const KMessageDialog) -> *mut QSize;
    pub fn KMessageDialog_SuperMinimumSizeHint(
        self_: *const KMessageDialog,
    ) -> *mut QSize;
    pub fn KMessageDialog_Open(self_: *mut KMessageDialog);
    pub fn KMessageDialog_SuperOpen(self_: *mut KMessageDialog);
    pub fn KMessageDialog_Exec(self_: *mut KMessageDialog) -> ::std::os::raw::c_int;
    pub fn KMessageDialog_SuperExec(self_: *mut KMessageDialog) -> ::std::os::raw::c_int;
    pub fn KMessageDialog_Done(
        self_: *mut KMessageDialog,
        param1: ::std::os::raw::c_int,
    );
    pub fn KMessageDialog_SuperDone(
        self_: *mut KMessageDialog,
        param1: ::std::os::raw::c_int,
    );
    pub fn KMessageDialog_Accept(self_: *mut KMessageDialog);
    pub fn KMessageDialog_SuperAccept(self_: *mut KMessageDialog);
    pub fn KMessageDialog_Reject(self_: *mut KMessageDialog);
    pub fn KMessageDialog_SuperReject(self_: *mut KMessageDialog);
    pub fn KMessageDialog_KeyPressEvent(
        self_: *mut KMessageDialog,
        param1: *mut QKeyEvent,
    );
    pub fn KMessageDialog_SuperKeyPressEvent(
        self_: *mut KMessageDialog,
        param1: *mut QKeyEvent,
    );
    pub fn KMessageDialog_CloseEvent(
        self_: *mut KMessageDialog,
        param1: *mut QCloseEvent,
    );
    pub fn KMessageDialog_SuperCloseEvent(
        self_: *mut KMessageDialog,
        param1: *mut QCloseEvent,
    );
    pub fn KMessageDialog_ResizeEvent(
        self_: *mut KMessageDialog,
        param1: *mut QResizeEvent,
    );
    pub fn KMessageDialog_SuperResizeEvent(
        self_: *mut KMessageDialog,
        param1: *mut QResizeEvent,
    );
    pub fn KMessageDialog_ContextMenuEvent(
        self_: *mut KMessageDialog,
        param1: *mut QContextMenuEvent,
    );
    pub fn KMessageDialog_SuperContextMenuEvent(
        self_: *mut KMessageDialog,
        param1: *mut QContextMenuEvent,
    );
    pub fn KMessageDialog_EventFilter(
        self_: *mut KMessageDialog,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn KMessageDialog_SuperEventFilter(
        self_: *mut KMessageDialog,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn KMessageDialog_DevType(self_: *const KMessageDialog) -> ::std::os::raw::c_int;
    pub fn KMessageDialog_SuperDevType(
        self_: *const KMessageDialog,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageDialog_HeightForWidth(
        self_: *const KMessageDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageDialog_SuperHeightForWidth(
        self_: *const KMessageDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageDialog_HasHeightForWidth(self_: *const KMessageDialog) -> bool;
    pub fn KMessageDialog_SuperHasHeightForWidth(self_: *const KMessageDialog) -> bool;
    pub fn KMessageDialog_PaintEngine(self_: *const KMessageDialog) -> *mut QPaintEngine;
    pub fn KMessageDialog_SuperPaintEngine(
        self_: *const KMessageDialog,
    ) -> *mut QPaintEngine;
    pub fn KMessageDialog_Event(self_: *mut KMessageDialog, event: *mut QEvent) -> bool;
    pub fn KMessageDialog_SuperEvent(
        self_: *mut KMessageDialog,
        event: *mut QEvent,
    ) -> bool;
    pub fn KMessageDialog_MousePressEvent(
        self_: *mut KMessageDialog,
        event: *mut QMouseEvent,
    );
    pub fn KMessageDialog_SuperMousePressEvent(
        self_: *mut KMessageDialog,
        event: *mut QMouseEvent,
    );
    pub fn KMessageDialog_MouseReleaseEvent(
        self_: *mut KMessageDialog,
        event: *mut QMouseEvent,
    );
    pub fn KMessageDialog_SuperMouseReleaseEvent(
        self_: *mut KMessageDialog,
        event: *mut QMouseEvent,
    );
    pub fn KMessageDialog_MouseDoubleClickEvent(
        self_: *mut KMessageDialog,
        event: *mut QMouseEvent,
    );
    pub fn KMessageDialog_SuperMouseDoubleClickEvent(
        self_: *mut KMessageDialog,
        event: *mut QMouseEvent,
    );
    pub fn KMessageDialog_MouseMoveEvent(
        self_: *mut KMessageDialog,
        event: *mut QMouseEvent,
    );
    pub fn KMessageDialog_SuperMouseMoveEvent(
        self_: *mut KMessageDialog,
        event: *mut QMouseEvent,
    );
    pub fn KMessageDialog_WheelEvent(
        self_: *mut KMessageDialog,
        event: *mut QWheelEvent,
    );
    pub fn KMessageDialog_SuperWheelEvent(
        self_: *mut KMessageDialog,
        event: *mut QWheelEvent,
    );
    pub fn KMessageDialog_KeyReleaseEvent(
        self_: *mut KMessageDialog,
        event: *mut QKeyEvent,
    );
    pub fn KMessageDialog_SuperKeyReleaseEvent(
        self_: *mut KMessageDialog,
        event: *mut QKeyEvent,
    );
    pub fn KMessageDialog_FocusInEvent(
        self_: *mut KMessageDialog,
        event: *mut QFocusEvent,
    );
    pub fn KMessageDialog_SuperFocusInEvent(
        self_: *mut KMessageDialog,
        event: *mut QFocusEvent,
    );
    pub fn KMessageDialog_FocusOutEvent(
        self_: *mut KMessageDialog,
        event: *mut QFocusEvent,
    );
    pub fn KMessageDialog_SuperFocusOutEvent(
        self_: *mut KMessageDialog,
        event: *mut QFocusEvent,
    );
    pub fn KMessageDialog_EnterEvent(
        self_: *mut KMessageDialog,
        event: *mut QEnterEvent,
    );
    pub fn KMessageDialog_SuperEnterEvent(
        self_: *mut KMessageDialog,
        event: *mut QEnterEvent,
    );
    pub fn KMessageDialog_LeaveEvent(self_: *mut KMessageDialog, event: *mut QEvent);
    pub fn KMessageDialog_SuperLeaveEvent(
        self_: *mut KMessageDialog,
        event: *mut QEvent,
    );
    pub fn KMessageDialog_PaintEvent(
        self_: *mut KMessageDialog,
        event: *mut QPaintEvent,
    );
    pub fn KMessageDialog_SuperPaintEvent(
        self_: *mut KMessageDialog,
        event: *mut QPaintEvent,
    );
    pub fn KMessageDialog_MoveEvent(self_: *mut KMessageDialog, event: *mut QMoveEvent);
    pub fn KMessageDialog_SuperMoveEvent(
        self_: *mut KMessageDialog,
        event: *mut QMoveEvent,
    );
    pub fn KMessageDialog_TabletEvent(
        self_: *mut KMessageDialog,
        event: *mut QTabletEvent,
    );
    pub fn KMessageDialog_SuperTabletEvent(
        self_: *mut KMessageDialog,
        event: *mut QTabletEvent,
    );
    pub fn KMessageDialog_ActionEvent(
        self_: *mut KMessageDialog,
        event: *mut QActionEvent,
    );
    pub fn KMessageDialog_SuperActionEvent(
        self_: *mut KMessageDialog,
        event: *mut QActionEvent,
    );
    pub fn KMessageDialog_DragEnterEvent(
        self_: *mut KMessageDialog,
        event: *mut QDragEnterEvent,
    );
    pub fn KMessageDialog_SuperDragEnterEvent(
        self_: *mut KMessageDialog,
        event: *mut QDragEnterEvent,
    );
    pub fn KMessageDialog_DragMoveEvent(
        self_: *mut KMessageDialog,
        event: *mut QDragMoveEvent,
    );
    pub fn KMessageDialog_SuperDragMoveEvent(
        self_: *mut KMessageDialog,
        event: *mut QDragMoveEvent,
    );
    pub fn KMessageDialog_DragLeaveEvent(
        self_: *mut KMessageDialog,
        event: *mut QDragLeaveEvent,
    );
    pub fn KMessageDialog_SuperDragLeaveEvent(
        self_: *mut KMessageDialog,
        event: *mut QDragLeaveEvent,
    );
    pub fn KMessageDialog_DropEvent(self_: *mut KMessageDialog, event: *mut QDropEvent);
    pub fn KMessageDialog_SuperDropEvent(
        self_: *mut KMessageDialog,
        event: *mut QDropEvent,
    );
    pub fn KMessageDialog_HideEvent(self_: *mut KMessageDialog, event: *mut QHideEvent);
    pub fn KMessageDialog_SuperHideEvent(
        self_: *mut KMessageDialog,
        event: *mut QHideEvent,
    );
    pub fn KMessageDialog_NativeEvent(
        self_: *mut KMessageDialog,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn KMessageDialog_SuperNativeEvent(
        self_: *mut KMessageDialog,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn KMessageDialog_ChangeEvent(self_: *mut KMessageDialog, param1: *mut QEvent);
    pub fn KMessageDialog_SuperChangeEvent(
        self_: *mut KMessageDialog,
        param1: *mut QEvent,
    );
    pub fn KMessageDialog_Metric(
        self_: *const KMessageDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageDialog_SuperMetric(
        self_: *const KMessageDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageDialog_InitPainter(
        self_: *const KMessageDialog,
        painter: *mut QPainter,
    );
    pub fn KMessageDialog_SuperInitPainter(
        self_: *const KMessageDialog,
        painter: *mut QPainter,
    );
    pub fn KMessageDialog_Redirected(
        self_: *const KMessageDialog,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn KMessageDialog_SuperRedirected(
        self_: *const KMessageDialog,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn KMessageDialog_SharedPainter(self_: *const KMessageDialog) -> *mut QPainter;
    pub fn KMessageDialog_SuperSharedPainter(
        self_: *const KMessageDialog,
    ) -> *mut QPainter;
    pub fn KMessageDialog_InputMethodEvent(
        self_: *mut KMessageDialog,
        param1: *mut QInputMethodEvent,
    );
    pub fn KMessageDialog_SuperInputMethodEvent(
        self_: *mut KMessageDialog,
        param1: *mut QInputMethodEvent,
    );
    pub fn KMessageDialog_InputMethodQuery(
        self_: *const KMessageDialog,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn KMessageDialog_SuperInputMethodQuery(
        self_: *const KMessageDialog,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn KMessageDialog_FocusNextPrevChild(
        self_: *mut KMessageDialog,
        next: bool,
    ) -> bool;
    pub fn KMessageDialog_SuperFocusNextPrevChild(
        self_: *mut KMessageDialog,
        next: bool,
    ) -> bool;
    pub fn KMessageDialog_TimerEvent(
        self_: *mut KMessageDialog,
        event: *mut QTimerEvent,
    );
    pub fn KMessageDialog_SuperTimerEvent(
        self_: *mut KMessageDialog,
        event: *mut QTimerEvent,
    );
    pub fn KMessageDialog_ChildEvent(
        self_: *mut KMessageDialog,
        event: *mut QChildEvent,
    );
    pub fn KMessageDialog_SuperChildEvent(
        self_: *mut KMessageDialog,
        event: *mut QChildEvent,
    );
    pub fn KMessageDialog_CustomEvent(self_: *mut KMessageDialog, event: *mut QEvent);
    pub fn KMessageDialog_SuperCustomEvent(
        self_: *mut KMessageDialog,
        event: *mut QEvent,
    );
    pub fn KMessageDialog_ConnectNotify(
        self_: *mut KMessageDialog,
        signal: *const QMetaMethod,
    );
    pub fn KMessageDialog_SuperConnectNotify(
        self_: *mut KMessageDialog,
        signal: *const QMetaMethod,
    );
    pub fn KMessageDialog_DisconnectNotify(
        self_: *mut KMessageDialog,
        signal: *const QMetaMethod,
    );
    pub fn KMessageDialog_SuperDisconnectNotify(
        self_: *mut KMessageDialog,
        signal: *const QMetaMethod,
    );
    pub fn KMessageDialog_AdjustPosition(
        self_: *mut KMessageDialog,
        param1: *mut QWidget,
    );
    pub fn KMessageDialog_UpdateMicroFocus(self_: *mut KMessageDialog);
    pub fn KMessageDialog_Create(self_: *mut KMessageDialog);
    pub fn KMessageDialog_Destroy(self_: *mut KMessageDialog);
    pub fn KMessageDialog_FocusNextChild(self_: *mut KMessageDialog) -> bool;
    pub fn KMessageDialog_FocusPreviousChild(self_: *mut KMessageDialog) -> bool;
    pub fn KMessageDialog_Sender(self_: *const KMessageDialog) -> *mut QObject;
    pub fn KMessageDialog_SenderSignalIndex(
        self_: *const KMessageDialog,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageDialog_Receivers(
        self_: *const KMessageDialog,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageDialog_IsSignalConnected(
        self_: *const KMessageDialog,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn KMessageDialog_GetDecodedMetricF(
        self_: *const KMessageDialog,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn KMessageDialog_Delete(self_: *mut KMessageDialog);
    pub fn QDialogButtonBox_New(parent: *mut QWidget) -> *mut QDialogButtonBox;
    pub fn QDialogButtonBox_New2() -> *mut QDialogButtonBox;
    pub fn QDialogButtonBox_New3(
        orientation: ::std::os::raw::c_int,
    ) -> *mut QDialogButtonBox;
    pub fn QDialogButtonBox_New4(
        buttons: ::std::os::raw::c_int,
    ) -> *mut QDialogButtonBox;
    pub fn QDialogButtonBox_New5(
        buttons: ::std::os::raw::c_int,
        orientation: ::std::os::raw::c_int,
    ) -> *mut QDialogButtonBox;
    pub fn QDialogButtonBox_New6(
        orientation: ::std::os::raw::c_int,
        parent: *mut QWidget,
    ) -> *mut QDialogButtonBox;
    pub fn QDialogButtonBox_New7(
        buttons: ::std::os::raw::c_int,
        parent: *mut QWidget,
    ) -> *mut QDialogButtonBox;
    pub fn QDialogButtonBox_New8(
        buttons: ::std::os::raw::c_int,
        orientation: ::std::os::raw::c_int,
        parent: *mut QWidget,
    ) -> *mut QDialogButtonBox;
    pub fn QDialogButtonBox_MetaObject(
        self_: *const QDialogButtonBox,
    ) -> *mut QMetaObject;
    pub fn QDialogButtonBox_Metacast(
        self_: *mut QDialogButtonBox,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QDialogButtonBox_Metacall(
        self_: *mut QDialogButtonBox,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QDialogButtonBox_SetOrientation(
        self_: *mut QDialogButtonBox,
        orientation: ::std::os::raw::c_int,
    );
    pub fn QDialogButtonBox_Orientation(
        self_: *const QDialogButtonBox,
    ) -> ::std::os::raw::c_int;
    pub fn QDialogButtonBox_AddButton(
        self_: *mut QDialogButtonBox,
        button: *mut QAbstractButton,
        role: ::std::os::raw::c_int,
    );
    pub fn QDialogButtonBox_AddButton2(
        self_: *mut QDialogButtonBox,
        text: libqt_string,
        role: ::std::os::raw::c_int,
    ) -> *mut QPushButton;
    pub fn QDialogButtonBox_AddButton3(
        self_: *mut QDialogButtonBox,
        button: ::std::os::raw::c_int,
    ) -> *mut QPushButton;
    pub fn QDialogButtonBox_RemoveButton(
        self_: *mut QDialogButtonBox,
        button: *mut QAbstractButton,
    );
    pub fn QDialogButtonBox_Clear(self_: *mut QDialogButtonBox);
    pub fn QDialogButtonBox_Buttons(self_: *const QDialogButtonBox) -> libqt_list;
    pub fn QDialogButtonBox_ButtonRole(
        self_: *const QDialogButtonBox,
        button: *mut QAbstractButton,
    ) -> ::std::os::raw::c_int;
    pub fn QDialogButtonBox_SetStandardButtons(
        self_: *mut QDialogButtonBox,
        buttons: ::std::os::raw::c_int,
    );
    pub fn QDialogButtonBox_StandardButtons(
        self_: *const QDialogButtonBox,
    ) -> ::std::os::raw::c_int;
    pub fn QDialogButtonBox_StandardButton(
        self_: *const QDialogButtonBox,
        button: *mut QAbstractButton,
    ) -> ::std::os::raw::c_int;
    pub fn QDialogButtonBox_Button(
        self_: *const QDialogButtonBox,
        which: ::std::os::raw::c_int,
    ) -> *mut QPushButton;
    pub fn QDialogButtonBox_SetCenterButtons(self_: *mut QDialogButtonBox, center: bool);
    pub fn QDialogButtonBox_CenterButtons(self_: *const QDialogButtonBox) -> bool;
    pub fn QDialogButtonBox_Clicked(
        self_: *mut QDialogButtonBox,
        button: *mut QAbstractButton,
    );
    pub fn QDialogButtonBox_Accepted(self_: *mut QDialogButtonBox);
    pub fn QDialogButtonBox_HelpRequested(self_: *mut QDialogButtonBox);
    pub fn QDialogButtonBox_Rejected(self_: *mut QDialogButtonBox);
    pub fn QDialogButtonBox_ChangeEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QEvent,
    );
    pub fn QDialogButtonBox_Event(
        self_: *mut QDialogButtonBox,
        event: *mut QEvent,
    ) -> bool;
    pub fn QDialogButtonBox_SuperMetaObject(
        self_: *const QDialogButtonBox,
    ) -> *mut QMetaObject;
    pub fn QDialogButtonBox_SuperMetacast(
        self_: *mut QDialogButtonBox,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QDialogButtonBox_SuperMetacall(
        self_: *mut QDialogButtonBox,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QDialogButtonBox_SuperChangeEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QEvent,
    );
    pub fn QDialogButtonBox_SuperEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QEvent,
    ) -> bool;
    pub fn QDialogButtonBox_DevType(
        self_: *const QDialogButtonBox,
    ) -> ::std::os::raw::c_int;
    pub fn QDialogButtonBox_SuperDevType(
        self_: *const QDialogButtonBox,
    ) -> ::std::os::raw::c_int;
    pub fn QDialogButtonBox_SetVisible(self_: *mut QDialogButtonBox, visible: bool);
    pub fn QDialogButtonBox_SuperSetVisible(self_: *mut QDialogButtonBox, visible: bool);
    pub fn QDialogButtonBox_SizeHint(self_: *const QDialogButtonBox) -> *mut QSize;
    pub fn QDialogButtonBox_SuperSizeHint(self_: *const QDialogButtonBox) -> *mut QSize;
    pub fn QDialogButtonBox_MinimumSizeHint(
        self_: *const QDialogButtonBox,
    ) -> *mut QSize;
    pub fn QDialogButtonBox_SuperMinimumSizeHint(
        self_: *const QDialogButtonBox,
    ) -> *mut QSize;
    pub fn QDialogButtonBox_HeightForWidth(
        self_: *const QDialogButtonBox,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QDialogButtonBox_SuperHeightForWidth(
        self_: *const QDialogButtonBox,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QDialogButtonBox_HasHeightForWidth(self_: *const QDialogButtonBox) -> bool;
    pub fn QDialogButtonBox_SuperHasHeightForWidth(
        self_: *const QDialogButtonBox,
    ) -> bool;
    pub fn QDialogButtonBox_PaintEngine(
        self_: *const QDialogButtonBox,
    ) -> *mut QPaintEngine;
    pub fn QDialogButtonBox_SuperPaintEngine(
        self_: *const QDialogButtonBox,
    ) -> *mut QPaintEngine;
    pub fn QDialogButtonBox_MousePressEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QMouseEvent,
    );
    pub fn QDialogButtonBox_SuperMousePressEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QMouseEvent,
    );
    pub fn QDialogButtonBox_MouseReleaseEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QMouseEvent,
    );
    pub fn QDialogButtonBox_SuperMouseReleaseEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QMouseEvent,
    );
    pub fn QDialogButtonBox_MouseDoubleClickEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QMouseEvent,
    );
    pub fn QDialogButtonBox_SuperMouseDoubleClickEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QMouseEvent,
    );
    pub fn QDialogButtonBox_MouseMoveEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QMouseEvent,
    );
    pub fn QDialogButtonBox_SuperMouseMoveEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QMouseEvent,
    );
    pub fn QDialogButtonBox_WheelEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QWheelEvent,
    );
    pub fn QDialogButtonBox_SuperWheelEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QWheelEvent,
    );
    pub fn QDialogButtonBox_KeyPressEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QKeyEvent,
    );
    pub fn QDialogButtonBox_SuperKeyPressEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QKeyEvent,
    );
    pub fn QDialogButtonBox_KeyReleaseEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QKeyEvent,
    );
    pub fn QDialogButtonBox_SuperKeyReleaseEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QKeyEvent,
    );
    pub fn QDialogButtonBox_FocusInEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QFocusEvent,
    );
    pub fn QDialogButtonBox_SuperFocusInEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QFocusEvent,
    );
    pub fn QDialogButtonBox_FocusOutEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QFocusEvent,
    );
    pub fn QDialogButtonBox_SuperFocusOutEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QFocusEvent,
    );
    pub fn QDialogButtonBox_EnterEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QEnterEvent,
    );
    pub fn QDialogButtonBox_SuperEnterEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QEnterEvent,
    );
    pub fn QDialogButtonBox_LeaveEvent(self_: *mut QDialogButtonBox, event: *mut QEvent);
    pub fn QDialogButtonBox_SuperLeaveEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QEvent,
    );
    pub fn QDialogButtonBox_PaintEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QPaintEvent,
    );
    pub fn QDialogButtonBox_SuperPaintEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QPaintEvent,
    );
    pub fn QDialogButtonBox_MoveEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QMoveEvent,
    );
    pub fn QDialogButtonBox_SuperMoveEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QMoveEvent,
    );
    pub fn QDialogButtonBox_ResizeEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QResizeEvent,
    );
    pub fn QDialogButtonBox_SuperResizeEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QResizeEvent,
    );
    pub fn QDialogButtonBox_CloseEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QCloseEvent,
    );
    pub fn QDialogButtonBox_SuperCloseEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QCloseEvent,
    );
    pub fn QDialogButtonBox_ContextMenuEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QContextMenuEvent,
    );
    pub fn QDialogButtonBox_SuperContextMenuEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QContextMenuEvent,
    );
    pub fn QDialogButtonBox_TabletEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QTabletEvent,
    );
    pub fn QDialogButtonBox_SuperTabletEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QTabletEvent,
    );
    pub fn QDialogButtonBox_ActionEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QActionEvent,
    );
    pub fn QDialogButtonBox_SuperActionEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QActionEvent,
    );
    pub fn QDialogButtonBox_DragEnterEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QDragEnterEvent,
    );
    pub fn QDialogButtonBox_SuperDragEnterEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QDragEnterEvent,
    );
    pub fn QDialogButtonBox_DragMoveEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QDragMoveEvent,
    );
    pub fn QDialogButtonBox_SuperDragMoveEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QDragMoveEvent,
    );
    pub fn QDialogButtonBox_DragLeaveEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QDragLeaveEvent,
    );
    pub fn QDialogButtonBox_SuperDragLeaveEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QDragLeaveEvent,
    );
    pub fn QDialogButtonBox_DropEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QDropEvent,
    );
    pub fn QDialogButtonBox_SuperDropEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QDropEvent,
    );
    pub fn QDialogButtonBox_ShowEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QShowEvent,
    );
    pub fn QDialogButtonBox_SuperShowEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QShowEvent,
    );
    pub fn QDialogButtonBox_HideEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QHideEvent,
    );
    pub fn QDialogButtonBox_SuperHideEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QHideEvent,
    );
    pub fn QDialogButtonBox_NativeEvent(
        self_: *mut QDialogButtonBox,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QDialogButtonBox_SuperNativeEvent(
        self_: *mut QDialogButtonBox,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QDialogButtonBox_Metric(
        self_: *const QDialogButtonBox,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QDialogButtonBox_SuperMetric(
        self_: *const QDialogButtonBox,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QDialogButtonBox_InitPainter(
        self_: *const QDialogButtonBox,
        painter: *mut QPainter,
    );
    pub fn QDialogButtonBox_SuperInitPainter(
        self_: *const QDialogButtonBox,
        painter: *mut QPainter,
    );
    pub fn QDialogButtonBox_Redirected(
        self_: *const QDialogButtonBox,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QDialogButtonBox_SuperRedirected(
        self_: *const QDialogButtonBox,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QDialogButtonBox_SharedPainter(
        self_: *const QDialogButtonBox,
    ) -> *mut QPainter;
    pub fn QDialogButtonBox_SuperSharedPainter(
        self_: *const QDialogButtonBox,
    ) -> *mut QPainter;
    pub fn QDialogButtonBox_InputMethodEvent(
        self_: *mut QDialogButtonBox,
        param1: *mut QInputMethodEvent,
    );
    pub fn QDialogButtonBox_SuperInputMethodEvent(
        self_: *mut QDialogButtonBox,
        param1: *mut QInputMethodEvent,
    );
    pub fn QDialogButtonBox_InputMethodQuery(
        self_: *const QDialogButtonBox,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QDialogButtonBox_SuperInputMethodQuery(
        self_: *const QDialogButtonBox,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QDialogButtonBox_FocusNextPrevChild(
        self_: *mut QDialogButtonBox,
        next: bool,
    ) -> bool;
    pub fn QDialogButtonBox_SuperFocusNextPrevChild(
        self_: *mut QDialogButtonBox,
        next: bool,
    ) -> bool;
    pub fn QDialogButtonBox_EventFilter(
        self_: *mut QDialogButtonBox,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QDialogButtonBox_SuperEventFilter(
        self_: *mut QDialogButtonBox,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QDialogButtonBox_TimerEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QTimerEvent,
    );
    pub fn QDialogButtonBox_SuperTimerEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QTimerEvent,
    );
    pub fn QDialogButtonBox_ChildEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QChildEvent,
    );
    pub fn QDialogButtonBox_SuperChildEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QChildEvent,
    );
    pub fn QDialogButtonBox_CustomEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QEvent,
    );
    pub fn QDialogButtonBox_SuperCustomEvent(
        self_: *mut QDialogButtonBox,
        event: *mut QEvent,
    );
    pub fn QDialogButtonBox_ConnectNotify(
        self_: *mut QDialogButtonBox,
        signal: *const QMetaMethod,
    );
    pub fn QDialogButtonBox_SuperConnectNotify(
        self_: *mut QDialogButtonBox,
        signal: *const QMetaMethod,
    );
    pub fn QDialogButtonBox_DisconnectNotify(
        self_: *mut QDialogButtonBox,
        signal: *const QMetaMethod,
    );
    pub fn QDialogButtonBox_SuperDisconnectNotify(
        self_: *mut QDialogButtonBox,
        signal: *const QMetaMethod,
    );
    pub fn QDialogButtonBox_UpdateMicroFocus(self_: *mut QDialogButtonBox);
    pub fn QDialogButtonBox_Create(self_: *mut QDialogButtonBox);
    pub fn QDialogButtonBox_Destroy(self_: *mut QDialogButtonBox);
    pub fn QDialogButtonBox_FocusNextChild(self_: *mut QDialogButtonBox) -> bool;
    pub fn QDialogButtonBox_FocusPreviousChild(self_: *mut QDialogButtonBox) -> bool;
    pub fn QDialogButtonBox_Sender(self_: *const QDialogButtonBox) -> *mut QObject;
    pub fn QDialogButtonBox_SenderSignalIndex(
        self_: *const QDialogButtonBox,
    ) -> ::std::os::raw::c_int;
    pub fn QDialogButtonBox_Receivers(
        self_: *const QDialogButtonBox,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QDialogButtonBox_IsSignalConnected(
        self_: *const QDialogButtonBox,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QDialogButtonBox_GetDecodedMetricF(
        self_: *const QDialogButtonBox,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QDialogButtonBox_Delete(self_: *mut QDialogButtonBox);
    pub fn QPushButton_New(parent: *mut QWidget) -> *mut QPushButton;
    pub fn QPushButton_New2() -> *mut QPushButton;
    pub fn QPushButton_New3(text: libqt_string) -> *mut QPushButton;
    pub fn QPushButton_New4(icon: *const QIcon, text: libqt_string) -> *mut QPushButton;
    pub fn QPushButton_New5(
        text: libqt_string,
        parent: *mut QWidget,
    ) -> *mut QPushButton;
    pub fn QPushButton_New6(
        icon: *const QIcon,
        text: libqt_string,
        parent: *mut QWidget,
    ) -> *mut QPushButton;
    pub fn QPushButton_MetaObject(self_: *const QPushButton) -> *mut QMetaObject;
    pub fn QPushButton_Metacast(
        self_: *mut QPushButton,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QPushButton_Metacall(
        self_: *mut QPushButton,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QPushButton_SizeHint(self_: *const QPushButton) -> *mut QSize;
    pub fn QPushButton_MinimumSizeHint(self_: *const QPushButton) -> *mut QSize;
    pub fn QPushButton_AutoDefault(self_: *const QPushButton) -> bool;
    pub fn QPushButton_SetAutoDefault(self_: *mut QPushButton, autoDefault: bool);
    pub fn QPushButton_IsDefault(self_: *const QPushButton) -> bool;
    pub fn QPushButton_SetDefault(self_: *mut QPushButton, defaultVal: bool);
    pub fn QPushButton_SetMenu(self_: *mut QPushButton, menu: *mut QMenu);
    pub fn QPushButton_Menu(self_: *const QPushButton) -> *mut QMenu;
    pub fn QPushButton_SetFlat(self_: *mut QPushButton, flat: bool);
    pub fn QPushButton_IsFlat(self_: *const QPushButton) -> bool;
    pub fn QPushButton_ShowMenu(self_: *mut QPushButton);
    pub fn QPushButton_Event(self_: *mut QPushButton, e: *mut QEvent) -> bool;
    pub fn QPushButton_PaintEvent(self_: *mut QPushButton, param1: *mut QPaintEvent);
    pub fn QPushButton_KeyPressEvent(self_: *mut QPushButton, param1: *mut QKeyEvent);
    pub fn QPushButton_FocusInEvent(self_: *mut QPushButton, param1: *mut QFocusEvent);
    pub fn QPushButton_FocusOutEvent(self_: *mut QPushButton, param1: *mut QFocusEvent);
    pub fn QPushButton_MouseMoveEvent(self_: *mut QPushButton, param1: *mut QMouseEvent);
    pub fn QPushButton_InitStyleOption(
        self_: *const QPushButton,
        option: *mut QStyleOptionButton,
    );
    pub fn QPushButton_HitButton(self_: *const QPushButton, pos: *const QPoint) -> bool;
    pub fn QPushButton_SuperMetaObject(self_: *const QPushButton) -> *mut QMetaObject;
    pub fn QPushButton_SuperMetacast(
        self_: *mut QPushButton,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn QPushButton_SuperMetacall(
        self_: *mut QPushButton,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn QPushButton_SuperSizeHint(self_: *const QPushButton) -> *mut QSize;
    pub fn QPushButton_SuperMinimumSizeHint(self_: *const QPushButton) -> *mut QSize;
    pub fn QPushButton_SuperEvent(self_: *mut QPushButton, e: *mut QEvent) -> bool;
    pub fn QPushButton_SuperPaintEvent(
        self_: *mut QPushButton,
        param1: *mut QPaintEvent,
    );
    pub fn QPushButton_SuperKeyPressEvent(
        self_: *mut QPushButton,
        param1: *mut QKeyEvent,
    );
    pub fn QPushButton_SuperFocusInEvent(
        self_: *mut QPushButton,
        param1: *mut QFocusEvent,
    );
    pub fn QPushButton_SuperFocusOutEvent(
        self_: *mut QPushButton,
        param1: *mut QFocusEvent,
    );
    pub fn QPushButton_SuperMouseMoveEvent(
        self_: *mut QPushButton,
        param1: *mut QMouseEvent,
    );
    pub fn QPushButton_SuperInitStyleOption(
        self_: *const QPushButton,
        option: *mut QStyleOptionButton,
    );
    pub fn QPushButton_SuperHitButton(
        self_: *const QPushButton,
        pos: *const QPoint,
    ) -> bool;
    pub fn QPushButton_CheckStateSet(self_: *mut QPushButton);
    pub fn QPushButton_SuperCheckStateSet(self_: *mut QPushButton);
    pub fn QPushButton_NextCheckState(self_: *mut QPushButton);
    pub fn QPushButton_SuperNextCheckState(self_: *mut QPushButton);
    pub fn QPushButton_KeyReleaseEvent(self_: *mut QPushButton, e: *mut QKeyEvent);
    pub fn QPushButton_SuperKeyReleaseEvent(self_: *mut QPushButton, e: *mut QKeyEvent);
    pub fn QPushButton_MousePressEvent(self_: *mut QPushButton, e: *mut QMouseEvent);
    pub fn QPushButton_SuperMousePressEvent(
        self_: *mut QPushButton,
        e: *mut QMouseEvent,
    );
    pub fn QPushButton_MouseReleaseEvent(self_: *mut QPushButton, e: *mut QMouseEvent);
    pub fn QPushButton_SuperMouseReleaseEvent(
        self_: *mut QPushButton,
        e: *mut QMouseEvent,
    );
    pub fn QPushButton_ChangeEvent(self_: *mut QPushButton, e: *mut QEvent);
    pub fn QPushButton_SuperChangeEvent(self_: *mut QPushButton, e: *mut QEvent);
    pub fn QPushButton_TimerEvent(self_: *mut QPushButton, e: *mut QTimerEvent);
    pub fn QPushButton_SuperTimerEvent(self_: *mut QPushButton, e: *mut QTimerEvent);
    pub fn QPushButton_DevType(self_: *const QPushButton) -> ::std::os::raw::c_int;
    pub fn QPushButton_SuperDevType(self_: *const QPushButton) -> ::std::os::raw::c_int;
    pub fn QPushButton_SetVisible(self_: *mut QPushButton, visible: bool);
    pub fn QPushButton_SuperSetVisible(self_: *mut QPushButton, visible: bool);
    pub fn QPushButton_HeightForWidth(
        self_: *const QPushButton,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QPushButton_SuperHeightForWidth(
        self_: *const QPushButton,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QPushButton_HasHeightForWidth(self_: *const QPushButton) -> bool;
    pub fn QPushButton_SuperHasHeightForWidth(self_: *const QPushButton) -> bool;
    pub fn QPushButton_PaintEngine(self_: *const QPushButton) -> *mut QPaintEngine;
    pub fn QPushButton_SuperPaintEngine(self_: *const QPushButton) -> *mut QPaintEngine;
    pub fn QPushButton_MouseDoubleClickEvent(
        self_: *mut QPushButton,
        event: *mut QMouseEvent,
    );
    pub fn QPushButton_SuperMouseDoubleClickEvent(
        self_: *mut QPushButton,
        event: *mut QMouseEvent,
    );
    pub fn QPushButton_WheelEvent(self_: *mut QPushButton, event: *mut QWheelEvent);
    pub fn QPushButton_SuperWheelEvent(self_: *mut QPushButton, event: *mut QWheelEvent);
    pub fn QPushButton_EnterEvent(self_: *mut QPushButton, event: *mut QEnterEvent);
    pub fn QPushButton_SuperEnterEvent(self_: *mut QPushButton, event: *mut QEnterEvent);
    pub fn QPushButton_LeaveEvent(self_: *mut QPushButton, event: *mut QEvent);
    pub fn QPushButton_SuperLeaveEvent(self_: *mut QPushButton, event: *mut QEvent);
    pub fn QPushButton_MoveEvent(self_: *mut QPushButton, event: *mut QMoveEvent);
    pub fn QPushButton_SuperMoveEvent(self_: *mut QPushButton, event: *mut QMoveEvent);
    pub fn QPushButton_ResizeEvent(self_: *mut QPushButton, event: *mut QResizeEvent);
    pub fn QPushButton_SuperResizeEvent(
        self_: *mut QPushButton,
        event: *mut QResizeEvent,
    );
    pub fn QPushButton_CloseEvent(self_: *mut QPushButton, event: *mut QCloseEvent);
    pub fn QPushButton_SuperCloseEvent(self_: *mut QPushButton, event: *mut QCloseEvent);
    pub fn QPushButton_ContextMenuEvent(
        self_: *mut QPushButton,
        event: *mut QContextMenuEvent,
    );
    pub fn QPushButton_SuperContextMenuEvent(
        self_: *mut QPushButton,
        event: *mut QContextMenuEvent,
    );
    pub fn QPushButton_TabletEvent(self_: *mut QPushButton, event: *mut QTabletEvent);
    pub fn QPushButton_SuperTabletEvent(
        self_: *mut QPushButton,
        event: *mut QTabletEvent,
    );
    pub fn QPushButton_ActionEvent(self_: *mut QPushButton, event: *mut QActionEvent);
    pub fn QPushButton_SuperActionEvent(
        self_: *mut QPushButton,
        event: *mut QActionEvent,
    );
    pub fn QPushButton_DragEnterEvent(
        self_: *mut QPushButton,
        event: *mut QDragEnterEvent,
    );
    pub fn QPushButton_SuperDragEnterEvent(
        self_: *mut QPushButton,
        event: *mut QDragEnterEvent,
    );
    pub fn QPushButton_DragMoveEvent(
        self_: *mut QPushButton,
        event: *mut QDragMoveEvent,
    );
    pub fn QPushButton_SuperDragMoveEvent(
        self_: *mut QPushButton,
        event: *mut QDragMoveEvent,
    );
    pub fn QPushButton_DragLeaveEvent(
        self_: *mut QPushButton,
        event: *mut QDragLeaveEvent,
    );
    pub fn QPushButton_SuperDragLeaveEvent(
        self_: *mut QPushButton,
        event: *mut QDragLeaveEvent,
    );
    pub fn QPushButton_DropEvent(self_: *mut QPushButton, event: *mut QDropEvent);
    pub fn QPushButton_SuperDropEvent(self_: *mut QPushButton, event: *mut QDropEvent);
    pub fn QPushButton_ShowEvent(self_: *mut QPushButton, event: *mut QShowEvent);
    pub fn QPushButton_SuperShowEvent(self_: *mut QPushButton, event: *mut QShowEvent);
    pub fn QPushButton_HideEvent(self_: *mut QPushButton, event: *mut QHideEvent);
    pub fn QPushButton_SuperHideEvent(self_: *mut QPushButton, event: *mut QHideEvent);
    pub fn QPushButton_NativeEvent(
        self_: *mut QPushButton,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QPushButton_SuperNativeEvent(
        self_: *mut QPushButton,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn QPushButton_Metric(
        self_: *const QPushButton,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QPushButton_SuperMetric(
        self_: *const QPushButton,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn QPushButton_InitPainter(self_: *const QPushButton, painter: *mut QPainter);
    pub fn QPushButton_SuperInitPainter(
        self_: *const QPushButton,
        painter: *mut QPainter,
    );
    pub fn QPushButton_Redirected(
        self_: *const QPushButton,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QPushButton_SuperRedirected(
        self_: *const QPushButton,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn QPushButton_SharedPainter(self_: *const QPushButton) -> *mut QPainter;
    pub fn QPushButton_SuperSharedPainter(self_: *const QPushButton) -> *mut QPainter;
    pub fn QPushButton_InputMethodEvent(
        self_: *mut QPushButton,
        param1: *mut QInputMethodEvent,
    );
    pub fn QPushButton_SuperInputMethodEvent(
        self_: *mut QPushButton,
        param1: *mut QInputMethodEvent,
    );
    pub fn QPushButton_InputMethodQuery(
        self_: *const QPushButton,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QPushButton_SuperInputMethodQuery(
        self_: *const QPushButton,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn QPushButton_FocusNextPrevChild(self_: *mut QPushButton, next: bool) -> bool;
    pub fn QPushButton_SuperFocusNextPrevChild(
        self_: *mut QPushButton,
        next: bool,
    ) -> bool;
    pub fn QPushButton_EventFilter(
        self_: *mut QPushButton,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QPushButton_SuperEventFilter(
        self_: *mut QPushButton,
        watched: *mut QObject,
        event: *mut QEvent,
    ) -> bool;
    pub fn QPushButton_ChildEvent(self_: *mut QPushButton, event: *mut QChildEvent);
    pub fn QPushButton_SuperChildEvent(self_: *mut QPushButton, event: *mut QChildEvent);
    pub fn QPushButton_CustomEvent(self_: *mut QPushButton, event: *mut QEvent);
    pub fn QPushButton_SuperCustomEvent(self_: *mut QPushButton, event: *mut QEvent);
    pub fn QPushButton_ConnectNotify(
        self_: *mut QPushButton,
        signal: *const QMetaMethod,
    );
    pub fn QPushButton_SuperConnectNotify(
        self_: *mut QPushButton,
        signal: *const QMetaMethod,
    );
    pub fn QPushButton_DisconnectNotify(
        self_: *mut QPushButton,
        signal: *const QMetaMethod,
    );
    pub fn QPushButton_SuperDisconnectNotify(
        self_: *mut QPushButton,
        signal: *const QMetaMethod,
    );
    pub fn QPushButton_UpdateMicroFocus(self_: *mut QPushButton);
    pub fn QPushButton_Create(self_: *mut QPushButton);
    pub fn QPushButton_Destroy(self_: *mut QPushButton);
    pub fn QPushButton_FocusNextChild(self_: *mut QPushButton) -> bool;
    pub fn QPushButton_FocusPreviousChild(self_: *mut QPushButton) -> bool;
    pub fn QPushButton_Sender(self_: *const QPushButton) -> *mut QObject;
    pub fn QPushButton_SenderSignalIndex(
        self_: *const QPushButton,
    ) -> ::std::os::raw::c_int;
    pub fn QPushButton_Receivers(
        self_: *const QPushButton,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn QPushButton_IsSignalConnected(
        self_: *const QPushButton,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn QPushButton_GetDecodedMetricF(
        self_: *const QPushButton,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn QPushButton_Delete(self_: *mut QPushButton);
    pub fn KMessageBox_QuestionTwoActions(
        parent: *mut QWidget,
        text: libqt_string,
        title: libqt_string,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_QuestionTwoActionsCancel(
        parent: *mut QWidget,
        text: libqt_string,
        title: libqt_string,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
        cancelAction: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_QuestionTwoActionsList(
        parent: *mut QWidget,
        text: libqt_string,
        strlist: libqt_list,
        title: libqt_string,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_WarningTwoActions(
        parent: *mut QWidget,
        text: libqt_string,
        title: libqt_string,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_WarningTwoActionsList(
        parent: *mut QWidget,
        text: libqt_string,
        strlist: libqt_list,
        title: libqt_string,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_WarningContinueCancel(
        parent: *mut QWidget,
        text: libqt_string,
        title: libqt_string,
        buttonContinue: *const KGuiItem,
        buttonCancel: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_WarningContinueCancelDetailed(
        parent: *mut QWidget,
        text: libqt_string,
        title: libqt_string,
        buttonContinue: *const KGuiItem,
        buttonCancel: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
        details: libqt_string,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_WarningContinueCancelList(
        parent: *mut QWidget,
        text: libqt_string,
        strlist: libqt_list,
        title: libqt_string,
        buttonContinue: *const KGuiItem,
        buttonCancel: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_WarningTwoActionsCancel(
        parent: *mut QWidget,
        text: libqt_string,
        title: libqt_string,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
        cancelAction: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_WarningTwoActionsCancelList(
        parent: *mut QWidget,
        text: libqt_string,
        strlist: libqt_list,
        title: libqt_string,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
        cancelAction: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_Error(
        parent: *mut QWidget,
        text: libqt_string,
        title: libqt_string,
        options: ::std::os::raw::c_int,
    );
    pub fn KMessageBox_Error2(
        parent: *mut QWidget,
        text: libqt_string,
        title: libqt_string,
        buttonOk: *const KGuiItem,
        options: ::std::os::raw::c_int,
    );
    pub fn KMessageBox_ErrorList(
        parent: *mut QWidget,
        text: libqt_string,
        strlist: libqt_list,
        title: libqt_string,
        options: ::std::os::raw::c_int,
    );
    pub fn KMessageBox_DetailedError(
        parent: *mut QWidget,
        text: libqt_string,
        details: libqt_string,
        title: libqt_string,
        options: ::std::os::raw::c_int,
    );
    pub fn KMessageBox_DetailedError2(
        parent: *mut QWidget,
        text: libqt_string,
        details: libqt_string,
        title: libqt_string,
        buttonOk: *const KGuiItem,
        options: ::std::os::raw::c_int,
    );
    pub fn KMessageBox_Information(
        parent: *mut QWidget,
        text: libqt_string,
        title: libqt_string,
        dontShowAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    );
    pub fn KMessageBox_InformationList(
        parent: *mut QWidget,
        text: libqt_string,
        strlist: libqt_list,
        title: libqt_string,
        dontShowAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    );
    pub fn KMessageBox_EnableAllMessages();
    pub fn KMessageBox_EnableMessage(dontShowAgainName: libqt_string);
    pub fn KMessageBox_MessageBox(
        parent: *mut QWidget,
        type_: ::std::os::raw::c_int,
        text: libqt_string,
        title: libqt_string,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
        cancelAction: *const KGuiItem,
        dontShowAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_ShouldBeShownTwoActions(
        dontShowAgainName: libqt_string,
        result: *mut ::std::os::raw::c_int,
    ) -> bool;
    pub fn KMessageBox_ShouldBeShownContinue(dontShowAgainName: libqt_string) -> bool;
    pub fn KMessageBox_SaveDontShowAgainTwoActions(
        dontShowAgainName: libqt_string,
        result: ::std::os::raw::c_int,
    );
    pub fn KMessageBox_SaveDontShowAgainContinue(dontShowAgainName: libqt_string);
    pub fn KMessageBox_SetDontShowAgainConfig(cfg: *mut KConfig);
    pub fn KMessageBox_SetDontShowAgainInterface(
        dontAskAgainInterface: *mut KMessageBoxDontAskAgainInterface,
    );
    pub fn KMessageBox_SetNotifyInterface(
        notifyInterface: *mut KMessageBoxNotifyInterface,
    );
    pub fn KMessageBox_CreateKMessageBox(
        dialog: *mut QDialog,
        buttons: *mut QDialogButtonBox,
        icon: ::std::os::raw::c_int,
        text: libqt_string,
        strlist: libqt_list,
        ask: libqt_string,
        checkboxReturn: *mut bool,
        options: ::std::os::raw::c_int,
        details: libqt_string,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_CreateKMessageBox2(
        dialog: *mut QDialog,
        buttons: *mut QDialogButtonBox,
        icon: *const QIcon,
        text: libqt_string,
        strlist: libqt_list,
        ask: libqt_string,
        checkboxReturn: *mut bool,
        options: ::std::os::raw::c_int,
        details: libqt_string,
        notifyType: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_QuestionTwoActionsWId(
        parent_id: usize,
        text: libqt_string,
        title: libqt_string,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_QuestionTwoActionsCancelWId(
        parent_id: usize,
        text: libqt_string,
        title: libqt_string,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
        cancelAction: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_QuestionTwoActionsListWId(
        parent_id: usize,
        text: libqt_string,
        strlist: libqt_list,
        title: libqt_string,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_WarningTwoActionsWId(
        parent_id: usize,
        text: libqt_string,
        title: libqt_string,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_WarningTwoActionsListWId(
        parent_id: usize,
        text: libqt_string,
        strlist: libqt_list,
        title: libqt_string,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_WarningContinueCancelWId(
        parent_id: usize,
        text: libqt_string,
        title: libqt_string,
        buttonContinue: *const KGuiItem,
        buttonCancel: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_WarningContinueCancelListWId(
        parent_id: usize,
        text: libqt_string,
        strlist: libqt_list,
        title: libqt_string,
        buttonContinue: *const KGuiItem,
        buttonCancel: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_WarningTwoActionsCancelWId(
        parent_id: usize,
        text: libqt_string,
        title: libqt_string,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
        cancelAction: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_WarningTwoActionsCancelListWId(
        parent_id: usize,
        text: libqt_string,
        strlist: libqt_list,
        title: libqt_string,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
        cancelAction: *const KGuiItem,
        dontAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KMessageBox_ErrorWId(
        parent_id: usize,
        text: libqt_string,
        title: libqt_string,
        options: ::std::os::raw::c_int,
    );
    pub fn KMessageBox_ErrorListWId(
        parent_id: usize,
        text: libqt_string,
        strlist: libqt_list,
        title: libqt_string,
        options: ::std::os::raw::c_int,
    );
    pub fn KMessageBox_DetailedErrorWId(
        parent_id: usize,
        text: libqt_string,
        details: libqt_string,
        title: libqt_string,
        options: ::std::os::raw::c_int,
    );
    pub fn KMessageBox_DetailedErrorWId2(
        parent_id: usize,
        text: libqt_string,
        details: libqt_string,
        title: libqt_string,
        buttonOk: *const KGuiItem,
        options: ::std::os::raw::c_int,
    );
    pub fn KMessageBox_InformationWId(
        parent_id: usize,
        text: libqt_string,
        title: libqt_string,
        dontShowAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    );
    pub fn KMessageBox_InformationListWId(
        parent_id: usize,
        text: libqt_string,
        strlist: libqt_list,
        title: libqt_string,
        dontShowAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    );
    pub fn KMessageBox_MessageBoxWId(
        parent_id: usize,
        type_: ::std::os::raw::c_int,
        text: libqt_string,
        title: libqt_string,
        primaryAction: *const KGuiItem,
        secondaryAction: *const KGuiItem,
        cancelAction: *const KGuiItem,
        dontShowAskAgainName: libqt_string,
        options: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KGuiItem_New() -> *mut KGuiItem;
    pub fn KGuiItem_New2(text: libqt_string) -> *mut KGuiItem;
    pub fn KGuiItem_New3(text: libqt_string, icon: *const QIcon) -> *mut KGuiItem;
    pub fn KGuiItem_New4(other: *const KGuiItem) -> *mut KGuiItem;
    pub fn KGuiItem_New5(text: libqt_string, iconName: libqt_string) -> *mut KGuiItem;
    pub fn KGuiItem_New6(
        text: libqt_string,
        iconName: libqt_string,
        toolTip: libqt_string,
    ) -> *mut KGuiItem;
    pub fn KGuiItem_New7(
        text: libqt_string,
        iconName: libqt_string,
        toolTip: libqt_string,
        whatsThis: libqt_string,
    ) -> *mut KGuiItem;
    pub fn KGuiItem_New8(
        text: libqt_string,
        icon: *const QIcon,
        toolTip: libqt_string,
    ) -> *mut KGuiItem;
    pub fn KGuiItem_New9(
        text: libqt_string,
        icon: *const QIcon,
        toolTip: libqt_string,
        whatsThis: libqt_string,
    ) -> *mut KGuiItem;
    pub fn KGuiItem_OperatorAssign(self_: *mut KGuiItem, other: *const KGuiItem);
    pub fn KGuiItem_SetText(self_: *mut KGuiItem, text: libqt_string);
    pub fn KGuiItem_Text(self_: *const KGuiItem) -> libqt_string;
    pub fn KGuiItem_PlainText(self_: *const KGuiItem) -> libqt_string;
    pub fn KGuiItem_SetIcon(self_: *mut KGuiItem, iconset: *const QIcon);
    pub fn KGuiItem_Icon(self_: *const KGuiItem) -> *mut QIcon;
    pub fn KGuiItem_SetIconName(self_: *mut KGuiItem, iconName: libqt_string);
    pub fn KGuiItem_IconName(self_: *const KGuiItem) -> libqt_string;
    pub fn KGuiItem_HasIcon(self_: *const KGuiItem) -> bool;
    pub fn KGuiItem_SetToolTip(self_: *mut KGuiItem, tooltip: libqt_string);
    pub fn KGuiItem_ToolTip(self_: *const KGuiItem) -> libqt_string;
    pub fn KGuiItem_SetWhatsThis(self_: *mut KGuiItem, whatsThis: libqt_string);
    pub fn KGuiItem_WhatsThis(self_: *const KGuiItem) -> libqt_string;
    pub fn KGuiItem_SetEnabled(self_: *mut KGuiItem, enable: bool);
    pub fn KGuiItem_IsEnabled(self_: *const KGuiItem) -> bool;
    pub fn KGuiItem_Assign(button: *mut QPushButton, item: *const KGuiItem);
    pub fn KGuiItem_Delete(self_: *mut KGuiItem);
    pub fn KStandardGuiItem_GuiItem(id: ::std::os::raw::c_int) -> *mut KGuiItem;
    pub fn KStandardGuiItem_StandardItem(id: ::std::os::raw::c_int) -> libqt_string;
    pub fn KStandardGuiItem_Ok() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Cancel() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Insert() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Discard() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Save() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Help() -> *mut KGuiItem;
    pub fn KStandardGuiItem_DontSave() -> *mut KGuiItem;
    pub fn KStandardGuiItem_SaveAs() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Apply() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Clear() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Defaults() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Close() -> *mut KGuiItem;
    pub fn KStandardGuiItem_CloseWindow() -> *mut KGuiItem;
    pub fn KStandardGuiItem_CloseDocument() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Print() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Properties() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Reset() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Overwrite() -> *mut KGuiItem;
    pub fn KStandardGuiItem_AdminMode() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Cont() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Del() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Open() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Back(useBidi: ::std::os::raw::c_int) -> *mut KGuiItem;
    pub fn KStandardGuiItem_Forward(useBidi: ::std::os::raw::c_int) -> *mut KGuiItem;
    pub fn KStandardGuiItem_Configure() -> *mut KGuiItem;
    pub fn KStandardGuiItem_BackAndForward() -> pair_kguiitem_kguiitem;
    pub fn KStandardGuiItem_Quit() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Find() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Stop() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Add() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Remove() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Test() -> *mut KGuiItem;
    pub fn KStandardGuiItem_Assign(
        button: *mut QPushButton,
        item: ::std::os::raw::c_int,
    );
    pub fn KStandardShortcut_Shortcut(id: ::std::os::raw::c_int) -> libqt_list;
    pub fn KStandardShortcut_Name(id: ::std::os::raw::c_int) -> libqt_string;
    pub fn KStandardShortcut_Label(id: ::std::os::raw::c_int) -> libqt_string;
    pub fn KStandardShortcut_WhatsThis(id: ::std::os::raw::c_int) -> libqt_string;
    pub fn KStandardShortcut_Find(keySeq: *const QKeySequence) -> ::std::os::raw::c_int;
    pub fn KStandardShortcut_FindByName(name: libqt_string) -> ::std::os::raw::c_int;
    pub fn KStandardShortcut_HardcodedDefaultShortcut(
        id: ::std::os::raw::c_int,
    ) -> libqt_list;
    pub fn KStandardShortcut_SaveShortcut(
        id: ::std::os::raw::c_int,
        newShortcut: libqt_list,
    );
    pub fn KStandardShortcut_Category(
        id: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KStandardShortcut_Open() -> libqt_list;
    pub fn KStandardShortcut_OpenNew() -> libqt_list;
    pub fn KStandardShortcut_Close() -> libqt_list;
    pub fn KStandardShortcut_Save() -> libqt_list;
    pub fn KStandardShortcut_Print() -> libqt_list;
    pub fn KStandardShortcut_Quit() -> libqt_list;
    pub fn KStandardShortcut_Undo() -> libqt_list;
    pub fn KStandardShortcut_Redo() -> libqt_list;
    pub fn KStandardShortcut_Cut() -> libqt_list;
    pub fn KStandardShortcut_Copy() -> libqt_list;
    pub fn KStandardShortcut_Paste() -> libqt_list;
    pub fn KStandardShortcut_PasteSelection() -> libqt_list;
    pub fn KStandardShortcut_SelectAll() -> libqt_list;
    pub fn KStandardShortcut_DeleteWordBack() -> libqt_list;
    pub fn KStandardShortcut_DeleteWordForward() -> libqt_list;
    pub fn KStandardShortcut_Find2() -> libqt_list;
    pub fn KStandardShortcut_FindNext() -> libqt_list;
    pub fn KStandardShortcut_FindPrev() -> libqt_list;
    pub fn KStandardShortcut_Replace() -> libqt_list;
    pub fn KStandardShortcut_ZoomIn() -> libqt_list;
    pub fn KStandardShortcut_ZoomOut() -> libqt_list;
    pub fn KStandardShortcut_Home() -> libqt_list;
    pub fn KStandardShortcut_Begin() -> libqt_list;
    pub fn KStandardShortcut_End() -> libqt_list;
    pub fn KStandardShortcut_BeginningOfLine() -> libqt_list;
    pub fn KStandardShortcut_EndOfLine() -> libqt_list;
    pub fn KStandardShortcut_Prior() -> libqt_list;
    pub fn KStandardShortcut_Next() -> libqt_list;
    pub fn KStandardShortcut_GotoLine() -> libqt_list;
    pub fn KStandardShortcut_AddBookmark() -> libqt_list;
    pub fn KStandardShortcut_TabNext() -> libqt_list;
    pub fn KStandardShortcut_TabPrev() -> libqt_list;
    pub fn KStandardShortcut_FullScreen() -> libqt_list;
    pub fn KStandardShortcut_Help() -> libqt_list;
    pub fn KStandardShortcut_Completion() -> libqt_list;
    pub fn KStandardShortcut_PrevCompletion() -> libqt_list;
    pub fn KStandardShortcut_NextCompletion() -> libqt_list;
    pub fn KStandardShortcut_SubstringCompletion() -> libqt_list;
    pub fn KStandardShortcut_RotateUp() -> libqt_list;
    pub fn KStandardShortcut_RotateDown() -> libqt_list;
    pub fn KStandardShortcut_WhatsThis2() -> libqt_list;
    pub fn KStandardShortcut_Reload() -> libqt_list;
    pub fn KStandardShortcut_Up() -> libqt_list;
    pub fn KStandardShortcut_Back() -> libqt_list;
    pub fn KStandardShortcut_Forward() -> libqt_list;
    pub fn KStandardShortcut_BackwardWord() -> libqt_list;
    pub fn KStandardShortcut_ForwardWord() -> libqt_list;
    pub fn KStandardShortcut_ShowMenubar() -> libqt_list;
    pub fn KStandardShortcut_DeleteFile() -> libqt_list;
    pub fn KStandardShortcut_RenameFile() -> libqt_list;
    pub fn KStandardShortcut_CreateFolder() -> libqt_list;
    pub fn KStandardShortcut_MoveToTrash() -> libqt_list;
    pub fn KStandardShortcut_Preferences() -> libqt_list;
    pub fn KStandardShortcut_ShowHideHiddenFiles() -> libqt_list;
    pub fn KStandardShortcut_OpenMainMenu() -> libqt_list;
    pub fn KStandardShortcut_OpenContextMenu() -> libqt_list;
    pub fn KIO_GetJobTracker() -> *mut KJobTrackerInterface;
    pub fn KIO_SetJobTracker(tracker: *mut KJobTrackerInterface);
    pub fn KStatusBarJobTracker_New(parent: *mut QWidget) -> *mut KStatusBarJobTracker;
    pub fn KStatusBarJobTracker_New2() -> *mut KStatusBarJobTracker;
    pub fn KStatusBarJobTracker_New3(
        parent: *mut QWidget,
        button: bool,
    ) -> *mut KStatusBarJobTracker;
    pub fn KStatusBarJobTracker_MetaObject(
        self_: *const KStatusBarJobTracker,
    ) -> *mut QMetaObject;
    pub fn KStatusBarJobTracker_Metacast(
        self_: *mut KStatusBarJobTracker,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KStatusBarJobTracker_Metacall(
        self_: *mut KStatusBarJobTracker,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KStatusBarJobTracker_RegisterJob(
        self_: *mut KStatusBarJobTracker,
        job: *mut KJob,
    );
    pub fn KStatusBarJobTracker_UnregisterJob(
        self_: *mut KStatusBarJobTracker,
        job: *mut KJob,
    );
    pub fn KStatusBarJobTracker_Widget(
        self_: *mut KStatusBarJobTracker,
        job: *mut KJob,
    ) -> *mut QWidget;
    pub fn KStatusBarJobTracker_SetStatusBarMode(
        self_: *mut KStatusBarJobTracker,
        statusBarMode: ::std::os::raw::c_int,
    );
    pub fn KStatusBarJobTracker_Description(
        self_: *mut KStatusBarJobTracker,
        job: *mut KJob,
        title: libqt_string,
        field1: libqt_pair,
        field2: libqt_pair,
    );
    pub fn KStatusBarJobTracker_TotalAmount(
        self_: *mut KStatusBarJobTracker,
        job: *mut KJob,
        unit: ::std::os::raw::c_int,
        amount: ::std::os::raw::c_ulonglong,
    );
    pub fn KStatusBarJobTracker_Percent(
        self_: *mut KStatusBarJobTracker,
        job: *mut KJob,
        percent: ::std::os::raw::c_ulong,
    );
    pub fn KStatusBarJobTracker_Speed(
        self_: *mut KStatusBarJobTracker,
        job: *mut KJob,
        value: ::std::os::raw::c_ulong,
    );
    pub fn KStatusBarJobTracker_SlotClean(
        self_: *mut KStatusBarJobTracker,
        job: *mut KJob,
    );
    pub fn KStatusBarJobTracker_Delete(self_: *mut KStatusBarJobTracker);
    pub fn KIO__RenameDialog_New(
        parent: *mut QWidget,
        title: libqt_string,
        src: *const QUrl,
        dest: *const QUrl,
        options: ::std::os::raw::c_int,
    ) -> *mut KIO__RenameDialog;
    pub fn KIO__RenameDialog_New2(
        parent: *mut QWidget,
        title: libqt_string,
        src: *const QUrl,
        dest: *const QUrl,
        options: ::std::os::raw::c_int,
        sizeSrc: ::std::os::raw::c_ulonglong,
    ) -> *mut KIO__RenameDialog;
    pub fn KIO__RenameDialog_New3(
        parent: *mut QWidget,
        title: libqt_string,
        src: *const QUrl,
        dest: *const QUrl,
        options: ::std::os::raw::c_int,
        sizeSrc: ::std::os::raw::c_ulonglong,
        sizeDest: ::std::os::raw::c_ulonglong,
    ) -> *mut KIO__RenameDialog;
    pub fn KIO__RenameDialog_New4(
        parent: *mut QWidget,
        title: libqt_string,
        src: *const QUrl,
        dest: *const QUrl,
        options: ::std::os::raw::c_int,
        sizeSrc: ::std::os::raw::c_ulonglong,
        sizeDest: ::std::os::raw::c_ulonglong,
        ctimeSrc: *const QDateTime,
    ) -> *mut KIO__RenameDialog;
    pub fn KIO__RenameDialog_New5(
        parent: *mut QWidget,
        title: libqt_string,
        src: *const QUrl,
        dest: *const QUrl,
        options: ::std::os::raw::c_int,
        sizeSrc: ::std::os::raw::c_ulonglong,
        sizeDest: ::std::os::raw::c_ulonglong,
        ctimeSrc: *const QDateTime,
        ctimeDest: *const QDateTime,
    ) -> *mut KIO__RenameDialog;
    pub fn KIO__RenameDialog_New6(
        parent: *mut QWidget,
        title: libqt_string,
        src: *const QUrl,
        dest: *const QUrl,
        options: ::std::os::raw::c_int,
        sizeSrc: ::std::os::raw::c_ulonglong,
        sizeDest: ::std::os::raw::c_ulonglong,
        ctimeSrc: *const QDateTime,
        ctimeDest: *const QDateTime,
        mtimeSrc: *const QDateTime,
    ) -> *mut KIO__RenameDialog;
    pub fn KIO__RenameDialog_New7(
        parent: *mut QWidget,
        title: libqt_string,
        src: *const QUrl,
        dest: *const QUrl,
        options: ::std::os::raw::c_int,
        sizeSrc: ::std::os::raw::c_ulonglong,
        sizeDest: ::std::os::raw::c_ulonglong,
        ctimeSrc: *const QDateTime,
        ctimeDest: *const QDateTime,
        mtimeSrc: *const QDateTime,
        mtimeDest: *const QDateTime,
    ) -> *mut KIO__RenameDialog;
    pub fn KIO__RenameDialog_MetaObject(
        self_: *const KIO__RenameDialog,
    ) -> *mut QMetaObject;
    pub fn KIO__RenameDialog_Metacast(
        self_: *mut KIO__RenameDialog,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KIO__RenameDialog_Metacall(
        self_: *mut KIO__RenameDialog,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__RenameDialog_NewDestUrl(self_: *mut KIO__RenameDialog) -> *mut QUrl;
    pub fn KIO__RenameDialog_AutoDestUrl(self_: *const KIO__RenameDialog) -> *mut QUrl;
    pub fn KIO__RenameDialog_CancelPressed(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_RenamePressed(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_SkipPressed(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_OverwritePressed(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_OverwriteAllPressed(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_OverwriteWhenOlderPressed(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_ResumePressed(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_ResumeAllPressed(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_SuggestNewNamePressed(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_SuperMetaObject(
        self_: *const KIO__RenameDialog,
    ) -> *mut QMetaObject;
    pub fn KIO__RenameDialog_SuperMetacast(
        self_: *mut KIO__RenameDialog,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KIO__RenameDialog_SuperMetacall(
        self_: *mut KIO__RenameDialog,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__RenameDialog_SetVisible(self_: *mut KIO__RenameDialog, visible: bool);
    pub fn KIO__RenameDialog_SuperSetVisible(
        self_: *mut KIO__RenameDialog,
        visible: bool,
    );
    pub fn KIO__RenameDialog_SizeHint(self_: *const KIO__RenameDialog) -> *mut QSize;
    pub fn KIO__RenameDialog_SuperSizeHint(
        self_: *const KIO__RenameDialog,
    ) -> *mut QSize;
    pub fn KIO__RenameDialog_MinimumSizeHint(
        self_: *const KIO__RenameDialog,
    ) -> *mut QSize;
    pub fn KIO__RenameDialog_SuperMinimumSizeHint(
        self_: *const KIO__RenameDialog,
    ) -> *mut QSize;
    pub fn KIO__RenameDialog_Open(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_SuperOpen(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_Exec(
        self_: *mut KIO__RenameDialog,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__RenameDialog_SuperExec(
        self_: *mut KIO__RenameDialog,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__RenameDialog_Done(
        self_: *mut KIO__RenameDialog,
        param1: ::std::os::raw::c_int,
    );
    pub fn KIO__RenameDialog_SuperDone(
        self_: *mut KIO__RenameDialog,
        param1: ::std::os::raw::c_int,
    );
    pub fn KIO__RenameDialog_Accept(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_SuperAccept(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_Reject(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_SuperReject(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_KeyPressEvent(
        self_: *mut KIO__RenameDialog,
        param1: *mut QKeyEvent,
    );
    pub fn KIO__RenameDialog_SuperKeyPressEvent(
        self_: *mut KIO__RenameDialog,
        param1: *mut QKeyEvent,
    );
    pub fn KIO__RenameDialog_CloseEvent(
        self_: *mut KIO__RenameDialog,
        param1: *mut QCloseEvent,
    );
    pub fn KIO__RenameDialog_SuperCloseEvent(
        self_: *mut KIO__RenameDialog,
        param1: *mut QCloseEvent,
    );
    pub fn KIO__RenameDialog_ShowEvent(
        self_: *mut KIO__RenameDialog,
        param1: *mut QShowEvent,
    );
    pub fn KIO__RenameDialog_SuperShowEvent(
        self_: *mut KIO__RenameDialog,
        param1: *mut QShowEvent,
    );
    pub fn KIO__RenameDialog_ResizeEvent(
        self_: *mut KIO__RenameDialog,
        param1: *mut QResizeEvent,
    );
    pub fn KIO__RenameDialog_SuperResizeEvent(
        self_: *mut KIO__RenameDialog,
        param1: *mut QResizeEvent,
    );
    pub fn KIO__RenameDialog_ContextMenuEvent(
        self_: *mut KIO__RenameDialog,
        param1: *mut QContextMenuEvent,
    );
    pub fn KIO__RenameDialog_SuperContextMenuEvent(
        self_: *mut KIO__RenameDialog,
        param1: *mut QContextMenuEvent,
    );
    pub fn KIO__RenameDialog_EventFilter(
        self_: *mut KIO__RenameDialog,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn KIO__RenameDialog_SuperEventFilter(
        self_: *mut KIO__RenameDialog,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn KIO__RenameDialog_DevType(
        self_: *const KIO__RenameDialog,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__RenameDialog_SuperDevType(
        self_: *const KIO__RenameDialog,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__RenameDialog_HeightForWidth(
        self_: *const KIO__RenameDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__RenameDialog_SuperHeightForWidth(
        self_: *const KIO__RenameDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__RenameDialog_HasHeightForWidth(self_: *const KIO__RenameDialog) -> bool;
    pub fn KIO__RenameDialog_SuperHasHeightForWidth(
        self_: *const KIO__RenameDialog,
    ) -> bool;
    pub fn KIO__RenameDialog_PaintEngine(
        self_: *const KIO__RenameDialog,
    ) -> *mut QPaintEngine;
    pub fn KIO__RenameDialog_SuperPaintEngine(
        self_: *const KIO__RenameDialog,
    ) -> *mut QPaintEngine;
    pub fn KIO__RenameDialog_Event(
        self_: *mut KIO__RenameDialog,
        event: *mut QEvent,
    ) -> bool;
    pub fn KIO__RenameDialog_SuperEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QEvent,
    ) -> bool;
    pub fn KIO__RenameDialog_MousePressEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QMouseEvent,
    );
    pub fn KIO__RenameDialog_SuperMousePressEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QMouseEvent,
    );
    pub fn KIO__RenameDialog_MouseReleaseEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QMouseEvent,
    );
    pub fn KIO__RenameDialog_SuperMouseReleaseEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QMouseEvent,
    );
    pub fn KIO__RenameDialog_MouseDoubleClickEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QMouseEvent,
    );
    pub fn KIO__RenameDialog_SuperMouseDoubleClickEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QMouseEvent,
    );
    pub fn KIO__RenameDialog_MouseMoveEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QMouseEvent,
    );
    pub fn KIO__RenameDialog_SuperMouseMoveEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QMouseEvent,
    );
    pub fn KIO__RenameDialog_WheelEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QWheelEvent,
    );
    pub fn KIO__RenameDialog_SuperWheelEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QWheelEvent,
    );
    pub fn KIO__RenameDialog_KeyReleaseEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QKeyEvent,
    );
    pub fn KIO__RenameDialog_SuperKeyReleaseEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QKeyEvent,
    );
    pub fn KIO__RenameDialog_FocusInEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QFocusEvent,
    );
    pub fn KIO__RenameDialog_SuperFocusInEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QFocusEvent,
    );
    pub fn KIO__RenameDialog_FocusOutEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QFocusEvent,
    );
    pub fn KIO__RenameDialog_SuperFocusOutEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QFocusEvent,
    );
    pub fn KIO__RenameDialog_EnterEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QEnterEvent,
    );
    pub fn KIO__RenameDialog_SuperEnterEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QEnterEvent,
    );
    pub fn KIO__RenameDialog_LeaveEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QEvent,
    );
    pub fn KIO__RenameDialog_SuperLeaveEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QEvent,
    );
    pub fn KIO__RenameDialog_PaintEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QPaintEvent,
    );
    pub fn KIO__RenameDialog_SuperPaintEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QPaintEvent,
    );
    pub fn KIO__RenameDialog_MoveEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QMoveEvent,
    );
    pub fn KIO__RenameDialog_SuperMoveEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QMoveEvent,
    );
    pub fn KIO__RenameDialog_TabletEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QTabletEvent,
    );
    pub fn KIO__RenameDialog_SuperTabletEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QTabletEvent,
    );
    pub fn KIO__RenameDialog_ActionEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QActionEvent,
    );
    pub fn KIO__RenameDialog_SuperActionEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QActionEvent,
    );
    pub fn KIO__RenameDialog_DragEnterEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QDragEnterEvent,
    );
    pub fn KIO__RenameDialog_SuperDragEnterEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QDragEnterEvent,
    );
    pub fn KIO__RenameDialog_DragMoveEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QDragMoveEvent,
    );
    pub fn KIO__RenameDialog_SuperDragMoveEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QDragMoveEvent,
    );
    pub fn KIO__RenameDialog_DragLeaveEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QDragLeaveEvent,
    );
    pub fn KIO__RenameDialog_SuperDragLeaveEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QDragLeaveEvent,
    );
    pub fn KIO__RenameDialog_DropEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QDropEvent,
    );
    pub fn KIO__RenameDialog_SuperDropEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QDropEvent,
    );
    pub fn KIO__RenameDialog_HideEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QHideEvent,
    );
    pub fn KIO__RenameDialog_SuperHideEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QHideEvent,
    );
    pub fn KIO__RenameDialog_NativeEvent(
        self_: *mut KIO__RenameDialog,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn KIO__RenameDialog_SuperNativeEvent(
        self_: *mut KIO__RenameDialog,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn KIO__RenameDialog_ChangeEvent(
        self_: *mut KIO__RenameDialog,
        param1: *mut QEvent,
    );
    pub fn KIO__RenameDialog_SuperChangeEvent(
        self_: *mut KIO__RenameDialog,
        param1: *mut QEvent,
    );
    pub fn KIO__RenameDialog_Metric(
        self_: *const KIO__RenameDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__RenameDialog_SuperMetric(
        self_: *const KIO__RenameDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__RenameDialog_InitPainter(
        self_: *const KIO__RenameDialog,
        painter: *mut QPainter,
    );
    pub fn KIO__RenameDialog_SuperInitPainter(
        self_: *const KIO__RenameDialog,
        painter: *mut QPainter,
    );
    pub fn KIO__RenameDialog_Redirected(
        self_: *const KIO__RenameDialog,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn KIO__RenameDialog_SuperRedirected(
        self_: *const KIO__RenameDialog,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn KIO__RenameDialog_SharedPainter(
        self_: *const KIO__RenameDialog,
    ) -> *mut QPainter;
    pub fn KIO__RenameDialog_SuperSharedPainter(
        self_: *const KIO__RenameDialog,
    ) -> *mut QPainter;
    pub fn KIO__RenameDialog_InputMethodEvent(
        self_: *mut KIO__RenameDialog,
        param1: *mut QInputMethodEvent,
    );
    pub fn KIO__RenameDialog_SuperInputMethodEvent(
        self_: *mut KIO__RenameDialog,
        param1: *mut QInputMethodEvent,
    );
    pub fn KIO__RenameDialog_InputMethodQuery(
        self_: *const KIO__RenameDialog,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn KIO__RenameDialog_SuperInputMethodQuery(
        self_: *const KIO__RenameDialog,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn KIO__RenameDialog_FocusNextPrevChild(
        self_: *mut KIO__RenameDialog,
        next: bool,
    ) -> bool;
    pub fn KIO__RenameDialog_SuperFocusNextPrevChild(
        self_: *mut KIO__RenameDialog,
        next: bool,
    ) -> bool;
    pub fn KIO__RenameDialog_TimerEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QTimerEvent,
    );
    pub fn KIO__RenameDialog_SuperTimerEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QTimerEvent,
    );
    pub fn KIO__RenameDialog_ChildEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QChildEvent,
    );
    pub fn KIO__RenameDialog_SuperChildEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QChildEvent,
    );
    pub fn KIO__RenameDialog_CustomEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QEvent,
    );
    pub fn KIO__RenameDialog_SuperCustomEvent(
        self_: *mut KIO__RenameDialog,
        event: *mut QEvent,
    );
    pub fn KIO__RenameDialog_ConnectNotify(
        self_: *mut KIO__RenameDialog,
        signal: *const QMetaMethod,
    );
    pub fn KIO__RenameDialog_SuperConnectNotify(
        self_: *mut KIO__RenameDialog,
        signal: *const QMetaMethod,
    );
    pub fn KIO__RenameDialog_DisconnectNotify(
        self_: *mut KIO__RenameDialog,
        signal: *const QMetaMethod,
    );
    pub fn KIO__RenameDialog_SuperDisconnectNotify(
        self_: *mut KIO__RenameDialog,
        signal: *const QMetaMethod,
    );
    pub fn KIO__RenameDialog_EnableRenameButton(
        self_: *mut KIO__RenameDialog,
        param1: libqt_string,
    );
    pub fn KIO__RenameDialog_AdjustPosition(
        self_: *mut KIO__RenameDialog,
        param1: *mut QWidget,
    );
    pub fn KIO__RenameDialog_UpdateMicroFocus(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_Create(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_Destroy(self_: *mut KIO__RenameDialog);
    pub fn KIO__RenameDialog_FocusNextChild(self_: *mut KIO__RenameDialog) -> bool;
    pub fn KIO__RenameDialog_FocusPreviousChild(self_: *mut KIO__RenameDialog) -> bool;
    pub fn KIO__RenameDialog_Sender(self_: *const KIO__RenameDialog) -> *mut QObject;
    pub fn KIO__RenameDialog_SenderSignalIndex(
        self_: *const KIO__RenameDialog,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__RenameDialog_Receivers(
        self_: *const KIO__RenameDialog,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__RenameDialog_IsSignalConnected(
        self_: *const KIO__RenameDialog,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn KIO__RenameDialog_GetDecodedMetricF(
        self_: *const KIO__RenameDialog,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn KIO__RenameDialog_Delete(self_: *mut KIO__RenameDialog);
    pub fn KIO__SkipDialog_New(
        parent: *mut QWidget,
        options: ::std::os::raw::c_int,
        _error_text: libqt_string,
    ) -> *mut KIO__SkipDialog;
    pub fn KIO__SkipDialog_MetaObject(self_: *const KIO__SkipDialog) -> *mut QMetaObject;
    pub fn KIO__SkipDialog_Metacast(
        self_: *mut KIO__SkipDialog,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KIO__SkipDialog_Metacall(
        self_: *mut KIO__SkipDialog,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__SkipDialog_SuperMetaObject(
        self_: *const KIO__SkipDialog,
    ) -> *mut QMetaObject;
    pub fn KIO__SkipDialog_SuperMetacast(
        self_: *mut KIO__SkipDialog,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KIO__SkipDialog_SuperMetacall(
        self_: *mut KIO__SkipDialog,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__SkipDialog_SetVisible(self_: *mut KIO__SkipDialog, visible: bool);
    pub fn KIO__SkipDialog_SuperSetVisible(self_: *mut KIO__SkipDialog, visible: bool);
    pub fn KIO__SkipDialog_SizeHint(self_: *const KIO__SkipDialog) -> *mut QSize;
    pub fn KIO__SkipDialog_SuperSizeHint(self_: *const KIO__SkipDialog) -> *mut QSize;
    pub fn KIO__SkipDialog_MinimumSizeHint(self_: *const KIO__SkipDialog) -> *mut QSize;
    pub fn KIO__SkipDialog_SuperMinimumSizeHint(
        self_: *const KIO__SkipDialog,
    ) -> *mut QSize;
    pub fn KIO__SkipDialog_Open(self_: *mut KIO__SkipDialog);
    pub fn KIO__SkipDialog_SuperOpen(self_: *mut KIO__SkipDialog);
    pub fn KIO__SkipDialog_Exec(self_: *mut KIO__SkipDialog) -> ::std::os::raw::c_int;
    pub fn KIO__SkipDialog_SuperExec(
        self_: *mut KIO__SkipDialog,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__SkipDialog_Done(
        self_: *mut KIO__SkipDialog,
        param1: ::std::os::raw::c_int,
    );
    pub fn KIO__SkipDialog_SuperDone(
        self_: *mut KIO__SkipDialog,
        param1: ::std::os::raw::c_int,
    );
    pub fn KIO__SkipDialog_Accept(self_: *mut KIO__SkipDialog);
    pub fn KIO__SkipDialog_SuperAccept(self_: *mut KIO__SkipDialog);
    pub fn KIO__SkipDialog_Reject(self_: *mut KIO__SkipDialog);
    pub fn KIO__SkipDialog_SuperReject(self_: *mut KIO__SkipDialog);
    pub fn KIO__SkipDialog_KeyPressEvent(
        self_: *mut KIO__SkipDialog,
        param1: *mut QKeyEvent,
    );
    pub fn KIO__SkipDialog_SuperKeyPressEvent(
        self_: *mut KIO__SkipDialog,
        param1: *mut QKeyEvent,
    );
    pub fn KIO__SkipDialog_CloseEvent(
        self_: *mut KIO__SkipDialog,
        param1: *mut QCloseEvent,
    );
    pub fn KIO__SkipDialog_SuperCloseEvent(
        self_: *mut KIO__SkipDialog,
        param1: *mut QCloseEvent,
    );
    pub fn KIO__SkipDialog_ShowEvent(
        self_: *mut KIO__SkipDialog,
        param1: *mut QShowEvent,
    );
    pub fn KIO__SkipDialog_SuperShowEvent(
        self_: *mut KIO__SkipDialog,
        param1: *mut QShowEvent,
    );
    pub fn KIO__SkipDialog_ResizeEvent(
        self_: *mut KIO__SkipDialog,
        param1: *mut QResizeEvent,
    );
    pub fn KIO__SkipDialog_SuperResizeEvent(
        self_: *mut KIO__SkipDialog,
        param1: *mut QResizeEvent,
    );
    pub fn KIO__SkipDialog_ContextMenuEvent(
        self_: *mut KIO__SkipDialog,
        param1: *mut QContextMenuEvent,
    );
    pub fn KIO__SkipDialog_SuperContextMenuEvent(
        self_: *mut KIO__SkipDialog,
        param1: *mut QContextMenuEvent,
    );
    pub fn KIO__SkipDialog_EventFilter(
        self_: *mut KIO__SkipDialog,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn KIO__SkipDialog_SuperEventFilter(
        self_: *mut KIO__SkipDialog,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn KIO__SkipDialog_DevType(
        self_: *const KIO__SkipDialog,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__SkipDialog_SuperDevType(
        self_: *const KIO__SkipDialog,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__SkipDialog_HeightForWidth(
        self_: *const KIO__SkipDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__SkipDialog_SuperHeightForWidth(
        self_: *const KIO__SkipDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__SkipDialog_HasHeightForWidth(self_: *const KIO__SkipDialog) -> bool;
    pub fn KIO__SkipDialog_SuperHasHeightForWidth(self_: *const KIO__SkipDialog) -> bool;
    pub fn KIO__SkipDialog_PaintEngine(
        self_: *const KIO__SkipDialog,
    ) -> *mut QPaintEngine;
    pub fn KIO__SkipDialog_SuperPaintEngine(
        self_: *const KIO__SkipDialog,
    ) -> *mut QPaintEngine;
    pub fn KIO__SkipDialog_Event(
        self_: *mut KIO__SkipDialog,
        event: *mut QEvent,
    ) -> bool;
    pub fn KIO__SkipDialog_SuperEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QEvent,
    ) -> bool;
    pub fn KIO__SkipDialog_MousePressEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QMouseEvent,
    );
    pub fn KIO__SkipDialog_SuperMousePressEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QMouseEvent,
    );
    pub fn KIO__SkipDialog_MouseReleaseEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QMouseEvent,
    );
    pub fn KIO__SkipDialog_SuperMouseReleaseEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QMouseEvent,
    );
    pub fn KIO__SkipDialog_MouseDoubleClickEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QMouseEvent,
    );
    pub fn KIO__SkipDialog_SuperMouseDoubleClickEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QMouseEvent,
    );
    pub fn KIO__SkipDialog_MouseMoveEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QMouseEvent,
    );
    pub fn KIO__SkipDialog_SuperMouseMoveEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QMouseEvent,
    );
    pub fn KIO__SkipDialog_WheelEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QWheelEvent,
    );
    pub fn KIO__SkipDialog_SuperWheelEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QWheelEvent,
    );
    pub fn KIO__SkipDialog_KeyReleaseEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QKeyEvent,
    );
    pub fn KIO__SkipDialog_SuperKeyReleaseEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QKeyEvent,
    );
    pub fn KIO__SkipDialog_FocusInEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QFocusEvent,
    );
    pub fn KIO__SkipDialog_SuperFocusInEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QFocusEvent,
    );
    pub fn KIO__SkipDialog_FocusOutEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QFocusEvent,
    );
    pub fn KIO__SkipDialog_SuperFocusOutEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QFocusEvent,
    );
    pub fn KIO__SkipDialog_EnterEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QEnterEvent,
    );
    pub fn KIO__SkipDialog_SuperEnterEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QEnterEvent,
    );
    pub fn KIO__SkipDialog_LeaveEvent(self_: *mut KIO__SkipDialog, event: *mut QEvent);
    pub fn KIO__SkipDialog_SuperLeaveEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QEvent,
    );
    pub fn KIO__SkipDialog_PaintEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QPaintEvent,
    );
    pub fn KIO__SkipDialog_SuperPaintEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QPaintEvent,
    );
    pub fn KIO__SkipDialog_MoveEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QMoveEvent,
    );
    pub fn KIO__SkipDialog_SuperMoveEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QMoveEvent,
    );
    pub fn KIO__SkipDialog_TabletEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QTabletEvent,
    );
    pub fn KIO__SkipDialog_SuperTabletEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QTabletEvent,
    );
    pub fn KIO__SkipDialog_ActionEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QActionEvent,
    );
    pub fn KIO__SkipDialog_SuperActionEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QActionEvent,
    );
    pub fn KIO__SkipDialog_DragEnterEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QDragEnterEvent,
    );
    pub fn KIO__SkipDialog_SuperDragEnterEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QDragEnterEvent,
    );
    pub fn KIO__SkipDialog_DragMoveEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QDragMoveEvent,
    );
    pub fn KIO__SkipDialog_SuperDragMoveEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QDragMoveEvent,
    );
    pub fn KIO__SkipDialog_DragLeaveEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QDragLeaveEvent,
    );
    pub fn KIO__SkipDialog_SuperDragLeaveEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QDragLeaveEvent,
    );
    pub fn KIO__SkipDialog_DropEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QDropEvent,
    );
    pub fn KIO__SkipDialog_SuperDropEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QDropEvent,
    );
    pub fn KIO__SkipDialog_HideEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QHideEvent,
    );
    pub fn KIO__SkipDialog_SuperHideEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QHideEvent,
    );
    pub fn KIO__SkipDialog_NativeEvent(
        self_: *mut KIO__SkipDialog,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn KIO__SkipDialog_SuperNativeEvent(
        self_: *mut KIO__SkipDialog,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn KIO__SkipDialog_ChangeEvent(self_: *mut KIO__SkipDialog, param1: *mut QEvent);
    pub fn KIO__SkipDialog_SuperChangeEvent(
        self_: *mut KIO__SkipDialog,
        param1: *mut QEvent,
    );
    pub fn KIO__SkipDialog_Metric(
        self_: *const KIO__SkipDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__SkipDialog_SuperMetric(
        self_: *const KIO__SkipDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__SkipDialog_InitPainter(
        self_: *const KIO__SkipDialog,
        painter: *mut QPainter,
    );
    pub fn KIO__SkipDialog_SuperInitPainter(
        self_: *const KIO__SkipDialog,
        painter: *mut QPainter,
    );
    pub fn KIO__SkipDialog_Redirected(
        self_: *const KIO__SkipDialog,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn KIO__SkipDialog_SuperRedirected(
        self_: *const KIO__SkipDialog,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn KIO__SkipDialog_SharedPainter(self_: *const KIO__SkipDialog) -> *mut QPainter;
    pub fn KIO__SkipDialog_SuperSharedPainter(
        self_: *const KIO__SkipDialog,
    ) -> *mut QPainter;
    pub fn KIO__SkipDialog_InputMethodEvent(
        self_: *mut KIO__SkipDialog,
        param1: *mut QInputMethodEvent,
    );
    pub fn KIO__SkipDialog_SuperInputMethodEvent(
        self_: *mut KIO__SkipDialog,
        param1: *mut QInputMethodEvent,
    );
    pub fn KIO__SkipDialog_InputMethodQuery(
        self_: *const KIO__SkipDialog,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn KIO__SkipDialog_SuperInputMethodQuery(
        self_: *const KIO__SkipDialog,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn KIO__SkipDialog_FocusNextPrevChild(
        self_: *mut KIO__SkipDialog,
        next: bool,
    ) -> bool;
    pub fn KIO__SkipDialog_SuperFocusNextPrevChild(
        self_: *mut KIO__SkipDialog,
        next: bool,
    ) -> bool;
    pub fn KIO__SkipDialog_TimerEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QTimerEvent,
    );
    pub fn KIO__SkipDialog_SuperTimerEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QTimerEvent,
    );
    pub fn KIO__SkipDialog_ChildEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QChildEvent,
    );
    pub fn KIO__SkipDialog_SuperChildEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QChildEvent,
    );
    pub fn KIO__SkipDialog_CustomEvent(self_: *mut KIO__SkipDialog, event: *mut QEvent);
    pub fn KIO__SkipDialog_SuperCustomEvent(
        self_: *mut KIO__SkipDialog,
        event: *mut QEvent,
    );
    pub fn KIO__SkipDialog_ConnectNotify(
        self_: *mut KIO__SkipDialog,
        signal: *const QMetaMethod,
    );
    pub fn KIO__SkipDialog_SuperConnectNotify(
        self_: *mut KIO__SkipDialog,
        signal: *const QMetaMethod,
    );
    pub fn KIO__SkipDialog_DisconnectNotify(
        self_: *mut KIO__SkipDialog,
        signal: *const QMetaMethod,
    );
    pub fn KIO__SkipDialog_SuperDisconnectNotify(
        self_: *mut KIO__SkipDialog,
        signal: *const QMetaMethod,
    );
    pub fn KIO__SkipDialog_AdjustPosition(
        self_: *mut KIO__SkipDialog,
        param1: *mut QWidget,
    );
    pub fn KIO__SkipDialog_UpdateMicroFocus(self_: *mut KIO__SkipDialog);
    pub fn KIO__SkipDialog_Create(self_: *mut KIO__SkipDialog);
    pub fn KIO__SkipDialog_Destroy(self_: *mut KIO__SkipDialog);
    pub fn KIO__SkipDialog_FocusNextChild(self_: *mut KIO__SkipDialog) -> bool;
    pub fn KIO__SkipDialog_FocusPreviousChild(self_: *mut KIO__SkipDialog) -> bool;
    pub fn KIO__SkipDialog_Sender(self_: *const KIO__SkipDialog) -> *mut QObject;
    pub fn KIO__SkipDialog_SenderSignalIndex(
        self_: *const KIO__SkipDialog,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__SkipDialog_Receivers(
        self_: *const KIO__SkipDialog,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn KIO__SkipDialog_IsSignalConnected(
        self_: *const KIO__SkipDialog,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn KIO__SkipDialog_GetDecodedMetricF(
        self_: *const KIO__SkipDialog,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn KIO__SkipDialog_Delete(self_: *mut KIO__SkipDialog);
    pub fn KIO__JobUiDelegateExtension_AskDeleteConfirmation(
        self_: *mut KIO__JobUiDelegateExtension,
        urls: libqt_list,
        deletionType: ::std::os::raw::c_int,
        confirmationType: ::std::os::raw::c_int,
    ) -> bool;
    pub fn KIO__JobUiDelegateExtension_UpdateUrlInClipboard(
        self_: *mut KIO__JobUiDelegateExtension,
        src: *const QUrl,
        dest: *const QUrl,
    );
    pub fn KIO_DefaultJobUiDelegateExtension() -> *mut KIO__JobUiDelegateExtension;
    pub fn KIO_SetDefaultJobUiDelegateExtension(
        extension: *mut KIO__JobUiDelegateExtension,
    );
    pub fn KPasswordDialog_New(parent: *mut QWidget) -> *mut KPasswordDialog;
    pub fn KPasswordDialog_New2() -> *mut KPasswordDialog;
    pub fn KPasswordDialog_New3(
        parent: *mut QWidget,
        flags: *const ::std::os::raw::c_int,
    ) -> *mut KPasswordDialog;
    pub fn KPasswordDialog_MetaObject(self_: *const KPasswordDialog) -> *mut QMetaObject;
    pub fn KPasswordDialog_Metacast(
        self_: *mut KPasswordDialog,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KPasswordDialog_Metacall(
        self_: *mut KPasswordDialog,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KPasswordDialog_SetPrompt(self_: *mut KPasswordDialog, prompt: libqt_string);
    pub fn KPasswordDialog_Prompt(self_: *const KPasswordDialog) -> libqt_string;
    pub fn KPasswordDialog_SetIcon(self_: *mut KPasswordDialog, icon: *const QIcon);
    pub fn KPasswordDialog_Icon(self_: *const KPasswordDialog) -> *mut QIcon;
    pub fn KPasswordDialog_AddCommentLine(
        self_: *mut KPasswordDialog,
        label: libqt_string,
        comment: libqt_string,
    );
    pub fn KPasswordDialog_ShowErrorMessage(
        self_: *mut KPasswordDialog,
        message: libqt_string,
    );
    pub fn KPasswordDialog_Password(self_: *const KPasswordDialog) -> libqt_string;
    pub fn KPasswordDialog_SetUsername(
        self_: *mut KPasswordDialog,
        username: libqt_string,
    );
    pub fn KPasswordDialog_Username(self_: *const KPasswordDialog) -> libqt_string;
    pub fn KPasswordDialog_SetDomain(self_: *mut KPasswordDialog, domain: libqt_string);
    pub fn KPasswordDialog_Domain(self_: *const KPasswordDialog) -> libqt_string;
    pub fn KPasswordDialog_SetAnonymousMode(
        self_: *mut KPasswordDialog,
        anonymous: bool,
    );
    pub fn KPasswordDialog_AnonymousMode(self_: *const KPasswordDialog) -> bool;
    pub fn KPasswordDialog_KeepPassword(self_: *const KPasswordDialog) -> bool;
    pub fn KPasswordDialog_SetKeepPassword(self_: *mut KPasswordDialog, b: bool);
    pub fn KPasswordDialog_SetUsernameReadOnly(
        self_: *mut KPasswordDialog,
        readOnly: bool,
    );
    pub fn KPasswordDialog_SetPassword(
        self_: *mut KPasswordDialog,
        password: libqt_string,
    );
    pub fn KPasswordDialog_SetKnownLogins(
        self_: *mut KPasswordDialog,
        knownLogins: libqt_map,
    );
    pub fn KPasswordDialog_Accept(self_: *mut KPasswordDialog);
    pub fn KPasswordDialog_ButtonBox(
        self_: *const KPasswordDialog,
    ) -> *mut QDialogButtonBox;
    pub fn KPasswordDialog_SetUsernameContextHelp(
        self_: *mut KPasswordDialog,
        help: libqt_string,
    );
    pub fn KPasswordDialog_SetRevealPasswordAvailable(
        self_: *mut KPasswordDialog,
        reveal: bool,
    );
    pub fn KPasswordDialog_IsRevealPasswordAvailable(
        self_: *const KPasswordDialog,
    ) -> bool;
    pub fn KPasswordDialog_RevealPasswordMode(
        self_: *const KPasswordDialog,
    ) -> ::std::os::raw::c_int;
    pub fn KPasswordDialog_SetRevealPasswordMode(
        self_: *mut KPasswordDialog,
        revealPasswordMode: ::std::os::raw::c_int,
    );
    pub fn KPasswordDialog_GotPassword(
        self_: *mut KPasswordDialog,
        password: libqt_string,
        keep: bool,
    );
    pub fn KPasswordDialog_GotUsernameAndPassword(
        self_: *mut KPasswordDialog,
        username: libqt_string,
        password: libqt_string,
        keep: bool,
    );
    pub fn KPasswordDialog_CheckPassword(self_: *mut KPasswordDialog) -> bool;
    pub fn KPasswordDialog_ShowErrorMessage2(
        self_: *mut KPasswordDialog,
        message: libqt_string,
        type_: ::std::os::raw::c_int,
    );
    pub fn KPasswordDialog_SuperMetaObject(
        self_: *const KPasswordDialog,
    ) -> *mut QMetaObject;
    pub fn KPasswordDialog_SuperMetacast(
        self_: *mut KPasswordDialog,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KPasswordDialog_SuperMetacall(
        self_: *mut KPasswordDialog,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KPasswordDialog_SuperAccept(self_: *mut KPasswordDialog);
    pub fn KPasswordDialog_SuperCheckPassword(self_: *mut KPasswordDialog) -> bool;
    pub fn KPasswordDialog_SetVisible(self_: *mut KPasswordDialog, visible: bool);
    pub fn KPasswordDialog_SuperSetVisible(self_: *mut KPasswordDialog, visible: bool);
    pub fn KPasswordDialog_SizeHint(self_: *const KPasswordDialog) -> *mut QSize;
    pub fn KPasswordDialog_SuperSizeHint(self_: *const KPasswordDialog) -> *mut QSize;
    pub fn KPasswordDialog_MinimumSizeHint(self_: *const KPasswordDialog) -> *mut QSize;
    pub fn KPasswordDialog_SuperMinimumSizeHint(
        self_: *const KPasswordDialog,
    ) -> *mut QSize;
    pub fn KPasswordDialog_Open(self_: *mut KPasswordDialog);
    pub fn KPasswordDialog_SuperOpen(self_: *mut KPasswordDialog);
    pub fn KPasswordDialog_Exec(self_: *mut KPasswordDialog) -> ::std::os::raw::c_int;
    pub fn KPasswordDialog_SuperExec(
        self_: *mut KPasswordDialog,
    ) -> ::std::os::raw::c_int;
    pub fn KPasswordDialog_Done(
        self_: *mut KPasswordDialog,
        param1: ::std::os::raw::c_int,
    );
    pub fn KPasswordDialog_SuperDone(
        self_: *mut KPasswordDialog,
        param1: ::std::os::raw::c_int,
    );
    pub fn KPasswordDialog_Reject(self_: *mut KPasswordDialog);
    pub fn KPasswordDialog_SuperReject(self_: *mut KPasswordDialog);
    pub fn KPasswordDialog_KeyPressEvent(
        self_: *mut KPasswordDialog,
        param1: *mut QKeyEvent,
    );
    pub fn KPasswordDialog_SuperKeyPressEvent(
        self_: *mut KPasswordDialog,
        param1: *mut QKeyEvent,
    );
    pub fn KPasswordDialog_CloseEvent(
        self_: *mut KPasswordDialog,
        param1: *mut QCloseEvent,
    );
    pub fn KPasswordDialog_SuperCloseEvent(
        self_: *mut KPasswordDialog,
        param1: *mut QCloseEvent,
    );
    pub fn KPasswordDialog_ShowEvent(
        self_: *mut KPasswordDialog,
        param1: *mut QShowEvent,
    );
    pub fn KPasswordDialog_SuperShowEvent(
        self_: *mut KPasswordDialog,
        param1: *mut QShowEvent,
    );
    pub fn KPasswordDialog_ResizeEvent(
        self_: *mut KPasswordDialog,
        param1: *mut QResizeEvent,
    );
    pub fn KPasswordDialog_SuperResizeEvent(
        self_: *mut KPasswordDialog,
        param1: *mut QResizeEvent,
    );
    pub fn KPasswordDialog_ContextMenuEvent(
        self_: *mut KPasswordDialog,
        param1: *mut QContextMenuEvent,
    );
    pub fn KPasswordDialog_SuperContextMenuEvent(
        self_: *mut KPasswordDialog,
        param1: *mut QContextMenuEvent,
    );
    pub fn KPasswordDialog_EventFilter(
        self_: *mut KPasswordDialog,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn KPasswordDialog_SuperEventFilter(
        self_: *mut KPasswordDialog,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn KPasswordDialog_DevType(
        self_: *const KPasswordDialog,
    ) -> ::std::os::raw::c_int;
    pub fn KPasswordDialog_SuperDevType(
        self_: *const KPasswordDialog,
    ) -> ::std::os::raw::c_int;
    pub fn KPasswordDialog_HeightForWidth(
        self_: *const KPasswordDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KPasswordDialog_SuperHeightForWidth(
        self_: *const KPasswordDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KPasswordDialog_HasHeightForWidth(self_: *const KPasswordDialog) -> bool;
    pub fn KPasswordDialog_SuperHasHeightForWidth(self_: *const KPasswordDialog) -> bool;
    pub fn KPasswordDialog_PaintEngine(
        self_: *const KPasswordDialog,
    ) -> *mut QPaintEngine;
    pub fn KPasswordDialog_SuperPaintEngine(
        self_: *const KPasswordDialog,
    ) -> *mut QPaintEngine;
    pub fn KPasswordDialog_Event(
        self_: *mut KPasswordDialog,
        event: *mut QEvent,
    ) -> bool;
    pub fn KPasswordDialog_SuperEvent(
        self_: *mut KPasswordDialog,
        event: *mut QEvent,
    ) -> bool;
    pub fn KPasswordDialog_MousePressEvent(
        self_: *mut KPasswordDialog,
        event: *mut QMouseEvent,
    );
    pub fn KPasswordDialog_SuperMousePressEvent(
        self_: *mut KPasswordDialog,
        event: *mut QMouseEvent,
    );
    pub fn KPasswordDialog_MouseReleaseEvent(
        self_: *mut KPasswordDialog,
        event: *mut QMouseEvent,
    );
    pub fn KPasswordDialog_SuperMouseReleaseEvent(
        self_: *mut KPasswordDialog,
        event: *mut QMouseEvent,
    );
    pub fn KPasswordDialog_MouseDoubleClickEvent(
        self_: *mut KPasswordDialog,
        event: *mut QMouseEvent,
    );
    pub fn KPasswordDialog_SuperMouseDoubleClickEvent(
        self_: *mut KPasswordDialog,
        event: *mut QMouseEvent,
    );
    pub fn KPasswordDialog_MouseMoveEvent(
        self_: *mut KPasswordDialog,
        event: *mut QMouseEvent,
    );
    pub fn KPasswordDialog_SuperMouseMoveEvent(
        self_: *mut KPasswordDialog,
        event: *mut QMouseEvent,
    );
    pub fn KPasswordDialog_WheelEvent(
        self_: *mut KPasswordDialog,
        event: *mut QWheelEvent,
    );
    pub fn KPasswordDialog_SuperWheelEvent(
        self_: *mut KPasswordDialog,
        event: *mut QWheelEvent,
    );
    pub fn KPasswordDialog_KeyReleaseEvent(
        self_: *mut KPasswordDialog,
        event: *mut QKeyEvent,
    );
    pub fn KPasswordDialog_SuperKeyReleaseEvent(
        self_: *mut KPasswordDialog,
        event: *mut QKeyEvent,
    );
    pub fn KPasswordDialog_FocusInEvent(
        self_: *mut KPasswordDialog,
        event: *mut QFocusEvent,
    );
    pub fn KPasswordDialog_SuperFocusInEvent(
        self_: *mut KPasswordDialog,
        event: *mut QFocusEvent,
    );
    pub fn KPasswordDialog_FocusOutEvent(
        self_: *mut KPasswordDialog,
        event: *mut QFocusEvent,
    );
    pub fn KPasswordDialog_SuperFocusOutEvent(
        self_: *mut KPasswordDialog,
        event: *mut QFocusEvent,
    );
    pub fn KPasswordDialog_EnterEvent(
        self_: *mut KPasswordDialog,
        event: *mut QEnterEvent,
    );
    pub fn KPasswordDialog_SuperEnterEvent(
        self_: *mut KPasswordDialog,
        event: *mut QEnterEvent,
    );
    pub fn KPasswordDialog_LeaveEvent(self_: *mut KPasswordDialog, event: *mut QEvent);
    pub fn KPasswordDialog_SuperLeaveEvent(
        self_: *mut KPasswordDialog,
        event: *mut QEvent,
    );
    pub fn KPasswordDialog_PaintEvent(
        self_: *mut KPasswordDialog,
        event: *mut QPaintEvent,
    );
    pub fn KPasswordDialog_SuperPaintEvent(
        self_: *mut KPasswordDialog,
        event: *mut QPaintEvent,
    );
    pub fn KPasswordDialog_MoveEvent(
        self_: *mut KPasswordDialog,
        event: *mut QMoveEvent,
    );
    pub fn KPasswordDialog_SuperMoveEvent(
        self_: *mut KPasswordDialog,
        event: *mut QMoveEvent,
    );
    pub fn KPasswordDialog_TabletEvent(
        self_: *mut KPasswordDialog,
        event: *mut QTabletEvent,
    );
    pub fn KPasswordDialog_SuperTabletEvent(
        self_: *mut KPasswordDialog,
        event: *mut QTabletEvent,
    );
    pub fn KPasswordDialog_ActionEvent(
        self_: *mut KPasswordDialog,
        event: *mut QActionEvent,
    );
    pub fn KPasswordDialog_SuperActionEvent(
        self_: *mut KPasswordDialog,
        event: *mut QActionEvent,
    );
    pub fn KPasswordDialog_DragEnterEvent(
        self_: *mut KPasswordDialog,
        event: *mut QDragEnterEvent,
    );
    pub fn KPasswordDialog_SuperDragEnterEvent(
        self_: *mut KPasswordDialog,
        event: *mut QDragEnterEvent,
    );
    pub fn KPasswordDialog_DragMoveEvent(
        self_: *mut KPasswordDialog,
        event: *mut QDragMoveEvent,
    );
    pub fn KPasswordDialog_SuperDragMoveEvent(
        self_: *mut KPasswordDialog,
        event: *mut QDragMoveEvent,
    );
    pub fn KPasswordDialog_DragLeaveEvent(
        self_: *mut KPasswordDialog,
        event: *mut QDragLeaveEvent,
    );
    pub fn KPasswordDialog_SuperDragLeaveEvent(
        self_: *mut KPasswordDialog,
        event: *mut QDragLeaveEvent,
    );
    pub fn KPasswordDialog_DropEvent(
        self_: *mut KPasswordDialog,
        event: *mut QDropEvent,
    );
    pub fn KPasswordDialog_SuperDropEvent(
        self_: *mut KPasswordDialog,
        event: *mut QDropEvent,
    );
    pub fn KPasswordDialog_HideEvent(
        self_: *mut KPasswordDialog,
        event: *mut QHideEvent,
    );
    pub fn KPasswordDialog_SuperHideEvent(
        self_: *mut KPasswordDialog,
        event: *mut QHideEvent,
    );
    pub fn KPasswordDialog_NativeEvent(
        self_: *mut KPasswordDialog,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn KPasswordDialog_SuperNativeEvent(
        self_: *mut KPasswordDialog,
        eventType: libqt_string,
        message: *mut ::std::os::raw::c_void,
        result: *mut isize,
    ) -> bool;
    pub fn KPasswordDialog_ChangeEvent(self_: *mut KPasswordDialog, param1: *mut QEvent);
    pub fn KPasswordDialog_SuperChangeEvent(
        self_: *mut KPasswordDialog,
        param1: *mut QEvent,
    );
    pub fn KPasswordDialog_Metric(
        self_: *const KPasswordDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KPasswordDialog_SuperMetric(
        self_: *const KPasswordDialog,
        param1: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int;
    pub fn KPasswordDialog_InitPainter(
        self_: *const KPasswordDialog,
        painter: *mut QPainter,
    );
    pub fn KPasswordDialog_SuperInitPainter(
        self_: *const KPasswordDialog,
        painter: *mut QPainter,
    );
    pub fn KPasswordDialog_Redirected(
        self_: *const KPasswordDialog,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn KPasswordDialog_SuperRedirected(
        self_: *const KPasswordDialog,
        offset: *mut QPoint,
    ) -> *mut QPaintDevice;
    pub fn KPasswordDialog_SharedPainter(self_: *const KPasswordDialog) -> *mut QPainter;
    pub fn KPasswordDialog_SuperSharedPainter(
        self_: *const KPasswordDialog,
    ) -> *mut QPainter;
    pub fn KPasswordDialog_InputMethodEvent(
        self_: *mut KPasswordDialog,
        param1: *mut QInputMethodEvent,
    );
    pub fn KPasswordDialog_SuperInputMethodEvent(
        self_: *mut KPasswordDialog,
        param1: *mut QInputMethodEvent,
    );
    pub fn KPasswordDialog_InputMethodQuery(
        self_: *const KPasswordDialog,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn KPasswordDialog_SuperInputMethodQuery(
        self_: *const KPasswordDialog,
        param1: ::std::os::raw::c_int,
    ) -> *mut QVariant;
    pub fn KPasswordDialog_FocusNextPrevChild(
        self_: *mut KPasswordDialog,
        next: bool,
    ) -> bool;
    pub fn KPasswordDialog_SuperFocusNextPrevChild(
        self_: *mut KPasswordDialog,
        next: bool,
    ) -> bool;
    pub fn KPasswordDialog_TimerEvent(
        self_: *mut KPasswordDialog,
        event: *mut QTimerEvent,
    );
    pub fn KPasswordDialog_SuperTimerEvent(
        self_: *mut KPasswordDialog,
        event: *mut QTimerEvent,
    );
    pub fn KPasswordDialog_ChildEvent(
        self_: *mut KPasswordDialog,
        event: *mut QChildEvent,
    );
    pub fn KPasswordDialog_SuperChildEvent(
        self_: *mut KPasswordDialog,
        event: *mut QChildEvent,
    );
    pub fn KPasswordDialog_CustomEvent(self_: *mut KPasswordDialog, event: *mut QEvent);
    pub fn KPasswordDialog_SuperCustomEvent(
        self_: *mut KPasswordDialog,
        event: *mut QEvent,
    );
    pub fn KPasswordDialog_ConnectNotify(
        self_: *mut KPasswordDialog,
        signal: *const QMetaMethod,
    );
    pub fn KPasswordDialog_SuperConnectNotify(
        self_: *mut KPasswordDialog,
        signal: *const QMetaMethod,
    );
    pub fn KPasswordDialog_DisconnectNotify(
        self_: *mut KPasswordDialog,
        signal: *const QMetaMethod,
    );
    pub fn KPasswordDialog_SuperDisconnectNotify(
        self_: *mut KPasswordDialog,
        signal: *const QMetaMethod,
    );
    pub fn KPasswordDialog_AdjustPosition(
        self_: *mut KPasswordDialog,
        param1: *mut QWidget,
    );
    pub fn KPasswordDialog_UpdateMicroFocus(self_: *mut KPasswordDialog);
    pub fn KPasswordDialog_Create(self_: *mut KPasswordDialog);
    pub fn KPasswordDialog_Destroy(self_: *mut KPasswordDialog);
    pub fn KPasswordDialog_FocusNextChild(self_: *mut KPasswordDialog) -> bool;
    pub fn KPasswordDialog_FocusPreviousChild(self_: *mut KPasswordDialog) -> bool;
    pub fn KPasswordDialog_Sender(self_: *const KPasswordDialog) -> *mut QObject;
    pub fn KPasswordDialog_SenderSignalIndex(
        self_: *const KPasswordDialog,
    ) -> ::std::os::raw::c_int;
    pub fn KPasswordDialog_Receivers(
        self_: *const KPasswordDialog,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn KPasswordDialog_IsSignalConnected(
        self_: *const KPasswordDialog,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn KPasswordDialog_GetDecodedMetricF(
        self_: *const KPasswordDialog,
        metricA: ::std::os::raw::c_int,
        metricB: ::std::os::raw::c_int,
    ) -> f64;
    pub fn KPasswordDialog_Delete(self_: *mut KPasswordDialog);
    pub fn KToolBarPopupAction_New(
        icon: *const QIcon,
        text: libqt_string,
        parent: *mut QObject,
    ) -> *mut KToolBarPopupAction;
    pub fn KToolBarPopupAction_MetaObject(
        self_: *const KToolBarPopupAction,
    ) -> *mut QMetaObject;
    pub fn KToolBarPopupAction_Metacast(
        self_: *mut KToolBarPopupAction,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KToolBarPopupAction_Metacall(
        self_: *mut KToolBarPopupAction,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KToolBarPopupAction_PopupMenu(
        self_: *const KToolBarPopupAction,
    ) -> *mut QMenu;
    pub fn KToolBarPopupAction_PopupMode(
        self_: *const KToolBarPopupAction,
    ) -> ::std::os::raw::c_int;
    pub fn KToolBarPopupAction_SetPopupMode(
        self_: *mut KToolBarPopupAction,
        popupMode: ::std::os::raw::c_int,
    );
    pub fn KToolBarPopupAction_CreateWidget(
        self_: *mut KToolBarPopupAction,
        parent: *mut QWidget,
    ) -> *mut QWidget;
    pub fn KToolBarPopupAction_SuperMetaObject(
        self_: *const KToolBarPopupAction,
    ) -> *mut QMetaObject;
    pub fn KToolBarPopupAction_SuperMetacast(
        self_: *mut KToolBarPopupAction,
        param1: *const ::std::os::raw::c_char,
    ) -> *mut ::std::os::raw::c_void;
    pub fn KToolBarPopupAction_SuperMetacall(
        self_: *mut KToolBarPopupAction,
        param1: ::std::os::raw::c_int,
        param2: ::std::os::raw::c_int,
        param3: *mut *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int;
    pub fn KToolBarPopupAction_SuperCreateWidget(
        self_: *mut KToolBarPopupAction,
        parent: *mut QWidget,
    ) -> *mut QWidget;
    pub fn KToolBarPopupAction_Event(
        self_: *mut KToolBarPopupAction,
        param1: *mut QEvent,
    ) -> bool;
    pub fn KToolBarPopupAction_SuperEvent(
        self_: *mut KToolBarPopupAction,
        param1: *mut QEvent,
    ) -> bool;
    pub fn KToolBarPopupAction_EventFilter(
        self_: *mut KToolBarPopupAction,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn KToolBarPopupAction_SuperEventFilter(
        self_: *mut KToolBarPopupAction,
        param1: *mut QObject,
        param2: *mut QEvent,
    ) -> bool;
    pub fn KToolBarPopupAction_DeleteWidget(
        self_: *mut KToolBarPopupAction,
        widget: *mut QWidget,
    );
    pub fn KToolBarPopupAction_SuperDeleteWidget(
        self_: *mut KToolBarPopupAction,
        widget: *mut QWidget,
    );
    pub fn KToolBarPopupAction_TimerEvent(
        self_: *mut KToolBarPopupAction,
        event: *mut QTimerEvent,
    );
    pub fn KToolBarPopupAction_SuperTimerEvent(
        self_: *mut KToolBarPopupAction,
        event: *mut QTimerEvent,
    );
    pub fn KToolBarPopupAction_ChildEvent(
        self_: *mut KToolBarPopupAction,
        event: *mut QChildEvent,
    );
    pub fn KToolBarPopupAction_SuperChildEvent(
        self_: *mut KToolBarPopupAction,
        event: *mut QChildEvent,
    );
    pub fn KToolBarPopupAction_CustomEvent(
        self_: *mut KToolBarPopupAction,
        event: *mut QEvent,
    );
    pub fn KToolBarPopupAction_SuperCustomEvent(
        self_: *mut KToolBarPopupAction,
        event: *mut QEvent,
    );
    pub fn KToolBarPopupAction_ConnectNotify(
        self_: *mut KToolBarPopupAction,
        signal: *const QMetaMethod,
    );
    pub fn KToolBarPopupAction_SuperConnectNotify(
        self_: *mut KToolBarPopupAction,
        signal: *const QMetaMethod,
    );
    pub fn KToolBarPopupAction_DisconnectNotify(
        self_: *mut KToolBarPopupAction,
        signal: *const QMetaMethod,
    );
    pub fn KToolBarPopupAction_SuperDisconnectNotify(
        self_: *mut KToolBarPopupAction,
        signal: *const QMetaMethod,
    );
    pub fn KToolBarPopupAction_CreatedWidgets(
        self_: *const KToolBarPopupAction,
    ) -> libqt_list;
    pub fn KToolBarPopupAction_Sender(self_: *const KToolBarPopupAction) -> *mut QObject;
    pub fn KToolBarPopupAction_SenderSignalIndex(
        self_: *const KToolBarPopupAction,
    ) -> ::std::os::raw::c_int;
    pub fn KToolBarPopupAction_Receivers(
        self_: *const KToolBarPopupAction,
        signal: *const ::std::os::raw::c_char,
    ) -> ::std::os::raw::c_int;
    pub fn KToolBarPopupAction_IsSignalConnected(
        self_: *const KToolBarPopupAction,
        signal: *const QMetaMethod,
    ) -> bool;
    pub fn KToolBarPopupAction_Delete(self_: *mut KToolBarPopupAction);
}
}
