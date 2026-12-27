//! Runs of either app with an archive that contradicts itself (0024 item 3; 0031): "Open Anyway"
//! is there exactly if something opens, and then ends in a listing and in no second refusal; and what
//! is said over the listing is what is true of it.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use super::accessibility::AccessibleNode;
use super::job_runs::{PATIENCE, windows};
use super::report::{ComparisonOutcome, VerifyReport};
use super::session::{AppSession, SessionRequest};
use super::{DesktopChecks, SessionNoise, compare_printed, dumped_tree, quit};
use crate::stage::{StagedProduct, repository_root};

/// What a plan has for this, in words.
#[derive(Debug)]
pub(super) struct DoubtWords {
    /// The heading where the contents would be.
    pub refused: String,
    /// The button that opens it all the same.
    pub way_past: String,
    pub described_in_more_than_one_way: String,
    pub opened_though_damaged: String,
}

/// Disputed archives of the corpus, and an entry of the reading that is preferred; `None`: there is
/// nothing to open. The rest of them differ in how they say it and not in what is shown
/// (`open_anyway_is_offered_for_what_opens_and_opens_it` of `archiver-core` has them all).
const DISPUTED: &[(&str, &str, Option<&str>)] = &[
    ("disputed", "two-ends", Some("the-other-archive.txt")),
    ("disputed-last-piled-up", "two-ends-last-piled-up", Some("deflated.txt")),
    ("disputed-both-piled-up", "two-ends-both-piled-up", None),
];

/// As `diogenes-job-host`'s `tests/scripted/engine.rs` has it: that worker opens an archive of this name
/// and says that another backend had called it damaged.
const OPENED_LENIENTLY: &str = "opened-leniently.zip";

/// Printed once for each archive that is refused. After "Open Anyway" there must be no second
/// one, and that would name another reading.
const THE_REFUSAL: SessionNoise = SessionNoise {
    holds: "failed: rust-zip was asked for the reading Undisputed and found that it leads to",
    because: "why a listing failed is for the log, in full",
};

pub(super) fn compare_doubts(checks: &dyn DesktopChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, lenient_worker: &Path, report: &mut VerifyReport) {
    let words = match checks.words_of_doubt() {
        Ok(words) => words,
        Err(problem) => return report.compared("in-doubt", "everything", Err(problem)),
    };
    let corpus = repository_root().join("tests/corpus/zip");
    let start = |scenario, archive: &Path, worker| {
        println!("run: {} {}", staged.program().display(), archive.display());
        let arguments = vec![archive.to_owned()];
        AppSession::start(&SessionRequest { staged, desktop: checks.desktop(), scenario, arguments, captures: captures.join(scenario), settle_seconds, worker, instead: None })
    };
    let end = |scenario, mut session: AppSession, report: &mut VerifyReport| {
        report.compared(scenario, "quitting", quit(&mut session, checks));
        report.compared(scenario, "what the app printed", compare_printed(&session, &[checks.session_noise(), &[THE_REFUSAL]].concat()));
        session.stop();
    };

    for (scenario, fixture, entry) in DISPUTED {
        match start(*scenario, &corpus.join(format!("{fixture}.zip")), None) {
            Ok(session) => {
                report.compared(scenario, "the refusal", compare_refusal(&session, &words, entry.is_some()));
                if let Some(entry) = entry {
                    report.compared(scenario, format!("after “{}”", words.way_past), compare_opened_anyway(&session, &words, entry));
                }
                end(*scenario, session, report);
            }
            Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
        }
    }

    let scenario = "opened-leniently";
    let folder = super::files_of_the_runs().join(format!("diogenes-verify-lenient-{}", std::process::id()));
    let archive = folder.join(OPENED_LENIENTLY);
    let copied = fs::create_dir_all(&folder).and_then(|()| fs::copy(corpus.join("plain.zip"), &archive));
    if let Err(error) = copied {
        return report.compared(scenario, "everything", Err(format!("{}: {error}", archive.display())));
    }
    match start(scenario, &archive, Some(lenient_worker.to_owned())) {
        Ok(session) => {
            let shown = dumped_tree(&session);
            let compared = shown.map(|app| ComparisonOutcome::of(differences_of_a_listing(&app, &words, &words.opened_though_damaged, "deflated.txt"), || format!("the files, under “{}”", words.opened_though_damaged)));
            report.compared(scenario, "what is said over the files", compared);
            end(scenario, session, report);
        }
        Err(failure) => report.compared(scenario, "everything", Err(failure.to_string())),
    }
    let _ = fs::remove_dir_all(&folder);
}

fn shows(app: &AccessibleNode, words: &str) -> bool {
    app.find(|node| node.is_showing() && node.name.contains(words)).is_some()
}

fn compare_refusal(session: &AppSession, words: &DoubtWords, can_be_opened: bool) -> Result<ComparisonOutcome, String> {
    let app = dumped_tree(session)?;
    let left_out = app.everything_not_dumped();
    if !left_out.is_empty() {
        return Err(format!("the accessibility dump is not whole: {left_out:?}"));
    }
    let mut differences = Vec::new();
    if !shows(&app, &words.refused) {
        differences.push(format!("it does not say “{}”", words.refused));
    }
    let has_button = app.find(|node| node.role == "button" && node.name == words.way_past && node.is_showing()).is_some();
    if has_button != can_be_opened {
        differences.push(format!("{} “{}”, and {} of this archive opens", if has_button { "it offers" } else { "it does not offer" }, words.way_past, if can_be_opened { "a reading" } else { "no reading" }));
    }
    // The sentences are the job's and not the plan's. One that speaks of opening it speaks of the button.
    let speaks_of_it = shows(&app, "anyway");
    if speaks_of_it != can_be_opened {
        differences.push(format!("its text {} opening it anyway", if speaks_of_it { "speaks of" } else { "does not speak of" }));
    }
    Ok(ComparisonOutcome::of(differences, || format!("“{}”, {} “{}”", words.refused, if can_be_opened { "with" } else { "without" }, words.way_past)))
}

fn compare_opened_anyway(session: &AppSession, words: &DoubtWords, entry: &str) -> Result<ComparisonOutcome, String> {
    session.press("button", &words.way_past)?;
    let began = Instant::now();
    loop {
        let shown = AccessibleNode { children: windows(session, "opened-anyway")?.into(), ..Default::default() };
        let differences = differences_of_a_listing(&shown, words, &words.described_in_more_than_one_way, entry);
        // It is read in another process.
        if differences.is_empty() || began.elapsed() > PATIENCE {
            return Ok(ComparisonOutcome::of(differences, || format!("the files, under “{}”", words.described_in_more_than_one_way)));
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// What is wrong with a window that is to show files, `entry` among them, under `notice` and
/// nothing else.
fn differences_of_a_listing(shown: &AccessibleNode, words: &DoubtWords, notice: &str, entry: &str) -> Vec<String> {
    let mut differences = Vec::new();
    for wanted in [notice, entry] {
        if !shows(shown, wanted) {
            differences.push(format!("it does not show “{wanted}”"));
        }
    }
    for unwanted in [&words.refused, &words.way_past, &words.described_in_more_than_one_way, &words.opened_though_damaged] {
        if unwanted != notice && shown.find(|node| node.is_showing() && node.role != "menu item" && node.name.contains(unwanted.as_str())).is_some() {
            differences.push(format!("it shows “{unwanted}”"));
        }
    }
    differences
}
