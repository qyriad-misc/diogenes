//! Fetches the pinned Windows App SDK from NuGet and turns it into the three
//! things a self-contained WinUI program written in Rust needs:
//!
//! 1. `.winmd` metadata, the input to `gen-bindings`;
//! 2. the reg-free WinRT section of the exe manifest (`activatableClass`
//!    entries), derived from each component's `package.appxfragment`;
//! 3. the Windows App Runtime files to place beside the exe.
//!
//! It runs on any host: the only external program is `curl`, which Windows 10+
//! ships as `curl.exe` and which honours the proxy environment on Linux. This
//! is the prototype of decision 0005's `xtask stage-winappsdk`.
//!
//! ```text
//! stage-winappsdk [--cache DIR] [--arch x64|arm64] [--manifest-fragment FILE] [--runtime-out DIR]
//! ```
//!
//! Without `--runtime-out` the 172 MB runtime package is not downloaded, which
//! is all that generating bindings and the manifest needs.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io::{self, Cursor, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use sha2::{Digest, Sha256};

const WINDOWS_APP_SDK_VERSION: &str = "2.6.4";

/// The files of `Microsoft.WindowsAppRuntime.2.msix` that a WinUI program needs
/// beside its exe. Taken from windows-rs (`reactor-setup/assets/runtime.txt`,
/// commit 2fbd74a8); names are matched case-insensitively against the first
/// path component of each msix entry, so a line names a file or a directory.
const RUNTIME_FILES: &str = include_str!("../../../manifest/runtime-files.txt");

/// One NuGet package of the SDK, pinned by content hash.
#[derive(Debug, Clone, Copy)]
struct SdkPackage {
    /// Lower-case NuGet id.
    id: &'static str,
    sha256: &'static str,
    role: SdkPackageRole,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SdkPackageRole {
    /// Carries `.winmd` metadata and a `package.appxfragment`.
    Component,
    /// Carries the framework msix for each architecture.
    Runtime,
}

const PACKAGES: &[SdkPackage] = &[
    SdkPackage {
        id: "microsoft.windowsappsdk.foundation",
        sha256: "d23b968700025000f93d38107708a9771b18dbe0fae57e9843c310556cf84091",
        role: SdkPackageRole::Component,
    },
    SdkPackage {
        id: "microsoft.windowsappsdk.interactiveexperiences",
        sha256: "9435ff933e11f0f899e9af288e46bc3248c034a7e9a5d2d8e0013eb3aad27933",
        role: SdkPackageRole::Component,
    },
    SdkPackage {
        id: "microsoft.windowsappsdk.winui",
        sha256: "7a5e7f87bedaf8e3e418159fc53e01208755e0ac0b06063b24f52799b7fb3adc",
        role: SdkPackageRole::Component,
    },
    SdkPackage {
        id: "microsoft.windowsappsdk.runtime",
        sha256: "3e6d1230df782973d09174cf874c947ee5fbbbe77198c52750771f71a085aa0c",
        role: SdkPackageRole::Runtime,
    },
];

#[derive(Debug)]
struct Options {
    cache: PathBuf,
    arch: String,
    manifest_fragment: Option<PathBuf>,
    runtime_out: Option<PathBuf>,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("stage-winappsdk: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let options = parse_options()?;
    let nupkg_dir = options.cache.join("nupkg");
    let winmd_dir = options.cache.join("winmd");
    create_dir(&nupkg_dir)?;
    create_dir(&winmd_dir)?;

    let mut fragments = Vec::new();
    for package in PACKAGES {
        if package.role == SdkPackageRole::Runtime && options.runtime_out.is_none() {
            continue;
        }
        let nupkg = fetch_package(package, &nupkg_dir)?;
        let mut archive = open_zip(&nupkg)?;
        match package.role {
            SdkPackageRole::Component => {
                let extracted = extract_metadata(&mut archive, &winmd_dir)?;
                println!("{}: {extracted} winmd files -> {}", package.id, winmd_dir.display());
                fragments.push((package.id, read_entry_text(&mut archive, "runtimes-framework/package.appxfragment")?));
            }
            SdkPackageRole::Runtime => {
                let out = options.runtime_out.as_deref().expect("checked above");
                let staged = stage_runtime(&mut archive, &options.arch, out)?;
                println!(
                    "{}: {} files, {:.1} MiB -> {}",
                    package.id,
                    staged.files,
                    staged.bytes as f64 / (1024.0 * 1024.0),
                    out.display()
                );
            }
        }
    }

    if let Some(path) = &options.manifest_fragment {
        let servers = activation_servers(&fragments)?;
        let classes: usize = servers.values().map(Vec::len).sum();
        write_file(path, manifest_fragment(&servers).as_bytes())?;
        println!("{} activatable classes in {} DLLs -> {}", classes, servers.len(), path.display());
    }
    Ok(())
}

fn parse_options() -> Result<Options, String> {
    let mut options = Options {
        cache: PathBuf::from(".winappsdk"),
        arch: "x64".to_owned(),
        manifest_fragment: None,
        runtime_out: None,
    };
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--cache" => options.cache = value()?.into(),
            "--arch" => options.arch = value()?,
            "--manifest-fragment" => options.manifest_fragment = Some(value()?.into()),
            "--runtime-out" => options.runtime_out = Some(value()?.into()),
            other => return Err(format!("unknown argument {other:?}; see the comment at the top of stage-winappsdk.rs")),
        }
    }
    Ok(options)
}

/// Downloads `package` into `dir` unless a file with the pinned hash is already there.
fn fetch_package(package: &SdkPackage, dir: &Path) -> Result<PathBuf, String> {
    let file_name = format!("{}.{WINDOWS_APP_SDK_VERSION}.nupkg", package.id);
    let path = dir.join(&file_name);
    if path.is_file() && sha256_of(&path)? == package.sha256 {
        return Ok(path);
    }
    // The flat-container route is NuGet's documented download URL:
    // https://learn.microsoft.com/nuget/api/package-base-address-resource
    let url = format!(
        "https://api.nuget.org/v3-flatcontainer/{id}/{WINDOWS_APP_SDK_VERSION}/{file_name}",
        id = package.id
    );
    println!("downloading {url}");
    let curl = if cfg!(windows) { "curl.exe" } else { "curl" };
    let status = Command::new(curl)
        .args(["--fail", "--silent", "--show-error", "--location", "--output"])
        .arg(&path)
        .arg(&url)
        .status()
        .map_err(|error| format!("could not run {curl} to download {url}: {error}"))?;
    if !status.success() {
        return Err(format!("{curl} failed ({status}) downloading {url}"));
    }
    let actual = sha256_of(&path)?;
    if actual != package.sha256 {
        return Err(format!(
            "{} has sha256 {actual}, expected {}. The pin in stage-winappsdk.rs and the package on \
             NuGet disagree; do not use this file.",
            path.display(),
            package.sha256
        ));
    }
    Ok(path)
}

fn sha256_of(path: &Path) -> Result<String, String> {
    let mut file = fs::File::open(path).map_err(|error| format!("open {}: {error}", path.display()))?;
    let mut hasher = Sha256::new();
    io::copy(&mut file, &mut hasher).map_err(|error| format!("read {}: {error}", path.display()))?;
    let mut hex = String::new();
    for byte in hasher.finalize() {
        write!(hex, "{byte:02x}").unwrap();
    }
    Ok(hex)
}

type Zip<R> = zip::ZipArchive<R>;

fn open_zip(path: &Path) -> Result<Zip<fs::File>, String> {
    let file = fs::File::open(path).map_err(|error| format!("open {}: {error}", path.display()))?;
    Zip::new(file).map_err(|error| format!("{} is not a readable zip: {error}", path.display()))
}

fn read_entry<R: Read + io::Seek>(archive: &mut Zip<R>, name: &str) -> Result<Vec<u8>, String> {
    let mut entry = archive.by_name(name).map_err(|error| format!("zip entry {name}: {error}"))?;
    let mut bytes = Vec::with_capacity(entry.size() as usize);
    entry.read_to_end(&mut bytes).map_err(|error| format!("read zip entry {name}: {error}"))?;
    Ok(bytes)
}

fn read_entry_text<R: Read + io::Seek>(archive: &mut Zip<R>, name: &str) -> Result<String, String> {
    let bytes = read_entry(archive, name)?;
    let text = String::from_utf8(bytes).map_err(|error| format!("zip entry {name} is not UTF-8: {error}"))?;
    Ok(text.trim_start_matches('\u{feff}').to_owned())
}

/// Copies every `metadata/**/*.winmd` into `out`, flat.
///
/// InteractiveExperiences ships its metadata once per minimum OS contract
/// (`metadata/10.0.17763.0`, `metadata/10.0.18362.0`); the later directory
/// sorts last and so wins, which is also the one windows-rs checked in.
fn extract_metadata<R: Read + io::Seek>(archive: &mut Zip<R>, out: &Path) -> Result<usize, String> {
    let mut names: Vec<String> = archive
        .file_names()
        .filter(|name| name.starts_with("metadata/") && name.ends_with(".winmd"))
        .map(str::to_owned)
        .collect();
    names.sort();
    for name in &names {
        let file_name = name.rsplit('/').next().expect("split yields at least one item");
        write_file(&out.join(file_name), &read_entry(archive, name)?)?;
    }
    Ok(names.len())
}

#[derive(Debug, Default)]
struct StagedRuntime {
    files: usize,
    bytes: u64,
}

fn stage_runtime<R: Read + io::Seek>(nupkg: &mut Zip<R>, arch: &str, out: &Path) -> Result<StagedRuntime, String> {
    let wanted: Vec<String> = RUNTIME_FILES.lines().map(|line| line.trim().to_ascii_lowercase()).filter(|line| !line.is_empty()).collect();
    let msix_name = format!("tools/MSIX/win10-{arch}/Microsoft.WindowsAppRuntime.2.msix");
    let msix_bytes = read_entry(nupkg, &msix_name)?;
    let mut msix = Zip::new(Cursor::new(msix_bytes)).map_err(|error| format!("{msix_name} is not a readable zip: {error}"))?;

    let mut staged = StagedRuntime::default();
    for index in 0..msix.len() {
        let mut entry = msix.by_index(index).map_err(|error| format!("{msix_name} entry {index}: {error}"))?;
        if entry.is_dir() {
            continue;
        }
        // MSIX percent-encodes entry names (OPC part names). None of the files
        // we take need decoding; refuse rather than guess if that changes.
        let name = entry.name().to_owned();
        let first = name.split('/').next().unwrap_or(&name).to_ascii_lowercase();
        if !wanted.contains(&first) {
            continue;
        }
        if name.contains('%') || name.split('/').any(|part| part == ".." || part.is_empty()) {
            return Err(format!("{msix_name}: entry name {name:?} needs handling this tool does not have"));
        }
        let mut bytes = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut bytes).map_err(|error| format!("read {msix_name}!{name}: {error}"))?;
        write_file(&out.join(&name), &bytes)?;
        staged.files += 1;
        staged.bytes += bytes.len() as u64;
    }
    for required in ["Microsoft.WindowsAppRuntime.dll", "Microsoft.ui.xaml.dll"] {
        if !out.join(required).is_file() {
            return Err(format!("{msix_name} did not yield {required}; the runtime file list no longer matches this SDK version"));
        }
    }
    Ok(staged)
}

/// DLL file name → activatable class ids and threading models, from the
/// `windows.activatableClass.inProcessServer` extensions of every fragment.
///
/// The fragments are small, regular XML written by Microsoft's build; this
/// reads them with string matching rather than an XML parser, and fails loudly
/// on anything it does not recognise instead of skipping it.
fn activation_servers(fragments: &[(&str, String)]) -> Result<BTreeMap<String, Vec<(String, String)>>, String> {
    let mut servers: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (package, fragment) in fragments {
        let mut rest = fragment.as_str();
        while let Some(start) = rest.find("<InProcessServer>") {
            let body_start = start + "<InProcessServer>".len();
            let end = rest[body_start..]
                .find("</InProcessServer>")
                .ok_or_else(|| format!("{package}: unterminated <InProcessServer>"))?;
            let body = &rest[body_start..body_start + end];
            rest = &rest[body_start + end..];

            let path = between(body, "<Path>", "</Path>").ok_or_else(|| format!("{package}: <InProcessServer> without <Path>"))?;
            let classes = servers.entry(path.trim().to_owned()).or_default();
            let mut class_rest = body;
            while let Some(at) = class_rest.find("<ActivatableClass ") {
                let element_end = class_rest[at..].find('>').ok_or_else(|| format!("{package}: unterminated <ActivatableClass>"))?;
                let element = &class_rest[at..at + element_end];
                class_rest = &class_rest[at + element_end..];
                let id = attribute(element, "ActivatableClassId").ok_or_else(|| format!("{package}: <ActivatableClass> without an id: {element}"))?;
                let threading = attribute(element, "ThreadingModel").ok_or_else(|| format!("{package}: {id} has no ThreadingModel"))?;
                classes.push((id.to_owned(), threading.to_owned()));
            }
        }
    }
    if servers.is_empty() {
        return Err("no activatable classes found in any package.appxfragment".to_owned());
    }
    Ok(servers)
}

fn between<'a>(text: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let start = text.find(open)? + open.len();
    let end = text[start..].find(close)?;
    Some(&text[start..start + end])
}

fn attribute<'a>(element: &'a str, name: &str) -> Option<&'a str> {
    between(element, &format!("{name}=\""), "\"")
}

/// The `<file>` elements that go inside the exe manifest's `<assembly>`.
///
/// This is the documented form of registration-free WinRT (Windows 10 1903+):
/// <https://blogs.windows.com/windowsdeveloper/2019/04/30/enhancing-non-packaged-desktop-apps-using-windows-runtime-components/>
fn manifest_fragment(servers: &BTreeMap<String, Vec<(String, String)>>) -> String {
    let mut xml = String::new();
    writeln!(xml, "<!-- Generated by spike-tools stage-winappsdk from the package.appxfragment files of").unwrap();
    writeln!(xml, "     Windows App SDK {WINDOWS_APP_SDK_VERSION} (Foundation, InteractiveExperiences, WinUI). Do not edit. -->").unwrap();
    for (dll, classes) in servers {
        writeln!(xml, "<file xmlns=\"urn:schemas-microsoft-com:asm.v3\" name=\"{dll}\">").unwrap();
        for (id, threading) in classes {
            writeln!(xml, "  <activatableClass xmlns=\"urn:schemas-microsoft-com:winrt.v1\" name=\"{id}\" threadingModel=\"{threading}\"/>").unwrap();
        }
        writeln!(xml, "</file>").unwrap();
    }
    xml
}

fn create_dir(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path).map_err(|error| format!("create directory {}: {error}", path.display()))
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        create_dir(parent)?;
    }
    fs::write(path, bytes).map_err(|error| format!("write {}: {error}", path.display()))
}
