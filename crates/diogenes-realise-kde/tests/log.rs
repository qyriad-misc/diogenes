//! What the jobs' log writes, and when: nothing until somebody asks for it by the name that the plan gives it (`KdeLogPlan`; 0033
//! section 2), on the real Qt. `cargo test -p diogenes-realise-kde` in the dev shell. Offscreen, as `collection.rs`.
//!
//! What is compared is what a process prints, so this program starts itself: once for each thing somebody may have asked for.

#[cfg(target_os = "linux")]
#[path = "common/app.rs"]
mod app;

#[cfg(target_os = "linux")]
fn main() {
    if std::env::var_os(linux::IS_THE_APP).is_some() {
        return linux::be_the_app();
    }
    linux::compare();
}

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
mod linux {
    use std::process::{Command, Stdio};

    use diogenes_plan::kde::KdeActionEffect;
    use diogenes_store::testing::{OPERATION_OPEN, RecordingApplication, RecordingExecutor, SYNTHETIC_APP, job_remarks};
    use diogenes_store::{Effect, Intent};
    use diogenes_ui_model::{ActionDeclaration, ActionEffect, AppDefinition, AppIdentityDeclaration, BrowserSceneDeclaration, SceneDeclaration};

    use crate::app::{QUIT, SCENE, open_from_outside, plan, settle, start_with};

    pub const IS_THE_APP: &str = "DIOGENES_LOG_TEST_IS_THE_APP";

    static DEFINITION: AppDefinition = AppDefinition {
        component: "log",
        identity: AppIdentityDeclaration::new("org.example.Log"),
        actions: &[ActionDeclaration { effect: ActionEffect::RoleDefined, ..ActionDeclaration::new(QUIT) }],
        scenes: &[SceneDeclaration::Browser(BrowserSceneDeclaration::new(SCENE))],
        ..SYNTHETIC_APP
    };

    /// A job says two things, one of which would do something to a terminal, and the app makes a mistake.
    pub fn be_the_app() {
        let executor = RecordingExecutor::default();
        let application = RecordingApplication { lists_for: Some(OPERATION_OPEN), ..Default::default() };
        // Kept: the app has to be there for its turns.
        let (ui, _app, store) = start_with(&DEFINITION, plan(KdeActionEffect::CloseWindow), application, executor.clone());
        open_from_outside(ui, &store, &["/shore.zip"]);
        let job = executor.take().into_iter().find_map(|effect| if let Effect::StartJob(request) = effect { Some(request.id) } else { None }).expect("an archive that is opened is listed");
        for remark in ["the tide", "the \u{1b}[31mebb"] {
            store.inbox().post(job_remarks(job, remark));
            settle(ui);
        }
        store.dispatch(Intent::EndedJobPutAway { job });
        settle(ui);
        // Nothing new, and so nothing is told again.
        settle(ui);
    }

    /// The lines that the app prints with these rules, by which of three things they are about.
    fn printed(rules: Option<&str>) -> (Vec<String>, usize) {
        let settings = std::env::temp_dir().join(format!("diogenes-log-test-{}", std::process::id()));
        std::fs::create_dir_all(&settings).expect("there is room for a test's files");
        let mut app = Command::new(std::env::current_exe().expect("this program is a file"));
        app.env(IS_THE_APP, "1").env("XDG_CONFIG_HOME", &settings).env_remove("QT_LOGGING_RULES").stdin(Stdio::null());
        if std::env::var_os("QT_QPA_PLATFORM").is_none() {
            app.env("QT_QPA_PLATFORM", "offscreen");
        }
        // Qt writes to the journal instead if nobody seems to be looking, as a pipe does not.
        app.env("QT_FORCE_STDERR_LOGGING", "1");
        app.envs(rules.map(|rules| ("QT_LOGGING_RULES", rules)));
        let ended = app.output().expect("this program can be started");
        std::fs::remove_dir_all(&settings).expect("the directory is this test's own");
        let printed = String::from_utf8_lossy(&ended.stderr).into_owned();
        assert!(ended.status.success(), "{printed}");
        let of_the_job = printed.lines().filter(|line| line.contains("reports:")).map(str::to_owned).collect();
        (of_the_job, printed.lines().filter(|line| line.contains("has not ended")).count())
    }

    pub fn compare() {
        const MISTAKE: usize = 1;
        // The mistake is told whatever somebody asks for: it is no job's.
        assert_eq!(printed(None), (vec![], MISTAKE));
        assert_eq!(printed(Some("org.example.Other.debug=true")), (vec![], MISTAKE));
        let (lines, mistakes) = printed(Some("org.example.Test.debug=true"));
        let [tide, ebb] = &lines[..] else { panic!("each is told once: {lines:?}") };
        assert!(tide.starts_with("org.example.Test: ") && tide.contains("the tide"), "{tide}");
        assert!(ebb.contains("ebb") && !ebb.contains('\u{1b}'), "{ebb:?}");
        assert_eq!(mistakes, MISTAKE);
        println!("ok  a job's remarks are in the log for whoever asks for it by its name, and for nobody else");
    }
}
