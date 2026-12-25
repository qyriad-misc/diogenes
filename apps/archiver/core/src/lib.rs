//! The archive manager's behaviour, with no toolkit (0009 D4; 0001 A4): what
//! each of its operations does ([`ArchiverApplication`]).
//!
//! `application` is called by the store inside `update`, on the UI thread, and is
//! held to the store's deny-lists; the wiring of effects, which follows, is outside
//! that module and is not (0011 D8.5).

#![deny(missing_docs)]

mod application;

pub use application::ArchiverApplication;
