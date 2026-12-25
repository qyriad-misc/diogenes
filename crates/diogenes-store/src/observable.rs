//! The small state the interface follows: how it is typed, and how a turn says
//! which of it changed (0003 D4, D7.1).

use std::collections::BTreeMap;

use diogenes_ui_model::{AppDefinition, CellValueType, Observable, ObservableDeclaration, ObservableId, ObservableScope, ObservableSource};

use crate::{DocumentId, StoredCellValue};

mod sealed {
    pub trait Sealed {}
    impl Sealed for bool {}
    impl Sealed for crate::StoredCellValue {}
}

/// A type an [`Observable`] handle can lead to. No ruling fixes this trait.
///
/// Two types have it: `bool`, for what is declared
/// [`Flag`](CellValueType::Flag), and [`StoredCellValue`], for an observable of
/// any declared type. Not `u64`, which would not say whether it is a size or a
/// number of things.
pub trait ObservableValue: sealed::Sealed + Sized {
    /// As the store keeps it.
    fn into_stored(self) -> StoredCellValue;
    /// Back from what the store keeps. `None`: that is a value of another type,
    /// so the handle does not match its declaration.
    fn from_stored(stored: &StoredCellValue) -> Option<Self>;
}

impl ObservableValue for bool {
    fn into_stored(self) -> StoredCellValue {
        StoredCellValue::Flag(self)
    }

    fn from_stored(stored: &StoredCellValue) -> Option<Self> {
        match stored {
            StoredCellValue::Flag(flag) => Some(*flag),
            _ => None,
        }
    }
}

impl ObservableValue for StoredCellValue {
    fn into_stored(self) -> StoredCellValue {
        self
    }

    fn from_stored(stored: &StoredCellValue) -> Option<Self> {
        Some(stored.clone())
    }
}

/// Where an observable stands in the definition's table, and in every table
/// kept beside it.
pub(crate) fn position_of(definition: &AppDefinition, id: ObservableId) -> Option<usize> {
    definition.observables.iter().position(|declared| declared.id == id)
}

/// What an observable is before anyone has said: a toggled one as declared, a
/// derived flag `false`, anything else absent.
pub(crate) fn initial_value(declared: &ObservableDeclaration) -> StoredCellValue {
    match (declared.source, declared.value) {
        (ObservableSource::ToggledByUser { initially }, _) => StoredCellValue::Flag(initially),
        (ObservableSource::DerivedByApp { .. }, CellValueType::Flag) => StoredCellValue::Flag(false),
        (ObservableSource::DerivedByApp { .. }, _) => StoredCellValue::Absent,
    }
}

/// Each declared observable as it is before anyone has said, in the order declared. The
/// app has such a table and so has every document; in each, the ones of the other scope
/// stay as they are here.
pub(crate) fn initial_values(definition: &AppDefinition) -> Vec<StoredCellValue> {
    definition.observables.iter().map(initial_value).collect()
}

/// Which observables have another value than they had: one bit for each of the app's,
/// and one for each of a document's for every document of which something changed
/// (0003 D4; 0025 item 2).
///
/// It covers observables only. Prompts, jobs, documents and selections have no
/// bit; a sink compares those with what it shows.
#[derive(Debug, Clone)]
pub struct ChangeSet {
    definition: &'static AppDefinition,
    of_the_app: ObservableBits,
    /// Of open documents only: what a document had goes with it.
    of_documents: BTreeMap<DocumentId, ObservableBits>,
}

impl ChangeSet {
    /// Nothing has changed yet. A test that calls [`update`](crate::update)
    /// makes one; the running store has its own.
    pub fn new(definition: &'static AppDefinition) -> Self {
        Self { definition, of_the_app: ObservableBits::none(definition), of_documents: BTreeMap::new() }
    }

    /// Did what [`StoreView::get`](crate::StoreView::get) answers for the same
    /// arguments change? `false` too for an observable the definition lacks, and for a
    /// document that has closed.
    ///
    /// A window that shows *another* document than it did reads everything again,
    /// whatever this says: nothing in the store need have changed (0025 item 3).
    pub fn contains<T>(&self, key: Observable<T>, document: Option<DocumentId>) -> bool {
        self.contains_id(key.id(), document)
    }

    /// [`contains`](Self::contains), for code that holds erased ids: a
    /// realiser going through its plan's conditions.
    pub fn contains_id(&self, id: ObservableId, document: Option<DocumentId>) -> bool {
        let Some(position) = position_of(self.definition, id) else { return false };
        match self.definition.observables[position].scope() {
            ObservableScope::OfTheApp => self.of_the_app.has(position),
            ObservableScope::OfADocument => document.and_then(|document| self.of_documents.get(&document)).is_some_and(|bits| bits.has(position)),
        }
    }

    /// Everything that changed: the app's (`None`), and then each document's, oldest
    /// first; within each, in the order declared.
    pub fn iter(&self) -> impl Iterator<Item = (Option<DocumentId>, ObservableId)> + '_ {
        let tables = std::iter::once((None, &self.of_the_app)).chain(self.of_documents.iter().map(|(document, bits)| (Some(*document), bits)));
        tables.flat_map(|(document, bits)| {
            let declared = self.definition.observables.iter().enumerate().filter(|(position, _)| bits.has(*position));
            declared.map(move |(_, declared)| (document, declared.id))
        })
    }

    /// Did none change?
    pub fn is_empty(&self) -> bool {
        self.of_the_app.is_empty() && self.of_documents.values().all(ObservableBits::is_empty)
    }

    pub(crate) fn insert_of_the_app(&mut self, position: usize) {
        self.of_the_app.insert(position);
    }

    pub(crate) fn insert_of(&mut self, document: DocumentId, changed: &ObservableBits) {
        self.of_documents.entry(document).or_insert_with(|| ObservableBits::none(self.definition)).insert_all(changed);
    }

    /// What a document had goes with it.
    pub(crate) fn keep_only(&mut self, is_open: impl Fn(DocumentId) -> bool) {
        self.of_documents.retain(|document, _| is_open(*document));
    }
}

/// One bit for each declared observable, in the order declared.
#[derive(Debug, Clone)]
pub(crate) struct ObservableBits(Vec<u64>);

impl ObservableBits {
    pub fn none(definition: &AppDefinition) -> Self {
        Self(vec![0; definition.observables.len().div_ceil(64)])
    }

    pub fn is_empty(&self) -> bool {
        self.0.iter().all(|word| *word == 0)
    }

    pub fn insert(&mut self, position: usize) {
        self.0[position / 64] |= 1 << (position % 64);
    }

    pub fn insert_all(&mut self, others: &Self) {
        self.0.iter_mut().zip(&others.0).for_each(|(word, other)| *word |= other);
    }

    pub fn clear(&mut self) {
        self.0.fill(0);
    }

    fn has(&self, position: usize) -> bool {
        self.0[position / 64] & (1 << (position % 64)) != 0
    }
}
