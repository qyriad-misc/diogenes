//! What the line of a job says, of several things that are true of it at once (0054 section 2).
//!
//! The store says which circumstances hold ([`JobCircumstances`]). Which of them a person reads is the platform's idiom, so
//! each plan has an order of its own, as data, and [`PlanJobLineOrder::told`] evaluates it: like
//! [`place_document`](crate::place_document), so that no realiser holds a rule.
//!
//! The words stay in the plans' own fields. Each plan module has a function `words_for`, which is a `match` without a wildcard:
//! a new circumstance does not compile until all four have said what they have for it.

use std::borrow::Cow;

use diogenes_ui_model::{JobCircumstance, JobCircumstances};

use crate::{Because, PlanLabel};

/// What a job's line says. The first step that is not passed over and whose circumstance holds decides.
///
/// It has a step for every circumstance there is. If one were needed twice, or two of them together, or one that does *not*
/// hold, this is the wrong form, and it is to be decided anew (0054 section 5).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub struct PlanJobLineOrder {
    /// First what counts most, and last what is passed over.
    pub steps: Cow<'static, [PlanJobLineStep]>,
}

/// What becomes of one circumstance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub struct PlanJobLineStep {
    /// Which.
    pub circumstance: JobCircumstance,
    /// This.
    pub answer: PlanJobLineAnswer,
    /// Why, and why here.
    pub because: Because,
}

/// What a line does with a circumstance that holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub enum PlanJobLineAnswer {
    /// The words that this plan has for it.
    Told,
    /// No line, and nothing that comes later either.
    Silent,
    /// Known, and not told: what comes later is told instead. These stand last.
    PassedOver,
}

impl PlanJobLineOrder {
    /// No step at all. A resolver begins with it. No plan may have it: [`job_line_faults`].
    pub const NO_STEPS: Self = Self { steps: Cow::Borrowed(&[]) };

    /// What the line tells of a job of which these hold. `None`: it has no line.
    pub fn told(&self, now: JobCircumstances) -> Option<JobCircumstance> {
        let decides = self.steps.iter().find(|step| step.answer != PlanJobLineAnswer::PassedOver && now.holds(step.circumstance))?;
        (decides.answer == PlanJobLineAnswer::Told).then_some(decides.circumstance)
    }
}

/// The words for one circumstance, borrowed from a plan's fields. It is no part of a plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanJobLineWords<'a> {
    /// Always these.
    One(&'a PlanLabel),
    /// One for each reason that a job can wait for (`JobQueueReason`).
    ByQueueReason {
        /// `JobsAtOnce`.
        at_once: &'a PlanLabel,
        /// `JobsOnDestinationDevice`.
        same_device: &'a PlanLabel,
        /// `JobsUnfinished`.
        unfinished: &'a PlanLabel,
    },
    /// With an amount in them, of which the whole is known or not (`JobTotal`).
    ByWhetherTheTotalIsKnown {
        /// It is, and does not grow any more: "{done}" and "{total}".
        known: &'a PlanLabel,
        /// It is not: "{done}".
        unknown: &'a PlanLabel,
    },
}

impl<'a> PlanJobLineWords<'a> {
    /// All of them.
    pub fn labels(self) -> impl Iterator<Item = &'a PlanLabel> {
        let labels = match self {
            Self::One(label) => [Some(label), None, None],
            Self::ByQueueReason { at_once, same_device, unfinished } => [Some(at_once), Some(same_device), Some(unfinished)],
            Self::ByWhetherTheTotalIsKnown { known, unknown } => [Some(known), Some(unknown), None],
        };
        labels.into_iter().flatten()
    }
}

/// What is wrong with an order, each in a clause: the check that the four idiom crates share, as they share the type (0002 D10.4, C20).
///
/// Every circumstance has one step; what is passed over stands last; what is told has words, none of them empty; what is not
/// told has none; and each step has a reason. `words_for` is the plan's own, and `says` renders a label.
pub fn job_line_faults<'a>(
    order: &PlanJobLineOrder,
    words_for: impl Fn(JobCircumstance) -> Option<PlanJobLineWords<'a>>,
    says: impl Fn(&PlanLabel) -> String,
) -> Vec<String> {
    let mut faults = Vec::new();
    for circumstance in JobCircumstance::ALL {
        match order.steps.iter().filter(|step| step.circumstance == *circumstance).count() {
            0 => faults.push(format!("the line of a job does not say what becomes of `{circumstance:?}`: tell it, or say why not")),
            1 => {}
            _ => faults.push(format!("the line of a job has more than one step for `{circumstance:?}`")),
        }
    }
    let mut is_passed_over = false;
    for PlanJobLineStep { circumstance, answer, because } in &*order.steps {
        if is_passed_over && *answer != PlanJobLineAnswer::PassedOver {
            faults.push(format!("in the line of a job `{circumstance:?}` stands behind what is passed over, which is last"));
        }
        is_passed_over |= *answer == PlanJobLineAnswer::PassedOver;
        if because.is_empty() {
            faults.push(format!("the line of a job does not say why `{circumstance:?}` is {answer:?}"));
        }
        match (answer, words_for(*circumstance)) {
            (PlanJobLineAnswer::Told, None) => faults.push(format!("the line of a job tells `{circumstance:?}`, and the plan has no words for it")),
            (PlanJobLineAnswer::Told, Some(words)) => {
                if words.labels().any(|label| says(label).trim().is_empty()) {
                    faults.push(format!("the line of a job tells `{circumstance:?}`, and one of its texts is empty"));
                }
            }
            (PlanJobLineAnswer::Silent | PlanJobLineAnswer::PassedOver, Some(_)) => faults.push(format!("the plan has words for `{circumstance:?}`, and the line of a job never tells it")),
            (PlanJobLineAnswer::Silent | PlanJobLineAnswer::PassedOver, None) => {}
        }
    }
    faults
}
