//! From `main` to the point where there can be a store: the application object, its
//! name on the bus, and the way back to the UI thread (0004 D1.4).

use std::cell::OnceCell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};

use diogenes_kde_toolkit::{
    KdeActivation, KdeApplication, KdeApplicationIdentity, KdeBusHandlers, KdeInstancePolicy, KdeStartError, KdeUiThreadWaker,
};
use diogenes_store::UiThreadWaker;
use diogenes_ui_model::AppDefinition;

use crate::arrivals::{files_among, path_of_url};
use crate::shell::KdeShell;
use crate::wording::{report, report_as};

/// Where what Qt calls before there is a shell will find it.
pub(crate) type KdeShellSlot = Rc<OnceCell<Weak<KdeShell>>>;

/// A KDE application with everything but a store and windows.
#[derive(Debug)]
pub struct KdeStartedApplication {
    pub(crate) application: KdeApplication,
    pub(crate) waker: KdeUiThreadWaker,
    pub(crate) shell: KdeShellSlot,
    /// The files it was started with.
    pub(crate) files: Vec<PathBuf>,
}

/// Has Qt's event loop run a turn of the store (0003 D4; 0004 D5.3).
#[derive(Debug, Clone, Copy)]
pub struct KdeStoreWaker(KdeUiThreadWaker);

impl UiThreadWaker for KdeStoreWaker {
    /// `QCoreApplication::postEvent`: any thread, and never runs the turn itself.
    fn wake(&self) {
        self.0.wake();
    }
}

/// Starts Qt and KDE on this thread, which is from now on the UI thread and must be the
/// main one, and takes the app's name on the session bus.
///
/// **It may not return**: if the app is running already, this process hands its
/// `arguments` over to that one and ends with status 0. So call it before anything else
/// is started.
///
/// # Errors
///
/// If this process has a KDE application already, or Qt cannot be given `arguments`.
pub fn start_kde(definition: &'static AppDefinition, arguments: impl IntoIterator<Item = OsString>) -> Result<KdeStartedApplication, KdeStartError> {
    report_as(definition.component);
    let identity = &definition.identity;
    let application = KdeApplication::new(
        KdeApplicationIdentity {
            component_name: definition.component,
            translation_domain: definition.component,
            display_name: identity.display_name,
            version: identity.version,
            short_description: identity.summary,
            licence: identity.licence,
            copyright: identity.copyright,
            homepage: identity.website,
            authors: identity.credits,
            organization_domain: &organization_domain(identity.id),
            desktop_file_name: identity.id,
            bug_address: identity.issue_tracker,
        },
        arguments,
    )?;

    let shell = KdeShellSlot::default();
    let (for_starts, for_urls, for_turns) = (Rc::clone(&shell), Rc::clone(&shell), Rc::clone(&shell));
    let handlers = KdeBusHandlers {
        activated: Box::new(move |ui, KdeActivation { arguments, working_directory }| {
            if let Some(shell) = for_starts.get().and_then(Weak::upgrade) {
                let files = files_among(arguments.into_iter().map(OsString::from), Path::new(&working_directory));
                shell.started_again(ui, files);
            }
        }),
        open_requested: Box::new(move |_ui, urls| {
            if let Some(shell) = for_urls.get().and_then(Weak::upgrade) {
                shell.open_files(urls.iter().filter_map(|url| path_of_url(url)));
            }
        }),
    };
    // One process, whose store knows every open document: a second start asks the first.
    if let Err(problem) = application.register_on_bus(KdeInstancePolicy::Unique, handlers) {
        report(format_args!("{problem}. The app goes on; each start of it is then a process of its own"));
    }

    let waker = KdeUiThreadWaker::new(application.ui(), move |ui| {
        if let Some(shell) = for_turns.get().and_then(Weak::upgrade) {
            shell.run_turn(ui);
        }
    });

    let files = match std::env::current_dir() {
        Ok(directory) => files_among(application.arguments(), &directory),
        Err(problem) => {
            report(format_args!("the working directory cannot be found ({problem}), so files named relative to it are not opened"));
            files_among(application.arguments(), Path::new(""))
        }
    };
    Ok(KdeStartedApplication { application, waker, shell, files })
}

impl KdeStartedApplication {
    /// What the store is to be made with. A turn asked for before
    /// [`realise_kde`](crate::realise_kde) waits for the event loop, and so for that.
    pub fn waker(&self) -> KdeStoreWaker {
        KdeStoreWaker(self.waker)
    }}

/// `KAboutData` wants the domain and the component apart, and joins them again for the
/// app's bus name: `me.example.Shells` is under `example.me`.
fn organization_domain(id: &str) -> String {
    let mut labels: Vec<&str> = id.split('.').rev().collect();
    if labels.len() > 1 {
        labels.remove(0);
    }
    labels.join(".")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ids_domain_is_what_is_before_its_last_label_the_right_way_round() {
        assert_eq!(organization_domain("org.kde.ark"), "kde.org");
        assert_eq!(organization_domain("me.example.deep.Shells"), "deep.example.me");
    }
}
