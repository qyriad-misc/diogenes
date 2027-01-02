//! The plan's words as Qt wants them, and what is said when the plan has a noun this
//! realiser cannot execute yet.

use std::fmt;
use std::sync::OnceLock;

use diogenes_plan::kde::{KdePlan, KdeTitleOfWorkedOn};
use diogenes_plan::{PlanArgument, PlanLabel, PlanMessage, PlanMnemonicMarker, render_label, render_label_with_mnemonic, render_message};
use diogenes_store::job::JobFailure;
use diogenes_store::legible_text;
use diogenes_ui_model::{AppDefinition, MessageDeclaration, OperationId, PhraseDeclaration};

/// Renders labels and messages with the app's catalogues.
#[derive(Debug, Clone, Copy)]
pub(crate) struct KdeWording {
    pub(crate) phrases: &'static [PhraseDeclaration],
    pub(crate) messages: &'static [MessageDeclaration],
}

impl KdeWording {
    pub(crate) const fn of(definition: &AppDefinition) -> Self {
        Self { phrases: definition.phrases, messages: definition.messages }
    }

    /// For what shows no access key: a heading, a title.
    pub(crate) fn plain(self, label: &PlanLabel) -> String {
        render_label(label, self.phrases)
    }

    /// For what reads one out of the text: a `QAction`.
    pub(crate) fn with_mnemonic(self, label: &PlanLabel) -> String {
        render_label_with_mnemonic(label, self.phrases, PlanMnemonicMarker::Ampersand)
    }

    /// `line` with this message in it and, under its argument's name, what the message is about; the message alone if that has no name that may be shown.
    /// The line of a job has it as `worked_on`, and that of a refusal as `name`, for it may be a setting (0065 section 4).
    pub(crate) fn about_a_thing(self, line: &PlanLabel, (argument, called): (PlanArgument, &str), message: String) -> String {
        if called.is_empty() {
            return message;
        }
        fill(&self.plain(line), |of| match of {
            PlanArgument::Message => Some(message.clone()),
            other => (other == argument).then(|| called.to_owned()),
        })
    }

    /// The title of a box about a job that worked on this, which has been through `legible_text`; the nameless one if it has no name that may be shown.
    pub(crate) fn title_about_worked_on(self, title: &KdeTitleOfWorkedOn, worked_on: &str) -> String {
        self.filled_title(title, worked_on, None)
    }

    /// What a box is called that says that this was not done to it, or to several if that is empty. `None` if the plan has no such job.
    pub(crate) fn title_of_what_was_not_done(self, plan: &KdePlan, operation: OperationId, worked_on: &str) -> Option<String> {
        let job = plan.jobs.iter().find(|planned| planned.operation == operation)?;
        Some(self.filled_title(&plan.not_done.title, worked_on, Some(&self.plain(&job.act))))
    }

    fn filled_title(self, KdeTitleOfWorkedOn { named, nameless }: &KdeTitleOfWorkedOn, worked_on: &str, act: Option<&str>) -> String {
        let title = if worked_on.is_empty() { nameless } else { named };
        fill(&self.plain(title), |argument| match argument {
            PlanArgument::WorkedOn => Some(worked_on.to_owned()),
            PlanArgument::Act => act.map(str::to_owned),
            _ => None,
        })
    }

    pub(crate) fn message(self, message: &PlanMessage) -> String {
        render_message(message, self.messages)
    }
}

/// `text`, which is a plan's, with the value of each argument in its place (0003 D5.5). One that nobody has a value for stays as it is,
/// and is noticed: conformance check C21 refuses a plan that has one (0065 section 3).
pub(crate) fn fill(text: &str, value_of: impl Fn(PlanArgument) -> Option<String>) -> String {
    fill_by_name(text, |name| value_of(PlanArgument::named(name)?))
}

/// The same of a text that may be the app's own, in a question that it declares: what an argument is called is then up to the app.
///
/// In one pass, because a value may have an argument's name in it: an archive may be called
/// `{item}.zip`.
pub(crate) fn fill_by_name(text: &str, value_of: impl Fn(&str) -> Option<String>) -> String {
    let mut filled = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, from_name)) = rest.split_once('{') {
        filled.push_str(before);
        match from_name.split_once('}').and_then(|(name, after)| Some((value_of(name)?, after))) {
            Some((value, after)) => {
                filled.push_str(&value);
                rest = after;
            }
            None => {
                filled.push('{');
                rest = from_name;
            }
        }
    }
    filled + rest
}

/// What happened, and in a line of its own what can be done. Neither obeys what it quotes.
pub(crate) fn failure_in_words(failure: &JobFailure) -> String {
    let lines = [Some(&failure.what), failure.remedy.as_ref()].into_iter().flatten();
    // Each by itself: the break between them is ours, and one inside is the archive's.
    lines.map(|line| legible_text(line)).collect::<Vec<_>>().join("\n")
}

/// What the lines of [`report`] begin with. A process has one KDE application.
static COMPONENT: OnceLock<&'static str> = OnceLock::new();

/// From now on [`report`] says whose app it is: [`AppDefinition::component`](diogenes_ui_model::AppDefinition::component),
/// as KDE has it. For whoever starts it, before anything else.
pub(crate) fn report_as(component: &'static str) {
    // One that is there already is of the application that this process has, and to start another is refused.
    let _ = COMPONENT.set(component);
}

/// For whoever maintains the app or packages it. Never for its user: that goes in a
/// window.
pub(crate) fn report(what: impl fmt::Display) {
    // No app has been started: a part is used by itself, as by a test.
    let whose = COMPONENT.get().copied().unwrap_or(env!("CARGO_PKG_NAME"));
    // May quote a name out of an archive, and a terminal obeys control characters.
    let line = format!("{whose}: {}\n", legible_text(&what.to_string()));
    // In one piece: `eprintln!` writes each part of a line by itself, and KDE and Qt write to the same place from threads of their own.
    eprint!("{line}");
}

/// The plan asks for something that no roadmap package has written here yet. Said and not
/// passed over, so that a plan which has moved ahead of its realiser is noticed the first
/// time it is run.
pub(crate) fn report_not_written(what: impl fmt::Display) {
    report(format_args!("the plan wants {what}, which the KDE realiser cannot do yet; the app goes on without it"));
}

/// For the tests of what fills a text (0065 section 4): texts with everything that their slots take.
#[cfg(test)]
pub(crate) mod in_slots {
    use diogenes_plan::{PlanLabelText, PlanMessageText, PlanTextSlot};

    use super::*;

    pub(crate) fn label_of(slot: &PlanTextSlot) -> PlanLabel {
        PlanLabel { text: PlanLabelText::Platform { text: slot.text_with_all().into() }, ..PlanLabel::platform("") }
    }

    pub(crate) fn message_of(slot: &PlanTextSlot) -> PlanMessage {
        PlanMessage { text: PlanMessageText::Platform { text: slot.text_with_all().into() }, shows_final_full_stop: false }
    }

    /// The values that the test has put in are in no braces.
    pub(crate) fn assert_filled(slot: &PlanTextSlot, text: &str) {
        assert!(slot.takes().next().is_some() && !text.is_empty() && !text.contains(['{', '}']), "{}: “{text}”", slot.what);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_put_in_once_whatever_is_in_it() {
        let value_of = |argument| match argument {
            PlanArgument::Item => Some("{worked_on}{.txt".to_owned()),
            PlanArgument::WorkedOn => Some("shore.zip".to_owned()),
            _ => None,
        };
        assert_eq!(fill("“{item}” in “{worked_on}”", value_of), "“{worked_on}{.txt” in “shore.zip”");
        assert_eq!(fill("{sand} of {worked_on}, {", value_of), "{sand} of shore.zip, {");
        // No argument of a plan's: an app calls its own as it likes.
        assert_eq!(fill_by_name("{sand} of {worked_on}", |name| (name == "sand").then(|| "{sand}".to_owned())), "{sand} of {worked_on}");
    }

    /// One inside another has no name to show, and a title must not end in "from ".
    #[test]
    fn a_title_has_a_name_or_no_place_for_one() {
        use crate::toy_plans::written::KDE_PLAN as PLAN;
        let wording = KdeWording { phrases: &[], messages: &[] };
        let titles = [&PLAN.job_endings.left_behind_title, &PLAN.job_endings.report.title];
        assert_eq!(titles.map(|title| wording.title_about_worked_on(title, "{act}{worked_on}.zip")), ["Unfinished Files from {act}{worked_on}.zip", "Details for {act}{worked_on}.zip"]);
        assert_eq!(titles.map(|title| wording.title_about_worked_on(title, "")), ["Unfinished Files", "Details"]);
        assert_eq!(wording.title_of_what_was_not_done(&PLAN, OperationId("nobody-planned-this"), "a.zip"), None);
    }

    #[test]
    fn a_failure_quotes_a_name_without_obeying_it() {
        let failure = JobFailure { what: "“a\nb” is damaged.".to_owned(), to: None, remedy: Some("Get it again.".to_owned()), way_past: None };
        assert_eq!(failure_in_words(&failure), "“a⏎b” is damaged.\nGet it again.");
    }

    /// 0065 section 4.
    #[test]
    fn whatever_a_title_and_a_line_take_is_filled() {
        use diogenes_plan::PlanTextSlot as Slot;
        use in_slots::{assert_filled, label_of};

        let mut plan = crate::toy_plans::written::KDE_PLAN.clone();
        let wording = KdeWording { phrases: &[], messages: &[] };
        let titles = [(Slot::KDE_TITLE_OF_WHAT_WAS_NOT_DONE, "a.zip"), (Slot::KDE_NAMELESS_TITLE_OF_WHAT_WAS_NOT_DONE, "")];
        plan.not_done.title = KdeTitleOfWorkedOn { named: label_of(&titles[0].0), nameless: label_of(&titles[1].0) };
        for (slot, worked_on) in titles {
            assert_filled(&slot, &wording.title_of_what_was_not_done(&plan, plan.jobs[0].operation, worked_on).unwrap());
        }
        let slot = Slot::KDE_TITLE_OF_WHAT_A_JOB_DID;
        assert_filled(&slot, &wording.title_about_worked_on(&KdeTitleOfWorkedOn { named: label_of(&slot), nameless: PlanLabel::platform("") }, "a.zip"));
        for (slot, argument) in [(Slot::KDE_LINE_OF_A_JOB, PlanArgument::WorkedOn), (Slot::LINE_OF_A_REFUSAL, PlanArgument::Name)] {
            assert_filled(&slot, &wording.about_a_thing(&label_of(&slot), (argument, "a.zip"), "It broke.".to_owned()));
        }
    }
}
