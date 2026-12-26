//! Which backend opens the archive: found by trying, in the order of the one
//! rule that governs, with the reason for each that was passed over (0007 D4).

use diogenes_archive::{ArchiveCandidateSet, ArchiveSession, ArchiveSource, BackendAttemptError};
use diogenes_archive_model::{
    ArchiveAnomaly, ArchiveContainer, ArchiveFormat, ArchiveOpenOptions, ArchiveVerb, BackendBuildIdentity, BackendCandidate, BackendChoice, BackendCodeKind,
    BackendExclusion, BackendFormatOffer, BackendReadOffer, BackendRefusal, BackendResolution, BackendRule, BackendRuleOrigin, governing_rule,
};
use diogenes_job_model::{JobIsolation, JobWirePath};
use diogenes_job_proto::{JobDiagnostic, JobError};

use crate::pipeline::stage::{JobStage, JobStop};

/// An archive, what is wanted of it, and how it may be opened.
#[derive(Debug)]
pub(crate) struct ArchiveToOpen<'a> {
    pub(crate) archive: &'a JobWirePath,
    pub(crate) source: &'a dyn ArchiveSource,
    /// What sniffing found, or `None`.
    pub(crate) format: Option<ArchiveFormat>,
    pub(crate) options: &'a ArchiveOpenOptions,
    /// `List`, or one of those that read entries.
    pub(crate) verb: ArchiveVerb,
    /// Where the job runs, as the host decided it.
    pub(crate) isolation: Option<JobIsolation>,
}

/// Tries candidates until one opens the archive (0007 D4.2).
///
/// A refusal is recorded and the next is tried; whatever else an attempt says
/// ends the job, and is believed (0016 item 1). An archive that is disputed ends it
/// too: a later candidate would open it by not looking, and "refused" would be true
/// on Windows alone, where there is no other (0024). Each refusal is a
/// `BackendPassedOver` too, as it happens: a job that then stops has no
/// `Planned`, and would otherwise not say whom it had asked before.
///
/// `BackendAttempting` precedes the first call to a candidate, which is
/// `presence`, and not only `open` (0022 item 4, which amends 0007 D4.2). That is
/// what loads a library, and if it dies there the host would blame the candidate
/// before it: a false strike (0014 "Why", 2).
pub(crate) fn open_archive(
    wanted: &ArchiveToOpen<'_>,
    choice: &BackendChoice,
    candidates: &ArchiveCandidateSet,
    stage: &JobStage,
) -> Result<(Box<dyn ArchiveSession>, BackendResolution), JobStop> {
    let sniffed = wanted.format.clone().unwrap_or_else(unrecognised);
    let mut passed_over: Vec<(BackendCandidate, BackendRefusal)> = Vec::new();

    for attempt in attempts(choice, &sniffed) {
        stage.cx.checkpoint()?;
        match try_to_open(&attempt, wanted, &sniffed, candidates, stage) {
            Ok((session, build)) => {
                let mut facts = session.facts().clone();
                facts.anomalies.extend(passed_over.iter().filter_map(|(refused_by, refusal)| match refusal {
                    BackendRefusal::Malformed { what, .. } => {
                        Some(ArchiveAnomaly::OpenedLeniently { refused_by: refused_by.clone(), text: what.clone() })
                    }
                    _ => None,
                }));
                let resolution = BackendResolution {
                    chosen: attempt.candidate,
                    build,
                    facts: Some(facts),
                    passed_over,
                    governed_by: attempt.rule.cloned(),
                    hand_off: None,
                };
                return Ok((session, resolution));
            }
            Err(BackendAttemptError::Refused(refusal)) => {
                stage.cx.note(JobDiagnostic::BackendPassedOver { candidate: attempt.candidate.clone(), refusal: refusal.clone() });
                passed_over.push((attempt.candidate, refusal));
            }
            Err(BackendAttemptError::Cancelled) => return Err(JobStop::Cancelled),
            Err(BackendAttemptError::Io { site, error }) => return Err(JobError::Io { site, error }.into()),
            Err(BackendAttemptError::Disputed(dispute)) => {
                let (archive, asked) = (wanted.archive.clone(), wanted.options.reading);
                return Err(JobError::ArchiveDisputed { archive, by: attempt.candidate, asked, dispute }.into());
            }
            Err(BackendAttemptError::PasswordRequired) => {
                return Err(JobError::PasswordRequired { archive: wanted.archive.clone(), for_entry: None }.into());
            }
        }
    }

    Err(JobError::NoBackendAccepted { archive: wanted.archive.clone(), passed_over }.into())
}

type OpenedByBackend = (Box<dyn ArchiveSession>, BackendBuildIdentity);

fn try_to_open(
    attempt: &BackendAttempt<'_>,
    wanted: &ArchiveToOpen<'_>,
    sniffed: &ArchiveFormat,
    candidates: &ArchiveCandidateSet,
    stage: &JobStage,
) -> Result<OpenedByBackend, BackendAttemptError> {
    if let Some(exclusion) = attempt.excluded_by {
        return Err(BackendRefusal::Excluded(exclusion.clone()).into());
    }
    let not_offered = || BackendRefusal::NotOffered { verb: wanted.verb, format: sniffed.clone() };
    let backend = match &attempt.candidate {
        BackendCandidate::Backend(id) => candidates.backend(id)?,
        BackendCandidate::Delegate(id) => {
            candidates.delegate(id)?;
            // It does whole verbs, which a listing is not (0007 D1), and nobody hands one
            // to a delegate yet: roadmap packages M6.E, L and M.
            return Err(not_offered().into());
        }
    };

    stage.cx.note(JobDiagnostic::BackendAttempting { candidate: attempt.candidate.clone() });
    let presence = backend.presence()?;
    let is_named_by_caller = attempt.rule.is_some_and(|rule| rule.origin == BackendRuleOrigin::JobOverride);
    if presence.code == BackendCodeKind::Foreign && wanted.isolation != Some(JobIsolation::WorkerProcess) && !is_named_by_caller {
        return Err(BackendRefusal::NeedsWorkerIsolation.into());
    }
    // A format that nothing recognised is not one that a backend declined to
    // offer: opening the file is how to find out.
    let offers_it = |format: &ArchiveFormat| wanted.format.as_ref().is_none_or(|wanted| wanted == format);
    let does_it = |offer: &BackendFormatOffer| match wanted.verb {
        ArchiveVerb::List => offer.list,
        _ => offer.read != BackendReadOffer::None,
    };
    if !presence.offers.iter().any(|offer| does_it(offer) && offers_it(&offer.format)) {
        return Err(not_offered().into());
    }

    let session = backend.open(wanted.source, wanted.options, &stage.cx)?;
    Ok((session, presence.build))
}

/// One candidate, and what put it there.
#[derive(Debug, PartialEq)]
struct BackendAttempt<'c> {
    candidate: BackendCandidate,
    /// `None`: the listing's own backend (0014 item 4.6).
    rule: Option<&'c BackendRule>,
    excluded_by: Option<&'c BackendExclusion>,
}

/// Whom to ask, in order, each once: a chain reached through a delegate's
/// `otherwise` names that delegate again (`choose_backend`).
///
/// A job that lists normally has a `Chain` (0014 item 4.2). `Pinned` is taken at
/// its word: that one, and no other. The hand-off that 0007 D4.4 allows a job on
/// certain entries is not written yet (roadmap package M6.D). For a listing the file may
/// have changed; that is a reason to list it and not one to refuse.
fn attempts<'c>(choice: &'c BackendChoice, format: &ArchiveFormat) -> Vec<BackendAttempt<'c>> {
    let mut found: Vec<BackendAttempt<'c>> = Vec::new();
    let mut add = |candidate: BackendCandidate, rule, exclusions: &'c [BackendExclusion]| {
        if found.iter().all(|earlier| earlier.candidate != candidate) {
            // `choose_backend` has judged the rest of the scope, and says so.
            let applies = |exclusion: &&BackendExclusion| {
                exclusion.candidate == candidate && exclusion.scope.format.as_ref().is_none_or(|excluded| excluded == format)
            };
            let excluded_by = exclusions.iter().find(applies);
            found.push(BackendAttempt { candidate, rule, excluded_by });
        }
    };

    let mut choice = choice;
    loop {
        match choice {
            BackendChoice::Chain { rules, exclusions } => {
                if let Some(rule) = governing_rule(rules, format) {
                    rule.order.iter().for_each(|candidate| add(candidate.clone(), Some(rule), exclusions));
                }
                return found;
            }
            BackendChoice::Pinned { seal, hand_off: _, exclusions } => {
                add(BackendCandidate::Backend(seal.backend.clone()), None, exclusions);
                return found;
            }
            BackendChoice::Delegate { delegate, rule, otherwise } => {
                add(BackendCandidate::Delegate(delegate.clone()), Some(rule), &[]);
                choice = otherwise;
            }
        }
    }
}

/// For a file nobody could place. No rule asks for it by name, so what governs
/// is a rule for any format, if there is one.
fn unrecognised() -> ArchiveFormat {
    ArchiveFormat { container: ArchiveContainer::Other("not recognised".to_owned()), filters: Vec::new() }
}

#[cfg(test)]
mod tests {
    use diogenes_archive_model::{ArchiveDelegateId, BackendExclusionOrigin, BackendId, BackendRuleId, BackendRuleScope};

    use super::*;

    fn format(container: ArchiveContainer) -> ArchiveFormat {
        ArchiveFormat { container, filters: Vec::new() }
    }

    fn backend(id: &str) -> BackendCandidate {
        BackendCandidate::Backend(BackendId(id.to_owned()))
    }

    fn delegate(id: &str) -> BackendCandidate {
        BackendCandidate::Delegate(ArchiveDelegateId(id.to_owned()))
    }

    fn rule(id: &str, wanted: Option<ArchiveContainer>, order: Vec<BackendCandidate>) -> BackendRule {
        BackendRule {
            id: BackendRuleId(id.to_owned()),
            when: BackendRuleScope { format: wanted.map(format), ..Default::default() },
            order,
            because: "a test".to_owned(),
            origin: BackendRuleOrigin::ShippedDefault,
        }
    }

    fn in_short(choice: &BackendChoice, container: ArchiveContainer) -> Vec<(BackendCandidate, Option<String>, bool)> {
        let short = |attempt: BackendAttempt<'_>| (attempt.candidate, attempt.rule.map(|rule| rule.id.0.clone()), attempt.excluded_by.is_some());
        attempts(choice, &format(container)).into_iter().map(short).collect()
    }

    #[test]
    fn the_format_picks_the_rule_and_the_exclusions() {
        let exclusion = BackendExclusion {
            candidate: backend("a"),
            scope: BackendRuleScope { format: Some(format(ArchiveContainer::Zip)), ..Default::default() },
            because: "it crashed".to_owned(),
            origin: BackendExclusionOrigin::HealthLedger,
        };
        let rules = vec![rule("zip", Some(ArchiveContainer::Zip), vec![backend("a"), backend("b")]), rule("any", None, vec![backend("a")])];
        let choice = BackendChoice::Chain { rules, exclusions: vec![exclusion] };

        let zip = || Some("zip".to_owned());
        assert_eq!(in_short(&choice, ArchiveContainer::Zip), [(backend("a"), zip(), true), (backend("b"), zip(), false)]);
        assert_eq!(in_short(&choice, ArchiveContainer::Rar), [(backend("a"), Some("any".to_owned()), false)]);
        assert_eq!(in_short(&BackendChoice::Chain { rules: vec![], exclusions: vec![] }, ArchiveContainer::Rar), []);
    }

    /// As `choose_backend` nests them: the innermost rule names the delegates
    /// again.
    #[test]
    fn nobody_is_asked_twice() {
        let whole = rule("whole", None, vec![delegate("d"), delegate("e"), backend("a"), backend("a")]);
        let chain = BackendChoice::Chain { rules: vec![whole.clone()], exclusions: vec![] };
        let around = |id: &str, otherwise| BackendChoice::Delegate {
            delegate: ArchiveDelegateId(id.to_owned()),
            rule: whole.clone(),
            otherwise: Box::new(otherwise),
        };
        let choice = around("d", around("e", chain));

        let asked: Vec<BackendCandidate> = in_short(&choice, ArchiveContainer::Zip).into_iter().map(|(candidate, ..)| candidate).collect();
        assert_eq!(asked, [delegate("d"), delegate("e"), backend("a")]);
    }
}
