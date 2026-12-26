//! What a person is asked: for parameters, before something is destroyed, and the
//! app's own questions.

use diogenes_plan::PlanLabel;
use diogenes_plan::gnome::{
    GnomeActionPlan, GnomeAlertAnswer, GnomeAlertDialogPlan, GnomeAlertResponse, GnomeBeforeConsequence, GnomeConsequencePlan, GnomeFileDialogMode,
    GnomeFileDialogPlan, GnomeFileFilter, GnomeFormDialogPlan, GnomeFormRow, GnomeGatheringPlan, GnomeGatheringStep, GnomeQuestionPlan,
    GnomeResponseAppearance,
};
use diogenes_ui_hints::{OperationConsequence, StandardActionRole};
use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionNaming, DeclaredRef, DocumentKindId, OperationDeclaration, ParamBinding, ParamDeclaration, ParamType, QuestionDeclaration,
};

use super::{GnomeResolver, is_offered, role_of};
use crate::rules::{GnomeAskedValue, GnomeConsequenceRule, GnomeGatheringMeans};
use crate::wording::{self, words};

impl<'a> GnomeResolver<'a> {
    fn performed(&self, action: &ActionDeclaration) -> Option<&'a OperationDeclaration> {
        match action.effect {
            ActionEffect::Performs { operation, .. } => self.operation(operation),
            _ => None,
        }
    }

    // ---- before something is destroyed -------------------------------------------------

    fn consequence_rule(&self, action: &ActionDeclaration) -> Option<Result<GnomeConsequenceRule, ()>> {
        let OperationConsequence::Destructive { reversal } = self.performed(action)?.consequence else { return None };
        Some(self.rules.consequences.iter().find(|row| row.reversal == reversal).copied().ok_or(()))
    }

    /// Whether, on GNOME, somebody is asked before this action destroys something.
    pub(super) fn asks_about_consequence(&self, action: &ActionDeclaration) -> bool {
        matches!(self.consequence_rule(action), Some(Ok(row)) if row.asks.is_some())
    }

    pub(super) fn consequences(&mut self) -> Vec<GnomeConsequencePlan> {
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
                None => GnomeBeforeConsequence::ProceedWithoutAsking,
                Some(cost) => GnomeBeforeConsequence::Ask(self.consequence_dialog(action, cost)),
            };
            consequences.push(GnomeConsequencePlan { action: action.id, before, because: row.rule.because() });
        }
        consequences
    }

    /// Nobody writes this dialog (0002 D7.1): it is made of what the action is
    /// called and what it is done to.
    fn consequence_dialog(&mut self, action: &ActionDeclaration, cost: &'static str) -> GnomeAlertDialogPlan {
        let verb = self.verb(action);
        let verb_text = diogenes_plan::render_label(&verb, self.definition.phrases);
        // A role's word is a bare verb and can take what it is done to; the app's
        // own name for an action may already have it.
        let done_to = role_of(action).and_then(|_| self.done_to(action)).map(|items| format!(" {items}")).unwrap_or_default();

        let mut cancel = words("Cancel");
        let mut proceed = verb;
        wording::give_access_keys(&mut [&mut cancel, &mut proceed], self.definition.phrases);
        GnomeAlertDialogPlan {
            heading: words(format!("{verb_text}{done_to}?")),
            body: Some(wording::platform_tells(cost)),
            // As in libadwaita's own example of a destructive question.
            responses: vec![
                GnomeAlertResponse {
                    answer: GnomeAlertAnswer::Dismiss,
                    label: cancel,
                    appearance: GnomeResponseAppearance::Default,
                    is_default: true,
                    is_close: true,
                },
                GnomeAlertResponse {
                    answer: GnomeAlertAnswer::Proceed,
                    label: proceed,
                    appearance: GnomeResponseAppearance::Destructive,
                    is_default: false,
                    is_close: false,
                },
            ]
            .into(),
        }
    }

    /// The items of the selection an action works on: "Specimens".
    fn done_to(&self, action: &ActionDeclaration) -> Option<String> {
        let ActionEffect::Performs { bindings, .. } = action.effect else { return None };
        let operation = self.performed(action)?;
        let of = bindings.iter().filter(|entry| entry.binding == ParamBinding::CurrentSelection).find_map(|entry| {
            operation.params.iter().find(|param| param.id == entry.param).and_then(|param| match param.value {
                ParamType::Entries { of } => Some(of),
                _ => None,
            })
        })?;
        let collection = self.definition.collections.iter().find(|collection| collection.id == of)?;
        Some(self.heading_text(collection.item.many))
    }

    /// What an action is called, on the button that finally does it.
    fn verb(&self, action: &ActionDeclaration) -> PlanLabel {
        match action.naming {
            ActionNaming::Named { phrase, .. } => self.heading(phrase),
            ActionNaming::Standard(role) => {
                let row = self.rules.roles.iter().find(|row| row.role == role);
                let text = row.map_or("", |row| match row.words {
                    crate::rules::GnomeRoleWords::Words(text) | crate::rules::GnomeRoleWords::BeforeAppName(text) => text,
                });
                PlanLabel { access_key: row.map(|row| row.access_key), ..words(text) }
            }
        }
    }

    // ---- for parameters ------------------------------------------------------------------

    /// What finishes a gathering says: what is then done, and not what the command is called, which
    /// the title says ("Extract To" is no answer to where to). A role has the platform's word
    /// (0042 section 5).
    fn finishing(&self, action: &ActionDeclaration, operation: &OperationDeclaration) -> PlanLabel {
        match (action.naming, operation.verb) {
            (ActionNaming::Named { .. }, Some(verb)) => self.heading(verb),
            // Without a verb the definition is ill-formed, and is reported as that.
            _ => self.verb(action),
        }
    }

    pub(super) fn gathering(&mut self, actions: &[GnomeActionPlan]) -> Vec<GnomeGatheringPlan> {
        let mut gathering = Vec::new();
        for action in self.offered_actions().filter(|action| action.asks()) {
            let Some(planned) = actions.iter().find(|planned| planned.name.id == action.id) else { continue };
            gathering.extend(self.gathering_for(action, planned));
        }
        gathering
    }

    /// One step after another, in the order the action asks. Rows that follow each
    /// other are one dialog.
    fn gathering_for(&mut self, action: &'a ActionDeclaration, planned: &GnomeActionPlan) -> Option<GnomeGatheringPlan> {
        let ActionEffect::Performs { bindings, .. } = action.effect else { return None };
        let operation = self.performed(action)?;
        let heading = wording::without_ellipsis(&planned.label);
        let mut steps: Vec<GnomeGatheringStep> = Vec::new();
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

            match row.by {
                GnomeGatheringMeans::NoIdiom => {
                    self.unanswered(subject, "GNOME has no way to ask for such a value in a dialog: bind it to the current selection instead");
                    continue;
                }
                GnomeGatheringMeans::FileDialog { mode, accept } => {
                    let mut accept_label = accept.map_or_else(|| self.finishing(action, operation), words);
                    wording::give_access_keys(&mut [&mut accept_label], self.definition.phrases);
                    steps.push(GnomeGatheringStep::FileDialog(GnomeFileDialogPlan {
                        param: param.id,
                        mode,
                        offers: self.file_filter(action, param, mode),
                        title: heading.clone(),
                        accept_label,
                    }));
                }
                GnomeGatheringMeans::Row { control, casing } => {
                    let form_row = GnomeFormRow { param: param.id, label: PlanLabel::phrase(param.label, casing), control };
                    if let Some(GnomeGatheringStep::Form(form)) = steps.last_mut() {
                        form.rows.to_mut().push(form_row);
                    } else {
                        let (mut cancel_label, mut accept_label) = (words("Cancel"), self.finishing(action, operation));
                        wording::give_access_keys(&mut [&mut cancel_label, &mut accept_label], self.definition.phrases);
                        steps.push(GnomeGatheringStep::Form(GnomeFormDialogPlan {
                            heading: heading.clone(),
                            rows: vec![form_row].into(),
                            cancel_label,
                            accept_label,
                        }));
                    }
                }
            }
            because.get_or_insert(row.rule.because());
        }
        Some(GnomeGatheringPlan { action: action.id, steps: steps.into(), because: because? })
    }

    fn file_filter(&mut self, action: &ActionDeclaration, param: &ParamDeclaration, mode: GnomeFileDialogMode) -> GnomeFileFilter {
        let kinds: Vec<DocumentKindId> = match (param.value, mode) {
            (ParamType::NewFile { kind }, _) => vec![kind],
            (ParamType::ExistingFiles { .. }, _) if role_of(action) == Some(StandardActionRole::Open) => {
                let rule = self.rules.open_lists_documents;
                self.record(DeclaredRef::Action(action.id), &rule);
                self.definition.documents.iter().filter(|kind| is_offered(kind.offered_on)).map(|kind| kind.id).collect()
            }
            _ => Vec::new(),
        };
        let label = match kinds.as_slice() {
            [] => return GnomeFileFilter::Anything,
            [only] => match self.definition.documents.iter().find(|kind| kind.id == *only) {
                Some(kind) => PlanLabel { access_key: None, ..self.heading(kind.noun.many) },
                None => return GnomeFileFilter::Anything,
            },
            _ => words("All Supported Files"),
        };
        GnomeFileFilter::Documents { kinds: kinds.into(), label, all_files_label: words("All Files") }
    }

    // ---- the app's own questions -------------------------------------------------------------

    pub(super) fn questions(&mut self) -> Vec<GnomeQuestionPlan> {
        self.definition.questions.iter().filter(|question| is_offered(question.offered_on)).map(|question| self.question(question)).collect()
    }

    fn question(&mut self, question: &QuestionDeclaration) -> GnomeQuestionPlan {
        let subject = DeclaredRef::Question(question.id);
        let choices: Vec<_> = question.choices.iter().filter(|choice| is_offered(choice.offered_on)).collect();
        if choices.len() > 3 {
            self.unanswered(
                subject,
                "it has more than three choices, and the guidelines give an alert dialog one to three buttons \
                 (https://developer.gnome.org/hig/patterns/feedback/dialogs.html): ask for less at once",
            );
        }
        if choices.iter().any(|choice| !self.rules.choices.iter().any(|row| row.role == choice.role)) {
            self.unanswered(subject, "the table of choices has no row for what one of its choices means: restore the row");
        }

        let mut responses: Vec<GnomeAlertResponse> = Vec::new();
        // The table's order is the buttons'.
        for row in self.rules.choices.iter() {
            for choice in choices.iter().filter(|choice| choice.role == row.role) {
                let has_default = responses.iter().any(|response| response.is_default);
                responses.push(GnomeAlertResponse {
                    answer: GnomeAlertAnswer::Choose(choice.id),
                    label: self.heading(choice.label),
                    appearance: row.appearance,
                    is_default: row.may_be_default && !has_default,
                    is_close: choice.id == question.if_dismissed,
                });
            }
        }
        wording::give_access_keys(&mut responses.iter_mut().map(|response| &mut response.label).collect::<Vec<_>>(), self.definition.phrases);

        let rule = self.rules.question;
        self.record(subject, &rule);
        GnomeQuestionPlan {
            question: question.id,
            dialog: GnomeAlertDialogPlan {
                heading: PlanLabel { access_key: None, ..self.heading(question.heading) },
                body: question.body.map(|message| wording::told(message, self.definition.messages)),
                responses: responses.into(),
            },
            because: rule.because(),
        }
    }
}

fn asked_value(value: ParamType) -> GnomeAskedValue {
    match value {
        ParamType::ExistingFiles { many: false } => GnomeAskedValue::ExistingFile,
        ParamType::ExistingFiles { many: true } => GnomeAskedValue::ExistingFiles,
        ParamType::DestinationDirectory => GnomeAskedValue::DestinationDirectory,
        ParamType::NewFile { .. } => GnomeAskedValue::NewFile,
        ParamType::Entries { .. } => GnomeAskedValue::Entries,
        ParamType::Flag => GnomeAskedValue::Flag,
        ParamType::Choice(_) => GnomeAskedValue::Choice,
        ParamType::Number { .. } => GnomeAskedValue::Number,
        ParamType::Text(_) => GnomeAskedValue::Text,
        ParamType::Secret => GnomeAskedValue::Secret,
    }
}
