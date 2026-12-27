//! What an earlier run of the app left behind, from the journal on the disk to what a person is told of it
//! (0033 section 6).

use std::fs::{self, File};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use archiver_core::{ArchiverComposition, sweep_into};
use archiver_definition::ARCHIVER;
use diogenes_job_host::{InProcessJobHost, JobHostConfig};
use diogenes_store::job::{JobSweepFinding, JobWireOsString};
use diogenes_store::testing::{CountingWaker, RecordingSettingStorage, RecordingSink};
use diogenes_store::{Intent, SettingDefaults, StoreDiagnostic, StoreLeftoverStanding};
use diogenes_ui_model::Platform;

#[test]
fn what_an_earlier_run_left_is_told_and_logged() {
    let state = std::env::temp_dir().join(format!("diogenes-archiver-core-{}-swept", std::process::id()));
    let journals = state.join("jobs");
    fs::create_dir_all(&journals).unwrap();
    // A disk that is not there: since yesterday, and for half a year.
    let missing = state.join("a disk in a drawer");
    let staging = |job: u128| missing.join(format!(".diogenes-staging-{job:032x}"));
    for (job, days) in [(1_u128, 1), (2, 180)] {
        let journal = journals.join(format!("{job:032x}.journal"));
        let staging = staging(job);
        let os = JobWireOsString::from_os_str(staging.as_os_str());
        let units = match &os {
            JobWireOsString::Unix(bytes) => format!(r#"{{"Unix":{bytes:?}}}"#),
            JobWireOsString::Windows(units) => format!(r#"{{"Windows":{units:?}}}"#),
        };
        fs::write(&journal, format!(r#"{{"job":"{job:032x}","places":[{{"os":{units}}}]}}"#)).unwrap();
        let written = SystemTime::now() - Duration::from_secs(days * 24 * 60 * 60);
        File::options().write(true).open(&journal).unwrap().set_modified(written).unwrap();
    }
    fs::write(journals.join(format!("{:032x}.journal", 3)), "no journal").unwrap();

    let config = JobHostConfig { state_directory: Some(state.clone()), ..Default::default() };
    let store = ArchiverComposition::new(Platform::Kde, SettingDefaults::as_declared(&ARCHIVER, Platform::Kde), Arc::new(CountingWaker::default()), Arc::new(InProcessJobHost::new()), Box::new(RecordingSettingStorage::default())).start();
    sweep_into(store.inbox(), &config);
    let findings = || {
        let finding = |said: &StoreDiagnostic| if let StoreDiagnostic::EarlierRunSwept(finding) = said { Some(finding.clone()) } else { None };
        store.with(|store| store.diagnostics().filter_map(finding).collect::<Vec<_>>())
    };
    let began = Instant::now();
    while findings().len() < 3 {
        assert!(began.elapsed() < Duration::from_secs(60), "{:?}", findings());
        std::thread::sleep(Duration::from_millis(1));
        store.run_turn(&mut RecordingSink::default());
    }
    assert!(findings().iter().any(|finding| matches!(finding, JobSweepFinding::NotUnderstood { .. })), "{:?}", findings());

    let mut told = store.with(|store| store.view().leftovers().to_vec());
    told.sort_by_key(|left| left.standing == StoreLeftoverStanding::GivenUp);
    let expected = [(StoreLeftoverStanding::FolderNotThere, 1), (StoreLeftoverStanding::GivenUp, 2)];
    let named: Vec<_> = told.iter().map(|left| (left.standing, left.places.iter().map(|place| place.os.to_os_string().unwrap()).collect::<Vec<_>>())).collect();
    assert_eq!(named, expected.map(|(standing, job)| (standing, vec![staging(job).into_os_string()])));

    told.iter().for_each(|left| store.dispatch(Intent::LeftoverPutAway { leftover: left.id }));
    assert!(store.with(|store| store.view().leftovers().is_empty()));
    fs::remove_dir_all(&state).unwrap();
}
