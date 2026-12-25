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
pub struct KLocalizedString {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QChar {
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
}

/// The units that link a GUI library (0004 D2.8).
#[cfg(feature = "gui")]
pub use gui_units::*;
#[cfg(feature = "gui")]
mod gui_units {
use super::*;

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
pub struct QJsonObject {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QUrl {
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
pub struct KMainWindow {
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
pub struct QLocale {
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
pub struct QShowEvent {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug)]
pub struct QSize {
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
}
}
