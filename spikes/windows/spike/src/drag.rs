//! Spike W3: dragging entries out of the list as **virtual files**.
//!
//! Decision 0005 D4: `LVN_BEGINDRAG` → `SHDoDragDrop` with a data object that
//! offers `CFSTR_FILEDESCRIPTORW` and `CFSTR_FILECONTENTS` as `IStream`, the
//! streams fed by a job. Nothing is extracted until a target asks. The two
//! questions are whether the contents are requested only on drop, and whether
//! the source's UI stays live while a slow producer feeds the stream.
//!
//! The second question turns on **which thread `IStream::Read` runs on**, so
//! the stream can be made two ways (`--stream=`):
//!
//! - `ui`: an ordinary COM object created on the UI thread. A target in
//!   another process reaches it through a stub in the UI thread's apartment.
//! - `mta`: a non-agile object created on a multithreaded-apartment thread and
//!   handed to the UI thread as a proxy. A target's calls then arrive on COM's
//!   worker threads and never touch the UI thread.
//!
//! `--target` runs the other half: a window that accepts the drop and reads
//! every stream to the end, synchronously, the way a naive target would.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{
    DATA_S_SAMEFORMATETC, DV_E_FORMATETC, E_NOTIMPL, E_POINTER, HGLOBAL, HWND, LPARAM, LRESULT, OLE_E_ADVISENOTSUPPORTED, POINTL, S_FALSE, S_OK, WPARAM,
};
use windows::Win32::System::Com::Marshal::CoMarshalInterThreadInterfaceInStream;
use windows::Win32::System::Com::StructuredStorage::CoGetInterfaceAndReleaseStream;
use windows::Win32::System::Com::{
    COINIT_MULTITHREADED, CoInitializeEx, DVASPECT_CONTENT, FORMATETC, IAdviseSink, IBindCtx, IDataObject, IDataObject_Impl, IEnumFORMATETC, IEnumSTATDATA,
    ISequentialStream_Impl, IStream, IStream_Impl, LOCKTYPE, STATFLAG, STATSTG, STGC, STGMEDIUM, STGMEDIUM_0, STGTY_STREAM, STREAM_SEEK, TYMED_HGLOBAL,
    TYMED_ISTREAM,
};
use windows::Win32::System::DataExchange::RegisterClipboardFormatW;
use windows::Win32::System::Memory::{GHND, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::{DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE, IDropTarget, IDropTarget_Impl, OleInitialize, RegisterDragDrop, ReleaseStgMedium};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Controls::{LVM_GETNEXTITEM, LVN_BEGINDRAG, LVNI_SELECTED, NMHDR, NMLISTVIEW};
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::Shell::{
    FD_FILESIZE, FD_PROGRESSUI, FILEDESCRIPTORW, FILEGROUPDESCRIPTORW, IDataObjectAsyncCapability, IDataObjectAsyncCapability_Impl, SHCreateDataObject,
    SHCreateStdEnumFmtEtc, SHDoDragDrop,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyWindow, MoveWindow, PostMessageW, PostQuitMessage, SW_SHOW, SetTimer, ShowWindow, WM_APP, WM_DESTROY, WM_NOTIFY, WM_PAINT, WM_SETFOCUS, WM_SIZE,
    WM_TIMER, WS_CLIPCHILDREN, WS_OVERLAPPEDWINDOW,
};
use windows::core::{BOOL, HRESULT, Interface, Ref, implement, w};

use crate::frame::{self, FrameBackdrop, FrameOptions};
use crate::listview::{VirtualList, synthetic_cell};
use crate::ui_thread::UiThreadBound;
use crate::{arg_flag, arg_value, msgloop, say};

/// Posted by the producer thread when a stream has been read to its end.
const WM_APP_TRANSFER_DONE: u32 = WM_APP + 5;
const TIMER_TICK: usize = 7;
/// The UI thread ticks this often; a gap much longer than this is a freeze.
const TICK_MS: u32 = 50;

/// Every virtual file is this big and takes about this long to "extract".
const FILE_SIZE: usize = 3 * 1024 * 1024;
const CHUNK: usize = 64 * 1024;
const CHUNK_DELAY: Duration = Duration::from_millis(30);
/// Before the first byte: a solid archive has to decode up to the entry.
/// Long enough that a `Read` waiting through it on the UI thread is a visible freeze.
const FIRST_BYTE_DELAY: Duration = Duration::from_millis(1500);

static UI_THREAD: AtomicU32 = AtomicU32::new(0);

fn on_ui_thread() -> bool {
    UI_THREAD.load(Ordering::Relaxed) == unsafe { GetCurrentThreadId() }
}

fn clipboard_format(name: windows::core::PCWSTR) -> u16 {
    unsafe { RegisterClipboardFormatW(name) as u16 }
}

fn format_name(format: u16) -> String {
    if format == clipboard_format(w!("FileGroupDescriptorW")) {
        "FileGroupDescriptorW".to_owned()
    } else if format == clipboard_format(w!("FileContents")) {
        "FileContents".to_owned()
    } else {
        let mut buffer = [0u16; 128];
        let length = unsafe { windows::Win32::System::DataExchange::GetClipboardFormatNameW(format as u32, &mut buffer) };
        if length > 0 { String::from_utf16_lossy(&buffer[..length as usize]) } else { format!("#{format}") }
    }
}

/// The byte at `offset` of every virtual file: lets the target check what it read.
fn content_byte(offset: usize) -> u8 {
    (offset % 251) as u8
}

// ---------------------------------------------------------------- producer

/// Bytes on their way from the "job" to whoever reads the stream.
#[derive(Debug, Default)]
struct Pipe {
    buffer: VecDeque<u8>,
    produced: usize,
    finished: bool,
}

/// Where a stream's `Read` calls arrived: the fact this spike exists to record.
#[derive(Debug, Default)]
struct ReadStats {
    calls: u32,
    on_ui_thread: u32,
    bytes: usize,
}

type SharedPipe = Arc<(Mutex<Pipe>, Condvar)>;

/// Starts the stand-in for a decision-0008 job: `FILE_SIZE` bytes in chunks,
/// slowly, on its own thread. Called when a target first asks for the contents.
fn start_producer(row: usize) -> SharedPipe {
    let pipe: SharedPipe = Arc::default();
    let producer = pipe.clone();
    std::thread::spawn(move || {
        let (lock, ready) = &*producer;
        let mut produced = 0;
        std::thread::sleep(FIRST_BYTE_DELAY);
        while produced < FILE_SIZE {
            std::thread::sleep(CHUNK_DELAY);
            let mut pipe = lock.lock().unwrap();
            pipe.buffer.extend((produced..produced + CHUNK).map(content_byte));
            produced += CHUNK;
            pipe.produced = produced;
            ready.notify_all();
        }
        lock.lock().unwrap().finished = true;
        ready.notify_all();
        say!("PRODUCER row {row}: finished producing {FILE_SIZE} bytes");
    });
    pipe
}

/// The read side of a `Pipe` as an `IStream`. Sequential only, like the
/// streams the shell's own virtual-file sources hand out.
///
/// `Agile = false`: with the default (free-threaded marshaler) COM would hand
/// the UI thread a direct pointer instead of a proxy, and the `mta` variant
/// would be the `ui` variant in disguise.
#[implement(IStream, Agile = false)]
struct ProducerStream {
    row: usize,
    pipe: SharedPipe,
    stats: Mutex<ReadStats>,
    notify: isize,
}

impl std::fmt::Debug for ProducerStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProducerStream").field("row", &self.row).finish_non_exhaustive()
    }
}

impl ISequentialStream_Impl for ProducerStream_Impl {
    fn Read(&self, pv: *mut core::ffi::c_void, cb: u32, pcbread: *mut u32) -> HRESULT {
        let (lock, ready) = &*self.pipe;
        let mut pipe = lock.lock().unwrap();
        // Blocks until the producer has something: this is the wait that
        // freezes the UI if it happens on the UI thread.
        while pipe.buffer.is_empty() && !pipe.finished {
            pipe = ready.wait(pipe).unwrap();
        }
        let count = (cb as usize).min(pipe.buffer.len());
        for (index, byte) in pipe.buffer.drain(..count).enumerate() {
            unsafe { pv.cast::<u8>().add(index).write(byte) };
        }
        let at_end = pipe.finished && pipe.buffer.is_empty();
        drop(pipe);
        if !pcbread.is_null() {
            unsafe { pcbread.write(count as u32) };
        }
        let mut stats = self.stats.lock().unwrap();
        stats.calls += 1;
        stats.on_ui_thread += on_ui_thread() as u32;
        stats.bytes += count;
        if stats.calls == 1 {
            say!("STREAM row {}: first Read on thread {} (UI thread: {})", self.row, unsafe { GetCurrentThreadId() }, on_ui_thread());
        }
        if at_end && count == 0 {
            say!("STREAM row {}: read to the end: {} bytes in {} Read calls, {} of them on the UI thread", self.row, stats.bytes, stats.calls, stats.on_ui_thread);
            _ = unsafe { PostMessageW(Some(HWND(self.notify as *mut _)), WM_APP_TRANSFER_DONE, WPARAM(self.row), LPARAM(0)) };
        }
        if count < cb as usize { S_FALSE } else { S_OK }
    }

    fn Write(&self, _pv: *const core::ffi::c_void, _cb: u32, _pcbwritten: *mut u32) -> HRESULT {
        E_NOTIMPL
    }
}

impl IStream_Impl for ProducerStream_Impl {
    fn Seek(&self, _dlibmove: i64, _dworigin: STREAM_SEEK, _plibnewposition: *mut u64) -> windows::core::Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn SetSize(&self, _libnewsize: u64) -> windows::core::Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn CopyTo(&self, _pstm: Ref<IStream>, _cb: u64, _pcbread: *mut u64, _pcbwritten: *mut u64) -> windows::core::Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn Commit(&self, _grfcommitflags: &STGC) -> windows::core::Result<()> {
        Ok(())
    }
    fn Revert(&self) -> windows::core::Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn LockRegion(&self, _liboffset: u64, _cb: u64, _dwlocktype: &LOCKTYPE) -> windows::core::Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn UnlockRegion(&self, _liboffset: u64, _cb: u64, _dwlocktype: u32) -> windows::core::Result<()> {
        Err(E_NOTIMPL.into())
    }
    fn Stat(&self, pstatstg: *mut STATSTG, _grfstatflag: &STATFLAG) -> windows::core::Result<()> {
        if pstatstg.is_null() {
            return Err(E_POINTER.into());
        }
        unsafe {
            pstatstg.write(STATSTG { r#type: STGTY_STREAM.0 as u32, cbSize: FILE_SIZE as u64, ..Default::default() });
        }
        Ok(())
    }
    fn Clone(&self) -> windows::core::Result<IStream> {
        Err(E_NOTIMPL.into())
    }
}

/// Where the stream object lives (`--stream=`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StreamHome {
    UiThread,
    MultithreadedApartment,
}

/// An `IStream` for `row`'s contents, usable from the UI thread.
fn make_stream(row: usize, home: StreamHome, notify: HWND) -> windows::core::Result<IStream> {
    let pipe = start_producer(row);
    let notify = notify.0 as isize;
    match home {
        StreamHome::UiThread => Ok(ProducerStream { row, pipe, stats: Mutex::default(), notify }.into()),
        StreamHome::MultithreadedApartment => {
            // The object is created in the MTA and travels here as a marshalled
            // reference; what the UI thread holds, and hands to OLE, is a proxy.
            let (send, receive) = mpsc::channel::<windows::core::Result<isize>>();
            std::thread::spawn(move || {
                _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
                let stream: IStream = ProducerStream { row, pipe, stats: Mutex::default(), notify }.into();
                let marshalled = unsafe { CoMarshalInterThreadInterfaceInStream(&IStream::IID, &stream) };
                _ = send.send(marshalled.map(|carrier| carrier.into_raw() as isize));
                // The MTA exists while a thread is in it. This one stays for the
                // life of the process: a spike's leak, a product's job thread.
                loop {
                    std::thread::park();
                }
            });
            let carrier = receive.recv().map_err(|_| windows::core::Error::from(E_POINTER))??;
            let carrier = unsafe { IStream::from_raw(carrier as *mut _) };
            unsafe { CoGetInterfaceAndReleaseStream(&carrier) }
        }
    }
}

// ---------------------------------------------------------------- data object

/// Offers the dragged rows as virtual files. Nothing is produced until a
/// target calls `GetData(FileContents)`.
///
/// Everything that is not one of the two virtual-file formats goes to a
/// shell-made data object (`SHCreateDataObject`): the drag helper stores its
/// drag image and bookkeeping formats there through `SetData`.
#[implement(IDataObject, IDataObjectAsyncCapability, Agile = false)]
struct WindowsArchiveDragObject {
    rows: Vec<usize>,
    home: StreamHome,
    /// The source frame, as an integer: `#[implement]` demands `Send + Sync`
    /// of every field, whatever apartment the object lives in.
    notify: isize,
    /// A single-threaded shell object. OLE calls this data object on the UI
    /// thread only (it is not agile), and the wrapper checks that it does.
    /// `None` where the shell cannot make one (Wine 11 answers E_NOTIMPL); the
    /// drag then has no image, and the virtual-file formats still work.
    bag: UiThreadBound<Option<IDataObject>>,
    descriptor_format: u16,
    contents_format: u16,
    async_mode: AtomicBool,
    in_operation: AtomicBool,
}

impl std::fmt::Debug for WindowsArchiveDragObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WindowsArchiveDragObject").field("rows", &self.rows).field("home", &self.home).finish_non_exhaustive()
    }
}

impl WindowsArchiveDragObject {
    fn descriptor(&self) -> windows::core::Result<STGMEDIUM> {
        let size = size_of::<u32>() + self.rows.len() * size_of::<FILEDESCRIPTORW>();
        let memory = unsafe { GlobalAlloc(GHND, size.max(size_of::<FILEGROUPDESCRIPTORW>())) }?;
        unsafe {
            let group = GlobalLock(memory).cast::<FILEGROUPDESCRIPTORW>();
            (*group).cItems = self.rows.len() as u32;
            let first = (&raw mut (*group).fgd).cast::<FILEDESCRIPTORW>();
            for (index, row) in self.rows.iter().enumerate() {
                // FILEDESCRIPTORW is a packed struct: build it by value, then store it unaligned.
                let mut name = [0u16; 260];
                for (slot, unit) in name.iter_mut().zip(synthetic_cell(*row, 0).encode_utf16()) {
                    *slot = unit;
                }
                let descriptor = FILEDESCRIPTORW { dwFlags: (FD_FILESIZE.0 | FD_PROGRESSUI.0) as u32, nFileSizeLow: FILE_SIZE as u32, cFileName: name, ..Default::default() };
                first.add(index).write_unaligned(descriptor);
            }
            _ = GlobalUnlock(memory);
        }
        Ok(STGMEDIUM { tymed: TYMED_HGLOBAL.0 as u32, u: STGMEDIUM_0 { hGlobal: memory }, pUnkForRelease: std::mem::ManuallyDrop::new(None) })
    }
}

impl IDataObject_Impl for WindowsArchiveDragObject_Impl {
    fn GetData(&self, pformatetcin: *const FORMATETC) -> windows::core::Result<STGMEDIUM> {
        let format = unsafe { &*pformatetcin };
        if format.cfFormat == self.descriptor_format && format.tymed & TYMED_HGLOBAL.0 as u32 != 0 {
            say!("DATAOBJ GetData(FileGroupDescriptorW) on thread {} (UI: {})", unsafe { GetCurrentThreadId() }, on_ui_thread());
            return self.descriptor();
        }
        if format.cfFormat == self.contents_format && format.tymed & TYMED_ISTREAM.0 as u32 != 0 {
            let Some(row) = self.rows.get(format.lindex.max(0) as usize).copied() else {
                return Err(DV_E_FORMATETC.into());
            };
            say!("DATAOBJ GetData(FileContents, lindex {}) on thread {} (UI: {}): starting the producer for row {row}", format.lindex, unsafe { GetCurrentThreadId() }, on_ui_thread());
            let stream = make_stream(row, self.home, HWND(self.notify as *mut _))?;
            return Ok(STGMEDIUM { tymed: TYMED_ISTREAM.0 as u32, u: STGMEDIUM_0 { pstm: std::mem::ManuallyDrop::new(Some(stream)) }, pUnkForRelease: std::mem::ManuallyDrop::new(None) });
        }
        match self.bag.get() {
            Some(bag) => unsafe { bag.GetData(pformatetcin) },
            None => Err(DV_E_FORMATETC.into()),
        }
    }

    fn GetDataHere(&self, _pformatetc: *const FORMATETC, _pmedium: *mut STGMEDIUM) -> windows::core::Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn QueryGetData(&self, pformatetc: *const FORMATETC) -> HRESULT {
        let format = unsafe { &*pformatetc };
        if format.cfFormat == self.descriptor_format || format.cfFormat == self.contents_format {
            return S_OK;
        }
        match self.bag.get() {
            Some(bag) => unsafe { bag.QueryGetData(pformatetc) },
            None => DV_E_FORMATETC,
        }
    }

    fn GetCanonicalFormatEtc(&self, _pformatectin: *const FORMATETC, pformatetcout: *mut FORMATETC) -> HRESULT {
        if !pformatetcout.is_null() {
            unsafe { (*pformatetcout).ptd = std::ptr::null_mut() };
        }
        DATA_S_SAMEFORMATETC
    }

    fn SetData(&self, pformatetc: *const FORMATETC, pmedium: *const STGMEDIUM, frelease: BOOL) -> windows::core::Result<()> {
        say!("DATAOBJ SetData({})", format_name(unsafe { (*pformatetc).cfFormat }));
        match self.bag.get() {
            Some(bag) => unsafe { bag.SetData(pformatetc, pmedium, frelease.as_bool()) },
            None => Err(E_NOTIMPL.into()),
        }
    }

    fn EnumFormatEtc(&self, dwdirection: u32) -> windows::core::Result<IEnumFORMATETC> {
        const DATADIR_GET: u32 = 1;
        if dwdirection != DATADIR_GET {
            return match self.bag.get() {
                Some(bag) => unsafe { bag.EnumFormatEtc(dwdirection) },
                None => Err(E_NOTIMPL.into()),
            };
        }
        let format = |format: u16, tymed| FORMATETC { cfFormat: format, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed };
        unsafe { SHCreateStdEnumFmtEtc(&[format(self.descriptor_format, TYMED_HGLOBAL.0 as u32), format(self.contents_format, TYMED_ISTREAM.0 as u32)]) }
    }

    fn DAdvise(&self, _pformatetc: *const FORMATETC, _advf: u32, _padvsink: Ref<IAdviseSink>) -> windows::core::Result<u32> {
        Err(OLE_E_ADVISENOTSUPPORTED.into())
    }
    fn DUnadvise(&self, _dwconnection: u32) -> windows::core::Result<()> {
        Err(OLE_E_ADVISENOTSUPPORTED.into())
    }
    fn EnumDAdvise(&self) -> windows::core::Result<IEnumSTATDATA> {
        Err(OLE_E_ADVISENOTSUPPORTED.into())
    }
}

/// Lets a target (Explorer does) pull the contents on a thread of its own
/// after the drop has returned.
impl IDataObjectAsyncCapability_Impl for WindowsArchiveDragObject_Impl {
    fn SetAsyncMode(&self, fdoopasync: BOOL) -> windows::core::Result<()> {
        self.async_mode.store(fdoopasync.as_bool(), Ordering::Relaxed);
        Ok(())
    }
    fn GetAsyncMode(&self) -> windows::core::Result<BOOL> {
        let mode = self.async_mode.load(Ordering::Relaxed);
        say!("DATAOBJ GetAsyncMode -> {mode}");
        Ok(mode.into())
    }
    fn StartOperation(&self, _pbcreserved: Ref<IBindCtx>) -> windows::core::Result<()> {
        say!("DATAOBJ StartOperation (the target will read asynchronously)");
        self.in_operation.store(true, Ordering::Relaxed);
        Ok(())
    }
    fn InOperation(&self) -> windows::core::Result<BOOL> {
        Ok(self.in_operation.load(Ordering::Relaxed).into())
    }
    fn EndOperation(&self, hresult: HRESULT, _pbcreserved: Ref<IBindCtx>, dweffects: u32) -> windows::core::Result<()> {
        say!("DATAOBJ EndOperation hr={:#010x} effects={dweffects}", hresult.0);
        self.in_operation.store(false, Ordering::Relaxed);
        Ok(())
    }
}

// ---------------------------------------------------------------- source

#[derive(Debug)]
struct SourceState {
    list: Rc<VirtualList>,
    home: StreamHome,
    ready: Cell<bool>,
    last_tick: Cell<Option<Instant>>,
    /// Longest gap between UI-thread timer ticks since the current drag began.
    worst_gap: Cell<Duration>,
    ticks_in_drag_loop: Cell<u32>,
    dragging: Cell<bool>,
    transfers_pending: Cell<u32>,
}

impl SourceState {
    fn selected_rows(&self) -> Vec<usize> {
        let (mut rows, mut row) = (Vec::new(), -1isize);
        loop {
            row = self.list.send(LVM_GETNEXTITEM, row as usize, LVNI_SELECTED as isize);
            if row < 0 || rows.len() >= 16 {
                return rows;
            }
            rows.push(row as usize);
        }
    }

    fn begin_drag(&self, hwnd: HWND, dragged: usize) {
        let mut rows = self.selected_rows();
        if !rows.contains(&dragged) {
            rows = vec![dragged];
        }
        let object: windows::core::Result<IDataObject> = (|| {
            let bag: windows::core::Result<IDataObject> = unsafe { SHCreateDataObject(None, None, None::<&IDataObject>) };
            if let Err(error) = &bag {
                say!("DRAG SHCreateDataObject failed ({error:?}); dragging without the shell's bag for drag-helper formats");
            }
            let bag = bag.ok();
            Ok(WindowsArchiveDragObject {
                rows: rows.clone(),
                home: self.home,
                notify: hwnd.0 as isize,
                bag: UiThreadBound::new(bag),
                descriptor_format: clipboard_format(w!("FileGroupDescriptorW")),
                contents_format: clipboard_format(w!("FileContents")),
                async_mode: AtomicBool::new(true),
                in_operation: AtomicBool::new(false),
            }
            .into())
        })();
        let object = match object {
            Ok(object) => object,
            Err(error) => {
                say!("DRAG could not build the data object: {error:?}");
                return;
            }
        };
        say!("DRAG begin: rows {rows:?}, stream home {:?}; entering SHDoDragDrop", self.home);
        self.worst_gap.set(Duration::ZERO);
        self.ticks_in_drag_loop.set(0);
        self.transfers_pending.set(rows.len() as u32);
        self.dragging.set(true);
        let result = unsafe { SHDoDragDrop(Some(hwnd), &object, None, DROPEFFECT_COPY) };
        self.dragging.set(false);
        say!("DRAG SHDoDragDrop returned {result:?}; {} UI ticks ran inside its loop; worst UI gap so far {} ms", self.ticks_in_drag_loop.get(), self.worst_gap.get().as_millis());
    }
}

fn run_source() -> i32 {
    let home = match arg_value("stream").as_deref() {
        Some("mta") => StreamHome::MultithreadedApartment,
        _ => StreamHome::UiThread,
    };
    let state: Rc<RefCell<Option<Rc<SourceState>>>> = Rc::new(RefCell::new(None));
    let proc_state = state.clone();
    let hwnd = frame::create_frame(
        FrameOptions {
            title: "Diogenes spike W3 source (w3-drag)",
            owner: None,
            style: WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            ex_style: Default::default(),
            size: Some((560, 560)),
            position: Some((20, 40)),
            backdrop: FrameBackdrop::Opaque,
        },
        Rc::new(move |hwnd, message, wparam: WPARAM, lparam: LPARAM| -> Option<LRESULT> {
            let state = proc_state.borrow().clone()?;
            match message {
                WM_SIZE => {
                    let (width, height) = frame::client_size(hwnd);
                    _ = unsafe { MoveWindow(state.list.hwnd, 0, 0, width, height, true) };
                    Some(LRESULT(0))
                }
                WM_NOTIFY => {
                    let header = unsafe { &*(lparam.0 as *const NMHDR) };
                    if header.hwndFrom == state.list.hwnd && header.code == LVN_BEGINDRAG {
                        let info = unsafe { &*(lparam.0 as *const NMLISTVIEW) };
                        say!("LVN_BEGINDRAG iItem={}", info.iItem);
                        state.begin_drag(hwnd, info.iItem.max(0) as usize);
                        return Some(LRESULT(0));
                    }
                    state.list.on_notify(lparam)
                }
                WM_SETFOCUS => {
                    _ = unsafe { SetFocus(Some(state.list.hwnd)) };
                    Some(LRESULT(0))
                }
                WM_PAINT => {
                    if !state.ready.replace(true) {
                        say!("READY cold-start: {:.0} ms since process creation", msgloop::ms_since_process_creation());
                        unsafe { SetTimer(Some(hwnd), TIMER_TICK, TICK_MS, None) };
                    }
                    None
                }
                WM_TIMER if wparam.0 == TIMER_TICK => {
                    let now = Instant::now();
                    if let Some(last) = state.last_tick.replace(Some(now)) {
                        let gap = now - last;
                        if gap > state.worst_gap.get() {
                            state.worst_gap.set(gap);
                        }
                        if gap > Duration::from_millis(250) {
                            say!("TICK the UI thread was away for {} ms", gap.as_millis());
                        }
                    }
                    if state.dragging.get() {
                        state.ticks_in_drag_loop.set(state.ticks_in_drag_loop.get() + 1);
                    }
                    Some(LRESULT(0))
                }
                WM_APP_TRANSFER_DONE => {
                    // This message may be the first thing the UI thread does after a
                    // freeze, ahead of the timer: count the time since the last tick too.
                    if let Some(last) = state.last_tick.get() {
                        state.worst_gap.set(state.worst_gap.get().max(last.elapsed()));
                    }
                    let pending = state.transfers_pending.get().saturating_sub(1);
                    state.transfers_pending.set(pending);
                    say!("TRANSFER row {} done; {pending} pending; worst UI gap since the drag began: {} ms", wparam.0, state.worst_gap.get().as_millis());
                    if pending == 0 {
                        say!("TRANSFER ALL DONE: worst UI gap {} ms (tick period {TICK_MS} ms)", state.worst_gap.get().as_millis());
                    }
                    Some(LRESULT(0))
                }
                WM_DESTROY => {
                    unsafe { PostQuitMessage(0) };
                    Some(LRESULT(0))
                }
                _ => None,
            }
        }),
    );
    let hwnd = match hwnd {
        Ok(hwnd) => hwnd,
        Err(error) => {
            say!("FATAL could not create the frame: {error:?}");
            return 4;
        }
    };
    let list = match VirtualList::create(hwnd, 100, 1000, frame::dpi(hwnd)) {
        Ok(list) => list,
        Err(error) => {
            say!("FATAL list-view creation failed: {error:?}");
            return 6;
        }
    };
    *state.borrow_mut() = Some(Rc::new(SourceState {
        list: list.clone(),
        home,
        ready: Cell::new(false),
        last_tick: Cell::new(None),
        worst_gap: Cell::new(Duration::ZERO),
        ticks_in_drag_loop: Cell::new(0),
        dragging: Cell::new(false),
        transfers_pending: Cell::new(0),
    }));
    let (width, height) = frame::client_size(hwnd);
    _ = unsafe { MoveWindow(list.hwnd, 0, 0, width, height, true) };
    _ = unsafe { ShowWindow(hwnd, SW_SHOW) };
    let code = msgloop::run(None, |_| false);
    say!("EXIT {code}");
    _ = unsafe { DestroyWindow(hwnd) };
    code
}

// ---------------------------------------------------------------- target

/// A drop target that behaves like a simple application's: on `Drop` it reads
/// the descriptor, then every file's stream to the end, on its own UI thread.
#[implement(IDropTarget)]
#[derive(Debug)]
struct TestDropTarget;

fn offered_formats(data: &IDataObject) -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(formats) = unsafe { data.EnumFormatEtc(1) } {
        let mut format = [FORMATETC::default()];
        while unsafe { formats.Next(&mut format, None) } == S_OK {
            names.push(format_name(format[0].cfFormat));
        }
    }
    names
}

impl IDropTarget_Impl for TestDropTarget_Impl {
    fn DragEnter(&self, pdataobj: Ref<IDataObject>, _grfkeystate: MODIFIERKEYS_FLAGS, _pt: &POINTL, pdweffect: *mut DROPEFFECT) -> windows::core::Result<()> {
        let formats = pdataobj.as_ref().map(offered_formats).unwrap_or_default();
        say!("TARGET DragEnter: formats offered {formats:?}");
        unsafe { pdweffect.write(DROPEFFECT_COPY) };
        Ok(())
    }
    fn DragOver(&self, _grfkeystate: MODIFIERKEYS_FLAGS, _pt: &POINTL, pdweffect: *mut DROPEFFECT) -> windows::core::Result<()> {
        unsafe { pdweffect.write(DROPEFFECT_COPY) };
        Ok(())
    }
    fn DragLeave(&self) -> windows::core::Result<()> {
        say!("TARGET DragLeave");
        Ok(())
    }
    fn Drop(&self, pdataobj: Ref<IDataObject>, _grfkeystate: MODIFIERKEYS_FLAGS, _pt: &POINTL, pdweffect: *mut DROPEFFECT) -> windows::core::Result<()> {
        unsafe { pdweffect.write(DROPEFFECT_NONE) };
        let data = pdataobj.ok()?;
        say!("TARGET Drop");
        let format = |format: u16, lindex: i32, tymed| FORMATETC { cfFormat: format, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex, tymed };
        let mut descriptor = unsafe { data.GetData(&format(clipboard_format(w!("FileGroupDescriptorW")), -1, TYMED_HGLOBAL.0 as u32)) }?;
        let memory: HGLOBAL = unsafe { descriptor.u.hGlobal };
        let mut files = Vec::new();
        unsafe {
            let group = GlobalLock(memory).cast::<FILEGROUPDESCRIPTORW>();
            let first = (&raw const (*group).fgd).cast::<FILEDESCRIPTORW>();
            for index in 0..(*group).cItems as usize {
                let entry = first.add(index).read_unaligned();
                let (name, size) = (entry.cFileName, entry.nFileSizeLow);
                let length = name.iter().position(|unit| *unit == 0).unwrap_or(name.len());
                files.push((String::from_utf16_lossy(&name[..length]), size as usize));
            }
            _ = GlobalUnlock(memory);
            say!("TARGET descriptor: {} bytes, {files:?}", GlobalSize(memory));
            ReleaseStgMedium(&mut descriptor);
        }
        for (index, (name, declared)) in files.iter().enumerate() {
            let started = Instant::now();
            let mut medium = unsafe { data.GetData(&format(clipboard_format(w!("FileContents")), index as i32, TYMED_ISTREAM.0 as u32)) }?;
            let stream: IStream = unsafe { (*medium.u.pstm).clone() }.ok_or_else(|| windows::core::Error::from(E_POINTER))?;
            let (mut total, mut wrong, mut buffer) = (0usize, 0usize, vec![0u8; 256 * 1024]);
            loop {
                let mut read = 0u32;
                let result = unsafe { stream.Read(buffer.as_mut_ptr().cast(), buffer.len() as u32, Some(&mut read)) };
                wrong += buffer[..read as usize].iter().enumerate().filter(|(offset, byte)| **byte != content_byte(total + offset)).count();
                total += read as usize;
                if result.is_err() || read == 0 {
                    break;
                }
            }
            drop(stream);
            unsafe { ReleaseStgMedium(&mut medium) };
            say!("TARGET read {name}: {total} bytes of {declared} declared, {wrong} wrong, in {} ms", started.elapsed().as_millis());
        }
        say!("TARGET DROP COMPLETE: {} file(s)", files.len());
        unsafe { pdweffect.write(DROPEFFECT_COPY) };
        Ok(())
    }
}

fn run_target() -> i32 {
    let ready = Rc::new(Cell::new(false));
    let proc_ready = ready.clone();
    let hwnd = frame::create_frame(
        FrameOptions {
            title: "Diogenes spike W3 drop target",
            owner: None,
            style: WS_OVERLAPPEDWINDOW,
            ex_style: Default::default(),
            size: Some((400, 300)),
            position: Some((600, 40)),
            backdrop: FrameBackdrop::Opaque,
        },
        Rc::new(move |_hwnd, message, _wparam: WPARAM, _lparam: LPARAM| -> Option<LRESULT> {
            match message {
                WM_PAINT => {
                    if !proc_ready.replace(true) {
                        say!("READY target");
                    }
                    None
                }
                WM_DESTROY => {
                    unsafe { PostQuitMessage(0) };
                    Some(LRESULT(0))
                }
                _ => None,
            }
        }),
    );
    let Ok(hwnd) = hwnd else {
        say!("FATAL could not create the target frame");
        return 4;
    };
    let target: IDropTarget = TestDropTarget.into();
    let registered = unsafe { RegisterDragDrop(hwnd, &target) };
    say!("TARGET RegisterDragDrop -> {registered:?}");
    _ = unsafe { ShowWindow(hwnd, SW_SHOW) };
    let code = msgloop::run(None, |_| false);
    say!("EXIT {code}");
    code
}

pub fn run() -> i32 {
    crate::crash::install();
    UI_THREAD.store(unsafe { GetCurrentThreadId() }, Ordering::Relaxed);
    say!("w3-drag: main; UI thread id {}", unsafe { GetCurrentThreadId() });
    // OLE drag and drop needs an STA initialised through OleInitialize (decision 0005 D2 step 1).
    let ole = unsafe { OleInitialize(None) };
    say!("OleInitialize -> {ole:?}");
    if arg_flag("target") { run_target() } else { run_source() }
}
