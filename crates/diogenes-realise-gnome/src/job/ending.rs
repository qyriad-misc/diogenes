//! What is told of a job that is done, in words: `GnomeJobEndingWords` and `GnomeJobReportPlan` (0033 section 4).

use diogenes_plan::{PlanArgument, PlanMessage};
use diogenes_store::job::{JobAccount, JobAccountClass, JobAccountCounts, JobAccountFate, JobAccountItem, JobInPlace};
use diogenes_store::legible_text;

use super::{GnomeJobWords, count};
use crate::wording::{failure_in_words, fill};

/// A row of the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum GnomeReportLine {
    /// The sentence of a class. What follows is of that class.
    Heading(String),
    /// A thing, as the archive calls it, and what became of it.
    Thing { name: String, became: String },
    /// How many more there are of the class.
    NotNamed(String),
}

impl GnomeJobWords {
    /// How many there were of a class, and what is said of so many. `None`: there was nothing of it.
    ///
    /// Without a wildcard, so that a class which nobody has words for does not compile (0033 section 4).
    fn of_class(&self, account: JobAccountCounts, class: JobAccountClass) -> Option<(u64, GnomeCounted)> {
        let words = &self.plan.job_presentation.ended;
        let (count, one, many) = match class {
            JobAccountClass::LeftOut => (account.left_out, &words.left_out_one, &words.left_out_many),
            JobAccountClass::LeftIncomplete => (account.left_incomplete, &words.left_incomplete_one, &words.left_incomplete_many),
            JobAccountClass::CalledOtherwise => (account.called_otherwise, &words.called_otherwise_one, &words.called_otherwise_many),
            JobAccountClass::KeptAsChosen => (account.kept_as_chosen, &words.kept_as_chosen_one, &words.kept_as_chosen_many),
        };
        (count > 0).then_some((count, GnomeCounted { count, one, many }))
    }

    /// A sentence for each class. `None`: all is as it was asked for.
    pub(super) fn in_sentences(&self, account: JobAccountCounts) -> Option<String> {
        let told: Vec<_> = JobAccountClass::ALL.into_iter().filter_map(|class| Some(self.of_class(account, class)?.1)).collect();
        match &told[..] {
            [] => None,
            [only] => Some(only.said(self)),
            several => Some(several.iter().map(|sentence| sentence.said_among_others(self)).collect::<Vec<_>>().join(" ")),
        }
    }

    /// What a cancelled job had finished. `None`: it is known that there is nothing of it (0070 section 3). `others`: another sentence comes
    /// after it.
    pub(super) fn in_place(&self, in_place: JobInPlace, others: bool) -> Option<String> {
        let words = &self.plan.job_presentation.ended;
        let (planned, things) = match in_place {
            JobInPlace { things: 0, may_be_more: false } => return None,
            JobInPlace { things: 1, may_be_more: false } => (&words.in_place_one, 1),
            JobInPlace { things, may_be_more: false } => (&words.in_place_many, things),
            JobInPlace { things: 0, may_be_more: true } => (&words.in_place_perhaps, 0),
            JobInPlace { things, may_be_more: true } => (&words.in_place_some, things),
        };
        let sentence = GnomeCounted { count: things, one: planned, many: planned };
        Some(if others { sentence.said_among_others(self) } else { sentence.said(self) })
    }

    /// `named` is `None` if the names had to go. Then the sentences are left, which say how many.
    pub(super) fn in_the_report(&self, account: JobAccountCounts, named: Option<&JobAccount>) -> Vec<GnomeReportLine> {
        let mut lines = Vec::new();
        for class in JobAccountClass::ALL {
            let Some((count, sentence)) = self.of_class(account, class) else { continue };
            lines.push(GnomeReportLine::Heading(sentence.said(self)));
            if class == JobAccountClass::KeptAsChosen {
                continue;
            }
            let before = lines.len();
            let parts = named.into_iter().flat_map(JobAccount::parts).filter(|part| part.cause.class() == class);
            lines.extend(parts.flat_map(|part| &part.named).map(|item| self.thing(item)));
            let not_named = count.saturating_sub(u64::try_from(lines.len() - before).unwrap_or(u64::MAX));
            // If no name is there at all, the heading has said how many.
            if not_named > 0 && lines.len() > before {
                let report = &self.plan.job_presentation.report;
                lines.push(GnomeReportLine::NotNamed(GnomeCounted { count: not_named, one: &report.not_named_one, many: &report.not_named_many }.said(self)));
            }
        }
        lines
    }

    /// What stands under the title of a report.
    pub(super) fn about_what_a_report_is(&self, worked_on: &str) -> String {
        fill(&self.wording.plain(&self.plan.job_presentation.report.subtitle), &[(PlanArgument::WorkedOn, worked_on)])
    }

    fn thing(&self, JobAccountItem { item, fate }: &JobAccountItem) -> GnomeReportLine {
        let became = match fate {
            JobAccountFate::NotThere(why) => failure_in_words(why),
            JobAccountFate::NowAt(place) => fill(&self.wording.message(&self.plan.job_presentation.report.now_called), &[(PlanArgument::Name, &legible_text(&place.to_string_lossy()))]),
        };
        GnomeReportLine::Thing { name: legible_text(&item.0).into_owned(), became }
    }
}

/// A sentence with a number in it, or the one for a single thing: never "1 items".
#[derive(Debug, Clone, Copy)]
struct GnomeCounted {
    count: u64,
    one: &'static PlanMessage,
    many: &'static PlanMessage,
}

impl GnomeCounted {
    fn said(self, words: &GnomeJobWords) -> String {
        fill(&words.wording.message(self.planned()), &[(PlanArgument::Count, &count(self.count))])
    }

    /// With its full stop, whatever the plan says of it by itself.
    fn said_among_others(self, words: &GnomeJobWords) -> String {
        let among_others = PlanMessage { shows_final_full_stop: true, ..self.planned().clone() };
        fill(&words.wording.message(&among_others), &[(PlanArgument::Count, &count(self.count))])
    }

    fn planned(self) -> &'static PlanMessage {
        if self.count == 1 { self.one } else { self.many }
    }
}

#[cfg(test)]
mod tests {
    use diogenes_store::job::{JobAccountCause, JobAccountPart, JobFailure, JobItemLabel, JobWireOsString};

    use super::*;
    use crate::wording::in_slots::{assert_filled, label_of, message_of};
    use crate::toy_plans;
    use crate::wording::GnomeWording;

    const WORDS: GnomeJobWords = GnomeJobWords { plan: &toy_plans::written::GNOME_PLAN, wording: GnomeWording { phrases: &[], messages: &[] } };
    const NONE: JobAccountCounts = JobAccountCounts::NONE;

    fn counts(of: impl Fn(&mut JobAccountCounts, u64), count: u64) -> JobAccountCounts {
        let mut counts = NONE;
        of(&mut counts, count);
        counts
    }

    /// Each class for none, one and several.
    #[test]
    fn one_thing_is_never_told_as_several() {
        assert_eq!(WORDS.in_sentences(NONE), None);
        let set: [fn(&mut JobAccountCounts, u64); 4] = [|of, count| of.left_out = count, |of, count| of.left_incomplete = count, |of, count| of.called_otherwise = count, |of, count| of.kept_as_chosen = count];
        let mut said = std::collections::BTreeSet::new();
        for set in set {
            assert_eq!(WORDS.in_sentences(counts(set, 0)), None);
            let [one, many] = [1, 23].map(|count| WORDS.in_sentences(counts(set, count)).unwrap());
            assert!(!one.contains('1') && !one.contains('{') && many.contains("23"), "{one} / {many}");
            said.extend([one, many]);
        }
        assert_eq!(said.len(), 8, "each class has words of its own: {said:?}");
    }

    #[test]
    fn sentences_that_follow_each_other_have_their_full_stops() {
        let together = WORDS.in_sentences(JobAccountCounts { left_out: 2, left_incomplete: 1, called_otherwise: 3, kept_as_chosen: 1 }).unwrap();
        assert_eq!(together.matches(". ").count(), 3, "{together}");
        assert!(together.ends_with('.'), "{together}");
    }

    /// What is named is under its class' sentence, whatever its cause, and obeys nothing that is in it.
    #[test]
    fn the_report_has_each_thing_under_what_is_said_of_it() {
        let not_there = |item: &str| JobAccountItem {
            item: JobItemLabel(item.to_owned()),
            fate: JobAccountFate::NotThere(JobFailure { what: "It is torn.".to_owned(), to: None, remedy: Some("Press it again.".to_owned()), way_past: None }),
        };
        let renamed = JobAccountItem { item: JobItemLabel("aux".to_owned()), fate: JobAccountFate::NowAt(JobWireOsString::Unix(b"{name}_\xff".to_vec())) };
        let account = JobAccount::of(vec![
            JobAccountPart { cause: JobAccountCause::NotSupported, count: 3, named: vec![not_there("moss")] },
            JobAccountPart { cause: JobAccountCause::Damaged, count: 1, named: vec![not_there("<b>fern\n1")] },
            JobAccountPart { cause: JobAccountCause::IncompleteFileLeft, count: 2, named: vec![renamed.clone()] },
            JobAccountPart { cause: JobAccountCause::RenamedByRule, count: 1, named: vec![renamed] },
            JobAccountPart { cause: JobAccountCause::KeptExistingAsChosen, count: 2, named: Vec::new() },
        ]);
        let counts = account.counts();
        let heading = |class| GnomeReportLine::Heading(WORDS.of_class(counts, class).unwrap().1.said(&WORDS));
        let torn = "It is torn.\n\nPress it again.";
        let thing = |name: &str, became: &str| GnomeReportLine::Thing { name: name.to_owned(), became: became.to_owned() };
        let lines = WORDS.in_the_report(counts, Some(&account));
        assert_eq!(lines[..3], [heading(JobAccountClass::LeftOut), thing("<b>fern⏎1", torn), thing("moss", torn)]);
        assert!(matches!(&lines[3], GnomeReportLine::NotNamed(more) if more.contains('2')), "of four, two are named: {:?}", lines[3]);
        assert_eq!(lines[4], heading(JobAccountClass::LeftIncomplete));
        assert!(matches!(&lines[5], GnomeReportLine::Thing { name, became } if name == "aux" && became.contains("{name}_\u{FFFD}")), "{:?}", lines[5]);
        assert!(matches!(&lines[6], GnomeReportLine::NotNamed(more) if !more.contains('1') && !more.contains('{')), "one more: {:?}", lines[6]);
        assert_eq!((&lines[7], &lines[9..]), (&heading(JobAccountClass::CalledOtherwise), &[heading(JobAccountClass::KeptAsChosen)][..]));

        // Their names had to go.
        assert_eq!(WORDS.in_the_report(counts, None), JobAccountClass::ALL.map(heading));
        assert_eq!(WORDS.in_the_report(NONE, None), []);
    }

    /// 0065 section 4.
    #[test]
    fn whatever_the_words_of_an_ending_take_is_filled() {
        use diogenes_plan::PlanTextSlot as Slot;

        let mut plan = WORDS.plan.clone();
        let report = &mut plan.job_presentation.report;
        (report.subtitle, report.now_called) = (label_of(&Slot::HEADING_OF_A_REPORT), message_of(&Slot::OTHER_NAME_IN_A_REPORT));
        (report.not_named_one, report.not_named_many) = (message_of(&Slot::ONE_ITEM_OF_AN_ENDING), message_of(&Slot::SEVERAL_ITEMS_OF_AN_ENDING));
        let words = GnomeJobWords { plan: Box::leak(Box::new(plan)), ..WORDS };

        assert_filled(&Slot::HEADING_OF_A_REPORT, &words.about_what_a_report_is("a.zip"));
        let now_at = JobAccountFate::NowAt(JobWireOsString::Unix(b"b.txt".to_vec()));
        let GnomeReportLine::Thing { became, .. } = words.thing(&JobAccountItem { item: JobItemLabel("a.txt".to_owned()), fate: now_at }) else { panic!("it is a thing") };
        assert_filled(&Slot::OTHER_NAME_IN_A_REPORT, &became);
        let report = &words.plan.job_presentation.report;
        for (slot, count) in [(Slot::ONE_ITEM_OF_AN_ENDING, 1), (Slot::SEVERAL_ITEMS_OF_AN_ENDING, 23)] {
            let counted = GnomeCounted { count, one: &report.not_named_one, many: &report.not_named_many };
            assert_filled(&slot, &counted.said(&words));
            assert_filled(&slot, &counted.said_among_others(&words));
        }
    }
}
