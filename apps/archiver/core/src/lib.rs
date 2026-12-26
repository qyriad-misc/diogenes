//! The archive manager's behaviour, with no toolkit (0009 D4; 0001 A4): what
//! each of its operations does, and who carries out what they cause.
//!
//! | | |
//! |---|---|
//! | [`ArchiverApplication`] | what each operation is for, what it starts, what it refuses and why. Called by the store, inside `update` |
//! | [`ArchiverEffectExecutor`] | does what `update` asked for: starts jobs, tells them things, has rows derived |
//! | [`ArchiverBackendRules`] | which backend opens which archive, with the reasons |
//! | [`ArchiverFactSource`] | what is told of an archive and of what is selected in it, beside the list and in Properties |
//! | [`LocalWallClock`] | what "14:30" in an archive means on this machine |
//! | [`sweep_into`] | what jobs of an earlier run left behind, told to the store |
//! | [`ArchiverComposition`] | all of it joined to the store. **A platform's program begins here** |
//!
//! `application` runs on the UI thread and is held to the store's deny-lists; the
//! rest is outside that module and is not (0011 D8.5).
//!
//! To see it work without a window:
//!
//! ```sh
//! cargo run -p archiver-core --example headless -- some.zip
//! ```

#![deny(missing_docs)]

mod application;
mod backends;
mod composition;
mod effects;
mod facts;
mod job_preparation;
mod sweep;
mod wall_clock;

pub use application::ArchiverApplication;
pub use backends::ArchiverBackendRules;
pub use composition::{ArchiverComposition, archiver_presentation, archiver_state};
pub use effects::ArchiverEffectExecutor;
pub use facts::ArchiverFactSource;
pub use sweep::sweep_into;
pub use wall_clock::LocalWallClock;
