//! A new member of a closed enum with no arm in `declaration()`: E0004, naming
//! the member (0001 D2.1).

use diogenes_ui_model::{ActionDeclaration, ActionId, closed_keys};

closed_keys! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum ShelfAction: ActionId {
        AddBook = "add-book",
        LendBook = "lend-book",
    }
}

impl ShelfAction {
    pub const fn declaration(self) -> ActionDeclaration {
        match self {
            Self::AddBook => ActionDeclaration::new(self.id()),
        }
    }
}

fn main() {}
