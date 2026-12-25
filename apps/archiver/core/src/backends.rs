//! Which backend opens which archive (0007 D4).

use diogenes_archive_model::{
    ArchiveContainer, ArchiveFormat, BackendCandidate, BackendExclusion, BackendId, BackendRule, BackendRuleId, BackendRuleOrigin, BackendRuleScope,
};

/// The orders in which backends are tried, and which are not to be.
///
/// `Default` is what the archiver ships. To say otherwise, add a rule: a user's
/// setting outranks what is shipped, and a job's own rule outranks both
/// ([`BackendRuleOrigin`]), so nothing shipped has to be taken out. Every rule has
/// to say `because`, which is shown to whoever asks why their archive was opened by
/// what opened it.
///
/// Today's two rules are the same on every platform. 0007 D4 has more, and in data
/// files, one for each platform; they come with the backends they are about
/// (roadmap milestone M6), because a rule that names a backend nobody has written
/// would tell everyone with a damaged zip about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiverBackendRules {
    /// Exactly one governs each archive: the highest origin, then the most specific
    /// scope, then the first in this list.
    pub rules: Vec<BackendRule>,
    /// Who is not to be used, whatever a rule says.
    pub exclusions: Vec<BackendExclusion>,
}

impl Default for ArchiverBackendRules {
    fn default() -> Self {
        Self { rules: vec![zip(), anything_else()], exclusions: Vec::new() }
    }
}

fn zip() -> BackendRule {
    BackendRule {
        id: BackendRuleId("any.zip".to_owned()),
        when: BackendRuleScope { format: Some(ArchiveFormat { container: ArchiveContainer::Zip, filters: Vec::new() }), ..Default::default() },
        order: vec![backend("rust-zip")],
        because: "it gives names as they are stored and reaches any entry by itself, behaves the same on every platform, \
                  and reads files from strangers in a memory-safe language"
            .to_owned(),
        origin: BackendRuleOrigin::ShippedDefault,
    }
}

/// For a file that nothing recognises, and one that is recognised for something else
/// than a zip.
///
/// Without this rule nobody is asked about either (0014 item 4.5), and both come to
/// the same words: there is nothing here for "this kind of archive". That is wrong of
/// a letter, a picture or a download that stopped before it began, which are no
/// archive of any kind. With it each reader is asked, and its answer, "not a format I
/// read" or "not one I offer", is what the person is told, with something to do that
/// fits.
///
/// It is also right for the backends to come. Recognising a file by a few of its bytes
/// is a guess (0007 D4.2), and a library that knows forty formats knows better; its
/// place is at the end of this order.
fn anything_else() -> BackendRule {
    BackendRule {
        id: BackendRuleId("any.anything-else".to_owned()),
        when: BackendRuleScope::default(),
        order: vec![backend("rust-zip")],
        because: "what a file is was only guessed from a few of its bytes, so every reader is asked before it is given up on".to_owned(),
        origin: BackendRuleOrigin::ShippedDefault,
    }
}

fn backend(id: &str) -> BackendCandidate {
    BackendCandidate::Backend(BackendId(id.to_owned()))
}
