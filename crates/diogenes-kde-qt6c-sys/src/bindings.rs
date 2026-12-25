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
pub struct QUrl {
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
}

/// The units that link a GUI library (0004 D2.8).
#[cfg(feature = "gui")]
pub use gui_units::*;
#[cfg(feature = "gui")]
mod gui_units {
use super::*;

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
pub struct KActionCollection {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KConfig {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KConfigGroup {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KHamburgerMenu {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct KMainWindow {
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
pub struct QCloseEvent {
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
pub struct QLayout {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QMainWindow {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QMargins {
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
pub struct QPixmap {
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
pub struct QStyleOptionViewItem {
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
pub struct QTreeView {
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
}
}
