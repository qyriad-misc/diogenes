//! `cargo xtask stage <target>`: builds a target and lays it out as installed, under
//! `target/stage/<target>/`, which is what runs (0009 D7, D8).
//!
//! What is built and installed is a table (`product.rs`); in what order, and whether this
//! host can, is [`resolve_build`]'s answer, and [`Staging::run_step`] executes it.

use std::cell::RefCell;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use diogenes_build_model::{
    BuildHostOs, BuildProvenance, BuildRoute, BuildRouteTaken, BuildStepDisposition, BuildStepId, BuildTargetDescription, BuildTargetName, resolve_build,
};
use diogenes_buildkit::BuildFileError;
use diogenes_buildkit::closure::{LinkedClosure, check_linked_closure, linked_closure, run_path_into};
use diogenes_buildkit::probe::probe_nix_devshell;
use diogenes_buildkit::staging::StagedTree;
use diogenes_buildkit::targets::{described_targets, provenance_in_devshell, read_target};

use crate::failure::{CommandFailure, CommandResult};

mod lock;
mod product;

use lock::StageLock;
use product::{ARCHIVER_PRODUCT, ProductBinary, ProductDataSource, from_app_to_worker};

#[derive(Debug, Clone, clap::Args)]
pub struct StageArgs {
    /// A file in targets/ without its ending, or `gnome` or `kde` for this host's own target
    #[arg(value_name = "TARGET")]
    target: String,

    /// The Cargo profile to build with
    #[arg(long, default_value = "dev")]
    profile: String,
}

impl StageArgs {
    /// As typed.
    pub fn target_name(&self) -> &str {
        &self.target
    }
}

pub fn run(args: StageArgs) -> CommandResult {
    let staged = stage(&args)?;
    println!();
    println!("Staged {}. To run it:", staged.target.name);
    println!("    XDG_DATA_DIRS=\"{}:$XDG_DATA_DIRS\" {}", staged.root.join("share").display(), staged.program().display());
    println!("To have it looked at: cargo xtask verify {}", args.target);
    Ok(())
}

/// A target that has been built and laid out.
#[derive(Debug)]
pub struct StagedProduct {
    pub target: BuildTargetDescription,
    /// `target/stage/<target>/`.
    pub root: PathBuf,
    /// Nobody lays out another in its place while this is there: `verify` starts the app from it again and again.
    _lock: StageLock,
}

impl StagedProduct {
    /// What a user runs (0009 D4.2).
    pub fn program(&self) -> PathBuf {
        self.root.join("bin/diogenes")
    }

    /// What its jobs run in, on the desktops, where the program looks for it.
    pub fn worker(&self) -> PathBuf {
        self.root.join("bin").join(from_app_to_worker(self.target.platform)).join("diogenes-job")
    }
}

/// Builds an example of `cargo_package` beside the staged product's own executables, for a run
/// that needs a program which is not shipped. After [`stage`], which finds out whether this host
/// can build at all.
pub fn build_example(staged: &StagedProduct, args: &StageArgs, cargo_package: &str, example: &str) -> Result<PathBuf, CommandFailure> {
    let could_not = |problem: String| CommandFailure::CouldNotRun {
        doing: format!("building the example {example} of {cargo_package}"),
        problem,
        remedy: format!("see it alone with: cargo build -p {cargo_package} --example {example}"),
    };
    let repository = repository_root();
    let mut cargo = Command::new(cargo());
    cargo
        .current_dir(repository)
        .args(["build", "--message-format", "json-render-diagnostics", "--locked", "--package", cargo_package, "--example", example, "--profile", &args.profile, "--target-dir"])
        .arg(repository.join("target/build").join(&staged.target.name.0))
        .stderr(Stdio::inherit());
    println!("cargo: the example {example} of {cargo_package}");
    let output = cargo.output().map_err(|error| could_not(format!("Cargo did not start: {error}")))?;
    if !output.status.success() {
        return Err(could_not(format!("Cargo ended with {}; what it says is above", output.status)));
    }
    String::from_utf8_lossy(&output.stdout).lines().filter_map(|line| executable_in(line, example)).next_back().ok_or_else(|| could_not("Cargo succeeded and names no executable of that name".to_owned()))
}

pub fn repository_root() -> &'static Path {
    // `xtask/` sits directly under the workspace root (0009 D4).
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask's manifest directory has a parent: the workspace root")
}

pub fn stage(args: &StageArgs) -> Result<StagedProduct, CommandFailure> {
    let repository = repository_root();
    let target = choose_target(repository, &args.target)?;
    let doing = || format!("staging {}", target.name);

    let resolution = resolve_build(this_host()?, &target, &[]);
    match resolution.route {
        BuildRoute::Native => {}
        BuildRoute::Delegated => {
            return Err(CommandFailure::CouldNotRun {
                doing: doing(),
                problem: format!("{} is built inside a Linux environment, and this host is {} (0009 D10)", target.name, std::env::consts::OS),
                remedy: format!(
                    "in a Linux container, virtual machine or WSL2 with Nix, from a clone of this repository:\n    \
                     nix develop --command cargo xtask stage {}",
                    target.name
                ),
            });
        }
        BuildRoute::Cross | BuildRoute::Unsupported { .. } | BuildRoute::NotYetResolved { .. } => {
            return Err(CommandFailure::CouldNotRun {
                doing: doing(),
                problem: format!("how this host builds {} is not worked out yet: {:?}", target.name, resolution.route),
                remedy: "see docs/roadmap.md, M9".to_owned(),
            });
        }
    }
    // Before anything compiles: Cargo would fail minutes later in a build script of GTK's
    // or Qt's, in words about pkg-config.
    probe_nix_devshell().map_err(|failure| CommandFailure::CouldNotRun {
        doing: doing(),
        problem: format!("what {} is compiled against is not here\n{}", target.name, indented(&failure.to_string())),
        remedy: format!("nix develop --command cargo xtask stage {}", args.target),
    })?;

    // Cargo is given no `--target` on this route, so what it builds is this compiler's own
    // triple. A description that says another would be believed by everything that reads it.
    let host_triple = rustc_host_triple(repository).map_err(|problem| CommandFailure::CouldNotRun {
        doing: doing(),
        problem: format!("the compiler does not say what it builds for: {problem}"),
        remedy: "install Rust with rustup (https://rustup.rs), or enter the Nix dev shell, which has it".to_owned(),
    })?;
    if host_triple != target.rust_triple {
        return Err(CommandFailure::CouldNotRun {
            doing: doing(),
            problem: format!("targets/{}.toml says `rust_triple = \"{}\"`, and this compiler builds for {host_triple}", target.name, target.rust_triple),
            remedy: "correct the file, or use a toolchain whose host is that triple: a cross build is not written yet (docs/roadmap.md, M9)".to_owned(),
        });
    }

    let staging = Staging { repository, target, args, built: RefCell::default() };
    let root = staging.stage_directory();
    // Before anything is built: the executables are in one place for each target, too.
    let lock = StageLock::take(&root).map_err(|error| could_not(format!("staging {}", staging.target.name), error))?;
    for (step, disposition) in &resolution.steps {
        match disposition {
            BuildStepDisposition::Runs => staging.run_step(*step)?,
            BuildStepDisposition::Skipped { loses, because } => println!("without {loses:?}: {because}"),
            BuildStepDisposition::Blocked { because, remedy } => {
                return Err(CommandFailure::CouldNotRun {
                    doing: format!("{step:?} for {}", staging.target.name),
                    problem: (*because).to_owned(),
                    remedy: (*remedy).to_owned(),
                });
            }
            BuildStepDisposition::NotYetResolved { roadmap_package } => println!("not done: {step:?}, which is roadmap package {roadmap_package}'s"),
        }
    }
    Ok(StagedProduct { target: staging.target, root, _lock: lock })
}

/// The target of that name; for a platform's name, this host's own target for it
/// (0009 D5.2). Says which it chose.
fn choose_target(repository: &Path, asked: &str) -> Result<BuildTargetDescription, CommandFailure> {
    let described = described_targets(repository).map_err(|error| could_not(format!("finding the target `{asked}`"), error))?;
    let known = described.iter().map(|name| name.0.as_str()).collect::<Vec<_>>().join(", ");

    let name = match asked {
        "gnome" | "kde" => {
            if let Err(failure) = probe_nix_devshell() {
                return Err(CommandFailure::CouldNotRun {
                    doing: format!("choosing this host's target for `{asked}`"),
                    problem: format!(
                        "outside the Nix dev shell that is a target made up from what this machine has installed (0009 D5.2),\n  \
                         which is not resolved yet (roadmap package M9.A); and this is not the dev shell:\n{}",
                        indented(&failure.to_string())
                    ),
                    remedy: format!("run the same command inside it: nix develop --command cargo xtask … {asked}"),
                });
            }
            let name = BuildTargetName(format!("{asked}-nix-{}", std::env::consts::ARCH));
            println!("target: {name}, which is `{asked}` inside the Nix dev shell");
            name
        }
        _ => BuildTargetName(asked.to_owned()),
    };

    if !described.contains(&name) {
        return Err(CommandFailure::CouldNotRun {
            doing: format!("finding the target `{name}`"),
            problem: format!("there is no targets/{name}.toml. There are: {known}"),
            remedy: "name one of those, or a platform (`gnome`, `kde`). The other targets of 0009 D5.1 are roadmap package M9.A's".to_owned(),
        });
    }
    let target = read_target(repository, &name).map_err(|error| could_not(format!("reading the target `{name}`"), error))?;

    // `resolve_build` knows a host by its system only, as ruled; this is the other half.
    if target.arch.to_string() != std::env::consts::ARCH {
        return Err(CommandFailure::CouldNotRun {
            doing: format!("staging {name}"),
            problem: format!("it is for {}, and this machine is {}", target.arch, std::env::consts::ARCH),
            remedy: "build it on a machine of its own kind (0009 D10 delegates it; a cross link is 0009 Deferred 4)".to_owned(),
        });
    }
    Ok(target)
}

fn this_host() -> Result<BuildHostOs, CommandFailure> {
    match std::env::consts::OS {
        "linux" => Ok(BuildHostOs::Linux),
        "macos" => Ok(BuildHostOs::Macos),
        "windows" => Ok(BuildHostOs::Windows),
        other => Err(CommandFailure::CouldNotRun {
            doing: "finding out what this host can build".to_owned(),
            problem: format!("it runs {other}, which is none of the build hosts of 0009 D10"),
            remedy: "build on Linux, macOS or Windows".to_owned(),
        }),
    }
}

/// One target being staged.
#[derive(Debug)]
struct Staging<'a> {
    repository: &'a Path,
    target: BuildTargetDescription,
    args: &'a StageArgs,
    /// Each executable, where Cargo said that it left it.
    built: RefCell<Vec<BuiltExecutable>>,
}

/// An executable that this run's own invocation of Cargo made, or found to be up to date.
#[derive(Debug)]
struct BuiltExecutable {
    cargo_package: &'static str,
    path: PathBuf,
}

impl Staging<'_> {
    fn run_step(&self, step: BuildStepId) -> CommandResult {
        match step {
            BuildStepId::CheckPlans => {
                println!("plans: checking that they are what the definition gives");
                crate::plan::check()
            }
            BuildStepId::CompileProductBinary => self.binaries().try_for_each(|binary| self.compile(binary)),
            BuildStepId::CheckLinkedClosure => self.binaries().try_for_each(|binary| self.check_closure(binary)),
            BuildStepId::CompileGSettingsSchemas => self.compile_settings_schemas(),
            BuildStepId::StageTree => self.lay_out(),
            // `verify` does it, which stages first.
            BuildStepId::VerifyByRunning => Ok(()),

            BuildStepId::FetchInputs
            | BuildStepId::CompileIntentsSwift
            | BuildStepId::ProcessIntentsMetadata
            | BuildStepId::CompileAssetCatalog
            | BuildStepId::AssembleAppBundle
            | BuildStepId::Codesign
            | BuildStepId::Notarise
            | BuildStepId::AssembleDiskImage
            | BuildStepId::StageWindowsAppRuntime
            | BuildStepId::PackIdentityPackage
            | BuildStepId::SignIdentityPackage
            | BuildStepId::CompileTranslations
            | BuildStepId::AssembleFlatpak => Err(CommandFailure::CouldNotRun {
                doing: format!("{step:?} for {}", self.target.name),
                problem: "the build model says it runs here, and nobody has written what it does".to_owned(),
                remedy: "write it in xtask/src/stage/, where its roadmap package says".to_owned(),
            }),
        }
    }

    /// The executables of this target that exist.
    fn binaries(&self) -> impl Iterator<Item = &'static ProductBinary> {
        let platform = self.target.platform;
        ARCHIVER_PRODUCT.binaries.iter().filter(move |binary| binary.platforms.contains(&platform) && binary.not_written_yet.is_none())
    }

    fn build_directory(&self) -> PathBuf {
        self.repository.join("target/build").join(&self.target.name.0)
    }

    fn stage_directory(&self) -> PathBuf {
        self.repository.join("target/stage").join(&self.target.name.0)
    }

    /// The executable that `compile` made. Not worked out from the names of the profile and the
    /// target: a `CARGO_BUILD_TARGET` or a `build.target` sends it to another directory, and
    /// then the one of an earlier build, still in the usual place, would be staged and verified.
    fn built(&self, binary: &ProductBinary) -> Result<PathBuf, CommandFailure> {
        let built = self.built.borrow();
        built.iter().find(|built| built.cargo_package == binary.cargo_package).map(|built| built.path.clone()).ok_or_else(|| CommandFailure::CouldNotRun {
            doing: format!("staging {}", self.target.name),
            problem: format!("{} has not been compiled by this run", binary.cargo_package),
            remedy: "CompileProductBinary has to come before this step in BUILD_STEPS (crates/diogenes-build-model/src/steps.rs)".to_owned(),
        })
    }

    fn compile(&self, binary: &ProductBinary) -> CommandResult {
        let doing = || format!("building {} for {}", binary.cargo_package, self.target.name);
        let provenance = self.write_provenance()?;

        // One package, always: Cargo unifies the features of all it is asked to build
        // together, which would put Qt's GUI units into the worker (0009 D7.2).
        let mut cargo = Command::new(cargo());
        cargo
            .current_dir(self.repository)
            .stdout(Stdio::piped())
            .args(["build", "--message-format", "json-render-diagnostics", "--locked", "--package", binary.cargo_package, "--profile", &self.args.profile, "--target-dir"])
            .arg(self.build_directory())
            .env("DIOGENES_BUILD_PROVENANCE", &provenance)
            .env("DIOGENES_FROM_APP_TO_WORKER", from_app_to_worker(self.target.platform));
        if !binary.cargo_features.is_empty() {
            cargo.args(["--features", &binary.cargo_features.join(",")]);
        }
        println!("cargo: {} into {}", binary.cargo_package, self.build_directory().display());

        let mut executable = None;
        let ended = cargo.spawn().and_then(|mut cargo| {
            for line in BufReader::new(cargo.stdout.take().expect("it was asked for")).lines() {
                executable = executable_in(&line?, binary.cargo_package).or(executable.take());
            }
            cargo.wait()
        });
        match ended {
            Ok(status) if status.success() => {
                let path = executable.ok_or_else(|| CommandFailure::CouldNotRun {
                    doing: doing(),
                    problem: format!("Cargo succeeded and names no executable called {}", binary.cargo_package),
                    remedy: "the package's [[bin]] target has the package's name (0009 D4.2); correct its manifest or ARCHIVER_PRODUCT in xtask/src/stage/product.rs".to_owned(),
                })?;
                self.built.borrow_mut().push(BuiltExecutable { cargo_package: binary.cargo_package, path });
                Ok(())
            }
            Ok(status) => Err(CommandFailure::CouldNotRun {
                doing: doing(),
                problem: format!("Cargo ended with {status}; what it says is above"),
                remedy: format!("mend that, or see it alone with: cargo build -p {} --target-dir {}", binary.cargo_package, self.build_directory().display()),
            }),
            Err(error) => Err(CommandFailure::CouldNotRun {
                doing: doing(),
                problem: format!("Cargo did not start: {error}"),
                remedy: "install Rust with rustup (https://rustup.rs), or enter the Nix dev shell, which has it".to_owned(),
            }),
        }
    }

    /// 0009 D7.5. Nothing embeds it yet: the build scripts that do are M9.D's.
    fn write_provenance(&self) -> Result<PathBuf, CommandFailure> {
        let could_not_write = |error| could_not(format!("writing down how {} is built", self.target.name), error);
        let mut inputs = Vec::new();
        for input in &self.target.inputs {
            inputs.push((input.id.clone(), provenance_in_devshell(self.repository, input).map_err(could_not_write)?));
        }
        let provenance = BuildProvenance {
            target: self.target.name.clone(),
            built_on: this_host()?,
            built_by: BuildRouteTaken::Native,
            rustc: rustc_version(self.repository),
            inputs,
            holes: Vec::new(),
        };

        let path = self.build_directory().join("provenance.json");
        let failed = |error: std::io::Error| could_not_write(BuildFileError { doing: "write", path: path.clone(), problem: error.to_string() });
        std::fs::create_dir_all(self.build_directory()).map_err(failed)?;
        let text = serde_json::to_string_pretty(&provenance).expect("provenance is strings and enums") + "\n";
        // Untouched when it says the same, so that no build script runs again for it.
        if std::fs::read_to_string(&path).ok().as_ref() != Some(&text) {
            std::fs::write(&path, text).map_err(failed)?;
        }
        Ok(path)
    }

    fn check_closure(&self, binary: &ProductBinary) -> CommandResult {
        let built = self.built(binary)?;
        let closure = linked_closure(&built).map_err(|error| could_not(format!("reading what {} loads", binary.cargo_package), error))?;
        let mut violations = check_linked_closure(&closure, &binary.may_load, binary.cargo_package);
        violations.extend(run_path_into(&closure, self.repository));
        if violations.is_empty() {
            println!("closure: {}", describe_closure(binary, &closure));
            return Ok(());
        }
        Err(CommandFailure::CheckFailed {
            check: "the linked closure (0009 D7.4)",
            findings: format!(
                "{}\n{}\nIt was not staged.",
                built.display(),
                violations.iter().map(|violation| format!("- {}", violation.0)).collect::<Vec<_>>().join("\n")
            ),
        })
    }

    fn compiled_schemas(&self) -> PathBuf {
        self.build_directory().join("schemas/gschemas.compiled")
    }

    /// Of every schema among this platform's plan artifacts.
    fn compile_settings_schemas(&self) -> CommandResult {
        let compiled = self.compiled_schemas();
        let into = compiled.parent().expect("it is in a directory");
        let failed = |problem: String, remedy: &str| CommandFailure::CouldNotRun {
            doing: format!("compiling the settings schema for {}", self.target.name),
            problem,
            remedy: remedy.to_owned(),
        };
        std::fs::create_dir_all(into).map_err(|error| failed(format!("{} could not be made: {error}", into.display()), "see that the directory is yours to write"))?;
        // Strict: else it leaves out a schema with a mistake in it, and succeeds.
        let mut compiler = Command::new("glib-compile-schemas");
        compiler.arg("--strict").arg("--targetdir").arg(into).arg(self.repository.join("plans/gnome"));
        let output = compiler.output().map_err(|error| failed(format!("`glib-compile-schemas` did not start: {error}"), "enter the Nix dev shell, which has it"))?;
        if !output.status.success() {
            let said = String::from_utf8_lossy(&output.stderr).into_owned();
            return Err(failed(format!("`glib-compile-schemas` ended with {}:\n{}", output.status, indented(&said)), "mend `emit_gnome_gsettings_schema` in crates/diogenes-idiom-gnome, and run `cargo xtask plan --write`"));
        }
        println!("schemas: {}", compiled.display());
        Ok(())
    }

    fn lay_out(&self) -> CommandResult {
        let root = self.stage_directory();
        let failed = |error: BuildFileError| could_not(format!("staging {}", self.target.name), error);
        let platform = self.target.platform;
        let tree = StagedTree::begin(&root).map_err(failed)?;
        println!("stage: {}", root.display());

        for binary in ARCHIVER_PRODUCT.binaries.iter().filter(|binary| binary.platforms.contains(&platform)) {
            let path = binary.installed_as.under_prefix(platform);
            if let Some(roadmap_package) = binary.not_written_yet {
                println!("    not there  {}: {} is a stub until roadmap package {roadmap_package}", path.display(), binary.cargo_package);
                continue;
            }
            tree.install(&self.built(binary)?, &path).map_err(failed)?;
            println!("    installed  {}", path.display());
        }
        for file in ARCHIVER_PRODUCT.data_files.iter().filter(|file| file.platforms.contains(&platform)) {
            let directory = file.installed_in.directory();
            match file.source {
                ProductDataSource::PlanArtifact(artifact) => {
                    let name = Path::new(artifact).file_name().expect("the table names files");
                    let path = directory.join(name);
                    tree.install(&self.repository.join("plans").join(artifact), &path).map_err(failed)?;
                    println!("    installed  {}", path.display());
                }
                ProductDataSource::CompiledGSettingsSchemas => {
                    let compiled = self.compiled_schemas();
                    let path = directory.join(compiled.file_name().expect("it is a file"));
                    tree.install(&compiled, &path).map_err(failed)?;
                    println!("    installed  {}", path.display());
                }
                ProductDataSource::AppIcon(picture, style) => {
                    let path = directory.join(style.file_name());
                    tree.install(&self.repository.join("assets/icons").join(picture), &path).map_err(failed)?;
                    println!("    installed  {}", path.display());
                }
                ProductDataSource::NotMadeYet { what, roadmap_package } => {
                    println!("    not there  {}/: {what} is not made yet (roadmap package: {roadmap_package})", directory.display());
                }
            }
        }
        Ok(())
    }
}

/// What a reader wants to know of a closure that broke no rule.
fn describe_closure(binary: &ProductBinary, closure: &LinkedClosure) -> String {
    let in_the_store = if closure.program.interpreter.as_ref().is_some_and(|loader| loader.starts_with("/nix/store/")) {
        "; its loader is in the Nix store, so it runs only where that is"
    } else {
        ""
    };
    format!(
        "{} is linked with {} libraries and loads {} in all; none that it may not{in_the_store}",
        binary.cargo_package,
        closure.program.needed.len(),
        closure.libraries.len()
    )
}

/// The path of the executable called `name`, if this line of Cargo's JSON is about it.
fn executable_in(line: &str, name: &str) -> Option<PathBuf> {
    #[derive(Debug, serde::Deserialize)]
    struct CargoMessage {
        target: Option<CargoMessageTarget>,
        executable: Option<PathBuf>,
    }
    #[derive(Debug, serde::Deserialize)]
    struct CargoMessageTarget {
        name: String,
    }
    let message: CargoMessage = serde_json::from_str(line).ok()?;
    message.executable.filter(|_| message.target.is_some_and(|target| target.name == name))
}

/// Cargo sets `CARGO` for what it runs, so that the same Cargo builds.
fn cargo() -> std::ffi::OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into())
}

/// What the pinned compiler builds for when it is not told.
fn rustc_host_triple(repository: &Path) -> Result<String, String> {
    let output = Command::new("rustc").arg("-vV").current_dir(repository).output().map_err(|error| format!("`rustc -vV` did not start: {error}"))?;
    let said = String::from_utf8_lossy(&output.stdout);
    said.lines().find_map(|line| line.strip_prefix("host: ")).map(str::to_owned).ok_or_else(|| format!("`rustc -vV` ended with {} and names no host", output.status))
}

fn rustc_version(repository: &Path) -> String {
    match Command::new("rustc").arg("--version").current_dir(repository).output() {
        Ok(output) if output.status.success() => String::from_utf8_lossy(&output.stdout).trim().to_owned(),
        Ok(output) => format!("unknown: `rustc --version` ended with {}", output.status),
        Err(error) => format!("unknown: `rustc --version` did not start: {error}"),
    }
}

pub fn could_not(doing: String, error: BuildFileError) -> CommandFailure {
    CommandFailure::CouldNotRun {
        doing,
        problem: error.to_string(),
        remedy: "see that the file or directory is there and yours to read and write; `df` tells whether the disk is full".to_owned(),
    }
}

pub fn indented(text: &str) -> String {
    text.lines().map(|line| format!("    {line}")).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_executable_is_the_one_cargo_names() {
        let line = |name: &str, executable: &str| format!(r#"{{"reason":"compiler-artifact","target":{{"kind":["bin"],"name":"{name}"}},"executable":{executable}}}"#);
        let found = executable_in(&line("archiver-kde", r#""/t/x86_64-unknown-linux-gnu/debug/archiver-kde""#), "archiver-kde");
        assert_eq!(found.as_deref(), Some(Path::new("/t/x86_64-unknown-linux-gnu/debug/archiver-kde")));
        assert_eq!(executable_in(&line("build-script-build", r#""/t/debug/build/x""#), "archiver-kde"), None);
        assert_eq!(executable_in(&line("archiver-kde", "null"), "archiver-kde"), None);
        assert_eq!(executable_in(r#"{"reason":"build-finished","success":true}"#, "archiver-kde"), None);
    }
}
