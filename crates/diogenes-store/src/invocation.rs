//! From an action, or a request by name, to the app's `perform` (0011 D4.1–D4.3;
//! 0002 D7.2). Library code, written once: an app cannot forget to ask, and no
//! realiser decides whether to.
//!
//! An action's operation may have to wait for a person twice: for the parameters
//! it asks for, and for a yes where it can cost something. While it waits it is a
//! [`PendingInvocation`] beside its prompt, and goes with it: when the question is
//! dismissed, or its document closes, nothing is left that could still happen.

use diogenes_ui_model::{
    ActionId, OperationDeclaration, OperationId, OperationTarget, ParamBinding, ParamBindingEntry, ParamConstant, ParamDeclaration, ParamDefault,
    ParamId, ParamType, Platform, Setting, SettingId,
};

use crate::answering::IntentOutcome;
use crate::job_flow::WHILE_QUITTING;
use crate::prompt::{OpenPrompt, ParamValueInShort};
use crate::state::Flow;
use crate::{
    ActionContext, ComputedParamRequest, DocumentId, JobWorkEntries, OperationArguments, OperationCall, OperationOrigin, OperationOutcome,
    OperationRefusal, OperationRefusalReason, ParamValue, PromptAnswer, PromptId, PromptQuestion, RequestOrigin, SelectionSummary, SettingValue,
    StoreDiagnostic, StoreUpdateScope,
};

/// An action whose operation waits for an answer.
#[derive(Debug)]
pub(crate) struct PendingInvocation {
    action: ActionId,
    operation: &'static OperationDeclaration,
    document: Option<DocumentId>,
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
        let document = context.document;
        let declared = self.expect_operation(operation, document)?;
        let platform = self.store.platform;
        if !context.locations.is_empty() {
            self.store.diagnostics.write(StoreDiagnostic::LocationsNotUsed { action, count: context.locations.len() });
        }

        let arguments = OperationArguments::new(operation, Vec::new());
        let mut pending = PendingInvocation { action, operation: declared, document, arguments, affects: SelectionSummary::default() };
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
            let computed = self.computed(operation, param, document, &pending.arguments, pending.origin());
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
                            pending.affects.add(self.amounts_to(&value, param, pending.document));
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
        let PendingInvocation { operation, document, mut arguments, .. } = pending;
        // They were bound in the order in which they could be. What the app gets
        // does not depend on which of them were asked for.
        arguments.put_in_order_of(operation.params);
        self.perform_declared(operation, OperationCall { operation: operation.id, document, arguments: &arguments, origin })
    }

    pub(crate) fn call_perform(&mut self, call: OperationCall<'_>) -> OperationOutcome {
        self.application.perform(call, &mut StoreUpdateScope::new(self.store, self.effects, call.origin.attendance(), self.asked))
    }

    /// 0011 D4.2: validate, fill in defaults, perform.
    ///
    /// What is not offered on this platform does not exist here: the operation
    /// is undeclared, and a parameter is neither accepted nor filled in
    /// (0017 item 5).
    pub(crate) fn operation_requested(
        &mut self,
        operation: OperationId,
        document: Option<DocumentId>,
        given: Vec<(ParamId, ParamValue)>,
        origin: RequestOrigin,
    ) -> Result<IntentOutcome, OperationRefusal> {
        let declared = self.expect_operation(operation, document)?;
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
        for param in offered(declared, platform) {
            if arguments.get(param.id).is_none() {
                let value = match self.declared_default(operation, param)? {
                    Some(value) => value,
                    None => self.computed(operation, param, document, &arguments, origin)?,
                };
                arguments.push(param.id, value);
            }
        }
        Ok(self.perform_declared(declared, OperationCall { operation, document, arguments: &arguments, origin }))
    }

    /// The operation, if it exists here and can be done to `document`.
    ///
    /// Not checked: whether the document is of the kind the operation is for,
    /// because nothing says which kind a document is.
    fn expect_operation(&self, operation: OperationId, document: Option<DocumentId>) -> Result<&'static OperationDeclaration, OperationRefusal> {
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
        if document.is_some_and(|document| !self.store.documents.contains_key(&document)) {
            return Err(refuse(OperationRefusalReason::NotNow, "What this is to be done to is not open any more. Open it again, and ask once more.".to_owned()));
        }
        if matches!(declared.target, OperationTarget::Document(_)) && document.is_none() {
            return Err(refuse(OperationRefusalReason::NotNow, "This is done to something that is open, and nothing was named. Open it first.".to_owned()));
        }
        Ok(declared)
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
        document: Option<DocumentId>,
        known: &OperationArguments,
        origin: OperationOrigin,
    ) -> Result<ParamValue, OperationRefusal> {
        let request = ComputedParamRequest { operation, param: param.id, document, known, origin };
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
