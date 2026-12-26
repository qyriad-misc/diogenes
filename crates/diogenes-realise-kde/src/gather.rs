//! Asking for what an action needs (0002 D7).

use std::path::PathBuf;

use diogenes_kde_toolkit::{
    KdeDialogParent, KdeFileChoice, KdeFileDialogMethods, KdeQtObjectGone, KdeQtParented, KdeUiThread, KdeWidgetMethods, new_file_dialog, new_password_dialog, qt,
};
use diogenes_plan::kde::{KdeFileDialogMode, KdeFileDialogPlan, KdeFileFilter, KdeGatheringDialog, KdeGatheringPlan};
use diogenes_store::{ParamValue, PromptAnswer};
use diogenes_ui_model::{ParamId, Platform};

use crate::shell::KdeShell;
use crate::wording::report_not_written;

/// What Qt calls "All files" (`QFileDialog::setMimeTypeFilters`), as `KdeFileFilter` says.
const ANY_FILE: &str = "application/octet-stream";

/// The dialog, not shown yet; `answered` runs once. `None`: it is one that is not written yet, or
/// there is no window to ask in.
pub(crate) fn ask_for_parameters(
    ui: KdeUiThread,
    shell: &KdeShell,
    plan: &'static KdeGatheringPlan,
    initial: &[(ParamId, ParamValue)],
    parent: KdeDialogParent<'_>,
    answered: impl FnOnce(PromptAnswer) + 'static,
) -> Result<Option<KdeQtParented<qt::QDialog>>, KdeQtObjectGone> {
    match (&plan.dialog, parent) {
        (KdeGatheringDialog::FileDialog(plan), Some(parent)) => ask_for_file(ui, shell, plan, initial, parent, answered).map(Some),
        (KdeGatheringDialog::PasswordDialog { param, prompt }, _) => {
            let Some(declared) = shell.definition.param_of(plan.action, *param) else {
                report_not_written(format_args!("a field for what the definition does not have: {plan:?}"));
                return Ok(None);
            };
            new_password_dialog(ui, parent, &shell.wording.plain(prompt), None, |_ui, typed| {
                // An empty field says "none" where there may be none.
                let value = typed.and_then(|typed| ParamValue::of_field(declared, typed));
                answered(value.map_or(PromptAnswer::Dismissed, |value| PromptAnswer::Gathered(vec![(*param, value)])));
            })
            .map(Some)
        }
        // They come with options and settings (roadmap package M3.H).
        (KdeGatheringDialog::FileWidgetWithOptions { .. } | KdeGatheringDialog::FormDialog { .. }, _) => {
            report_not_written(format_args!("a dialog with rows in it: {plan:?}"));
            Ok(None)
        }
        (KdeGatheringDialog::FileDialog(_), None) => Ok(None),
    }
}

fn ask_for_file(
    ui: KdeUiThread,
    shell: &KdeShell,
    plan: &'static KdeFileDialogPlan,
    initial: &[(ParamId, ParamValue)],
    parent: &KdeQtParented<qt::QWidget>,
    answered: impl FnOnce(PromptAnswer) + 'static,
) -> Result<KdeQtParented<qt::QDialog>, KdeQtObjectGone> {
    let dialog = new_file_dialog(
        ui,
        parent,
        match plan.mode {
            KdeFileDialogMode::ExistingFile => KdeFileChoice::OneFile,
            KdeFileDialogMode::ExistingFiles => KdeFileChoice::SeveralFiles,
            KdeFileDialogMode::Directory => KdeFileChoice::Folder,
            KdeFileDialogMode::SaveFile => KdeFileChoice::NewFile,
        },
    )?;
    dialog.set_window_title(ui, &shell.wording.plain(&plan.title))?;
    if let Some(label) = &plan.accept_label {
        dialog.set_accept_label(ui, &shell.wording.with_mnemonic(label))?;
    }
    match &plan.offers {
        KdeFileFilter::Anything => {}
        KdeFileFilter::Documents(kinds) => {
            let kinds = shell.definition.documents.iter().filter(|kind| kinds.contains(&kind.id));
            let types = kinds.flat_map(|kind| kind.content_types).filter(|content| content.offered_on.contains(Platform::Kde));
            let mime_types: Vec<&str> = types.map(|content| content.mime_type).chain([ANY_FILE]).collect();
            dialog.set_mime_type_filters(ui, &mime_types)?;
        }
    }
    match initial.iter().find(|(param, _)| *param == plan.param) {
        Some((_, ParamValue::Files(files))) => {
            if let Some(file) = files.first() {
                dialog.select_file(ui, &file.to_string_lossy())?;
            }
        }
        Some((_, ParamValue::NewFile(file))) => dialog.select_file(ui, &file.to_string_lossy())?,
        Some((_, ParamValue::Directory(directory))) => dialog.set_directory(ui, &directory.to_string_lossy())?,
        Some(_) | None => {}
    }

    dialog.on_chosen(ui, move |_ui, chosen| {
        answered(chosen.and_then(|paths| value_of(plan.mode, paths)).map_or(PromptAnswer::Dismissed, |value| PromptAnswer::Gathered(vec![(plan.param, value)])));
    })?;
    Ok(dialog.upcast())
}

/// `None`: nothing was chosen after all.
fn value_of(mode: KdeFileDialogMode, paths: Vec<String>) -> Option<ParamValue> {
    let mut paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    match mode {
        KdeFileDialogMode::ExistingFile | KdeFileDialogMode::ExistingFiles => (!paths.is_empty()).then_some(ParamValue::Files(paths)),
        KdeFileDialogMode::SaveFile => paths.pop().map(ParamValue::NewFile),
        KdeFileDialogMode::Directory => paths.pop().map(ParamValue::Directory),
    }
}
