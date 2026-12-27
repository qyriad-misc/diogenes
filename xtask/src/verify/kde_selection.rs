//! Runs of the KDE app in which the keys of what follows the selection are pressed (0019 D16;
//! `KdeWithoutASelectionPlan`): what is asked, and what is on the disk.

use std::path::Path;
use std::time::Duration;

use archiver_definition::{ARCHIVER, ArchiverAction};
use diogenes_plan::kde::{KdeActionMaker, KdeActionPlan, KdeFileDialogPlan, KdeGatheringDialog};
use diogenes_ui_model::ActionId;

use super::accessibility::read_applications;
use super::job_runs::{ARCHIVE, left_over, listed, wait_until, with_session};
use super::kde::{KdeChecks, compare_file_dialog, label};
use super::report::{ComparisonOutcome, VerifyReport, quoted_list};
use super::session::AppSession;
use crate::stage::StagedProduct;

const FILES: &[(&str, u64)] = &[("one.bin", 1), ("two.bin", 1), ("three.bin", 1)];

#[derive(Debug)]
struct KeysOnTheSelection {
    scenario: &'static str,
    /// What is pressed first, with the keyboard in the list.
    select: &'static [&'static str],
    selected: usize,
    /// Which command, by its keys.
    invokes: ArchiverAction,
    /// What they do.
    does: ArchiverAction,
}

const RUNS: &[KeysOnTheSelection] = &[
    KeysOnTheSelection { scenario: "keys-with-nothing-selected", select: &[], selected: 0, invokes: ArchiverAction::ExtractTo, does: ArchiverAction::ExtractAll },
    KeysOnTheSelection { scenario: "keys-with-one-selected", select: &["Down"], selected: 1, invokes: ArchiverAction::ExtractTo, does: ArchiverAction::ExtractTo },
    KeysOnTheSelection { scenario: "keys-with-two-selected", select: &["Down", "Shift+Down"], selected: 2, invokes: ArchiverAction::ExtractTo, does: ArchiverAction::ExtractTo },
    KeysOnTheSelection { scenario: "everything-with-one-selected", select: &["Down"], selected: 1, invokes: ArchiverAction::ExtractAll, does: ArchiverAction::ExtractAll },
];

pub(super) fn compare_keys(checks: &KdeChecks, staged: &StagedProduct, captures: &Path, settle_seconds: u32, report: &mut VerifyReport) {
    let scratch = super::files_of_the_runs().join(format!("diogenes-verify-keys-{}", std::process::id()));
    for run in RUNS {
        let folder = scratch.join(run.scenario);
        with_session(checks, staged, captures, settle_seconds, report, run.scenario, &folder, FILES, |session, report| {
            let selecting = if run.select.is_empty() { Ok(()) } else { session.press_keys(run.select) };
            if let Err(problem) = selecting {
                return report.compared(run.scenario, "everything", Err(problem));
            }
            report.compared(run.scenario, "what is asked then", run.compare_dialog(checks, session));
            report.compared(run.scenario, "what is on the disk", run.compare_disk(checks, session, &folder));
        });
    }
    let _ = std::fs::remove_dir_all(&scratch);
}

fn planned(checks: &KdeChecks, action: ActionId) -> Result<&KdeActionPlan, String> {
    checks.plan().actions.iter().find(|planned| planned.action == action).ok_or_else(|| format!("the plan has no action `{}`", action.0))
}

impl KeysOnTheSelection {
    /// By the plan's keys.
    fn compare_dialog(&self, checks: &KdeChecks, session: &AppSession) -> Result<ComparisonOutcome, String> {
        let KdeActionMaker::Custom(custom) = &planned(checks, self.invokes.id())?.made_by else { return Err("the plan leaves the keys to KDE".to_owned()) };
        let keys = custom.default_shortcuts.first().ok_or_else(|| format!("the plan has no keys for `{}`", self.invokes.id().0))?;
        session.press_keys(&[&keys.0])?;
        std::thread::sleep(Duration::from_secs(1));
        session.capture_again("folder-dialog.png", "folder-dialog.txt")?;
        let gathering = checks.plan().gathering.iter().find(|gathering| gathering.action == self.does.id()).ok_or("the plan does not say how that asks for a folder")?;
        let KdeGatheringDialog::FileDialog(planned) = &gathering.dialog else { return Err(format!("the plan asks for a folder otherwise: {:?}", gathering.dialog)) };
        Ok(compare_file_dialog(&read_applications(&session.read_capture("folder-dialog.txt")?)?, planned))
    }

    /// Accepts the folder that the dialog begins in, which is the archive's.
    fn compare_disk(&self, checks: &KdeChecks, session: &AppSession, folder: &Path) -> Result<ComparisonOutcome, String> {
        let gathering = checks.plan().gathering.iter().find(|gathering| gathering.action == self.does.id());
        let Some(KdeGatheringDialog::FileDialog(KdeFileDialogPlan { title, accept_label: Some(accept), .. })) = gathering.map(|gathering| &gathering.dialog) else {
            return Err("the plan does not say what the dialog's button is called".to_owned());
        };
        // Only in the dialog: the main window has buttons too that extract something.
        session.press_in(&format!("{} — {}", label(title), ARCHIVER.identity.display_name), "button", &label(accept))?;
        let wanted = if self.does == ArchiverAction::ExtractAll { FILES.len() } else { self.selected };
        // The archive is there too.
        wait_until(|| listed(folder).len() > wanted && left_over(folder).is_empty());
        std::thread::sleep(Duration::from_secs(1));
        let mut differences = left_over(folder);
        let files: Vec<String> = listed(folder).into_iter().filter(|name| name != ARCHIVE).collect();
        if files.len() != wanted {
            differences.push(format!("{} of {} entries were selected, and {wanted} should have come out; there are {}", self.selected, FILES.len(), quoted_list(&files)));
        }
        Ok(ComparisonOutcome::of(differences, || format!("beside the archive: {}", quoted_list(&files))))
    }
}
