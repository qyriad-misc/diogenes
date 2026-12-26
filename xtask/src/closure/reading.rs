//! What an executable asks its loader for, by the format it is in.

use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};

use diogenes_buildkit::BuildFileError;
use diogenes_buildkit::closure::{ElfLinkage, LinkedClosure, LoadedLibrary, read_elf_linkage};
use object::read::macho::MachOFile64;
use object::read::pe::PeFile64;
use object::{Endianness, FileKind, LittleEndian};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ExecutableFormat {
    Elf,
    Pe,
    MachO,
}

/// Everything that `program` loads at start, as far as the module's head says. A DLL's name
/// is in lower case, since Windows does not tell the two apart, and a library's or framework's
/// on macOS is that of its file.
pub(super) fn linked_closure(program: &Path) -> Result<(ExecutableFormat, LinkedClosure), BuildFileError> {
    let bytes = read(program)?;
    let format = match FileKind::parse(&*bytes) {
        Ok(FileKind::Elf64) => ExecutableFormat::Elf,
        Ok(FileKind::Pe64) => ExecutableFormat::Pe,
        Ok(FileKind::MachO64) => ExecutableFormat::MachO,
        Ok(other) => return Err(failed("make sense of", program, format!("{other:?} is no format of a program that is built here"))),
        Err(error) => return Err(failed("read the headers of", program, error)),
    };

    let own = linkage(format, program)?;
    let loader_is_in = own.interpreter.iter().filter_map(|loader| Path::new(loader).parent().map(Path::to_owned)).collect::<Vec<_>>();
    let mut libraries: BTreeMap<String, LoadedLibrary> = BTreeMap::new();
    let mut to_follow = VecDeque::from([(file_name(program), program.to_owned(), own.clone())]);
    while let Some((asker, asker_is_at, linkage_of_asker)) = to_follow.pop_front() {
        for name in &linkage_of_asker.needed {
            if libraries.contains_key(name) {
                continue;
            }
            let found = match format {
                ExecutableFormat::Elf => on_linux(name, &asker_is_at, &linkage_of_asker, &loader_is_in),
                ExecutableFormat::Pe => beside(name, program),
                ExecutableFormat::MachO => None,
            };
            if let Some(path) = &found {
                to_follow.push_back((name.clone(), path.clone(), linkage(format, path)?));
            }
            // On the other two it is the system's own then, which is known by its name.
            let found_at = found.or_else(|| (format != ExecutableFormat::Elf).then(|| PathBuf::from(name)));
            libraries.insert(name.clone(), LoadedLibrary { found_at, needed_by: asker.clone() });
        }
    }
    Ok((format, LinkedClosure { program: own, libraries }))
}

/// What one file asks for. Only an ELF file says more than names.
fn linkage(format: ExecutableFormat, file: &Path) -> Result<ElfLinkage, BuildFileError> {
    let named = |names: fn(&[u8]) -> object::read::Result<Vec<String>>| {
        let needed = names(&read(file)?).map_err(|error| failed("read the headers of", file, error))?;
        Ok(ElfLinkage { interpreter: None, needed, run_path: Vec::new() })
    };
    match format {
        ExecutableFormat::Elf => read_elf_linkage(file),
        ExecutableFormat::Pe => named(imports),
        ExecutableFormat::MachO => named(load_commands),
    }
}

/// Where glibc's loader would find it: in the asker's `RUNPATH`, beside the loader, which is where
/// Nix has the C library, or in the system's directories, those of Debian and its kin among them.
/// `diogenes_buildkit::closure::linked_closure`, which `stage` uses, knows all but those, since
/// it runs in the Nix shell.
fn on_linux(name: &str, asker: &Path, linkage: &ElfLinkage, loader_is_in: &[PathBuf]) -> Option<PathBuf> {
    let origin = asker.parent().unwrap_or(Path::new("/")).to_string_lossy();
    let run_path = linkage.run_path.iter().map(|at| PathBuf::from(at.replace("${ORIGIN}", &origin).replace("$ORIGIN", &origin)));
    let system = ["/lib/x86_64-linux-gnu", "/usr/lib/x86_64-linux-gnu", "/lib/aarch64-linux-gnu", "/usr/lib/aarch64-linux-gnu", "/lib64", "/usr/lib64", "/lib", "/usr/lib"];
    run_path.chain(loader_is_in.iter().cloned()).chain(system.map(PathBuf::from)).map(|directory| directory.join(name)).find(|candidate| candidate.is_file())
}

/// In the program's directory, where Windows looks first. The name in it may be written in
/// other letters.
fn beside(name: &str, program: &Path) -> Option<PathBuf> {
    let directory = program.parent().filter(|directory| !directory.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let entries = std::fs::read_dir(directory).into_iter().flatten().flatten();
    entries.map(|entry| entry.path()).find(|path| file_name(path).to_lowercase() == name)
}

fn read(path: &Path) -> Result<Vec<u8>, BuildFileError> {
    std::fs::read(path).map_err(|error| failed("read", path, error))
}

fn failed(doing: &'static str, path: &Path, problem: impl ToString) -> BuildFileError {
    BuildFileError { doing, path: path.to_owned(), problem: problem.to_string() }
}

fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()
}

/// What a PE file imports, at start or on first use.
fn imports(bytes: &[u8]) -> object::read::Result<Vec<String>> {
    let file = PeFile64::parse(bytes)?;
    let mut found = Vec::new();
    if let Some(table) = file.import_table()? {
        let mut descriptors = table.descriptors()?;
        while let Some(descriptor) = descriptors.next()? {
            found.push(table.name(descriptor.name.get(LittleEndian))?);
        }
    }
    if let Some(table) = file.delay_load_import_table()? {
        let mut descriptors = table.descriptors()?;
        while let Some(descriptor) = descriptors.next()? {
            found.push(table.name(descriptor.dll_name_rva.get(LittleEndian))?);
        }
    }
    Ok(found.into_iter().map(|name| String::from_utf8_lossy(name).to_lowercase()).collect())
}

fn load_commands(bytes: &[u8]) -> object::read::Result<Vec<String>> {
    let file = MachOFile64::<Endianness>::parse(bytes)?;
    let mut found = Vec::new();
    let mut commands = file.macho_load_commands()?;
    while let Some(command) = commands.next()? {
        if let Some(library) = command.dylib()? {
            let name = command.string(file.endian(), library.dylib.name)?;
            found.push(file_name(Path::new(&*String::from_utf8_lossy(name))));
        }
    }
    Ok(found)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    fn numbers(numbers: &[u32]) -> Vec<u8> {
        numbers.iter().flat_map(|number| number.to_le_bytes()).collect()
    }

    /// A PE file with one section, in which there is nothing but the two tables.
    ///
    /// <https://learn.microsoft.com/windows/win32/debug/pe-format>
    pub(crate) fn pe(imported: &[&str], imported_later: &[&str]) -> Vec<u8> {
        const SECTION: u32 = 0x1000;
        const IN_FILE: u32 = 0x400;
        // Each with one of zeroes at its end, and the names behind them.
        let tables = [20 * (imported.len() + 1), 32 * (imported_later.len() + 1)];
        let mut names = Vec::new();
        let mut name = |text: &str| {
            let at = SECTION as usize + tables[0] + tables[1] + names.len();
            names.extend(text.bytes().chain([0]));
            at as u32
        };
        let mut section: Vec<u8> = imported.iter().flat_map(|text| numbers(&[1, 0, 0, name(text), 1])).collect();
        section.resize(tables[0], 0);
        section.extend(imported_later.iter().flat_map(|text| numbers(&[1, name(text), 0, 0, 0, 0, 0, 0])));
        section.resize(tables[0] + tables[1], 0);
        section.extend(names);
        section.resize(0x400, 0);

        let mut file = b"MZ".to_vec();
        file.resize(0x3c, 0);
        file.extend(numbers(&[0x40]));
        file.extend(b"PE\0\0");
        // x86_64, one section, and an optional header of 112 bytes and 16 directories.
        file.extend([0x8664u16, 1, 0, 0, 0, 0, 0, 0, 240, 0x22].map(u16::to_le_bytes).concat());
        let mut optional = 0x20bu16.to_le_bytes().to_vec();
        optional.resize(32, 0);
        optional.extend(numbers(&[SECTION, 0x200]));
        optional.resize(56, 0);
        optional.extend(numbers(&[2 * SECTION, IN_FILE]));
        optional.resize(108, 0);
        optional.extend(numbers(&[16]));
        let mut directories = [[0; 2]; 16];
        directories[1] = [SECTION, tables[0] as u32];
        directories[13] = [SECTION + tables[0] as u32, tables[1] as u32];
        optional.extend(numbers(directories.as_flattened()));
        file.extend(optional);
        file.extend(b".rdata\0\0");
        file.extend(numbers(&[0x400, SECTION, 0x400, IN_FILE, 0, 0, 0, 0x4000_0040]));
        file.resize(IN_FILE as usize, 0);
        file.extend(section);
        file
    }

    /// A Mach-O program for arm64 with nothing but its load commands (`mach-o/loader.h`).
    pub(crate) fn macho(libraries: &[&str]) -> Vec<u8> {
        const LC_LOAD_DYLIB: u32 = 0xc;
        let commands: Vec<Vec<u8>> = libraries
            .iter()
            .map(|library| {
                let length = (24 + library.len() + 1).next_multiple_of(8);
                let mut command = numbers(&[LC_LOAD_DYLIB, length as u32, 24, 0, 0, 0]);
                command.extend(library.bytes());
                command.resize(length, 0);
                command
            })
            .collect();
        let commands = (commands.len() as u32, commands.concat());
        [numbers(&[0xfeed_facf, 0x0100_000c, 0, 2, commands.0, commands.1.len() as u32, 0, 0]), commands.1].concat()
    }

    /// One that comes through a library of the app's own.
    #[test]
    fn a_dll_beside_the_program_is_followed() {
        let folder = std::env::temp_dir().join(format!("diogenes-beside-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("worker.exe"), pe(&["KERNEL32.dll", "Archive.dll"], &[])).unwrap();
        std::fs::write(folder.join("archive.dll"), pe(&["USER32.dll"], &[])).unwrap();
        let (format, closure) = linked_closure(&folder.join("worker.exe")).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(format, ExecutableFormat::Pe);
        assert_eq!(closure.program.needed, ["kernel32.dll", "archive.dll"]);
        assert_eq!(closure.way_to("user32.dll"), ["worker.exe", "archive.dll", "user32.dll"]);
    }
}
