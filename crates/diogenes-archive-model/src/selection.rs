//! Which backend does the work, why, and why not the others (0007 D4).
//!
//! Selection is an ordered chain, resolved by attempting to open the archive,
//! and recorded. Everything here is made so that "why was this backend used?"
//! has an answer in one sentence.

use serde::{Deserialize, Serialize};

use crate::{
    ArchiveAppleDoublePresence, ArchiveDelegateId, ArchiveDelegateTerms, ArchiveEncryptionScheme, ArchiveFormat, ArchiveListingSeal,
    ArchiveSessionFacts, ArchiveVerb, BackendBuildIdentity, BackendCandidate, EntryCompressionMethod, JobArchiveFingerprint,
};

/// An order in which to try candidates, and where it applies (0007 D4).
///
/// One rule governs a resolution: highest `origin`, then most specific scope,
/// then file order. Orders are never merged, so the explanation is always
/// "this rule, this order, because …" (D4.1). To forbid a candidate there is
/// [`BackendExclusion`]; leaving it out of an order is not that.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackendRule {
    pub id: BackendRuleId,
    pub when: BackendRuleScope,
    /// Total order; the first that opens wins.
    pub order: Vec<BackendCandidate>,
    /// Mandatory; shown verbatim.
    pub because: String,
    pub origin: BackendRuleOrigin,
}

/// "linux.rar.read", "macos.zip-appledouble.extract-all" (0007 D4).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct BackendRuleId(pub String);

/// Where a rule or an exclusion applies (0007 D4). Each part is optional and
/// `None` means any; the more that are `Some`, the more specific. `Default` is
/// "everywhere".
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackendRuleScope {
    pub platform: Option<BackendRulePlatform>,
    pub format: Option<ArchiveFormat>,
    pub verb: Option<ArchiveVerb>,
    pub facts: Option<BackendFactsPredicate>,
}

/// The platforms 0007 D4's tables of default orders have a column for.
///
/// Its own type although `diogenes-ui-model` has a `Platform`: this crate is in
/// the worker's closure and depends on `diogenes-job-model` alone (0012 "The
/// crates"). `diogenes-store`, which sees both, has the one conversion, an
/// exhaustive `match` (0014 item 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BackendRulePlatform {
    Macos,
    Windows,
    Kde,
    Gnome,
}

/// A condition on what is already known about an open document (0007 D4). No
/// ruling fixes this shape: this is the one condition a shipped rule uses. If
/// nothing is known, no condition holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BackendFactsPredicate {
    /// The findings about all entries are known, and `apple_double != None`. While nobody has
    /// gone through the entries it does not hold (0037 item 7).
    CarriesAppleDouble,
}

/// Who made a rule. Later variants win: `ShippedDefault < UserSetting <
/// Automation < JobOverride` (0007 D4), and `Ord` says the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum BackendRuleOrigin {
    ShippedDefault,
    UserSetting,
    Automation,
    JobOverride,
}

/// "Do not use this one here, because …" (0007 D4). Separate from a rule's
/// order so that forbidding is always deliberate and always explained.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackendExclusion {
    pub candidate: BackendCandidate,
    pub scope: BackendRuleScope,
    pub because: String,
    pub origin: BackendExclusionOrigin,
}

/// Who forbade a candidate (0007 D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BackendExclusionOrigin {
    Rule(BackendRuleOrigin),
    /// It crashed, or failed its self-test (0007 D4.6).
    HealthLedger,
    /// This way of shipping the app does not allow it: system libarchive in an
    /// App Store build.
    Distribution,
}

/// 0008's `JobSpec.backend`: which candidates to try. Built WITHOUT touching
/// the archive; executed in the worker during `Planning` (0007 D4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[expect(clippy::large_enum_variant, reason = "as 0007 D4 writes it; there is one per job, so its size costs nothing")]
pub enum BackendChoice {
    /// The first candidate that opens the archive, in the order of the one rule
    /// that governs.
    ///
    /// Which one that is depends on the format, and nobody knows an existing
    /// archive's format until the worker has looked at it. So `rules` is every
    /// rule that could still govern, highest precedence first (D4.1), and the
    /// worker, having sniffed, takes [`governing_rule`]. Everything else a scope
    /// asks about is settled already. One rule still governs; orders are never
    /// merged (0014 item 4).
    Chain { rules: Vec<BackendRule>, exclusions: Vec<BackendExclusion> },
    /// The backend that made the listing the job's entries come from, and no
    /// other: "list with one, extract with another" cannot be asked for (D4.3).
    /// `hand_off` is the one sanctioned exception, and it is verified (D4.4).
    Pinned { seal: ArchiveListingSeal, hand_off: Option<BackendRule>, exclusions: Vec<BackendExclusion> },
    /// A platform facility does the whole verb; if it refuses or fails,
    /// `otherwise`, recorded (D4.5).
    Delegate { delegate: ArchiveDelegateId, rule: BackendRule, otherwise: Box<BackendChoice> },
}

/// The answer to "why was this backend used?" (0007 D4). In every job's event
/// stream, in the document's small state, and in automation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackendResolution {
    pub chosen: BackendCandidate,
    pub build: BackendBuildIdentity,
    /// `None` for a delegate with no session.
    pub facts: Option<ArchiveSessionFacts>,
    /// In order, with the candidate's own text.
    pub passed_over: Vec<(BackendCandidate, BackendRefusal)>,
    /// The rule whose order put `chosen` where it was. `None`: no rule did. The
    /// listing's own backend serves the jobs on its entries (D4.3; 0014 item 4).
    pub governed_by: Option<BackendRule>,
    pub hand_off: Option<BackendHandOff>,
}

/// A job that ran on another backend than the one its entries were listed by
/// (0007 D4.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackendHandOff {
    pub from: ArchiveListingSeal,
    /// What the sealing backend said.
    pub why: BackendRefusal,
    /// How many entries matched exactly one of the new session's: all of them,
    /// or there is no hand-off.
    pub verified: u64,
}

/// Why one candidate will not do. Candidate-level: the chain continues (0007
/// D4). A failure of the *source*, such as an I/O error, is not one of these
/// and stops the chain, since another backend would meet it too: in
/// `diogenes-archive`, `BackendAttemptError` has a variant for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackendRefusal {
    /// The facility was looked for on this machine and not found.
    Absent { looked_for: String, error: String },
    /// This build does not carry the candidate, whatever the machine has: a
    /// feature is off, or it is not of this platform (0012 C3).
    NotInThisBuild { because: String },
    /// Its declared offer rules it out; it was not asked (0007 D2).
    NotOffered { verb: ArchiveVerb, format: ArchiveFormat },
    NotThisFormat,
    /// `at` is an offset in the archive.
    Malformed { what: String, at: Option<u64> },
    /// The archive needs something this backend lacks.
    Unsupported(ArchiveFeature),
    /// The candidate failed for a reason of its own, which says nothing about
    /// the archive: a library ran out of memory, a service it relies on did not
    /// answer. `what` is in its own words (0016 item 1).
    Failed { what: String },
    SelfTestFailed { format: ArchiveFormat, failure: String },
    /// It has killed a worker on this archive, or on others like it. Boxed,
    /// here and nowhere else, because this is the error of every method that
    /// opens an archive and a strike alone is twice the size of the next variant.
    Quarantined(Box<BackendStrike>),
    Excluded(BackendExclusion),
    /// Foreign code is not run inside the app (0007 D4.8).
    NeedsWorkerIsolation,
    NeedsLocalPath,
    TermsUnacceptable { terms: ArchiveDelegateTerms, why: String },
}

/// Something an archive needs of its reader. No ruling fixes this shape: the
/// kinds 0007's briefs name, and room for a backend's own words.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchiveFeature {
    Method(EntryCompressionMethod),
    Encryption(ArchiveEncryptionScheme),
    MultiVolume,
    Other(String),
}

/// One worker death that was this candidate's doing (0007 D4.6). No ruling
/// fixes this shape: the parts are the keys that section counts strikes by.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BackendStrike {
    pub candidate: BackendCandidate,
    /// A changed build starts clean.
    pub build: BackendBuildIdentity,
    pub archive: JobArchiveFingerprint,
    /// Two archives of one format quarantine the candidate for that format.
    /// `None` if the worker died before the format was known to the host.
    pub format: Option<ArchiveFormat>,
}

/// What a job wants of a backend, as far as the caller knows (0014 item 4):
/// what a [`BackendRuleScope`] can ask about, apart from the facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackendChoiceRequest {
    pub platform: BackendRulePlatform,
    pub verb: ArchiveVerb,
    /// The format to create. `None` for an archive that exists, whose format is
    /// in what is known of the document or is the worker's to find out. Never a
    /// guess from a file name: the worker has the name too, and the file.
    pub format: Option<ArchiveFormat>,
}

/// What the store remembers about how a document's archive is read. No ruling
/// fixes this shape; it is the three things 0007 "Consequences" (0003) has the
/// store keep.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveDocumentBackendState {
    pub seal: ArchiveListingSeal,
    pub facts: ArchiveSessionFacts,
    /// Of the document's latest job, which need not be the one that listed it.
    pub resolution: BackendResolution,
}

/// Fills `JobSpec.backend` (0007 D4). Pure, no I/O: the UI process and
/// automation both call it, so the same request gets the same choice.
///
/// `rules` in file order. `known` is what earlier jobs learnt about the
/// document; without it no rule about facts applies and nothing can be pinned.
///
/// The format counts as known if it is to be created, or if `known` has it and
/// the verb is not `List`, since a file is listed again because it may be
/// another file now. A rule that needs a format is left out if it is known to be
/// another, and kept in [`BackendChoice::Chain`] if it is not known.
/// [`BackendChoice::Delegate`] is chosen only when it is known; a delegate in the
/// order of a chain is reached there, by the worker, on D4.5's terms.
/// `Delegate` has no room for exclusions, so an excluded delegate is not chosen.
///
/// # Where the doc of the types leaves something open
///
/// - `known` counts for nothing when the verb is `List`, for the reason above,
///   or `Create`, which is about another archive: no fact holds, and nothing is
///   pinned.
/// - A delegate is chosen if it is the first candidate of the governing rule's
///   order that is not excluded, and the verb is one a delegate performs
///   (`ExtractAll`, `Create`; `ArchiveWholeVerb`). Several in a row are nested, so
///   each has the next as its `otherwise`. What follows is reached through the
///   innermost: the pinned backend, or the chain, whose rule is the whole rule
///   as written and names the delegates again. A worker that comes to it that
///   way has tried them.
/// - `hand_off` is the governing rule as written, the pinned backend included.
/// - Exclusions that cannot apply are left out, by the same test as rules, so
///   the worker has only their format left to compare.
pub fn choose_backend(
    request: &BackendChoiceRequest,
    rules: &[BackendRule],
    exclusions: &[BackendExclusion],
    known: Option<&ArchiveDocumentBackendState>,
) -> BackendChoice {
    let known = known.filter(|_| !matches!(request.verb, ArchiveVerb::List | ArchiveVerb::Create));
    let format = request.format.as_ref().or(known.map(|known| &known.facts.format));
    let could_apply = |scope: &BackendRuleScope| {
        let BackendRuleScope { platform, format: wanted, verb, facts } = scope;
        platform.is_none_or(|platform| platform == request.platform)
            && verb.is_none_or(|verb| verb == request.verb)
            && facts.is_none_or(|predicate| known.is_some_and(|known| predicate.holds(&known.facts)))
            && match (wanted, format) {
                (Some(wanted), Some(format)) => wanted == format,
                (None, _) | (_, None) => true,
            }
    };

    let exclusions: Vec<BackendExclusion> = exclusions.iter().filter(|exclusion| could_apply(&exclusion.scope)).cloned().collect();
    let mut rules: Vec<BackendRule> = rules.iter().filter(|rule| could_apply(&rule.when)).cloned().collect();
    // Stable, so what ties stays in file order.
    rules.sort_by_key(|rule| std::cmp::Reverse((rule.origin, rule.when.specificity())));
    if format.is_some() {
        rules.truncate(1);
    }
    let governing = format.and(rules.first()).cloned();

    let excluded: Vec<BackendCandidate> = exclusions.iter().map(|exclusion| exclusion.candidate.clone()).collect();
    let without_delegate = match known {
        Some(known) => BackendChoice::Pinned { seal: known.seal.clone(), hand_off: governing.clone(), exclusions },
        None => BackendChoice::Chain { rules, exclusions },
    };

    let Some(rule) = governing.filter(|_| matches!(request.verb, ArchiveVerb::ExtractAll | ArchiveVerb::Create)) else {
        return without_delegate;
    };
    let leading: Vec<&ArchiveDelegateId> = rule
        .order
        .iter()
        .filter(|candidate| !excluded.contains(candidate))
        .map_while(|candidate| match candidate {
            BackendCandidate::Delegate(delegate) => Some(delegate),
            BackendCandidate::Backend(_) => None,
        })
        .collect();
    leading.into_iter().rev().fold(without_delegate, |otherwise, delegate| BackendChoice::Delegate {
        delegate: delegate.clone(),
        rule: rule.clone(),
        otherwise: Box::new(otherwise),
    })
}

impl BackendRuleScope {
    /// How many things it asks about (0007 D4.1).
    fn specificity(&self) -> usize {
        let Self { platform, format, verb, facts } = self;
        [platform.is_some(), format.is_some(), verb.is_some(), facts.is_some()].into_iter().filter(|asked| *asked).count()
    }
}

impl BackendFactsPredicate {
    fn holds(self, facts: &ArchiveSessionFacts) -> bool {
        match self {
            Self::CarriesAppleDouble => facts.contents.known().is_some_and(|findings| findings.apple_double != ArchiveAppleDoublePresence::None),
        }
    }
}

/// The rule that governs an archive of this `format`: the first that does not
/// ask for another. `rules` as [`BackendChoice::Chain`] carries them. `None`: no
/// rule speaks of this format, so nothing is tried.
///
/// The last step of D4.1, apart from the rest because it alone needs to know
/// what the archive is (0014 item 4).
pub fn governing_rule<'r>(rules: &'r [BackendRule], format: &ArchiveFormat) -> Option<&'r BackendRule> {
    rules.iter().find(|rule| rule.when.format.as_ref().is_none_or(|wanted| wanted == format))
}
