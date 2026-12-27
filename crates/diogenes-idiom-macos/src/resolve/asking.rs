//! What a person is asked: for parameters, before something is destroyed, and the
//! app's own questions.

use diogenes_plan::PlanLabel;
use diogenes_plan::macos::{
    MacosAlertAnswer, MacosAlertButton, MacosAlertKey, MacosAlertPlan, MacosAllowedContent, MacosBeforeConsequence, MacosConsequencePlan, MacosFormRow,
    MacosGatheringPanel, MacosGatheringPlan, MacosPresentation, MacosQuestionPlan,
};
use diogenes_ui_hints::{OperationConsequence, StandardActionRole};
use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionNaming, DeclaredRef, OperationDeclaration, OperationTarget, ParamBinding, ParamDeclaration, ParamId, ParamType,
    QuestionDeclaration,
};

use super::{MacosResolver, is_offered, role_of};
use crate::rules::{MacosAskedValue, MacosConsequenceRule, MacosGatheringMeans, MacosWords};
use crate::wording::{self, words};

/// The one panel an action can ask with, until its rows are known.
#[derive(Debug)]
enum Panel {
    Open { param: ParamId, chooses_folder: bool, allows_multiple: bool, allows: MacosAllowedContent, message: Option<PlanLabel>, prompt: PlanLabel },
    Save { param: ParamId, allows: MacosAllowedContent, prompt: PlanLabel },
}

impl<'a> MacosResolver<'a> {
    // ---- before something is destroyed -------------------------------------------------

    fn consequence_rule(&self, action: &ActionDeclaration) -> Option<Result<MacosConsequenceRule, ()>> {
        let OperationConsequence::Destructive { reversal } = self.performed(action)?.consequence else { return None };
        Some(self.rules.consequences.iter().find(|row| row.reversal == reversal).copied().ok_or(()))
    }

    /// Whether, on macOS, somebody is asked before this action destroys something.
    pub(super) fn asks_about_consequence(&self, action: &ActionDeclaration) -> bool {
        matches!(self.consequence_rule(action), Some(Ok(row)) if row.asks.is_some())
    }

    pub(super) fn consequences(&mut self) -> Vec<MacosConsequencePlan> {
        let mut consequences = Vec::new();
        for action in self.offered_actions() {
            let subject = DeclaredRef::Action(action.id);
            let row = match self.consequence_rule(action) {
                None => continue,
                Some(Ok(row)) => row,
                Some(Err(())) => {
                    self.unanswered(subject, "the table of consequences has no row for whether it can be undone: restore the row");
                    continue;
                }
            };
            self.record(subject, &row.rule);
            let before = match row.asks {
                None => MacosBeforeConsequence::ProceedWithoutAsking,
                Some(cost) => MacosBeforeConsequence::Ask(self.consequence_alert(action, cost)),
            };
            consequences.push(MacosConsequencePlan { action: action.id, before, because: row.rule.because() });
        }
        consequences
    }

    /// Nobody writes this alert (0002 D7.1): it is made of what the action is called
    /// and what it is done to.
    fn consequence_alert(&self, action: &ActionDeclaration, cost: &'static str) -> MacosAlertPlan {
        let as_a_sentence = |label: PlanLabel| diogenes_plan::render_label(&label, self.definition.phrases);
        let casing = self.rules.wording.questions.0;
        let message = match action.naming {
            // The app's own name for an action may already say what it is done to.
            ActionNaming::Named { phrase, .. } => format!("{}?", as_a_sentence(wording::phrase(phrase, casing))),
            ActionNaming::Standard(_) => {
                let verb = as_a_sentence(self.verb(action));
                match self.done_to(action) {
                    Some(items) => format!("{verb} the selected {}?", as_a_sentence(wording::phrase(items, casing))),
                    None => format!("{verb}?"),
                }
            }
        };
        MacosAlertPlan {
            critical: false,
            message_text: words(message),
            informative_text: Some(wording::platform_tells(cost)),
            buttons: vec![
                MacosAlertButton {
                    answer: MacosAlertAnswer::Proceed,
                    label: self.verb(action),
                    // It was chosen deliberately, so it is not styled as a danger. The
                    // guidelines would let Return press it, too; 0001 D3.6 does not.
                    is_destructive: false,
                    key: MacosAlertKey::None,
                },
                MacosAlertButton { answer: MacosAlertAnswer::Dismiss, label: words("Cancel"), is_destructive: false, key: MacosAlertKey::Escape },
            ]
            .into(),
            presented: self.presentation(self.performed(action)),
        }
    }

    /// What the items are called that an action works on, if it works on the
    /// selection.
    fn done_to(&self, action: &ActionDeclaration) -> Option<diogenes_ui_model::PhraseKey> {
        let ActionEffect::Performs { bindings, .. } = action.effect else { return None };
        let operation = self.performed(action)?;
        let of = bindings.iter().filter(|entry| entry.binding == ParamBinding::CurrentSelection).find_map(|entry| {
            operation.params.iter().find(|param| param.id == entry.param).and_then(|param| match param.value {
                ParamType::Entries { of } => Some(of),
                _ => None,
            })
        })?;
        self.definition.collections.iter().find(|collection| collection.id == of).map(|collection| collection.item.many)
    }

    /// What an action is called, on the button that finally does it.
    fn verb(&self, action: &ActionDeclaration) -> PlanLabel {
        match action.naming {
            ActionNaming::Named { phrase, .. } => self.title(phrase),
            ActionNaming::Standard(role) => match self.rules.roles.iter().find(|row| row.role == role).map(|row| row.words) {
                Some(MacosWords::Words(verb) | MacosWords::BeforeAppName(verb) | MacosWords::AfterAppName(verb)) => words(verb),
                Some(MacosWords::AppName) | None => words(""),
            },
        }
    }

    /// A sheet is on the window of the document it is about.
    fn presentation(&self, operation: Option<&OperationDeclaration>) -> MacosPresentation {
        match operation.map(|operation| operation.target) {
            Some(OperationTarget::Document(_) | OperationTarget::DocumentOrFiles(_)) => MacosPresentation::Sheet,
            Some(OperationTarget::Application) | None => MacosPresentation::ApplicationModal,
        }
    }

    // ---- for parameters ------------------------------------------------------------------

    /// What finishes a gathering says: what is then done, and not what the command is called, which
    /// the panel's message says ("Extract To" is no answer to where to). A role has the platform's word
    /// (0042 section 5).
    fn finishing(&self, action: &ActionDeclaration, operation: &OperationDeclaration) -> PlanLabel {
        match (action.naming, operation.verb) {
            (ActionNaming::Named { .. }, Some(verb)) => self.title(verb),
            // Without a verb the definition is ill-formed, and is reported as that.
            _ => self.verb(action),
        }
    }

    pub(super) fn gathering(&mut self) -> Vec<MacosGatheringPlan> {
        let mut gathering = Vec::new();
        for action in self.offered_actions().filter(|action| action.asks()) {
            gathering.extend(self.gathering_for(action));
        }
        gathering
    }

    /// One panel for everything: Apple's take a view of ours below the files, and
    /// without files it is a form.
    fn gathering_for(&mut self, action: &'a ActionDeclaration) -> Option<MacosGatheringPlan> {
        let ActionEffect::Performs { bindings, .. } = action.effect else { return None };
        let operation = self.performed(action)?;
        let mut panel: Option<Panel> = None;
        let mut rows: Vec<MacosFormRow> = Vec::new();
        let mut because = None;

        for entry in bindings.iter().filter(|entry| entry.binding == ParamBinding::Ask) {
            let Some(param) = operation.params.iter().find(|param| param.id == entry.param && is_offered(param.offered_on)) else { continue };
            let subject = DeclaredRef::Param { operation: operation.id, param: param.id };
            let asked = asked_value(param.value);
            let Some(row) = self.rules.gathering.iter().find(|row| row.asked == asked).copied() else {
                self.unanswered(subject, "the table of ways to ask has no row for its kind of value: restore the row");
                continue;
            };
            self.record(subject, &row.rule);
            self.record(DeclaredRef::Action(action.id), &row.rule);

            let is_a_panel = matches!(row.by, MacosGatheringMeans::OpenPanel { .. } | MacosGatheringMeans::SavePanel { .. });
            if is_a_panel && panel.is_some() {
                self.unanswered(subject, "its action asks for files twice, and one panel can ask only once: give one of the two a default");
                continue;
            }
            match row.by {
                MacosGatheringMeans::NoIdiom => {
                    self.unanswered(subject, "macOS has no way to ask for such a value in a panel: bind it to the current selection instead");
                    continue;
                }
                MacosGatheringMeans::OpenPanel { chooses_folder, allows_multiple, prompt } => {
                    let prompt = prompt.filter(|_| role_of(action).is_none()).map_or_else(|| self.finishing(action, operation), words);
                    let allows = if chooses_folder { MacosAllowedContent::Anything } else { self.allowed_content(action, param) };
                    // A sheet has no title, and the prompt does not say which files.
                    let message = match action.naming {
                        ActionNaming::Named { phrase, .. } if chooses_folder => Some(self.title(phrase)),
                        _ => None,
                    };
                    panel = Some(Panel::Open { param: param.id, chooses_folder, allows_multiple, allows, message, prompt });
                }
                MacosGatheringMeans::SavePanel { prompt } => {
                    panel = Some(Panel::Save { param: param.id, allows: self.allowed_content(action, param), prompt: words(prompt) });
                }
                MacosGatheringMeans::Row(control) => rows.push(MacosFormRow { param: param.id, label: self.title(param.label), control }),
            }
            if is_a_panel || because.is_none() {
                because = Some(row.rule.because());
            }
        }

        let panel = match panel {
            Some(Panel::Open { param, chooses_folder, allows_multiple, allows, message, prompt }) => {
                MacosGatheringPanel::OpenPanel { param, chooses_folder, allows_multiple, allows, message, prompt, accessory_rows: rows.into() }
            }
            Some(Panel::Save { param, allows, prompt }) => MacosGatheringPanel::SavePanel { param, allows, prompt, accessory_rows: rows.into() },
            None => MacosGatheringPanel::Form { heading: self.verb(action), rows: rows.into(), accept_label: self.finishing(action, operation), cancel_label: words("Cancel") },
        };
        Some(MacosGatheringPlan { action: action.id, panel, presented: self.presentation(Some(operation)), because: because? })
    }

    fn allowed_content(&mut self, action: &ActionDeclaration, param: &ParamDeclaration) -> MacosAllowedContent {
        match param.value {
            ParamType::NewFile { kind } => MacosAllowedContent::Documents(vec![kind].into()),
            ParamType::ExistingFiles { .. } if role_of(action) == Some(StandardActionRole::Open) => {
                let rule = self.rules.open_lists_documents;
                self.record(DeclaredRef::Action(action.id), &rule);
                let kinds: Vec<_> = self.definition.documents.iter().filter(|kind| is_offered(kind.offered_on)).map(|kind| kind.id).collect();
                if kinds.is_empty() { MacosAllowedContent::Anything } else { MacosAllowedContent::Documents(kinds.into()) }
            }
            _ => MacosAllowedContent::Anything,
        }
    }

    // ---- the app's own questions -------------------------------------------------------------

    pub(super) fn questions(&mut self) -> Vec<MacosQuestionPlan> {
        self.definition.questions.iter().filter(|question| is_offered(question.offered_on)).map(|question| self.question(question)).collect()
    }

    fn question(&mut self, question: &QuestionDeclaration) -> MacosQuestionPlan {
        let subject = DeclaredRef::Question(question.id);
        let choices: Vec<_> = question.choices.iter().filter(|choice| is_offered(choice.offered_on)).collect();
        if choices.len() > 3 {
            self.unanswered(
                subject,
                "it has more than three choices, and an alert has \"up to three buttons\" \
                 (https://developer.apple.com/design/human-interface-guidelines/alerts): ask for less at once",
            );
        }
        if choices.iter().any(|choice| !self.rules.choices.iter().any(|row| row.role == choice.role)) {
            self.unanswered(subject, "the table of choices has no row for what one of its choices means: restore the row");
        }

        let mut buttons: Vec<MacosAlertButton> = Vec::new();
        // The table's order is the buttons'.
        for row in self.rules.choices.iter() {
            for choice in choices.iter().filter(|choice| choice.role == row.role) {
                let has_default = buttons.iter().any(|button| button.key == MacosAlertKey::Return);
                buttons.push(MacosAlertButton {
                    answer: MacosAlertAnswer::Choose(choice.id),
                    label: self.title(choice.label),
                    is_destructive: row.is_destructive,
                    key: if choice.id == question.if_dismissed {
                        MacosAlertKey::Escape
                    } else if row.may_be_default && !has_default {
                        MacosAlertKey::Return
                    } else {
                        MacosAlertKey::None
                    },
                });
            }
        }

        let rule = self.rules.question;
        self.record(subject, &rule);
        MacosQuestionPlan {
            question: question.id,
            alert: MacosAlertPlan {
                critical: false,
                message_text: wording::phrase(question.heading, self.rules.wording.questions.0),
                informative_text: question.body.map(wording::told),
                buttons: buttons.into(),
                // A question comes up in the work on a document (0002 D7.3).
                presented: MacosPresentation::Sheet,
            },
            because: rule.because(),
        }
    }
}

fn asked_value(value: ParamType) -> MacosAskedValue {
    match value {
        ParamType::ExistingFiles { many: false } => MacosAskedValue::ExistingFile,
        ParamType::ExistingFiles { many: true } => MacosAskedValue::ExistingFiles,
        ParamType::DestinationDirectory => MacosAskedValue::DestinationDirectory,
        ParamType::NewFile { .. } => MacosAskedValue::NewFile,
        ParamType::Entries { .. } => MacosAskedValue::Entries,
        ParamType::Flag => MacosAskedValue::Flag,
        ParamType::Choice(_) => MacosAskedValue::Choice,
        ParamType::Number { .. } => MacosAskedValue::Number,
        ParamType::Text(_) => MacosAskedValue::Text,
        ParamType::Secret => MacosAskedValue::Secret,
    }
}
