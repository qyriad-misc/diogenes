//! `undeclared_action.rs` with the missing arm. That this compiles is what shows
//! that the arm is why the other does not.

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
            Self::LendBook => ActionDeclaration::new(self.id()),
        }
    }
}

fn main() {}
