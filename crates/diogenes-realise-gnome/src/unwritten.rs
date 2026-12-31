//! What the plan has and no code here does yet, said as the app starts and not when somebody comes to it: a dialog or
//! a command that nobody has tried would else go unnoticed. `cargo xtask verify gnome` fails for each line.
//!
//! What a window is made of says so itself, when the window is made.

use diogenes_plan::gnome::{GnomeActionEffect, GnomeCatalogAction, GnomeGatheringStep, GnomePartRealisation, GnomePlan};

use diogenes_plan::PlannedWidthMemory;

use crate::wording::warn_not_written;

pub(crate) fn warn_what_is_not_written(plan: &GnomePlan) {
    for planned in plan.actions.iter().filter(|planned| !is_written(planned.effect)) {
        warn_not_written(format_args!("{:?} of the action `{}`", planned.effect, planned.name.id.0));
    }
    for planned in &*plan.catalog_actions {
        match planned.action {
            GnomeCatalogAction::KeyboardShortcuts | GnomeCatalogAction::CloseWindow | GnomeCatalogAction::NewWindow | GnomeCatalogAction::ShowOperations | GnomeCatalogAction::GoUp | GnomeCatalogAction::OpenItemLocation | GnomeCatalogAction::ToggleUtilityPane
            | GnomeCatalogAction::SortBy(..) | GnomeCatalogAction::SortDirection(..) | GnomeCatalogAction::ChooseColumns(_) => {}
            GnomeCatalogAction::CopyEntries => warn_not_written(format_args!("the command {:?}", planned.action)),
        }
    }
    if !plan.automation.methods.is_empty() {
        warn_not_written(format_args!("the D-Bus interface `{}` for scripts", plan.automation.interface));
    }
    for planned in &*plan.gathering {
        if planned.steps.iter().any(|step| matches!(step, GnomeGatheringStep::Form(_))) {
            warn_not_written(format_args!("a form for the action `{}`", planned.action.0));
        }
    }
    for part in plan.windows.iter().flat_map(|window| &*window.parts) {
        if matches!(&part.realised_as, GnomePartRealisation::ColumnView(view) if view.column_memory.as_ref().is_some_and(|memory| memory.widths == PlannedWidthMemory::Kept)) {
            warn_not_written(format_args!("remembering how wide the columns of the list `{}` are", part.part.0));
        }
        if matches!(&part.realised_as, GnomePartRealisation::ColumnView(view) if view.entry_transfer.is_some()) {
            warn_not_written(format_args!("what leaves the list `{}` by drag or by the clipboard", part.part.0));
        }
    }
}

const fn is_written(effect: GnomeActionEffect) -> bool {
    match effect {
        GnomeActionEffect::StoreOnly | GnomeActionEffect::PresentAboutDialog | GnomeActionEffect::CloseWindow | GnomeActionEffect::CloseEveryWindow | GnomeActionEffect::QuitApplication
        | GnomeActionEffect::RevealSearch(_)
        | GnomeActionEffect::PresentPreferencesDialog
        | GnomeActionEffect::PresentWindow(_) => true,
        GnomeActionEffect::OfferRecentDocuments
        | GnomeActionEffect::SelectAll(_) => false,
    }
}
