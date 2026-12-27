//! What scripts, Shortcuts and the Finder know of the app. Everything here is stated
//! in the definition and given macOS's shape; no name or code is made up.

use std::borrow::Cow;

use diogenes_plan::macos::{
    MacosActionPlan, MacosAppIntentPlan, MacosAutomationPlan, MacosDocumentTypePlan, MacosRuntimeClassPlan, MacosScriptClassPlan, MacosScriptCommandPlan,
    MacosScriptPropertyPlan, MacosScriptingDictionary,
};
use diogenes_ui_model::{
    AutomationSubject, DeclaredRef, DocumentKindId, FourCharCode, OperationDeclaration, OperationScripting, OperationTarget, PhraseKey,
};

use super::{MacosResolver, is_offered};
use crate::rules::{MacosRuntimeClassRule, MacosRuntimeClassUse};
use crate::wording;

impl MacosResolver<'_> {
    pub(super) fn automation(&mut self, actions: &[MacosActionPlan]) -> MacosAutomationPlan {
        let mut commands = Vec::new();
        let mut app_intents = Vec::new();
        for operation in self.offered_operations() {
            let OperationScripting::Scripted { apple_event, in_shortcuts } = operation.scripting else { continue };
            let (name, rule) = self.command_name(operation);
            self.record(DeclaredRef::Operation(operation.id), &rule);
            commands.push(MacosScriptCommandPlan { operation: operation.id, name: Cow::Owned(name), code: apple_event, because: rule.because() });
            if in_shortcuts {
                app_intents.extend(self.app_intent(operation, actions));
            }
        }

        let suite = self.rules.scripting_suite;
        MacosAutomationPlan {
            dictionary: MacosScriptingDictionary {
                suite_name: Cow::Owned(format!("{} Suite", self.definition.identity.display_name)),
                // The class half of its events. Without a verb there is no suite of
                // ours to have a code.
                suite_code: commands.first().map_or(FourCharCode(*b"    "), |command| command.code.class),
                commands: commands.into(),
                classes: self.script_classes().into(),
                because: suite.because(),
            },
            app_intents: app_intents.into(),
        }
    }

    /// `add-specimens` is "add specimens". `open` would be the Standard Suite's own
    /// verb, so it says what it opens: "open herbarium".
    fn command_name(&self, operation: &OperationDeclaration) -> (String, crate::rules::MacosRule) {
        let name = operation.id.0.replace('-', " ");
        if !self.rules.scripting_standard_verbs.words.contains(&name.as_str()) {
            return (name, self.rules.scripting_command);
        }
        let kind = match operation.target {
            OperationTarget::Document(kind) | OperationTarget::DocumentOrFiles(kind) => self.document_noun(Some(kind)),
            OperationTarget::Application => self.document_noun(None),
        };
        let object = kind.map_or_else(
            || self.definition.identity.display_name.to_lowercase(),
            |noun| diogenes_plan::render_label(&wording::phrase(noun, diogenes_plan::PlanCasing::Sentence), self.definition.phrases),
        );
        (format!("{name} {object}"), self.rules.scripting_standard_verbs.rule)
    }

    /// Of that kind, or of the first there is.
    fn document_noun(&self, kind: Option<DocumentKindId>) -> Option<PhraseKey> {
        self.definition.documents.iter().find(|declared| kind.is_none_or(|kind| kind == declared.id)).map(|declared| declared.noun.one)
    }

    fn app_intent(&mut self, operation: &OperationDeclaration, actions: &[MacosActionPlan]) -> Option<MacosAppIntentPlan> {
        let subject = DeclaredRef::Operation(operation.id);
        // An operation has no name for people. It has the one of what they choose to
        // do it.
        let action = self.offered_actions().find(|action| self.performed(action).is_some_and(|performed| performed.id == operation.id));
        let Some(planned) = action.and_then(|action| actions.iter().find(|planned| planned.action == action.id)) else {
            self.unanswered(subject, "it is offered in Shortcuts and no action performs it, so nothing says what to call it there: offer an action");
            return None;
        };
        let rule = self.rules.app_intents;
        self.record(subject, &rule);
        Some(MacosAppIntentPlan {
            operation: operation.id,
            type_name: Cow::Owned(format!("{}Intent", camel_case(operation.id.0))),
            title: wording::without_ellipsis(&planned.label),
            because: rule.because(),
        })
    }

    fn script_classes(&self) -> Vec<MacosScriptClassPlan> {
        let classes = self.definition.automation.classes.iter().filter(|class| is_offered(class.offered_on));
        classes
            .clone()
            .map(|class| MacosScriptClassPlan {
                represents: class.represents,
                name: Cow::Borrowed(class.name),
                code: class.code,
                cocoa_class: MacosRuntimeClassUse::answering_for(class.represents)
                    .and_then(|needed_for| self.rules.runtime_classes.iter().find(|row| row.needed_for == needed_for))
                    .map(|row| Cow::Borrowed(row.name)),
                properties: (class.properties.iter())
                    .filter(|property| is_offered(property.offered_on))
                    .map(|property| MacosScriptPropertyPlan {
                        name: Cow::Borrowed(property.name),
                        code: property.code,
                        reads: property.reads,
                        writable: property.reads.is_settable(),
                    })
                    .collect::<Vec<_>>()
                    .into(),
                // A list: an entry lapses with the class it names.
                elements: (class.elements.iter().copied())
                    .filter(|element| classes.clone().any(|class| class.represents == *element))
                    .collect::<Vec<AutomationSubject>>()
                    .into(),
                because: self.rules.scripting_class.because(),
            })
            .collect()
    }

    pub(super) fn document_types(&mut self) -> Vec<MacosDocumentTypePlan> {
        let row = self.rules.document_types;
        let mut types = Vec::new();
        for kind in self.definition.documents.iter().filter(|kind| is_offered(kind.offered_on)) {
            for content in kind.content_types.iter().filter(|content| is_offered(content.offered_on)) {
                let Some(identifier) = content.uniform_type_identifier else {
                    // A kind of document is no subject of its own; its window is.
                    if let Some(scene) = self.browsers().find(|browser| browser.document == kind.id) {
                        self.unanswered(
                            DeclaredRef::Scene(scene.id),
                            "a content type of its document has no uniform type identifier, by which alone macOS knows it: \
                             state one, or do not offer the type here",
                        );
                    }
                    continue;
                };
                types.push(MacosDocumentTypePlan {
                    kind: kind.id,
                    uniform_type_identifier: Cow::Borrowed(identifier),
                    role: row.role,
                    document_class: Cow::Borrowed(row.document_class),
                    because: row.rule.because(),
                });
            }
        }
        types
    }

    pub(super) fn runtime_classes(&self) -> Vec<MacosRuntimeClassPlan> {
        let represented = |wanted: MacosRuntimeClassUse| {
            (self.definition.automation.classes.iter())
                .filter(|class| is_offered(class.offered_on))
                .any(|class| MacosRuntimeClassUse::answering_for(class.represents) == Some(wanted))
        };
        let is_needed = |row: &&MacosRuntimeClassRule| match row.needed_for {
            MacosRuntimeClassUse::DocumentWindows => self.browsers().next().is_some(),
            MacosRuntimeClassUse::ScriptedDocuments | MacosRuntimeClassUse::ScriptedItems => represented(row.needed_for),
            MacosRuntimeClassUse::ScriptCommands => {
                self.offered_operations().any(|operation| matches!(operation.scripting, OperationScripting::Scripted { .. }))
            }
        };
        (self.rules.runtime_classes.iter())
            .filter(is_needed)
            .map(|row| MacosRuntimeClassPlan { name: Cow::Borrowed(row.name), looked_up_by: row.looked_up_by })
            .collect()
    }
}

/// `add-specimens` as a Swift type: `AddSpecimens`.
fn camel_case(wire_id: &str) -> String {
    let words = wire_id.split('-').map(|word| {
        let mut letters = word.chars();
        letters.next().map(|first| first.to_ascii_uppercase().to_string() + letters.as_str()).unwrap_or_default()
    });
    words.collect()
}
