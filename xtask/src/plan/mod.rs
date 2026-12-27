//! `cargo xtask plan --write | --check | --explain <platform> <wire-id> | --report`
//! (0001 D3.3–D3.5; 0002 D10).
//!
//! It resolves the one definition for the four platforms, on any host, and
//!
//! - writes or compares what is under `plans/` (`files.rs`, `source.rs`, `outline.rs`);
//! - says what is wrong with a plan whatever is checked in: what its resolver
//!   reported, a conformance property it lacks, a pure crate that is not (`purity.rs`);
//! - answers why one thing is where it is (`explain.rs`), and what the plans come to
//!   and rest on (`report.rs`).
//!
//! `platforms.rs` is where the four are told apart. What comes after works on a plan
//! read back from the expression that makes it (`tree.rs`), and only `surfaces.rs`
//! has to be told what a field of a plan means.

use archiver_definition::ARCHIVER;
use diogenes_plan::IdiomDiagnostic;
use diogenes_ui_model::DeclaredRef;

use crate::failure::{CommandFailure, CommandResult};
use crate::stage::repository_root;

mod declared;
mod explain;
mod fields_read;
mod files;
mod outline;
mod platforms;
mod purity;
mod report;
mod source;
mod surfaces;
mod tree;

use files::{FileState, planned_files, plans_directory, strangers};
use platforms::ResolvedPlatform;
pub use outline::in_a_word;
pub use surfaces::command_with_its_column;
pub use tree::{PlanNode, PlanValue};

#[derive(Debug, clap::Args)]
#[group(id = "plan-mode", required = true, multiple = false, args = ["write", "check", "explain", "report"])]
pub struct PlanArgs {
    /// Resolve all four platforms and rewrite `plans/`
    #[arg(long)]
    write: bool,

    /// Fail if `plans/` is not what --write would write, or a plan has something wrong with it
    #[arg(long)]
    check: bool,

    /// Say where a declared thing is on one platform, and why; or what one rule rests on and decided
    #[arg(long, num_args = 2, value_names = ["PLATFORM", "WIRE-ID"])]
    explain: Option<Vec<String>>,

    /// Count what each platform offers, places, overrides, and does without a source
    #[arg(long)]
    report: bool,
}

pub fn run(args: PlanArgs) -> CommandResult {
    if args.write {
        return write();
    }
    if let Some(asked) = args.explain {
        return explain_one(&asked);
    }
    if args.report {
        print!("{}", report::report(&ResolvedPlatform::all(), &ARCHIVER));
        return Ok(());
    }
    check()?;
    println!("plan --check: all four plans are sound, and `plans/` is what the definition, the rules and the overrides give.");
    println!("{}", fields_read::how_far(repository_root())?);
    Ok(())
}

fn explain_one(asked: &[String]) -> CommandResult {
    let [platform, id] = asked else { unreachable!("the command line takes two") };
    let cannot = |problem: String, remedy: &str| CommandFailure::CouldNotRun {
        doing: format!("`plan --explain {platform} {id}`"),
        problem,
        remedy: remedy.to_owned(),
    };

    let Some(resolved) = ResolvedPlatform::named(platform) else {
        return Err(cannot(format!("`{platform}` is not a platform"), "name one of gnome, kde, macos, windows; then the wire id: `--explain kde open`"));
    };
    let answer = explain::explain(&resolved, &ARCHIVER, id)
        .map_err(|problem| cannot(problem, "ask about a wire id as the definition spells it, or about a rule's id"))?;
    print!("{answer}");
    Ok(())
}

fn write() -> CommandResult {
    let resolved = ResolvedPlatform::all();
    let faults: Vec<String> = resolved.iter().flat_map(faults).collect();
    if !faults.is_empty() {
        return Err(CommandFailure::CheckFailed {
            check: "plan --write",
            findings: format!("{}\nNothing was written. `plans/` is as it was.", list(&faults)),
        });
    }

    let plans = plans_directory();
    let mut has_changed = false;
    for platform in &resolved {
        let files = planned_files(platform, &plans)?;
        for file in &files {
            let said = match file.state()? {
                FileState::Current => "unchanged",
                FileState::Missing => "new",
                FileState::Stale { .. } => "rewritten",
            };
            if said != "unchanged" {
                file.write()?;
                has_changed = true;
            }
            println!("{said:<10} {}", file.path.strip_prefix(plans.parent().unwrap_or(&plans)).unwrap_or(&file.path).display());
        }
        for stranger in strangers(platform, &plans, &files)? {
            println!("not ours   {}: delete it, or `plan --check` fails", stranger.display());
        }
    }
    if has_changed {
        println!("\nRead `git diff plans/`, the outlines first: it is what the change does on each platform.");
    }
    Ok(())
}

/// `plan --check`, as `cargo xtask check` runs it too (0009 D8).
pub fn check() -> CommandResult {
    let plans = plans_directory();
    let mut problems = Vec::new();
    let mut is_stale = false;

    // A definition that is not well-formed does not compile, and this program has it
    // in it. The same checks run here all the same (0002 D10.5), for one that a
    // caller has computed.
    problems.extend(ARCHIVER.problems().map(|problem| format!("the definition: {problem}")));
    problems.extend(purity::impurities(plans.parent().unwrap_or(&plans))?);
    problems.extend(fields_read::unread_fields(plans.parent().unwrap_or(&plans))?);

    for platform in ResolvedPlatform::all() {
        problems.extend(faults(&platform));

        let files = planned_files(&platform, &plans)?;
        for file in &files {
            match file.state()? {
                FileState::Current => {}
                FileState::Missing => {
                    is_stale = true;
                    // `--write` would begin its version at 1 again, and KDE ignores our file
                    // where the user has a copy with a higher one (0001 D6.4).
                    let first = if file.path.extension().is_some_and(|extension| extension == "rc") {
                        ". Restore it from git before you run `--write`: its version is kept nowhere else"
                    } else {
                        ""
                    };
                    problems.push(format!("{}: {} is missing{first}", platform.name, file.path.display()));
                }
                FileState::Stale { difference } => {
                    is_stale = true;
                    problems.push(format!("{}: {} is stale, {difference}", platform.name, file.path.display()));
                }
            }
        }
        for stranger in strangers(&platform, &plans, &files)? {
            problems.push(format!(
                "{}: {} is not a file `cargo xtask plan` writes, and only those live there: delete it",
                platform.name,
                stranger.display()
            ));
        }
    }

    if problems.is_empty() {
        return Ok(());
    }
    let mut findings = list(&problems);
    if is_stale {
        findings.push_str(
            "\nThe definition, a platform's rules or the app's overrides changed since `plans/` was written, or it was edited \
             by hand. Run `cargo xtask plan --write`, read `git diff plans/`, and commit it with the change that caused it.",
        );
    }
    Err(CommandFailure::CheckFailed { check: "plan --check", findings })
}

/// What is wrong with a plan whatever is checked in: what its resolver reported, and
/// the properties it does not have.
fn faults(resolved: &ResolvedPlatform) -> Vec<String> {
    let mut faults = Vec::new();
    for diagnostic in &resolved.diagnostics {
        faults.push(format!("{}: {diagnostic}{}", resolved.name, where_to_ask(diagnostic, resolved.key)));
    }
    for failure in &resolved.conformance {
        faults.push(format!(
            "{}: {}. No plan may have this, whoever's app it is (conformance property {}): change the override in \
             apps/archiver/idiom/src/{key}.rs, the row in crates/diogenes-idiom-{key} or the declaration that led to it. \
             `cargo xtask plan --explain {key} <wire-id>` shows which it was",
            resolved.name,
            failure.problem,
            failure.property,
            key = resolved.key,
        ));
    }
    faults
}

/// The command that shows what a diagnostic is about, spelled out.
fn where_to_ask(diagnostic: &IdiomDiagnostic, key: &str) -> String {
    let subject = match diagnostic {
        IdiomDiagnostic::OverrideDidNotApply { subject, .. }
        | IdiomDiagnostic::RedundantOverride { subject, .. }
        | IdiomDiagnostic::Unanswered { subject, .. } => subject,
        IdiomDiagnostic::UndeclaredPhrase { .. } | IdiomDiagnostic::UndeclaredMessage { .. } | IdiomDiagnostic::NoWindow => return String::new(),
    };
    let id = match subject {
        DeclaredRef::Action(id) => id.0,
        DeclaredRef::Operation(id) => id.0,
        DeclaredRef::Param { param, .. } => param.0,
        DeclaredRef::Group(id) => id.0,
        DeclaredRef::Scene(id) => id.0,
        DeclaredRef::Part(id) => id.0,
        DeclaredRef::Question(id) => id.0,
        DeclaredRef::Setting(id) => id.0,
    };
    format!(". To see what decides about it: `cargo xtask plan --explain {key} {id}`")
}

fn list(problems: &[String]) -> String {
    let count = match problems.len() {
        1 => "1 problem".to_owned(),
        several => format!("{several} problems"),
    };
    format!("{count}:\n  - {}", problems.join("\n  - "))
}

/// A plan as a tree that can be walked without knowing its type, for whoever compares all of it with something.
pub fn as_tree(plan: &impl databake::Bake) -> PlanValue {
    PlanValue::read(&source::written(plan))
}

#[cfg(test)]
mod tests {
    use super::*;
    use diogenes_ui_model::Platform;

    /// So that a bare `cargo test` says what CI would. (The build script of
    /// `archiver-plans` does not: a bare `cargo test` does not build that crate.)
    #[test]
    fn the_checked_in_plans_are_sound_and_current() {
        if let Err(failure) = check() {
            panic!("{failure}");
        }
    }

    fn explained(platform: Platform, asked: &str) -> String {
        explain::explain(&ResolvedPlatform::of(platform), &ARCHIVER, asked).expect("there is an answer")
    }

    #[test]
    fn an_explanation_says_where_and_because_of_what() {
        let open = explained(Platform::Kde, "open");
        // The menus and the toolbar call it `file_open`, and it is found there all the same.
        assert!(open.contains("tool_bars, mainToolBar") && open.contains("menu_bar, file"), "{open}");
        // What the rule says comes first, and then what it is called and what shows it.
        assert!(open.contains("because: KDE's own file puts every standard action"), "{open}");
        assert!(open.contains("\n       kde.standards.places-by-name: https://"), "{open}");
        // An action and an operation may share an id.
        assert!(open.contains("The action `open`") && open.contains("The operation `open`"), "{open}");

        // Windows says what an action is called around the places it is in.
        let quit = explained(Platform::Windows, "quit");
        assert!(quit.contains("“Exit”") && quit.contains("windows.action.exit-closes-every-frame"), "{quit}");
    }

    /// The sentence is the definition's, as it is written (0042 section 8).
    #[test]
    fn an_explanation_says_what_comes_of_leaving_a_parameter_out() {
        for platform in Platform::ALL {
            let destination = explained(*platform, "destination");
            let sentence = "of `extract`: the app works it out. “The files go to the folder that the archive is in.”\n";
            assert!(destination.contains(sentence), "{destination}");
            // Two operations have such a one.
            let entries = explained(*platform, "entries");
            assert!(entries.contains("of `open-entry`: it is refused") && entries.contains("of `extract`: everything\n"), "{entries}");
        }
    }

    #[test]
    fn everything_declared_can_be_asked_about_on_every_platform() {
        for resolved in ResolvedPlatform::all() {
            for declared in declared::declared_ids(&ARCHIVER) {
                explain::explain(&resolved, &ARCHIVER, declared.id).unwrap_or_else(|problem| panic!("{}: {problem}", resolved.name));
            }
            for rule in &resolved.rules {
                explain::explain(&resolved, &ARCHIVER, rule.id).unwrap_or_else(|problem| panic!("{}: {problem}", resolved.name));
            }
        }
    }

    #[test]
    fn a_misspelt_id_is_answered_with_what_was_meant() {
        let kde = ResolvedPlatform::of(Platform::Kde);
        let unknown = |asked: &str| explain::explain(&kde, &ARCHIVER, asked).expect_err("nothing has this id");
        assert!(unknown("open-entries").contains("action `open-entry`"), "{}", unknown("open-entries"));
        assert!(unknown("kde.wording.elipsis").contains("kde.wording.ellipsis"), "{}", unknown("kde.wording.elipsis"));
    }
}
