//! What a person is asked: for parameters, before something is destroyed, and the
//! app's own questions.

use std::borrow::Cow;

use diogenes_plan::{PlanJobLineOrder, PlanJobLineStep, PlanLabel};
use diogenes_plan::kde::{
    KdeActionEffect, KdeActionMaker, KdeActionPlan, KdeBeforeConsequence, KdeCatalogActionPlan, KdeConsequencePlan, KdeEntryFailedPlan, KdeFileDialogMode, KdeFileDialogPlan,
    KdeFileFilter, KdeFormRow, KdeGatheringDialog, KdeGatheringPlan, KdeGoAheadPlan, KdeGoAheadWords, KdeGuiItem, KdeIconName, KdeJobPasswordPlan, KdeJobQuestionsPlan, KdeJobQueuedWords,
    KdeNameTakenByAFolderPlan, KdeNameTakenPlan, KdeNameTakenSource, KdeMessageBoxAnswer, KdeMessageBoxButton, KdeMessageBoxKind, KdeMessageBoxPlan, KdeRefusalsPlan,
    KdeMessageBoxPosition, KdeMessageBoxText, KdeQuestionPlan,
};
use diogenes_ui_hints::{OperationConsequence, QuestionChoiceRole, StandardActionRole};
use diogenes_ui_model::{
    ActionDeclaration, ActionEffect, ActionNaming, DeclaredRef, DocumentContents, DocumentKindId, NounPhrase, OperationDeclaration, ParamBinding, ParamDeclaration, ParamType,
    QuestionChoiceDeclaration, QuestionDeclaration,
};

use super::{KdeResolver, is_offered, role_of};
use crate::rules::{KdeAskedValue, KdeGatheringMeans, KdeGoAheadRule, KdeGoAheadTexts, KdeJobQuestionRules, KdeJobQueuedRule, KdeRefusalsRule, KdeRule};
use crate::wording::{self, words};

/// The most buttons a `KMessageBox` has for going on, beside "Cancel".
const WAYS_ON: usize = 2;

impl<'a> KdeResolver<'a> {
    // ---- before something is destroyed -------------------------------------------------

    pub(super) fn consequences(&mut self) -> Vec<KdeConsequencePlan> {
        let mut consequences = Vec::new();
        for action in self.offered_actions() {
            let Some(OperationConsequence::Destructive { reversal }) = self.performed(action).map(|operation| operation.consequence) else { continue };
            let subject = DeclaredRef::Action(action.id);
            let Some(row) = self.rules.consequences.iter().find(|row| row.reversal == reversal).copied() else {
                self.unanswered(subject, "the table of consequences has no row for whether it can be undone: restore the row");
                continue;
            };
            self.record(subject, &row.rule);
            let before = match row.asks {
                None => KdeBeforeConsequence::ProceedWithoutAsking,
                Some(cost) => KdeBeforeConsequence::Ask(self.consequence_box(action, cost)),
            };
            consequences.push(KdeConsequencePlan { action: action.id, before, because: row.rule.because() });
        }
        consequences
    }

    /// Nobody writes this box (0002 D7.1): it is made of what the action is called
    /// and what it is done to. "Permanently delete all items from the Trash?" is how
    /// the guidelines want it, and not "Are you sure you want to"
    /// (text_and_labels, "Mood and tone").
    fn consequence_box(&mut self, action: &'a ActionDeclaration, cost: &'static str) -> KdeMessageBoxPlan {
        // A role's word is a bare verb and can take what it is done to; the app's own
        // name for an action may already have it.
        let items = role_of(action).and_then(|_| self.done_to(action));
        let (titles, labels) = (self.rules.wording.titles.0, self.rules.wording.labels.0);
        let with_items = |verb: String, casing| match items {
            Some(items) => format!("{verb} {}", self.text(items.many, casing)),
            None => verb,
        };
        let (title, question) = match action.naming {
            ActionNaming::Standard(_) => {
                let verb = self.verb(action);
                (with_items(verb.clone(), titles), with_items(verb, labels))
            }
            ActionNaming::Named { phrase, .. } => (self.text(phrase, titles), self.text(phrase, labels)),
        };
        let proceed = match (role_of(action), action.naming) {
            (Some(StandardActionRole::Delete), _) => KdeGuiItem::StandardDelete,
            (_, ActionNaming::Named { phrase, icon, .. }) => {
                let icon = self.icon(DeclaredRef::Action(action.id), icon).map(|name| KdeIconName(name.into()));
                KdeGuiItem::Custom { label: self.title(phrase), icon }
            }
            (_, ActionNaming::Standard(_)) => KdeGuiItem::Custom { label: words(self.verb(action)), icon: None },
        };
        KdeMessageBoxPlan {
            kind: KdeMessageBoxKind::Warning,
            title: words(title),
            text: KdeMessageBoxText::Message(wording::platform_tells(format!("{question}? {cost}"))),
            dangerous: true,
            buttons: vec![
                KdeMessageBoxButton { position: KdeMessageBoxPosition::Primary, answer: KdeMessageBoxAnswer::Proceed, gui_item: proceed },
                KdeMessageBoxButton {
                    position: KdeMessageBoxPosition::Cancel,
                    answer: KdeMessageBoxAnswer::Dismiss,
                    gui_item: KdeGuiItem::StandardCancel,
                },
            ]
            .into(),
        }
    }

    /// What the items of the selection are that an action works on.
    fn done_to(&self, action: &ActionDeclaration) -> Option<NounPhrase> {
        let ActionEffect::Performs { bindings, .. } = action.effect else { return None };
        let operation = self.performed(action)?;
        let of = bindings.iter().filter(|entry| entry.binding == ParamBinding::CurrentSelection).find_map(|entry| {
            operation.params.iter().find(|param| param.id == entry.param).and_then(|param| match param.value {
                ParamType::Entries { of } => Some(of),
                _ => None,
            })
        })?;
        self.definition.collections.iter().find(|collection| collection.id == of).map(|collection| collection.item)
    }

    /// What an action is called, without ornament.
    pub(super) fn verb(&self, action: &ActionDeclaration) -> String {
        match action.naming {
            ActionNaming::Named { phrase, .. } => self.text(phrase, self.rules.wording.titles.0),
            ActionNaming::Standard(role) => self.role_row(role).map_or_else(String::new, |row| row.verb.to_owned()),
        }
    }

    // ---- for parameters ------------------------------------------------------------------

    pub(super) fn gathering(&mut self, actions: &[KdeActionPlan]) -> Vec<KdeGatheringPlan> {
        let mut gathering = Vec::new();
        for action in self.offered_actions().filter(|action| action.asks()) {
            let Some(planned) = actions.iter().find(|planned| planned.action == action.id) else { continue };
            gathering.extend(self.gathering_for(action, planned));
        }
        gathering
    }

    /// What finishes a gathering says: what is then done, and not what the command is called, which
    /// the title says ("Extract To" is no answer to where to). A role has KDE's word
    /// (0042 section 5).
    fn finishing(&self, action: &ActionDeclaration, operation: &OperationDeclaration) -> PlanLabel {
        match (action.naming, operation.verb) {
            (ActionNaming::Named { .. }, Some(verb)) => self.title(verb),
            // Without a verb the definition is ill-formed, and is reported as that.
            _ => words(self.verb(action)),
        }
    }

    /// Everything in one dialog: "Don't display more than one dialog at a time."
    fn gathering_for(&mut self, action: &'a ActionDeclaration, planned: &KdeActionPlan) -> Option<KdeGatheringPlan> {
        let ActionEffect::Performs { bindings, .. } = action.effect else { return None };
        let operation = self.performed(action)?;

        let mut asked: Vec<(&ParamDeclaration, KdeGatheringMeans, KdeRule)> = Vec::new();
        for entry in bindings.iter().filter(|entry| entry.binding == ParamBinding::Ask) {
            let Some(param) = operation.params.iter().find(|param| param.id == entry.param && is_offered(param.offered_on)) else { continue };
            let subject = DeclaredRef::Param { operation: operation.id, param: param.id };
            let value = asked_value(param.value);
            let Some(row) = self.rules.gathering.iter().find(|row| row.asked == value).copied() else {
                self.unanswered(subject, "the table of ways to ask has no row for its kind of value: restore the row");
                continue;
            };
            if row.by == KdeGatheringMeans::NoIdiom {
                self.unanswered(subject, "KDE has no way to ask for such a value in a dialog: bind it to the current selection instead");
                continue;
            }
            if matches!(row.by, KdeGatheringMeans::File(_)) && asked.iter().any(|(_, means, _)| matches!(means, KdeGatheringMeans::File(_))) {
                self.unanswered(subject, "it is the second file its action asks for, and a dialog has one file widget: ask for one of them");
                continue;
            }
            self.record(subject, &row.rule);
            self.record(DeclaredRef::Action(action.id), &row.rule);
            asked.push((param, row.by, row.rule));
        }

        let file = asked.iter().find_map(|&(param, means, rule)| match means {
            KdeGatheringMeans::File(mode) => Some((param, mode, rule)),
            _ => None,
        });
        let rows: Vec<KdeFormRow> = asked
            .iter()
            .filter_map(|&(param, means, _)| match means {
                KdeGatheringMeans::Row(control) | KdeGatheringMeans::Password(control) => {
                    Some(KdeFormRow { param: param.id, label: PlanLabel::phrase(param.label, self.rules.wording.labels.0), control })
                }
                KdeGatheringMeans::File(_) | KdeGatheringMeans::NoIdiom => None,
            })
            .collect();

        let (dialog, rule) = match (file, asked.as_slice()) {
            (Some((param, mode, rule)), _) => {
                // The words of KDE's own action are for KDE to choose, and so its dialogs keep KDE's.
                let is_ours = matches!(planned.made_by, KdeActionMaker::Custom(_));
                let accept_label = (is_ours && mode == KdeFileDialogMode::Directory).then(|| self.finishing(action, operation));
                let rule = if accept_label.is_some() { self.rules.destination_named_after_action } else { rule };
                let (offers, title) = (self.file_filter(action, param), self.dialog_title(action, planned));
                let file = KdeFileDialogPlan { param: param.id, mode, offers, title, accept_label };
                if rows.is_empty() {
                    (KdeGatheringDialog::FileDialog(file), rule)
                } else {
                    (KdeGatheringDialog::FileWidgetWithOptions { file, options: rows.into() }, self.rules.one_dialog)
                }
            }
            (None, []) => return None,
            (None, [(param, KdeGatheringMeans::Password(_), rule)]) => {
                (KdeGatheringDialog::PasswordDialog { param: param.id, prompt: PlanLabel::phrase(param.label, self.rules.wording.labels.0) }, *rule)
            }
            (None, [(_, _, rule), ..]) => {
                let accept_label = self.finishing(action, operation);
                (KdeGatheringDialog::FormDialog { title: self.dialog_title(action, planned), rows: rows.into(), accept_label }, *rule)
            }
        };
        self.record(DeclaredRef::Action(action.id), &rule);
        Some(KdeGatheringPlan { action: action.id, dialog, because: rule.because() })
    }

    /// "Echo its label in the dialog title. Good: Save… → Save File"
    /// (text_and_labels, "Window titles"): the command, and what it is done to where
    /// the command does not say. Ark's is "Open Archive".
    fn dialog_title(&self, action: &ActionDeclaration, planned: &KdeActionPlan) -> PlanLabel {
        if let KdeActionMaker::Custom(custom) = &planned.made_by {
            return wording::without_ellipsis(&custom.label);
        }
        let verb = self.verb(action);
        let mut kinds = self.definition.documents.iter().filter(|kind| is_offered(kind.offered_on));
        match (role_of(action), kinds.next(), kinds.next()) {
            (Some(StandardActionRole::Open | StandardActionRole::New), Some(only), None) => {
                words(format!("{verb} {}", self.text(only.noun.one, self.rules.wording.titles.0)))
            }
            _ => words(verb),
        }
    }

    fn file_filter(&mut self, action: &ActionDeclaration, param: &ParamDeclaration) -> KdeFileFilter {
        let kinds: Vec<DocumentKindId> = match param.value {
            ParamType::NewFile { kind } => vec![kind],
            ParamType::ExistingFiles { .. } if role_of(action) == Some(StandardActionRole::Open) => {
                let rule = self.rules.open_lists_documents;
                self.record(DeclaredRef::Action(action.id), &rule);
                self.definition.documents.iter().filter(|kind| is_offered(kind.offered_on)).map(|kind| kind.id).collect()
            }
            _ => Vec::new(),
        };
        if kinds.is_empty() { KdeFileFilter::Anything } else { KdeFileFilter::Documents(kinds.into()) }
    }

    // ---- the app's own questions -------------------------------------------------------------

    pub(super) fn questions(&mut self) -> Vec<KdeQuestionPlan> {
        self.definition.questions.iter().filter(|question| is_offered(question.offered_on)).map(|question| self.question(question)).collect()
    }

    /// The choice that dismissing the box makes is "Cancel", which Escape presses, or
    /// the second of two (`questionTwoActions` returns `SecondaryAction` for anything
    /// that is not the primary one). The others are the primary and the secondary
    /// button, in the table's order.
    fn question(&mut self, question: &'a QuestionDeclaration) -> KdeQuestionPlan {
        let subject = DeclaredRef::Question(question.id);
        let mut ways_on: Vec<&QuestionChoiceDeclaration> = Vec::new();
        let offered = || question.choices.iter().filter(|choice| is_offered(choice.offered_on));
        for row in self.rules.choices.iter() {
            ways_on.extend(offered().filter(|choice| choice.role == row.role && choice.id != question.if_dismissed));
        }
        if offered().any(|choice| !self.rules.choices.iter().any(|row| row.role == choice.role)) {
            self.unanswered(subject, "the table of choices has no row for what one of its choices means: restore the row");
        }
        if ways_on.len() > WAYS_ON {
            self.unanswered(
                subject,
                "it has more than three choices, and a `KMessageBox` has at most three buttons \
                 (https://api.kde.org/kmessagebox.html): ask for less at once",
            );
        }

        let is_dangerous = ways_on.first().is_some_and(|choice| choice.role == QuestionChoiceRole::ProceedDestructively);
        let mut buttons: Vec<KdeMessageBoxButton> = Vec::new();
        for (choice, position) in ways_on.iter().zip([KdeMessageBoxPosition::Primary, KdeMessageBoxPosition::Secondary]) {
            buttons.push(self.question_button(choice, position));
        }
        if let Some(way_back) = offered().find(|choice| choice.id == question.if_dismissed) {
            let is_second_of_two = buttons.len() == 1 && way_back.role != QuestionChoiceRole::Cancel;
            let position = if is_second_of_two { KdeMessageBoxPosition::Secondary } else { KdeMessageBoxPosition::Cancel };
            buttons.push(self.question_button(way_back, position));
        }

        let rule = self.rules.question;
        self.record(subject, &rule);
        KdeQuestionPlan {
            question: question.id,
            message_box: KdeMessageBoxPlan {
                kind: if is_dangerous { KdeMessageBoxKind::Warning } else { KdeMessageBoxKind::Question },
                title: self.plain_title(question.heading),
                text: match question.body {
                    Some(message) => KdeMessageBoxText::Message(wording::told(message)),
                    None => KdeMessageBoxText::Heading(PlanLabel::phrase(question.heading, self.rules.wording.labels.0)),
                },
                dangerous: is_dangerous,
                buttons: buttons.into(),
            },
            because: rule.because(),
        }
    }

    // ---- the questions of a job, and its end ----------------------------------------------------

    pub(super) fn job_questions(&self) -> KdeJobQuestionsPlan {
        let KdeJobQuestionRules { name_taken, name_taken_by_a_folder: (folder_title, folder_rule), password, entry_failed, go_ahead, while_unanswered } = self.rules.job_questions;
        KdeJobQuestionsPlan {
            name_taken: KdeNameTakenPlan {
                title: words(name_taken.title),
                refused_title: words(name_taken.refused_title),
                source: if self.definition.documents.iter().filter(|kind| is_offered(kind.offered_on)).all(|kind| kind.contents == DocumentContents::AnArchive) {
                    KdeNameTakenSource::InTheArchive
                } else {
                    KdeNameTakenSource::UnderTheDocument
                },
                cancel: name_taken.cancel,
                because: name_taken.rule.because(),
            },
            name_taken_by_a_folder: KdeNameTakenByAFolderPlan { title: words(folder_title), because: folder_rule.because() },
            password: KdeJobPasswordPlan {
                prompt_for_entry: wording::platform_tells(password.for_entry),
                prompt_for_the_whole: wording::platform_tells(password.for_the_whole),
                after_a_wrong_one: wording::platform_tells(password.after_a_wrong_one),
                cancel: password.cancel,
                because: password.rule.because(),
            },
            entry_failed: KdeEntryFailedPlan { cancel: entry_failed.cancel, because: entry_failed.rule.because() },
            go_ahead: go_ahead_plan(go_ahead),
            while_unanswered: words(while_unanswered),
        }
    }

    /// 0054 section 2: whoever wants another order passes another table.
    pub(super) fn job_line(&self) -> PlanJobLineOrder {
        let steps = self.rules.job_line.iter().map(|row| PlanJobLineStep { circumstance: row.circumstance, answer: row.answer, because: row.rule.because() });
        PlanJobLineOrder { steps: steps.collect() }
    }

    pub(super) fn queued(&self) -> KdeJobQueuedWords {
        let KdeJobQueuedRule { at_once, same_device, unfinished } = self.rules.queued;
        KdeJobQueuedWords { at_once: words(at_once), same_device: words(same_device), unfinished: words(unfinished) }
    }

    pub(super) fn refusals(&self) -> KdeRefusalsPlan {
        let KdeRefusalsRule { line, several, settings_not_saved, mistake, setting_not_written, rule } = &self.rules.refusals;
        let tells = |text: &&'static str| wording::platform_tells(*text);
        KdeRefusalsPlan {
            line: words(*line),
            several: tells(several),
            settings_not_saved: tells(settings_not_saved),
            mistake: tells(mistake),
            setting_not_written: setting_not_written.node.clone(),
            because: rule.because(),
        }
    }

    /// Only for a caller whose rules let something end the process.
    pub(super) fn quit_with_jobs(&self, actions: &[KdeActionPlan], catalog: &[KdeCatalogActionPlan]) -> Option<KdeMessageBoxPlan> {
        let mut effects = actions.iter().map(|action| action.effect).chain(catalog.iter().map(|action| action.effect));
        if !effects.any(|effect| effect == KdeActionEffect::Quit) {
            return None;
        }
        let rule = self.rules.quit_with_jobs;
        let button = |position, answer, gui_item| KdeMessageBoxButton { position, answer, gui_item };
        let proceed = KdeGuiItem::Custom { label: words(rule.proceed), icon: Some(KdeIconName(rule.icon.into())) };
        Some(KdeMessageBoxPlan {
            kind: KdeMessageBoxKind::Warning,
            title: words(rule.title),
            text: KdeMessageBoxText::Message(wording::platform_tells(rule.text)),
            // Neither button is one to press by mistake (0027 item 5.8).
            dangerous: true,
            buttons: vec![
                button(KdeMessageBoxPosition::Primary, KdeMessageBoxAnswer::Proceed, proceed),
                button(KdeMessageBoxPosition::Cancel, KdeMessageBoxAnswer::Dismiss, KdeGuiItem::StandardCancel),
            ]
            .into(),
        })
    }

    fn question_button(&self, choice: &QuestionChoiceDeclaration, position: KdeMessageBoxPosition) -> KdeMessageBoxButton {
        let row = self.rules.choices.iter().find(|row| row.role == choice.role);
        let gui_item = match row {
            Some(row) if row.is_worded_by_kde => KdeGuiItem::StandardCancel,
            _ => KdeGuiItem::Custom {
                label: self.title(choice.label),
                icon: row.and_then(|row| row.icon).map(|name| KdeIconName(Cow::Borrowed(name))),
            },
        };
        KdeMessageBoxButton { position, answer: KdeMessageBoxAnswer::Choose(choice.id), gui_item }
    }
}

fn asked_value(value: ParamType) -> KdeAskedValue {
    match value {
        ParamType::ExistingFiles { many: false } => KdeAskedValue::ExistingFile,
        ParamType::ExistingFiles { many: true } => KdeAskedValue::ExistingFiles,
        ParamType::DestinationDirectory => KdeAskedValue::DestinationDirectory,
        ParamType::NewFile { .. } => KdeAskedValue::NewFile,
        ParamType::Entries { .. } => KdeAskedValue::Entries,
        ParamType::Flag => KdeAskedValue::Flag,
        ParamType::Choice(_) => KdeAskedValue::Choice,
        ParamType::Number { .. } => KdeAskedValue::Number,
        ParamType::Text(_) => KdeAskedValue::Text,
        ParamType::Secret => KdeAskedValue::Secret,
    }
}

fn go_ahead_plan(KdeGoAheadRule { about, many_folders: KdeGoAheadTexts { title, text, of_one }, so_far, lacks_bytes, lacks_files, proceed, icon, cancel, rule }: KdeGoAheadRule) -> KdeGoAheadPlan {
    let instead = |KdeGoAheadTexts { title, text, of_one }: KdeGoAheadTexts| KdeGoAheadWords { title: words(title), text: wording::platform_tells(text), text_of_one: of_one.map(wording::platform_tells) };
    let button = |position, answer, gui_item| KdeMessageBoxButton { position, answer, gui_item };
    let proceed = KdeGuiItem::Custom { label: words(proceed), icon: Some(KdeIconName(icon.into())) };
    KdeGoAheadPlan {
        message_box: KdeMessageBoxPlan {
            kind: KdeMessageBoxKind::Warning,
            title: words(title),
            text: KdeMessageBoxText::Message(wording::platform_tells(text)),
            dangerous: true,
            buttons: vec![
                button(KdeMessageBoxPosition::Primary, KdeMessageBoxAnswer::Proceed, proceed),
                button(KdeMessageBoxPosition::Cancel, KdeMessageBoxAnswer::Dismiss, KdeGuiItem::StandardCancel),
            ]
            .into(),
        },
        about: words(about),
        // It counts, so a rule without a text for one item says the other: that the number is in it is for C12.
        text_of_one: wording::platform_tells(of_one.unwrap_or(text)),
        so_far: instead(so_far),
        lacks_bytes: instead(lacks_bytes),
        lacks_files: instead(lacks_files),
        cancel,
        because: rule.because(),
    }
}
