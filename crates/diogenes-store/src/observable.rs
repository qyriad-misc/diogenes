//! The small state the interface follows: how it is typed, and how a turn says
//! which of it changed (0003 D4, D7.1).

use diogenes_ui_model::{AppDefinition, CellValueType, Observable, ObservableDeclaration, ObservableId, ObservableSource};

use crate::StoredCellValue;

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
        (ObservableSource::DerivedByApp, CellValueType::Flag) => StoredCellValue::Flag(false),
        (ObservableSource::DerivedByApp, _) => StoredCellValue::Absent,
    }
}

/// Which declared observables have another value than they had: one bit each
/// (0003 D4).
///
/// It covers observables only. Prompts, jobs, documents and selections have no
/// bit; a sink compares those with what it shows.
#[derive(Debug, Clone)]
pub struct ChangeSet {
    definition: &'static AppDefinition,
    bits: Vec<u64>,
}

impl ChangeSet {
    /// Nothing has changed yet. A test that calls [`update`](crate::update)
    /// makes one; the running store has its own.
    pub fn new(definition: &'static AppDefinition) -> Self {
        Self { definition, bits: vec![0; definition.observables.len().div_ceil(64)] }
    }

    /// Did this observable change? `false` too for one the definition lacks.
    pub fn contains<T>(&self, key: Observable<T>) -> bool {
        self.contains_id(key.id())
    }

    /// [`contains`](Self::contains), for code that holds erased ids: a
    /// realiser going through its plan's conditions.
    pub fn contains_id(&self, id: ObservableId) -> bool {
        position_of(self.definition, id).is_some_and(|position| self.has(position))
    }

    /// Every observable that changed, in the order declared.
    pub fn iter(&self) -> impl Iterator<Item = ObservableId> + '_ {
        self.definition.observables.iter().enumerate().filter(|(position, _)| self.has(*position)).map(|(_, declared)| declared.id)
    }

    /// Did none change?
    pub fn is_empty(&self) -> bool {
        self.bits.iter().all(|word| *word == 0)
    }

    pub(crate) fn insert(&mut self, position: usize) {
        self.bits[position / 64] |= 1 << (position % 64);
    }

    fn has(&self, position: usize) -> bool {
        self.bits[position / 64] & (1 << (position % 64)) != 0
    }
}
