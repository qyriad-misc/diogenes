//! From an action, or a request by name, to the app's `perform` (0011 D4.1–D4.3;
//! 0002 D7.2). Library code, written once: an app cannot forget to ask, and no
//! realiser decides whether to.
//!
//! An action's operation may have to wait for a person twice: for the parameters
//! it asks for, and for a yes where it can cost something. While it waits it is a
//! [`PendingInvocation`] beside its prompt, and goes with it: when the question is
//! dismissed, or its document closes, nothing is left that could still happen.

use std::path::{Path, PathBuf};

use diogenes_ui_model::{
    ActionId, OperationDeclaration, OperationId, OperationTarget, ParamBinding, ParamBindingEntry, ParamConstant, ParamDeclaration, ParamDefault,
    ParamId, ParamType, Platform, Setting, SettingId,
};

use crate::answering::{AskedItem, IntentOutcome, answer_lost};
use crate::document::{WaitingWork, give_the_whole_path};
use crate::job_flow::WHILE_QUITTING;
use crate::prompt::{OpenPrompt, ParamValueInShort};
use crate::state::Flow;
use crate::{
    ActionContext, ComputedParamRequest, DocumentId, DocumentLocation, JobWorkEntries, OpenedDocument, OperationArguments, OperationCall, OperationItemOutcome,
    OperationItemStep, OperationOrigin, OperationOutcome, OperationRefusal, OperationRefusalReason, OperationSubject, OperationThing, ParamValue, PromptAnswer, PromptId, PromptQuestion, RequestOrigin, SelectionSummary, SettingValue,
    StoreDiagnostic, StoreUpdateScope,
};

/// An action whose operation waits for an answer.
#[derive(Debug)]
pub(crate) struct PendingInvocation {
    action: ActionId,
    operation: &'static OperationDeclaration,
    /// In whose window.
    document: Option<DocumentId>,
    /// What it is to be done to: that document, or the files that came with the action.
    subject: OperationSubject,
    /// Of files: what the app works out for each of them when it is done.
    for_each_file: Vec<&'static ParamDeclaration>,
    /// Every value known so far. A selection in here is the one there was when
    /// the action was invoked, whatever the user selects meanwhile.
    arguments: OperationArguments,
    /// How much the entries among them come to.
    affects: SelectionSummary,
}

impl PendingInvocation {
    /// The document in whose window it was invoked.
    pub(crate) fn document(&self) -> Option<DocumentId> {
        self.document
    }

    fn origin(&self) -> OperationOrigin {
        OperationOrigin::Invoked { action: self.action }
    }
}

/// The parameters that exist here (0017 item 5), in the order declared.
fn offered(operation: &'static OperationDeclaration, platform: Platform) -> impl Iterator<Item = &'static ParamDeclaration> {
    operation.params.iter().filter(move |param| param.offered_on.contains(platform))
}

fn bad_argument(operation: OperationId, param: ParamId, message: String) -> OperationRefusal {
    OperationRefusal { operation, reason: OperationRefusalReason::BadArgument { param }, message }
}

fn bad_subject(operation: OperationId, message: String) -> OperationRefusal {
    OperationRefusal { operation, reason: OperationRefusalReason::BadSubject, message }
}

fn not_open_any_more(operation: OperationId) -> OperationRefusal {
    let message = "What this is to be done to is not open any more. Open it again, and ask once more.".to_owned();
    OperationRefusal { operation, reason: OperationRefusalReason::NotNow, message }
}

/// What the one call of the app is about, if no files were named. It follows the target: in whose
/// window something was asked of the application is for the store to know, and not for the app (0044
/// section 1).
fn done_to(declared: &OperationDeclaration, subject: &OperationSubject) -> OperationThing<'static> {
    match (declared.target, subject.document()) {
        (OperationTarget::Application, _) | (_, None) => OperationThing::Application,
        (OperationTarget::Document(_) | OperationTarget::DocumentOrFiles(_), Some(document)) => OperationThing::Document { document, named: None },
    }
}

impl Flow<'_> {
    /// 0011 D4.1, for an action that is offered and enabled: bind, compute, and
    /// then ask or go on.
    pub(crate) fn perform_action(
        &mut self,
        action: ActionId,
        operation: OperationId,
        bindings: &'static [ParamBindingEntry],
        context: &ActionContext,
    ) -> Result<IntentOutcome, OperationRefusal> {
        let of_files = !context.locations.is_empty() && self.store.view().is_done_to_files(action);
        let (window, subject) = match (of_files, context.document) {
            // It may have closed since. It only says where to ask.
            (true, window) => (window.filter(|window| self.store.documents.contains_key(window)), OperationSubject::Files(context.locations.clone())),
            (false, Some(document)) => (Some(document), OperationSubject::Document(document)),
            (false, None) => (None, OperationSubject::Application),
        };
        let declared = self.expect_operation(operation, &subject)?;
        let platform = self.store.platform;
        if !context.locations.is_empty() && !of_files {
            self.store.diagnostics.write(StoreDiagnostic::LocationsNotUsed { action, count: context.locations.len() });
        }

        // Of files nothing is known, and nothing in them can be counted.
        let document = subject.document();
        let arguments = OperationArguments::new(operation, Vec::new());
        let affects = SelectionSummary::default();
        let mut pending = PendingInvocation { action, operation: declared, document: window, subject, for_each_file: Vec::new(), arguments, affects };
        let mut asking = Vec::new();
        let mut initial = Vec::new();
        let mut to_compute = Vec::new();

        for param in offered(declared, platform) {
            let bound = bindings.iter().find(|bound| bound.param == param.id).map_or(ParamBinding::Default, |bound| bound.binding);
            match bound {
                ParamBinding::Fixed(constant) => {
                    let value = self.constant(operation, param, constant)?;
                    pending.affects.add(self.amounts_to(&value, param, document));
                    pending.arguments.push(param.id, value);
                }
                ParamBinding::CurrentSelection => {
                    let (selected, summary) = self.current_selection(operation, param, document)?;
                    pending.arguments.push(param.id, selected);
                    pending.affects.add(summary);
                }
                ParamBinding::Default => match self.declared_default(operation, param)? {
                    Some(value) => {
                        pending.affects.add(self.amounts_to(&value, param, document));
                        pending.arguments.push(param.id, value);
                    }
                    None => to_compute.push(param),
                },
                ParamBinding::Ask => {
                    asking.push(param.id);
                    match self.declared_default(operation, param) {
                        // Its field begins empty.
                        Ok(Some(ParamValue::NotGiven)) => {}
                        Ok(Some(value)) => initial.push((param.id, value)),
                        Ok(None) => to_compute.push(param),
                        // It has no default, which is the usual reason to ask.
                        Err(_) => {}
                    }
                }
            }
        }

        for param in to_compute {
            if of_files && !asking.contains(&param.id) {
                pending.for_each_file.push(param);
                continue;
            }
            // Asked for once, whatever it is done to. Of several files the first is a place to begin, of those
            // that it can be done to: a folder made from a path that is not whole would be nowhere.
            let about = match &pending.subject {
                OperationSubject::Files(files) => files.iter().find(|file| file.is_absolute()).map(|file| self.thing_at(file)),
                subject => Some(done_to(declared, subject)),
            };
            let Some(about) = about else { continue };
            let computed = self.computed(operation, param, about, &pending.arguments, pending.origin());
            match (computed, asking.contains(&param.id)) {
                (Ok(value), true) => initial.push((param.id, value)),
                (Ok(value), false) => {
                    pending.affects.add(self.amounts_to(&value, param, document));
                    pending.arguments.push(param.id, value);
                }
                (Err(refusal), true) => self.store.diagnostics.write(StoreDiagnostic::NoInitialValue { action, refusal }),
                (Err(refusal), false) => return Err(refusal),
            }
        }

        if asking.is_empty() {
            return Ok(self.confirm(pending));
        }
        initial.sort_by_key(|(param, _)| asking.iter().position(|asked| asked == param));
        self.ask_for(PromptQuestion::Gather { action, asking, initial }, pending);
        Ok(IntentOutcome::Completed)
    }

    /// The answer to a question an invocation waits for. `Err`: it does not fit,
    /// and the question stays open.
    pub(crate) fn invocation_answered(&mut self, prompt: PromptId, answer: PromptAnswer) -> Result<IntentOutcome, StoreDiagnostic> {
        let open = self.store.prompts.remove(prompt).ok_or(StoreDiagnostic::UnknownPrompt { prompt })?;

        let (open, because) = match (open, answer) {
            // Nothing is gathered, the thing is not done, the app is not called.
            (_, PromptAnswer::Dismissed) => return Ok(IntentOutcome::Completed),
            (OpenPrompt { question: PromptQuestion::Consequence { .. }, invocation: Some(pending), .. }, PromptAnswer::Proceed) => {
                return Ok(self.perform_pending(pending));
            }
            (
                OpenPrompt { question: PromptQuestion::Gather { action, asking, initial }, about, invocation: Some(mut pending), is_set_aside },
                PromptAnswer::Gathered(values),
            ) => match fits_what_was_asked(pending.operation, &asking, &values) {
                Ok(()) => {
                    for (id, value) in values {
                        if let Some(param) = pending.operation.params.iter().find(|param| param.id == id) {
                            pending.affects.add(self.amounts_to(&value, param, pending.subject.document()));
                        }
                        pending.arguments.push(id, value);
                    }
                    return Ok(self.confirm(pending));
                }
                Err(because) => {
                    (OpenPrompt { question: PromptQuestion::Gather { action, asking, initial }, about, invocation: Some(pending), is_set_aside }, because)
                }
            },
            (open, PromptAnswer::Gathered(_)) => (open, "it asks for a yes and was given parameters".to_owned()),
            (open, PromptAnswer::Proceed) => (open, "it asks for parameters and was told to go ahead without them".to_owned()),
            (open, PromptAnswer::Chose(_) | PromptAnswer::Job(_)) => {
                (open, "it was given the answer to another kind of question".to_owned())
            }
        };
        self.store.prompts.insert(prompt, open);
        Err(StoreDiagnostic::InvocationAnswerDoesNotFit { prompt, because })
    }

    /// Everything is known. 0011 D4.1d: where it can cost the user something,
    /// ask; the plan says whether anyone sees the question (0002 D7.2).
    fn confirm(&mut self, pending: PendingInvocation) -> IntentOutcome {
        if !pending.operation.is_destructive() {
            return self.perform_pending(pending);
        }
        let question = PromptQuestion::Consequence { action: pending.action, operation: pending.operation.id, affects: pending.affects };
        self.ask_for(question, pending);
        IntentOutcome::Completed
    }

    fn ask_for(&mut self, question: PromptQuestion, pending: PendingInvocation) {
        let prompt = self.store.next_prompt_id();
        self.store.prompts.insert(prompt, OpenPrompt { question, about: pending.document, invocation: Some(pending), is_set_aside: false });
    }

    fn perform_pending(&mut self, pending: PendingInvocation) -> IntentOutcome {
        let origin = pending.origin();
        let PendingInvocation { operation, subject, for_each_file, mut arguments, .. } = pending;
        if let OperationSubject::Files(files) = subject {
            return self.when_places_are_known(WaitingWork::ForEachFile { declared: operation, files, arguments, for_each_file, origin });
        }
        // They were bound in the order in which they could be. What the app gets
        // does not depend on which of them were asked for.
        arguments.put_in_order_of(operation.params);
        self.when_places_are_known(WaitingWork::AsOne { declared: operation, subject, arguments, origin })
    }

    pub(crate) fn perform_as_one(
        &mut self,
        declared: &'static OperationDeclaration,
        subject: &OperationSubject,
        arguments: &OperationArguments,
        origin: OperationOrigin,
    ) -> IntentOutcome {
        let about = done_to(declared, subject);
        // It may have waited, and somebody has closed it meanwhile.
        if about.document().is_some_and(|document| !self.store.documents.contains_key(&document)) {
            return IntentOutcome::Refused(not_open_any_more(declared.id));
        }
        self.perform_declared(declared, OperationCall { operation: declared.id, about, arguments, origin })
    }

    pub(crate) fn call_perform(&mut self, call: OperationCall<'_>) -> OperationOutcome {
        self.application.perform(call, &mut StoreUpdateScope::new(self.store, self.effects, call.origin.attendance(), self.asked))
    }

    /// 0011 D4.2: validate, fill in defaults, perform.
    ///
    /// What is not offered on this platform does not exist here: the operation
    /// is undeclared, and a parameter is neither accepted nor filled in
    /// (0017 item 5).
    ///
    /// `Err`: what is wrong lies in the call, and nothing was done to anything (0029 item 5).
    pub(crate) fn operation_requested(
        &mut self,
        operation: OperationId,
        subject: OperationSubject,
        given: Vec<(ParamId, ParamValue)>,
        origin: RequestOrigin,
    ) -> Result<IntentOutcome, OperationRefusal> {
        let declared = self.expect_operation(operation, &subject)?;
        let platform = self.store.platform;

        let mut arguments = OperationArguments::new(operation, Vec::new());
        for (id, value) in given {
            let bad = |what: String| bad_argument(operation, id, what);
            let param = offered(declared, platform)
                .find(|param| param.id == id)
                .ok_or_else(|| bad(format!("It has no parameter `{}`.", id.0)))?;
            if arguments.get(id).is_some() {
                return Err(bad(format!("The parameter `{}` was given twice.", id.0)));
            }
            value.check_given_for(param).map_err(|wrong| bad(format!("The parameter `{}` {wrong}.", id.0)))?;
            arguments.push(id, value);
        }

        let origin = OperationOrigin::Requested { origin };
        let mut for_each_file = Vec::new();
        for param in offered(declared, platform) {
            if arguments.get(param.id).is_none() {
                let value = match (self.declared_default(operation, param)?, &subject) {
                    (Some(value), _) => value,
                    (None, OperationSubject::Files(_)) => {
                        for_each_file.push(param);
                        continue;
                    }
                    (None, OperationSubject::Application | OperationSubject::Document(_)) => {
                        self.computed(operation, param, done_to(declared, &subject), &arguments, origin)?
                    }
                };
                arguments.push(param.id, value);
            }
        }
        Ok(self.when_places_are_known(match subject {
            OperationSubject::Files(files) => WaitingWork::ForEachFile { declared, files, arguments, for_each_file, origin },
            subject => WaitingWork::AsOne { declared, subject, arguments, origin },
        }))
    }

    /// 0044 section 3. `arguments` has everything but what is worked out `for_each_file`.
    pub(crate) fn perform_for_each_file(
        &mut self,
        declared: &'static OperationDeclaration,
        files: Vec<PathBuf>,
        mut arguments: OperationArguments,
        for_each_file: &[&'static ParamDeclaration],
        origin: OperationOrigin,
    ) -> Result<IntentOutcome, OperationRefusal> {
        if let Some(param) = arguments.selected_somewhere() {
            let message = "These are from an archive that is open. Name that archive, or describe the files.".to_owned();
            return Err(bad_argument(declared.id, param, message));
        }
        let mut items = Vec::with_capacity(files.len());
        for file in files {
            let (document, step) = if file.is_absolute() {
                let about = self.thing_at(&file);
                let outcome = self.perform_for_one(declared, about, &mut arguments, for_each_file, origin);
                // The next has its own.
                arguments.take_back(for_each_file);
                let step = match outcome {
                    Ok(OperationOutcome::Completed) => OperationItemStep::Done,
                    Ok(OperationOutcome::AwaitsJob(job)) => OperationItemStep::AwaitsJob(job),
                    Ok(OperationOutcome::Refused(refusal)) | Err(refusal) => OperationItemStep::Refused(refusal),
                    Ok(OperationOutcome::ForEach(_)) => {
                        self.store.diagnostics.write(StoreDiagnostic::AnswerOfAnotherForm { operation: declared.id, declared: declared.answers });
                        OperationItemStep::Refused(answer_lost(declared.id))
                    }
                };
                (about.document().map_or(OpenedDocument::NotOpen, OpenedDocument::AlreadyOpen), step)
            } else {
                (OpenedDocument::NotOpen, OperationItemStep::Refused(bad_subject(declared.id, give_the_whole_path(&file))))
            };
            items.push(AskedItem { asked_for: DocumentLocation::File(file), outcome: OperationItemOutcome { document, step } });
        }
        Ok(IntentOutcome::ForEach(items))
    }

    fn perform_for_one(
        &mut self,
        declared: &'static OperationDeclaration,
        about: OperationThing<'_>,
        arguments: &mut OperationArguments,
        to_compute: &[&'static ParamDeclaration],
        origin: OperationOrigin,
    ) -> Result<OperationOutcome, OperationRefusal> {
        for param in to_compute {
            let value = self.computed(declared.id, param, about, arguments, origin)?;
            arguments.push(param.id, value);
        }
        arguments.put_in_order_of(declared.params);
        Ok(self.call_perform(OperationCall { operation: declared.id, about, arguments, origin }))
    }

    /// The document, if that file is open, by whichever path.
    fn thing_at<'a>(&self, file: &'a Path) -> OperationThing<'a> {
        let location = DocumentLocation::File(file.to_owned());
        self.store.document_for(&location).map_or(OperationThing::File(file), |document| {
            let named = (self.store.view().location(document) != Some(&location)).then_some(file);
            OperationThing::Document { document, named }
        })
    }

    /// The operation, if it exists here and can be done to `subject`.
    ///
    /// Not checked: whether the document is of the kind the operation is for,
    /// because nothing says which kind a document is.
    fn expect_operation(&self, operation: OperationId, subject: &OperationSubject) -> Result<&'static OperationDeclaration, OperationRefusal> {
        let refuse = |reason, message| OperationRefusal { operation, reason, message };
        if self.store.is_ending() {
            return Err(refuse(OperationRefusalReason::NotNow, WHILE_QUITTING.to_owned()));
        }
        let declared = self.store.definition.operations.iter().find(|declared| declared.id == operation).ok_or_else(|| {
            refuse(OperationRefusalReason::Undeclared, "There is no such operation. Look for its name in the scripting dictionary.".to_owned())
        })?;
        let platform = self.store.platform;
        if !declared.offered_on.contains(platform) {
            return Err(refuse(OperationRefusalReason::Undeclared, format!("It is not offered on {platform:?}. No other call replaces it here.")));
        }
        if subject.document().is_some_and(|document| !self.store.documents.contains_key(&document)) {
            return Err(not_open_any_more(operation));
        }
        let bad = |message: &str| Err(bad_subject(operation, message.to_owned()));
        match (declared.target, subject) {
            (OperationTarget::Application | OperationTarget::Document(_) | OperationTarget::DocumentOrFiles(_), OperationSubject::Document(_))
            | (OperationTarget::Application, OperationSubject::Application) => Ok(declared),
            (OperationTarget::Document(_), OperationSubject::Application) => {
                Err(refuse(OperationRefusalReason::NotNow, "This is done to something that is open, and nothing was named. Open it first.".to_owned()))
            }
            (OperationTarget::DocumentOrFiles(_), OperationSubject::Application) => {
                bad("This is done to something that is open, or to files, and neither was named.")
            }
            (OperationTarget::DocumentOrFiles(_), OperationSubject::Files(files)) if files.is_empty() => {
                bad("This was to be done to files, and the list of them is empty. Name at least one.")
            }
            (OperationTarget::DocumentOrFiles(_), OperationSubject::Files(_)) => Ok(declared),
            (OperationTarget::Document(_), OperationSubject::Files(_)) => {
                bad("This is done to something that is open, and files were named. Open them first, and name what was opened.")
            }
            (OperationTarget::Application, OperationSubject::Files(_)) => {
                bad("This is done to the app itself, and files were named. If it needs files, give them as one of its parameters.")
            }
        }
    }

    /// The default the definition itself knows. `None`: the app computes it.
    /// `Err`: there is none, and it has to be given.
    fn declared_default(&self, operation: OperationId, param: &ParamDeclaration) -> Result<Option<ParamValue>, OperationRefusal> {
        let constant = match param.default {
            ParamDefault::Computed { .. } => return Ok(None),
            ParamDefault::Absent { .. } => return Ok(Some(ParamValue::NotGiven)),
            ParamDefault::Required => {
                return Err(bad_argument(operation, param.id, format!("Its parameter `{}` is required and was not given.", param.id.0)));
            }
            ParamDefault::Fixed(constant) => constant,
            ParamDefault::FromSetting(setting) => return self.set_value(operation, param, setting).map(Some),
        };
        self.constant(operation, param, constant).map(Some)
    }

    /// What the setting is now that the parameter is taken from. An invocation that waits for an
    /// answer keeps what it was given, and so does a job (0045 section 6).
    fn set_value(&self, operation: OperationId, param: &ParamDeclaration, setting: SettingId) -> Result<ParamValue, OperationRefusal> {
        let constant = match self.store.view().setting(Setting::<SettingValue>::new(setting)) {
            SettingValue::Directory(Some(folder)) => return self.if_it_fits(operation, param, ParamValue::Directory(folder)),
            SettingValue::Text(text) => return self.if_it_fits(operation, param, ParamValue::Text(text)),
            SettingValue::Directory(None) => ParamConstant::NoDirectoryChosen,
            SettingValue::Flag(flag) => ParamConstant::Flag(flag),
            SettingValue::Choice(choice) => ParamConstant::Choice(choice),
            SettingValue::Number(number) => ParamConstant::Number(number),
        };
        self.constant(operation, param, constant)
    }

    fn constant(&self, operation: OperationId, param: &ParamDeclaration, constant: ParamConstant) -> Result<ParamValue, OperationRefusal> {
        let value = match constant {
            ParamConstant::Flag(flag) => ParamValue::Flag(flag),
            ParamConstant::Choice(choice) => ParamValue::Choice(choice),
            ParamConstant::Number(number) => ParamValue::Number(number),
            ParamConstant::Text(text) => ParamValue::Text(text.to_owned()),
            ParamConstant::Everything => ParamValue::Entries(JobWorkEntries::All),
            ParamConstant::NoDirectoryChosen => {
                let message = format!("Its parameter `{}` was not given, and the setting it is taken from is not set.", param.id.0);
                return Err(bad_argument(operation, param.id, message));
            }
        };
        self.if_it_fits(operation, param, value)
    }

    fn if_it_fits(&self, operation: OperationId, param: &ParamDeclaration, value: ParamValue) -> Result<ParamValue, OperationRefusal> {
        if value.fits(param.value) {
            Ok(value)
        } else {
            let value = ParamValueInShort(&value);
            let message = format!("The definition gives its parameter `{}` {value}, and it takes {:?}. Correct the definition.", param.id.0, param.value);
            Err(bad_argument(operation, param.id, message))
        }
    }

    fn computed(
        &mut self,
        operation: OperationId,
        param: &ParamDeclaration,
        about: OperationThing<'_>,
        known: &OperationArguments,
        origin: OperationOrigin,
    ) -> Result<ParamValue, OperationRefusal> {
        let request = ComputedParamRequest { operation, param: param.id, about, known, origin };
        let value = self.application.compute_param(request, self.store.view())?;
        if value.fits(param.value) {
            return Ok(value);
        }
        let value = ParamValueInShort(&value).to_string();
        self.store.diagnostics.write(StoreDiagnostic::ComputedValueDoesNotFit { operation, param: param.id, value, takes: param.value });
        let message = "This app could not work out everything that it needs for this, which is a mistake in the app. Do it in a way that asks you first.".to_owned();
        Err(OperationRefusal { operation, reason: OperationRefusalReason::NoComputedValue { param: param.id }, message })
    }

    /// What is selected in the document the action was invoked in, and how much
    /// that is. O(1). An empty selection is a value like any other: whether an
    /// action makes sense without one is for its `enabled` observable to say, and
    /// for the app to refuse.
    fn current_selection(
        &self,
        operation: OperationId,
        param: &ParamDeclaration,
        document: Option<DocumentId>,
    ) -> Result<(ParamValue, SelectionSummary), OperationRefusal> {
        let ParamType::Entries { of } = param.value else {
            let message = format!("The action binds its parameter `{}` to the selection, and it takes {:?}. Correct the definition.", param.id.0, param.value);
            return Err(bad_argument(operation, param.id, message));
        };
        let view = self.store.view();
        let selected = document.and_then(|document| Some((view.selection(document, of)?, view.selection_summary(document, of))));
        let (selection, summary) = selected.ok_or_else(|| OperationRefusal {
            operation,
            reason: OperationRefusalReason::NotNow,
            message: "This is done to what is selected, and there is nothing to select from here. Open something first.".to_owned(),
        })?;
        Ok((ParamValue::Entries(JobWorkEntries::Selected(selection)), summary))
    }

    /// How much is affected if this is the value of `param`: nothing, unless it
    /// is entries.
    fn amounts_to(&self, value: &ParamValue, param: &ParamDeclaration, document: Option<DocumentId>) -> SelectionSummary {
        match (value, param.value) {
            (ParamValue::Entries(JobWorkEntries::Selected(selection)), _) => selection.summary(),
            (ParamValue::Entries(JobWorkEntries::All), ParamType::Entries { of }) => {
                let shown = document.and_then(|document| self.store.view().snapshot(document, of));
                shown.map_or_else(SelectionSummary::default, |shown| shown.table().totals())
            }
            _ => SelectionSummary::default(),
        }
    }
}

/// A value for every parameter asked for, each once and of its type, and no
/// others. `Err`: what is wrong.
fn fits_what_was_asked(operation: &OperationDeclaration, asking: &[ParamId], values: &[(ParamId, ParamValue)]) -> Result<(), String> {
    for (nth, (id, value)) in values.iter().enumerate() {
        let param = operation.params.iter().find(|param| param.id == *id && asking.contains(id));
        let param = param.ok_or_else(|| format!("it did not ask for the parameter `{}`", id.0))?;
        if values[..nth].iter().any(|(earlier, _)| earlier == id) {
            return Err(format!("the parameter `{}` was given twice", id.0));
        }
        value.check_given_for(param).map_err(|wrong| format!("the parameter `{}` {wrong}", id.0))?;
    }
    match asking.iter().find(|asked| !values.iter().any(|(id, _)| id == *asked)) {
        Some(missing) => Err(format!("the parameter `{}` was asked for and not given", missing.0)),
        None => Ok(()),
    }
}
