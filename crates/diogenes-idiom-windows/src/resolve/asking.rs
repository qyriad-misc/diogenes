//! What a person is asked: for parameters, before something is destroyed, and the
//! app's own questions.

use diogenes_plan::PlanLabel;
use diogenes_plan::windows::{
    WindowsActionPlan, WindowsBeforeConsequence, WindowsCommandBarItem, WindowsConsequencePlan, WindowsFileDialogMode, WindowsFileDialogPlan, WindowsFileTypes, WindowsFormPlan,
    WindowsFormRow, WindowsGatheringPlan, WindowsGatheringStep, WindowsInitialFolder, WindowsPromptAnswer, WindowsPromptButton, WindowsPromptPlan,
    WindowsQuestionPlan,
};
use diogenes_ui_hints::{OperationConsequence, StandardActionRole};
use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionNaming, DeclaredRef, DocumentKindId, OperationDeclaration, ParamBinding, ParamDeclaration, ParamDefault, ParamType, PhraseKey,
    QuestionDeclaration,
};

use super::{WindowsResolver, is_offered, role_of};
use crate::rules::{WindowsAskedValue, WindowsConsequenceRule, WindowsGatheringMeans, WindowsRoleWords};
use crate::wording::{self, words};

impl<'a> WindowsResolver<'a> {
    // ---- before something is destroyed -------------------------------------------------

    fn consequence_rule(&self, action: &ActionDeclaration) -> Option<Result<WindowsConsequenceRule, ()>> {
        let OperationConsequence::Destructive { reversal } = self.performed(action)?.consequence else { return None };
        Some(self.rules.consequences.iter().find(|row| row.reversal == reversal).copied().ok_or(()))
    }

    /// Whether, on Windows, somebody is asked before this action destroys something.
    pub(super) fn asks_about_consequence(&self, action: &ActionDeclaration) -> bool {
        matches!(self.consequence_rule(action), Some(Ok(row)) if row.asks.is_some())
    }

    pub(super) fn consequences(&mut self) -> Vec<WindowsConsequencePlan> {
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
                None => WindowsBeforeConsequence::ProceedWithoutAsking,
                Some(cost) => WindowsBeforeConsequence::Ask(self.consequence_prompt(action, cost)),
            };
            consequences.push(WindowsConsequencePlan { action: action.id, before, because: row.rule.because() });
        }
        consequences
    }

    /// Nobody writes this prompt (0002 D7.1): it is made of what the action is called
    /// and what it is done to.
    fn consequence_prompt(&self, action: &ActionDeclaration, cost: &'static str) -> WindowsPromptPlan {
        let text = |label: &PlanLabel| diogenes_plan::render_label(label, self.definition.phrases);
        let mut proceed = self.verb(action);
        // A role's word is a bare verb and can take what it is done to; the app's own
        // name for an action may already have it.
        let done_to = role_of(action).and_then(|_| self.done_to(action)).map(|items| format!(" the selected {}", text(&self.label(items))));
        let heading = words(format!("{}{}?", text(&proceed), done_to.unwrap_or_default()));

        wording::give_access_keys(&mut [&mut proceed], &[self.wished_access_key(WindowsCommandBarItem::Action(action.id))], self.definition.phrases);
        WindowsPromptPlan {
            heading,
            body: Some(wording::platform_tells(cost)),
            // The one that does it is on the left; what is safe is on the right and,
            // for a risky action, the default (`uxguide/mess-confirm`, "Default values").
            buttons: vec![
                WindowsPromptButton { answer: WindowsPromptAnswer::Proceed, label: proceed, is_default: false, is_cancel: false },
                WindowsPromptButton { answer: WindowsPromptAnswer::Dismiss, label: words("Cancel"), is_default: true, is_cancel: true },
            ]
            .into(),
        }
    }

    /// What the items are called that an action works on, if it works on the
    /// selection.
    fn done_to(&self, action: &ActionDeclaration) -> Option<PhraseKey> {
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
            ActionNaming::Named { phrase, .. } => self.label(phrase),
            ActionNaming::Standard(role) => {
                let row = self.rules.roles.iter().find(|row| row.role == role);
                words(row.map_or("", |row| match row.words {
                    WindowsRoleWords::Words(verb) | WindowsRoleWords::BeforeAppName(verb) => verb,
                }))
            }
        }
    }

    // ---- for parameters ------------------------------------------------------------------

    /// What finishes a gathering says: what is then done, and not what the command is called, which
    /// the title says ("Extract To" is no answer to where to). A role has the platform's word
    /// (0042 section 5).
    fn finishing(&self, action: &ActionDeclaration, operation: &OperationDeclaration) -> PlanLabel {
        match (action.naming, operation.verb) {
            (ActionNaming::Named { .. }, Some(verb)) => self.label(verb),
            // Without a verb the definition is ill-formed, and is reported as that.
            _ => self.verb(action),
        }
    }

    pub(super) fn gathering(&mut self, actions: &[WindowsActionPlan]) -> Vec<WindowsGatheringPlan> {
        let mut gathering = Vec::new();
        for action in self.offered_actions().filter(|action| action.asks()) {
            let Some(planned) = actions.iter().find(|planned| planned.placed.action == action.id) else { continue };
            gathering.extend(self.gathering_for(action, planned));
        }
        gathering
    }

    /// One step after another, in the order the action asks. Rows that follow each
    /// other are one prompt.
    fn gathering_for(&mut self, action: &'a ActionDeclaration, planned: &WindowsActionPlan) -> Option<WindowsGatheringPlan> {
        let ActionEffect::Performs { bindings, .. } = action.effect else { return None };
        let operation = self.performed(action)?;
        // "Set the dialog box title to reflect the command that launched it."
        let title = wording::without_ellipsis(&planned.label);
        let mut steps: Vec<WindowsGatheringStep> = Vec::new();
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
                WindowsGatheringMeans::NoIdiom => {
                    self.unanswered(subject, "Windows has no way to ask for such a value in a dialog: bind it to the current selection instead");
                    continue;
                }
                WindowsGatheringMeans::FileDialog { mode, accept } => {
                    steps.push(WindowsGatheringStep::FileDialog(WindowsFileDialogPlan {
                        param: param.id,
                        mode,
                        offers: self.file_types(action, param),
                        title: title.clone(),
                        accept_label: accept.map_or_else(|| self.finishing(action, operation), words),
                        // What the app works out belongs to this document, as "beside the
                        // archive" does. Otherwise the dialog knows best where the user
                        // was last.
                        initial_folder: match (mode, param.default) {
                            (WindowsFileDialogMode::PickFolder | WindowsFileDialogMode::Save, ParamDefault::Computed { .. }) => WindowsInitialFolder::Imposed,
                            _ => WindowsInitialFolder::Suggested,
                        },
                    }));
                }
                WindowsGatheringMeans::Row(control) => {
                    let form_row = WindowsFormRow { param: param.id, label: self.label(param.label), control };
                    if let Some(WindowsGatheringStep::Form(form)) = steps.last_mut() {
                        form.rows.to_mut().push(form_row);
                    } else {
                        steps.push(WindowsGatheringStep::Form(WindowsFormPlan {
                            heading: title.clone(),
                            rows: vec![form_row].into(),
                            accept_label: self.finishing(action, operation),
                            cancel_label: words("Cancel"),
                        }));
                    }
                }
            }
            because.get_or_insert(row.rule.because());
        }
        Some(WindowsGatheringPlan { action: action.id, steps: steps.into(), because: because? })
    }

    fn file_types(&mut self, action: &ActionDeclaration, param: &ParamDeclaration) -> WindowsFileTypes {
        let kinds: Vec<DocumentKindId> = match param.value {
            ParamType::NewFile { kind } => vec![kind],
            ParamType::ExistingFiles { .. } if role_of(action) == Some(StandardActionRole::Open) => {
                let rule = self.rules.open_lists_documents;
                self.record(DeclaredRef::Action(action.id), &rule);
                self.definition.documents.iter().filter(|kind| is_offered(kind.offered_on)).map(|kind| kind.id).collect()
            }
            _ => Vec::new(),
        };
        let label = match kinds.as_slice() {
            [] => return WindowsFileTypes::Anything,
            [only] => match self.definition.documents.iter().find(|kind| kind.id == *only) {
                Some(kind) => self.noun(kind.noun.many),
                None => return WindowsFileTypes::Anything,
            },
            _ => words("All supported files"),
        };
        WindowsFileTypes::Documents { kinds: kinds.into(), label, all_files_label: words("All files") }
    }

    // ---- the app's own questions -------------------------------------------------------------

    pub(super) fn questions(&mut self) -> Vec<WindowsQuestionPlan> {
        self.definition.questions.iter().filter(|question| is_offered(question.offered_on)).map(|question| self.question(question)).collect()
    }

    fn question(&mut self, question: &QuestionDeclaration) -> WindowsQuestionPlan {
        let subject = DeclaredRef::Question(question.id);
        let choices: Vec<_> = question.choices.iter().filter(|choice| is_offered(choice.offered_on)).collect();
        if choices.len() > 3 {
            self.unanswered(
                subject,
                "it has more than three choices, and a dialog on Windows has one safe button and \"one or two action buttons\" \
                 (https://learn.microsoft.com/windows/apps/develop/ui/controls/dialogs-and-flyouts/dialogs): ask for less at once",
            );
        }
        if choices.iter().any(|choice| !self.rules.choices.iter().any(|row| row.role == choice.role)) {
            self.unanswered(subject, "the table of choices has no row for what one of its choices means: restore the row");
        }

        let mut buttons: Vec<WindowsPromptButton> = Vec::new();
        let mut wishes = Vec::new();
        // The table's order is the buttons'.
        for row in self.rules.choices.iter() {
            for choice in choices.iter().filter(|choice| choice.role == row.role) {
                let has_default = buttons.iter().any(|button| button.is_default);
                wishes.push(self.phrase_access_key(choice.label));
                buttons.push(WindowsPromptButton {
                    answer: WindowsPromptAnswer::Choose(choice.id),
                    label: self.label(choice.label),
                    is_default: row.may_be_default && !has_default,
                    is_cancel: choice.id == question.if_dismissed,
                });
            }
        }
        wording::give_access_keys(&mut buttons.iter_mut().map(|button| &mut button.label).collect::<Vec<_>>(), &wishes, self.definition.phrases);

        let rule = self.rules.question;
        self.record(subject, &rule);
        WindowsQuestionPlan {
            question: question.id,
            prompt: WindowsPromptPlan {
                heading: self.label(question.heading),
                body: question.body.map(wording::told),
                buttons: buttons.into(),
            },
            because: rule.because(),
        }
    }
}

fn asked_value(value: ParamType) -> WindowsAskedValue {
    match value {
        ParamType::ExistingFiles { many: false } => WindowsAskedValue::ExistingFile,
        ParamType::ExistingFiles { many: true } => WindowsAskedValue::ExistingFiles,
        ParamType::DestinationDirectory => WindowsAskedValue::DestinationDirectory,
        ParamType::NewFile { .. } => WindowsAskedValue::NewFile,
        ParamType::Entries { .. } => WindowsAskedValue::Entries,
        ParamType::Flag => WindowsAskedValue::Flag,
        ParamType::Choice(_) => WindowsAskedValue::Choice,
        ParamType::Number { .. } => WindowsAskedValue::Number,
        ParamType::Text(_) => WindowsAskedValue::Text,
        ParamType::Secret => WindowsAskedValue::Secret,
    }
}
