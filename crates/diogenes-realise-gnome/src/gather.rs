//! Asking for what an action needs (0002 D7; 0010 D7.3).

use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use diogenes_plan::gnome::{GnomeFileDialogMode, GnomeFileDialogPlan, GnomeFileFilter, GnomeGatheringPlan, GnomeGatheringStep};
use diogenes_store::{Intent, ParamValue, PromptAnswer, PromptId, StoreHandle};
use diogenes_ui_model::{AppDefinition, DocumentKindId, ParamId, Platform};
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::wording::{GnomeWording, warn_not_written};

/// One question to a person, from the plan. Owns everything it needs, because it outlives
/// the turn that began it.
#[derive(Debug)]
pub(crate) struct GnomeGathering {
    pub(crate) prompt: PromptId,
    pub(crate) plan: &'static GnomeGatheringPlan,
    pub(crate) definition: &'static AppDefinition,
    pub(crate) wording: GnomeWording,
    pub(crate) store: StoreHandle,
    /// Whose window asks.
    pub(crate) parent: Option<adw::ApplicationWindow>,
    /// What to show first, by parameter.
    pub(crate) initial: Vec<(ParamId, ParamValue)>,
}

impl GnomeGathering {
    /// Goes through the plan's steps and answers the prompt once. Leaving a step without
    /// an answer dismisses the whole.
    ///
    /// Dropped before it is done, when the prompt has gone, it takes its dialog down and
    /// answers nothing: the futures of `gio` cancel when they are dropped.
    pub(crate) async fn ask(self) {
        let mut gathered = Vec::with_capacity(self.plan.steps.len());
        for step in &*self.plan.steps {
            let answer = match step {
                GnomeGatheringStep::FileDialog(dialog) => self.ask_for_file(dialog).await,
                GnomeGatheringStep::Form(_) => {
                    warn_not_written(format_args!("a form for the action `{}`", self.plan.action.0));
                    None
                }
            };
            let Some(answer) = answer else {
                return self.answer(PromptAnswer::Dismissed);
            };
            gathered.push(answer);
        }
        self.answer(PromptAnswer::Gathered(gathered));
    }

    fn answer(&self, answer: PromptAnswer) {
        self.store.dispatch(Intent::PromptAnswered { prompt: self.prompt, answer });
    }

    async fn ask_for_file(&self, plan: &GnomeFileDialogPlan) -> Option<(ParamId, ParamValue)> {
        let dialog = gtk::FileDialog::builder()
            .title(self.wording.plain(&plan.title))
            .accept_label(self.wording.with_mnemonic(&plan.accept_label))
            .modal(true)
            .build();
        match &plan.offers {
            GnomeFileFilter::Anything => {}
            GnomeFileFilter::Documents { kinds, label, all_files_label } => {
                let (documents, everything) = (gtk::FileFilter::new(), gtk::FileFilter::new());
                documents.set_name(Some(&self.wording.plain(label)));
                admit_kinds(&documents, self.definition, kinds);
                everything.set_name(Some(&self.wording.plain(all_files_label)));
                everything.add_pattern("*");

                dialog.set_filters(Some(&[documents.clone(), everything].into_iter().collect::<gio::ListStore>()));
                dialog.set_default_filter(Some(&documents));
            }
        }
        match self.initial.iter().find(|(param, _)| *param == plan.param) {
            Some((_, ParamValue::Files(files))) => dialog.set_initial_file(files.first().and_then(|file| file_at(file)).as_ref()),
            Some((_, ParamValue::NewFile(file))) => dialog.set_initial_file(file_at(file).as_ref()),
            Some((_, ParamValue::Directory(directory))) => dialog.set_initial_folder(file_at(directory).as_ref()),
            Some(_) | None => {}
        }

        let parent = self.parent.as_ref();
        let chosen = match plan.mode {
            GnomeFileDialogMode::Open => dialog.open_future(parent).await.map(|file| vec![file]),
            GnomeFileDialogMode::OpenMultiple => {
                dialog.open_multiple_future(parent).await.map(|files| files.iter::<gio::File>().filter_map(Result::ok).collect())
            }
            GnomeFileDialogMode::Save => dialog.save_future(parent).await.map(|file| vec![file]),
            GnomeFileDialogMode::SelectFolder => dialog.select_folder_future(parent).await.map(|file| vec![file]),
        };
        let chosen = match chosen {
            Ok(chosen) => chosen,
            Err(error) => {
                if !error.matches(gtk::DialogError::Dismissed) {
                    glib::g_warning!("diogenes", "the file dialog for `{}` could not be shown: {error}. Is a portal or a file chooser installed?", self.plan.action.0);
                }
                return None;
            }
        };

        let mut paths = Vec::with_capacity(chosen.len());
        for file in chosen {
            let Some(path) = file.path() else {
                glib::g_warning!("diogenes", "“{}” has no path on this machine, and only what has one can be used. Copy it here first.", file.uri());
                return None;
            };
            paths.push(path);
        }
        let value = match plan.mode {
            GnomeFileDialogMode::Open | GnomeFileDialogMode::OpenMultiple => ParamValue::Files(paths),
            GnomeFileDialogMode::Save => ParamValue::NewFile(paths.pop()?),
            GnomeFileDialogMode::SelectFolder => ParamValue::Directory(paths.pop()?),
        };
        Some((plan.param, value))
    }
}

/// The file at `path`, for a dialog to begin with. `None`, and a line in the log, for a path with a
/// NUL: an initial value may be made from a name in an archive, no file can have it, and the
/// binding panics. The dialog then begins where it likes.
fn file_at(path: &Path) -> Option<gio::File> {
    if path.as_os_str().as_bytes().contains(&0) {
        glib::g_message!("diogenes", "a file dialog was to begin with {path:?}, which no file can be called; it begins without");
        return None;
    }
    Some(gio::File::for_path(path))
}

/// Lets `filter` through what the definition declares these kinds to be. By extension
/// also, for a file whose type the desktop does not know.
fn admit_kinds(filter: &gtk::FileFilter, definition: &AppDefinition, kinds: &[DocumentKindId]) {
    let kinds = definition.documents.iter().filter(|kind| kinds.contains(&kind.id));
    for content in kinds.flat_map(|kind| kind.content_types).filter(|content| content.offered_on.contains(Platform::Gnome)) {
        filter.add_mime_type(content.mime_type);
        for extension in content.extensions {
            filter.add_suffix(extension);
        }
    }
}
