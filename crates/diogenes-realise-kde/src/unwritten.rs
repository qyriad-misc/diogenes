//! What the plan has and no code here does yet, said as the app starts and not when somebody comes to it: a dialog or
//! a command that nobody has tried would else go unnoticed. `cargo xtask verify kde` fails for each line.
//!
//! What a window is made of says so itself, when the window is made.

use diogenes_plan::kde::{KdeActionEffect, KdeGatheringDialog, KdePlan};

use crate::wording::report_not_written;

pub(crate) fn report_what_is_not_written(plan: &KdePlan) {
    let effects = plan.actions.iter().map(|action| (&action.name, action.effect)).chain(plan.catalog_actions.iter().map(|action| (&action.name, action.effect)));
    for (name, effect) in effects.filter(|(_, effect)| !is_written(*effect)) {
        report_not_written(format_args!("{effect:?} of `{}`", name.0));
    }
    if !plan.automation.methods.is_empty() {
        report_not_written(format_args!("the D-Bus interface `{}` for scripts", plan.automation.interface));
    }
    for planned in &*plan.gathering {
        match &planned.dialog {
            KdeGatheringDialog::FileDialog(_) | KdeGatheringDialog::PasswordDialog { .. } => {}
            KdeGatheringDialog::FileWidgetWithOptions { .. } | KdeGatheringDialog::FormDialog { .. } => {
                report_not_written(format_args!("a dialog with rows in it for `{}`", planned.action.0));
            }
        }
    }
}

const fn is_written(effect: KdeActionEffect) -> bool {
    match effect {
        KdeActionEffect::StoreOnly
        | KdeActionEffect::FrameworkHandles
        | KdeActionEffect::CloseWindow
        | KdeActionEffect::CloseTabElseWindow
        | KdeActionEffect::NewWindow
        | KdeActionEffect::DetachTab
        | KdeActionEffect::MergeAllWindows
        | KdeActionEffect::ShowNextTab
        | KdeActionEffect::ShowPreviousTab
        | KdeActionEffect::Quit
        | KdeActionEffect::ShowFilterBar(_)
        | KdeActionEffect::ShowConfigDialog
        | KdeActionEffect::ShowWindow(_)
        | KdeActionEffect::ToggleInfoPanel
        | KdeActionEffect::SelectAll(_)
        | KdeActionEffect::SortBy(..)
        | KdeActionEffect::SortDirection(..)
        | KdeActionEffect::ShowColumn(..)
        | KdeActionEffect::ResetColumns(..) => true,
        KdeActionEffect::OfferRecentDocuments => false,
    }
}
