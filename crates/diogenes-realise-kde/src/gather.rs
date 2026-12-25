//! Asking for what an action needs (0002 D7).

use std::path::PathBuf;
use std::rc::Rc;

use diogenes_kde_toolkit::{KdeFileChoice, KdeFileDialogMethods, KdeQtObjectGone, KdeQtParented, KdeUiThread, KdeWidgetMethods, new_file_dialog, qt};
use diogenes_plan::kde::{KdeFileDialogMode, KdeFileDialogPlan, KdeFileFilter};
use diogenes_store::{Intent, ParamValue, PromptAnswer, PromptId};
use diogenes_ui_model::{ParamId, Platform};

use crate::shell::KdeShell;

/// What Qt calls "All files" (`QFileDialog::setMimeTypeFilters`), as `KdeFileFilter` says.
const ANY_FILE: &str = "application/octet-stream";

/// Shows the dialog over `parent` and returns. The answer goes to the store when there is
/// one.
pub(crate) fn ask_for_file(
    ui: KdeUiThread,
    shell: &Rc<KdeShell>,
    prompt: PromptId,
    plan: &'static KdeFileDialogPlan,
    initial: &[(ParamId, ParamValue)],
    parent: &KdeQtParented<qt::KXmlGuiWindow>,
) -> Result<KdeQtParented<qt::QFileDialog>, KdeQtObjectGone> {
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

    let shell = Rc::downgrade(shell);
    dialog.open(ui, move |_ui, chosen| {
        // Taken down because the prompt has gone: there is nobody to answer.
        let Some(shell) = shell.upgrade().filter(|shell| shell.has_been_answered(prompt)) else { return };
        let answer = chosen.and_then(|paths| value_of(plan.mode, paths)).map_or(PromptAnswer::Dismissed, |value| PromptAnswer::Gathered(vec![(plan.param, value)]));
        shell.store.dispatch(Intent::PromptAnswered { prompt, answer });
    })?;
    Ok(dialog)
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
