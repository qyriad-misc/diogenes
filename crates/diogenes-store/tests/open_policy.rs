//! 0013's table of what "open this" means, `Clipboard` included (0010).

use diogenes_store::RequestOrigin::{Automation, Clipboard, DragAndDrop, FileManager, OpenPanel, Recents, Restoration};
use diogenes_store::job::JobPromptRoute;
use diogenes_store::{
    OpenDisposition, OpenDispositionBecause as Because, OpenDispositionCase, OpenDispositionChoice, OpenDispositionPolicy, OperationOrigin,
    RequestAttendance,
};
use diogenes_ui_model::ActionId;

const DISPOSITIONS: [OpenDisposition; 4] =
    [OpenDisposition::Browse, OpenDisposition::ExtractBeside, OpenDisposition::ExtractSmart, OpenDisposition::Ask];

fn every_origin() -> Vec<OperationOrigin> {
    let requested = [FileManager, OpenPanel, Recents, Restoration, Automation, DragAndDrop, Clipboard];
    let mut origins: Vec<_> = requested.map(|origin| OperationOrigin::Requested { origin }).into();
    origins.push(OperationOrigin::Invoked { action: ActionId("open") });
    origins
}

/// The table, row by row, against every case there is.
#[test]
fn the_first_row_that_matches_decides() {
    for from_file_manager in DISPOSITIONS {
        let policy = OpenDispositionPolicy { from_file_manager };
        for origin in every_origin() {
            for already_open in [false, true] {
                for asked in DISPOSITIONS.map(Some).into_iter().chain([None]) {
                    let from_a_file_manager = origin == OperationOrigin::Requested { origin: FileManager };
                    let (disposition, because) = if let Some(asked) = asked {
                        (asked, Because::AskedFor)
                    } else if already_open {
                        (OpenDisposition::Browse, Because::AlreadyOpen)
                    } else if from_a_file_manager {
                        (from_file_manager, Because::FileManagerPolicy)
                    } else {
                        (OpenDisposition::Browse, Because::PlainOpen)
                    };
                    let nobody = origin == OperationOrigin::Requested { origin: Automation };
                    let expected = if disposition == OpenDisposition::Ask && nobody {
                        OpenDispositionChoice { disposition: OpenDisposition::Browse, because: Because::NobodyToAsk }
                    } else {
                        OpenDispositionChoice { disposition, because }
                    };

                    let case = OpenDispositionCase { origin, asked, already_open };
                    assert_eq!(policy.choose(case), expected, "{policy:?} on {case:?}");
                }
            }
        }
    }
}

#[test]
fn the_standard_policy_shows_whatever_nobody_asked_otherwise_of() {
    for origin in every_origin() {
        let choice = OpenDispositionPolicy::STANDARD.choose(OpenDispositionCase { origin, asked: None, already_open: false });
        assert_eq!(choice.disposition, OpenDisposition::Browse);
    }
}

#[test]
fn only_automation_is_unattended() {
    for origin in every_origin() {
        let nobody = origin == OperationOrigin::Requested { origin: Automation };
        let expected = if nobody { RequestAttendance::Unattended } else { RequestAttendance::Attended };
        assert_eq!(origin.attendance(), expected, "{origin:?}");
        let route = if nobody { JobPromptRoute::Unattended } else { JobPromptRoute::Interactive };
        assert_eq!(origin.prompt_route(), route, "{origin:?}");
    }
}
