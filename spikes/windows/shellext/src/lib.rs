//! Spike W5's shell command: the smallest `IExplorerCommand` that can show
//! whether an identity package puts a verb in the Windows 11 context menu.
//!
//! Decision 0005 D8 calls this `diogenes-shell.dll`: "IExplorerCommand; no UI
//! toolkit, no runtime". It is loaded into a COM surrogate by the package's
//! `com:SurrogateServer` registration, not into Explorer itself.
//!
//! When invoked it appends the selected paths to
//! `%TEMP%\diogenes-spike-verb.log`, which is how the driver knows it ran.
#![cfg(windows)]
#![allow(non_snake_case)]

use std::ffi::c_void;
use std::io::Write;

use windows::Win32::Foundation::{CLASS_E_CLASSNOTAVAILABLE, CLASS_E_NOAGGREGATION, E_NOTIMPL, E_POINTER, S_FALSE};
use windows::Win32::System::Com::{CoTaskMemFree, IBindCtx, IClassFactory, IClassFactory_Impl};
use windows::Win32::UI::Shell::{ECF_DEFAULT, ECS_ENABLED, IEnumExplorerCommand, IExplorerCommand, IExplorerCommand_Impl, IShellItemArray, SHStrDupW, SIGDN_FILESYSPATH};
use windows::core::{BOOL, GUID, HRESULT, IUnknown, Interface, PWSTR, Ref, implement, w};

/// Must match `Clsid` and `com:Class/@Id` in `identity/AppxManifest.xml`.
pub const CLSID_SPIKE_VERB: GUID = GUID::from_u128(0x7c4e7f3a_5b1d_4e0a_9c6b_d106e7e50001);

fn note(text: &str) {
    let path = std::env::temp_dir().join("diogenes-spike-verb.log");
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        _ = writeln!(file, "{text}");
    }
}

#[implement(IExplorerCommand)]
#[derive(Debug)]
struct SpikeVerb;

impl IExplorerCommand_Impl for SpikeVerb_Impl {
    fn GetTitle(&self, _items: Ref<IShellItemArray>) -> windows::core::Result<PWSTR> {
        unsafe { SHStrDupW(w!("Diogenes spike verb")) }
    }
    fn GetIcon(&self, _items: Ref<IShellItemArray>) -> windows::core::Result<PWSTR> {
        Err(E_NOTIMPL.into())
    }
    fn GetToolTip(&self, _items: Ref<IShellItemArray>) -> windows::core::Result<PWSTR> {
        Err(E_NOTIMPL.into())
    }
    fn GetCanonicalName(&self) -> windows::core::Result<GUID> {
        Ok(GUID::zeroed())
    }
    fn GetState(&self, _items: Ref<IShellItemArray>, _ok_to_be_slow: BOOL) -> windows::core::Result<u32> {
        note("GetState");
        Ok(ECS_ENABLED.0 as u32)
    }
    fn Invoke(&self, items: Ref<IShellItemArray>, _bind: Ref<IBindCtx>) -> windows::core::Result<()> {
        let mut paths = Vec::new();
        if let Some(items) = items.as_ref() {
            for index in 0..unsafe { items.GetCount() }.unwrap_or(0) {
                if let Ok(name) = unsafe { items.GetItemAt(index) }.and_then(|item| unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }) {
                    paths.push(unsafe { name.to_string() }.unwrap_or_default());
                    unsafe { CoTaskMemFree(Some(name.0.cast())) };
                }
            }
        }
        note(&format!("Invoke {paths:?}"));
        Ok(())
    }
    fn GetFlags(&self) -> windows::core::Result<u32> {
        Ok(ECF_DEFAULT.0 as u32)
    }
    fn EnumSubCommands(&self) -> windows::core::Result<IEnumExplorerCommand> {
        Err(E_NOTIMPL.into())
    }
}

#[implement(IClassFactory)]
#[derive(Debug)]
struct SpikeVerbFactory;

impl IClassFactory_Impl for SpikeVerbFactory_Impl {
    fn CreateInstance(&self, outer: Ref<IUnknown>, iid: *const GUID, object: *mut *mut c_void) -> windows::core::Result<()> {
        if object.is_null() {
            return Err(E_POINTER.into());
        }
        unsafe { object.write(std::ptr::null_mut()) };
        if outer.is_some() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        note("CreateInstance");
        let verb: IExplorerCommand = SpikeVerb.into();
        unsafe { verb.query(iid, object) }.ok()
    }
    fn LockServer(&self, _lock: BOOL) -> windows::core::Result<()> {
        Ok(())
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllGetClassObject(clsid: *const GUID, iid: *const GUID, object: *mut *mut c_void) -> HRESULT {
    if object.is_null() || clsid.is_null() || iid.is_null() {
        return E_POINTER;
    }
    unsafe { object.write(std::ptr::null_mut()) };
    if unsafe { *clsid } != CLSID_SPIKE_VERB {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    note("DllGetClassObject");
    let factory: IClassFactory = SpikeVerbFactory.into();
    unsafe { factory.query(iid, object) }
}

#[unsafe(no_mangle)]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    // Never: tracking object counts is not what this spike is about.
    S_FALSE
}
