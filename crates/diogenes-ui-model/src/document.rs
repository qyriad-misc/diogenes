//! The kinds of document an app works on.

use crate::{DocumentKindId, NounPhrase, PlatformSet};

/// A kind of document the app opens, shows and changes: "archive".
///
/// Its content types tell each platform which files the app is for; they
/// become `CFBundleDocumentTypes`, `MimeType=` and Windows file associations
/// (0002 D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentKindDeclaration {
    /// Which kind this is.
    pub id: DocumentKindId,
    /// What a user calls one of them, and several.
    pub noun: NounPhrase,
    /// The file types that are this kind of document.
    pub content_types: &'static [ContentTypeDeclaration],
    /// When a change reaches the file.
    pub commit_policy: DocumentCommitPolicy,
    /// Where the kind exists at all (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl DocumentKindDeclaration {
    /// A kind with no file types yet, written through. Its noun must be stated.
    pub const fn new(id: DocumentKindId) -> Self {
        Self {
            id,
            noun: NounPhrase::UNSTATED,
            content_types: &[],
            commit_policy: DocumentCommitPolicy::WriteThrough,
            offered_on: PlatformSet::ALL,
        }
    }
}

/// When an edit to a document reaches its file (0006 D1.2).
///
/// It decides what the platform may show about unsaved work: with
/// `WriteThrough` there is never any. There is one member in v1. A staged
/// policy is added by the decision that implements it, not reserved in advance
/// (0006 Deferred 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentCommitPolicy {
    /// At once: every change is a job that replaces the file (0008).
    WriteThrough,
}

/// One type of file, in each of the ways platforms name file types.
///
/// Stated in all of them, because no platform's name can be computed from
/// another's: Linux desktops match by MIME type, macOS by uniform type
/// identifier, Windows by extension.
///
/// **No ruling fixes this shape** (0002 "Amendments", G3); 0002 D1 says only
/// what it has to yield.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContentTypeDeclaration {
    /// The MIME type: "application/zip".
    pub mime_type: &'static str,
    /// The macOS uniform type identifier: "public.zip-archive". `None` says
    /// that none is known, not that macOS should not open such files.
    pub uniform_type_identifier: Option<&'static str>,
    /// File name extensions without the dot, the usual one first: "zip".
    pub extensions: &'static [&'static str],
    /// Where the app is offered for such files (0001 D1.3).
    pub offered_on: PlatformSet,
}

impl ContentTypeDeclaration {
    /// A type known only by its MIME type, everywhere.
    pub const fn new(mime_type: &'static str) -> Self {
        Self { mime_type, uniform_type_identifier: None, extensions: &[], offered_on: PlatformSet::ALL }
    }
}
