//! The three commands that keep the KDE binding honest (0004 D2, D4):
//! `kde-vendor`, `kde-bindings` and `kde-check`. They share this directory
//! because one roadmap package, M1.M, owns all three.

pub mod bindings;
pub mod check;
pub mod vendor;
