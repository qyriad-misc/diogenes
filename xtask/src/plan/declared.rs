//! What the definition declares, as ids: what `--explain` can be asked about.

use diogenes_ui_model::{AppDefinition, PlatformSet, SceneDeclaration, WireIdFamily};

/// One declared thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeclaredId {
    pub family: WireIdFamily,
    pub id: &'static str,
    /// Where it says it is offered. What is declared inside another thing exists at
    /// most where that does (0015 D5), which is not worked out here.
    pub offered_on: PlatformSet,
}

/// Every declared thing that has a wire id, but for the choices of a parameter or of a
/// setting: their labels are in no plan yet, and one that comes to be is found there.
pub fn declared_ids(definition: &AppDefinition) -> Vec<DeclaredId> {
    let mut ids = Vec::new();
    let mut declare = |family, id, offered_on| ids.push(DeclaredId { family, id, offered_on });

    for action in definition.actions {
        declare(WireIdFamily::Action, action.id.0, action.offered_on);
    }
    for operation in definition.operations {
        declare(WireIdFamily::Operation, operation.id.0, operation.offered_on);
        operation.params.iter().for_each(|param| declare(WireIdFamily::Param, param.id.0, param.offered_on));
    }
    for group in definition.groups {
        declare(WireIdFamily::ActionGroup, group.id.0, group.offered_on);
    }
    for scene in definition.scenes {
        declare(WireIdFamily::Scene, scene.id().0, scene.offered_on());
        let mut part = |id: diogenes_ui_model::PartId, offered_on| declare(WireIdFamily::Part, id.0, offered_on);
        match scene {
            SceneDeclaration::FactSheet(sheet) => part(sheet.detail.id, sheet.detail.offered_on),
            SceneDeclaration::Browser(browser) => {
                part(browser.collection.id, browser.collection.offered_on);
                browser.location.iter().for_each(|location| part(location.id, location.offered_on));
                browser.filter.iter().for_each(|filter| part(filter.id, filter.offered_on));
                browser.detail.iter().for_each(|detail| part(detail.id, detail.offered_on));
                browser.placeholders.iter().for_each(|placeholder| part(placeholder.id, placeholder.offered_on));
                browser.unreadable.iter().for_each(|unreadable| part(unreadable.id, unreadable.offered_on));
                browser.in_doubt.iter().for_each(|in_doubt| part(in_doubt.id, in_doubt.offered_on));
                browser.notices.iter().for_each(|notice| part(notice.id, notice.offered_on));
                browser.hand_written.iter().for_each(|region| part(region.id, region.offered_on));
            }
        }
    }
    for collection in definition.collections {
        declare(WireIdFamily::Collection, collection.id.0, collection.offered_on);
        collection.columns.iter().for_each(|column| declare(WireIdFamily::Column, column.id.0, column.offered_on));
    }
    for sheet in definition.fact_sheets {
        declare(WireIdFamily::FactSheet, sheet.id.0, sheet.offered_on);
        sheet.facts.iter().for_each(|fact| declare(WireIdFamily::Fact, fact.id.0, fact.offered_on));
    }
    for question in definition.questions {
        declare(WireIdFamily::Question, question.id.0, question.offered_on);
        question.choices.iter().for_each(|choice| declare(WireIdFamily::Choice, choice.id.0, choice.offered_on));
    }
    for kind in definition.documents {
        declare(WireIdFamily::DocumentKind, kind.id.0, kind.offered_on);
    }
    for observable in definition.observables {
        declare(WireIdFamily::Observable, observable.id.0, observable.offered_on);
    }
    for page in definition.settings.pages {
        declare(WireIdFamily::SettingsPage, page.id.0, page.offered_on);
    }
    let paged = definition.settings.pages.iter().flat_map(|page| page.groups).flat_map(|group| group.settings);
    for setting in paged.chain(definition.settings.without_page) {
        declare(WireIdFamily::Setting, setting.id.0, setting.offered_on);
    }
    for phrase in definition.phrases {
        declare(WireIdFamily::Phrase, phrase.key.0, PlatformSet::ALL);
    }
    for message in definition.messages {
        declare(WireIdFamily::Message, message.key.0, PlatformSet::ALL);
    }
    ids
}

/// The type a plan writes an id of this family as.
pub fn type_name(family: WireIdFamily) -> &'static str {
    match family {
        WireIdFamily::Action => "ActionId",
        WireIdFamily::Operation => "OperationId",
        WireIdFamily::Param => "ParamId",
        WireIdFamily::ActionGroup => "ActionGroupId",
        WireIdFamily::Scene => "SceneId",
        WireIdFamily::Part => "PartId",
        WireIdFamily::Collection => "CollectionId",
        WireIdFamily::Column => "ColumnId",
        WireIdFamily::FactSheet => "FactSheetId",
        WireIdFamily::Fact => "FactId",
        WireIdFamily::Question => "QuestionId",
        WireIdFamily::Choice => "ChoiceId",
        WireIdFamily::DocumentKind => "DocumentKindId",
        WireIdFamily::SettingsPage => "SettingsPageId",
        WireIdFamily::Setting => "SettingId",
        WireIdFamily::Observable => "ObservableId",
        WireIdFamily::Phrase => "PhraseKey",
        WireIdFamily::Message => "MessageKey",
    }
}
