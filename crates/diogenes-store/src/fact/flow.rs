//! What `update` does about facts (0025 item 5): who watches what, what is asked after a document was
//! published, and what is kept of the answer.

use std::sync::Arc;

use diogenes_ui_model::{DetailPart, FactId, PartId, PlatformSet, SceneDeclaration};

use crate::{DerivationRequest, DocumentId, DocumentPublication, Effect, StoreDiagnostic, StoreState, StoredCellValue};

impl StoreState {
    pub(crate) fn watch_facts(&mut self, document: DocumentId, part: PartId, watched: bool) -> Result<Option<Effect>, StoreDiagnostic> {
        let declared = self.detail_part(part).ok_or(StoreDiagnostic::NoSuchDetailPart { part })?;
        let state = self.documents.get_mut(&document).ok_or(StoreDiagnostic::UnknownDocument { input: "Intent::FactsWatched", document })?;
        if watched {
            state.facts.watch(declared);
            // What it shows is about what is published, so it is asked for then.
            self.outbox.publish.insert(document);
            return Ok(None);
        }
        Ok(state.facts.unwatch(part).then_some(Effect::Derive(DerivationRequest::ForgetFacts { document, part })))
    }

    /// Asks for the facts that the parts in view show of what is being published.
    pub(crate) fn facts_of(&mut self, publication: &Arc<DocumentPublication>) {
        let document = publication.document;
        let summary = self.definition.collections.first().map(|collection| self.view().selection_summary(document, collection.id)).unwrap_or_default();
        let Some(state) = self.documents.get_mut(&document) else { return };
        let (requests, emptied) = state.facts.published(publication, summary);
        self.outbox.facts_wanted.extend(requests);
        self.outbox.facts_changed.extend(emptied.into_iter().map(|part| (document, part)));
    }

    /// Keeps the facts that are as they are declared.
    pub(crate) fn facts_derived(&mut self, document: DocumentId, part: PartId, revision: u64, mut values: Vec<(FactId, StoredCellValue)>) -> Result<(), StoreDiagnostic> {
        let Some(state) = self.documents.get_mut(&document) else { return Ok(()) };
        let Some(sheet) = state.facts.declared(part).map(|declared| declared.facts) else { return Ok(()) };
        let sheet = self.definition.fact_sheets.iter().find(|declared| declared.id == sheet);
        let declared = |fact| sheet.into_iter().flat_map(|sheet| sheet.facts).find(|declared| declared.id == fact);
        let mut wrong = None;
        values.retain(|(fact, value)| {
            let because = match (declared(*fact), value.as_cell().value_type()) {
                (_, None) => return false,
                (Some(declared), Some(value)) if declared.value == value => return true,
                (Some(declared), Some(value)) => format!("`{}` is declared {:?} and was given {value:?}", fact.0, declared.value),
                (None, _) => format!("`{}` is not on its sheet", fact.0),
            };
            wrong = wrong.take().or(Some(because));
            false
        });
        if state.facts.answered(part, revision, values) {
            self.outbox.facts_changed.insert((document, part));
        }
        let because = wrong.map(|wrong| format!("{wrong}, so it is not shown; correct the application's `StoreFactSource`"));
        because.map_or(Ok(()), |because| Err(StoreDiagnostic::FactsNotDerived { document, part, because }))
    }

    /// The declared part that shows facts, if there is one of this id here.
    fn detail_part(&self, part: PartId) -> Option<DetailPart> {
        let here = |platforms: PlatformSet| platforms.contains(self.platform);
        let mut details = self.definition.scenes.iter().filter_map(|scene| match scene {
            SceneDeclaration::Browser(browser) => browser.detail.filter(|_| here(browser.offered_on)),
            SceneDeclaration::FactSheet(sheet) => here(sheet.offered_on).then_some(sheet.detail),
        });
        details.find(|detail| detail.id == part && here(detail.offered_on))
    }
}
