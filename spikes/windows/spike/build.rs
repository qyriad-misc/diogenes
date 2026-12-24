//! Composes each spike binary's application manifest and links it in as an
//! `RT_MANIFEST` resource.
//!
//! The resource is written here as a `.res` file, byte by byte, and handed to
//! the linker as an input. That works identically with MSVC `link.exe` and with
//! llvm-mingw's `ld.lld`, and needs no `rc.exe`, `mt.exe` or `windres` on any
//! host. (`/MANIFEST:EMBED` through lld, which windows-reactor-setup uses for
//! gnullvm, needs `mt.exe` on PATH and so fails when cross-building from Linux:
//! verified 2026-12-24 with llvm-mingw 20261215.)

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// What distinguishes one spike's manifest from another's.
#[derive(Debug, Clone, Copy)]
struct ManifestVariant {
    bin: &'static str,
    /// Where the reg-free WinRT `<file>` entries say the runtime DLLs are.
    runtime: RuntimeFiles,
    /// Whether the `<msix>` element linking the exe to an identity package is present (decision 0005 D8.2).
    identity_link: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RuntimeFiles {
    BesideExe,
    Subdirectory,
}

const VARIANTS: &[ManifestVariant] = &[
    ManifestVariant { bin: "w0-hello", runtime: RuntimeFiles::BesideExe, identity_link: false },
    ManifestVariant { bin: "w0-hello-subdir", runtime: RuntimeFiles::Subdirectory, identity_link: false },
    ManifestVariant { bin: "w1-seam", runtime: RuntimeFiles::BesideExe, identity_link: false },
    ManifestVariant { bin: "w2-list", runtime: RuntimeFiles::BesideExe, identity_link: false },
    ManifestVariant { bin: "w3-drag", runtime: RuntimeFiles::BesideExe, identity_link: false },
    ManifestVariant { bin: "w4-prompt", runtime: RuntimeFiles::BesideExe, identity_link: false },
    ManifestVariant { bin: "w5-identity", runtime: RuntimeFiles::BesideExe, identity_link: true },
];

/// Must match `spikes/windows/identity/AppxManifest.xml`.
const IDENTITY_LINK: &str = r#"<msix xmlns="urn:schemas-microsoft-com:msix.v1" publisher="CN=Diogenes Spike" packageName="Diogenes.Spike" applicationId="DiogenesSpike"/>"#;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let activation_path = manifest_dir.join("../manifest/winappsdk-2.6.4-activation.xml");
    println!("cargo:rerun-if-changed={}", activation_path.display());
    let activation = fs::read_to_string(&activation_path)
        .unwrap_or_else(|error| panic!("read {}: {error}. Generate it with `cargo run -p spike-tools --bin stage-winappsdk -- --manifest-fragment manifest/winappsdk-2.6.4-activation.xml`", activation_path.display()));
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    for variant in VARIANTS {
        let manifest = compose_manifest(variant, &activation);
        // Kept beside the .res for inspection.
        fs::write(out_dir.join(format!("{}.manifest", variant.bin)), &manifest).unwrap();
        let res = out_dir.join(format!("{}.res", variant.bin));
        write_manifest_res(&res, manifest.as_bytes());
        println!("cargo:rustc-link-arg-bin={}={}", variant.bin, res.display());
    }
}

fn compose_manifest(variant: &ManifestVariant, activation: &str) -> String {
    let activation = match variant.runtime {
        RuntimeFiles::BesideExe => activation.to_owned(),
        RuntimeFiles::Subdirectory => activation.replace(" name=\"", " name=\"winappsdk\\").replace("<activatableClass xmlns=\"urn:schemas-microsoft-com:winrt.v1\" name=\"winappsdk\\", "<activatableClass xmlns=\"urn:schemas-microsoft-com:winrt.v1\" name=\""),
    };
    let identity = if variant.identity_link { IDENTITY_LINK } else { "" };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly manifestVersion="1.0" xmlns="urn:schemas-microsoft-com:asm.v1">
<assemblyIdentity type="win32" name="Diogenes.Spike.{bin}" version="0.0.0.1"/>
{identity}
<dependency><dependentAssembly>
  <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
</dependentAssembly></dependency>
<compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application>
  <supportedOS Id="{{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}}"/>
  <maxversiontested Id="10.0.26100.0"/>
</application></compatibility>
<application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings>
  <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
  <longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware>
  <activeCodePage xmlns="http://schemas.microsoft.com/SMI/2019/WindowsSettings">UTF-8</activeCodePage>
</windowsSettings></application>
{activation}</assembly>
"#,
        bin = variant.bin,
    )
}

/// A `.res` file holding one resource: type `RT_MANIFEST` (24), name
/// `CREATEPROCESS_MANIFEST_RESOURCE_ID` (1), language en-US.
///
/// Format: <https://learn.microsoft.com/windows/win32/menurc/resource-file-formats>.
/// Every entry is a RESOURCEHEADER followed by DWORD-aligned data, and the file
/// starts with an empty entry that marks it as 32-bit.
fn write_manifest_res(path: &Path, manifest: &[u8]) {
    fn entry(resource_type: u16, name: u16, data: &[u8]) -> Vec<u8> {
        let mut header = Vec::new();
        for value in [0xFFFF, resource_type, 0xFFFF, name] {
            header.extend_from_slice(&value.to_le_bytes());
        }
        header.extend_from_slice(&0u32.to_le_bytes()); // DataVersion
        header.extend_from_slice(&(if data.is_empty() { 0u16 } else { 0x0030 }).to_le_bytes()); // MemoryFlags: MOVEABLE | PURE
        header.extend_from_slice(&(if data.is_empty() { 0u16 } else { 0x0409 }).to_le_bytes()); // LanguageId
        header.extend_from_slice(&0u32.to_le_bytes()); // Version
        header.extend_from_slice(&0u32.to_le_bytes()); // Characteristics
        let mut out = Vec::new();
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(8 + header.len() as u32).to_le_bytes());
        out.extend_from_slice(&header);
        out.extend_from_slice(data);
        while out.len() % 4 != 0 {
            out.push(0);
        }
        out
    }
    let mut res = entry(0, 0, &[]);
    res.extend_from_slice(&entry(24, 1, manifest));
    fs::write(path, res).unwrap_or_else(|error| panic!("write {}: {error}", path.display()));
}
