//! What a person can do to the columns of a list without a pointer (0056).

use std::borrow::Cow;

use diogenes_plan::windows::{
    WindowsAccessKey, WindowsCatalogCommand, WindowsCatalogCommandPlan, WindowsClassicMenuItem, WindowsCommandBarItem, WindowsCommandMenuItem, WindowsCommandMenuPlan, WindowsGlyph,
    WindowsPlacement,
};
use diogenes_plan::{PlanLabel, PlannedColumnMemory, columns_remembered_as};
use diogenes_ui_hints::ColumnStanding;
use diogenes_ui_model::{BrowserSceneDeclaration, CollectionDeclaration, CollectionPart, ColumnDeclaration, ColumnSort, DeclaredRef, SortDirection};

use super::{WindowsResolver, is_offered};
use crate::rules::{WindowsMenuWords, WindowsRule};
use crate::wording;

/// The columns of a collection that there are on Windows.
fn offered(collection: &CollectionDeclaration) -> impl Iterator<Item = &ColumnDeclaration> {
    collection.columns.iter().filter(|column| is_offered(column.offered_on))
}

fn is_sortable(column: &&ColumnDeclaration) -> bool {
    column.sort != ColumnSort::NotSortable
}

/// Whether somebody may put it away.
fn can_be_chosen(column: &&ColumnDeclaration) -> bool {
    column.standing != ColumnStanding::Identifying
}

/// A menu about the columns of a list, for either chrome: groups of commands with a line between them.
#[derive(Debug)]
pub(super) struct ColumnMenu {
    words: WindowsMenuWords,
    rule: WindowsRule,
    groups: [Vec<WindowsCatalogCommand>; 2],
}

impl ColumnMenu {
    /// On the command bar.
    pub(super) fn on_the_bar(&self, dynamic_overflow_order: Option<u16>) -> WindowsCommandBarItem {
        let groups: Vec<Vec<_>> = self.groups.iter().map(|group| group.iter().copied().map(WindowsCommandMenuItem::Catalog).collect()).collect();
        WindowsCommandBarItem::Menu(WindowsCommandMenuPlan {
            label: wording::words(self.words.words),
            glyph: self.words.glyph.map(WindowsGlyph),
            // The one it would like, until those of all commands are settled.
            access_key: Some(WindowsAccessKey(self.words.access_key)),
            dynamic_overflow_order,
            items: groups.join(&WindowsCommandMenuItem::Separator).into(),
            because: self.rule.because(),
        })
    }

    /// In a menu of the classic menu bar.
    fn in_a_classic_menu(&self) -> WindowsClassicMenuItem {
        let item = |command: &WindowsCatalogCommand| WindowsClassicMenuItem::Catalog { command: *command, access_key: None };
        let groups: Vec<Vec<_>> = self.groups.iter().map(|group| group.iter().map(item).collect()).collect();
        WindowsClassicMenuItem::Submenu { title: wording::words(self.words.words), access_key: Some(WindowsAccessKey(self.words.access_key)), items: groups.join(&WindowsClassicMenuItem::Separator).into() }
    }
}

impl<'a> WindowsResolver<'a> {
    fn listed(&self, scene: &BrowserSceneDeclaration) -> Option<&'a CollectionDeclaration> {
        let part = Some(scene.collection).filter(|part| is_offered(part.offered_on))?;
        self.definition.collections.iter().find(|collection| collection.id == part.collection)
    }

    /// "Sort", if the frame's list can be sorted by anything.
    pub(super) fn sort_menu(&self, scene: &BrowserSceneDeclaration) -> Option<ColumnMenu> {
        let collection = self.listed(scene)?;
        let by_column: Vec<_> = offered(collection).filter(is_sortable).map(|column| WindowsCatalogCommand::SortBy(collection.id, column.id)).collect();
        let directions = [SortDirection::Ascending, SortDirection::Descending].map(|direction| WindowsCatalogCommand::SortDirection(collection.id, direction));
        let rules = &self.rules.sorting;
        (!by_column.is_empty()).then(|| ColumnMenu { words: rules.menu, rule: rules.rule, groups: [by_column, directions.to_vec()] })
    }

    /// "Columns", if there is one to choose.
    pub(super) fn columns_menu(&self, scene: &BrowserSceneDeclaration) -> Option<ColumnMenu> {
        let collection = self.listed(scene)?;
        let shows: Vec<_> = offered(collection).filter(can_be_chosen).map(|column| WindowsCatalogCommand::ShowColumn(collection.id, column.id)).collect();
        let rules = &self.rules.column_choice;
        (!shows.is_empty()).then(|| ColumnMenu { words: rules.menu, rule: rules.rule, groups: [shows, vec![WindowsCatalogCommand::ResetColumns(collection.id)]] })
    }

    /// The same two in the classic menu bar.
    pub(super) fn classic_column_menus(&self, scene: &BrowserSceneDeclaration) -> Vec<WindowsClassicMenuItem> {
        self.sort_menu(scene).iter().chain(&self.columns_menu(scene)).map(ColumnMenu::in_a_classic_menu).collect()
    }

    /// Every command of those menus, once.
    pub(super) fn column_commands(&self) -> Vec<WindowsCatalogCommandPlan> {
        let mut commands: Vec<WindowsCatalogCommandPlan> = Vec::new();
        for scene in self.browsers() {
            let Some(collection) = self.listed(scene) else { continue };
            for ColumnMenu { rule, groups, .. } in self.sort_menu(scene).into_iter().chain(self.columns_menu(scene)) {
                for command in groups.into_iter().flatten() {
                    if commands.iter().any(|other| other.command == command) {
                        continue;
                    }
                    let titled = |id| offered(collection).find(|column| column.id == id).map(|column| self.label(column.title)).unwrap_or_else(|| wording::words(""));
                    let (label, rule): (PlanLabel, WindowsRule) = match command {
                        WindowsCatalogCommand::SortBy(_, column) | WindowsCatalogCommand::ShowColumn(_, column) => (titled(column), rule),
                        WindowsCatalogCommand::SortDirection(_, SortDirection::Ascending) => (wording::words(self.rules.sorting.ascending), rule),
                        WindowsCatalogCommand::SortDirection(_, SortDirection::Descending) => (wording::words(self.rules.sorting.descending), rule),
                        WindowsCatalogCommand::ResetColumns(_) => (wording::words(self.rules.column_memory.reset), self.rules.column_memory.rule),
                        WindowsCatalogCommand::NewWindow | WindowsCatalogCommand::ToggleDetailsPane => continue,
                    };
                    commands.push(WindowsCatalogCommandPlan {
                        command,
                        label,
                        glyph: None,
                        placements: Cow::Borrowed(&[WindowsPlacement::CommandBarMenu]),
                        access_key: None,
                        accelerator: None,
                        because: rule.because(),
                    });
                }
            }
        }
        commands
    }

    pub(super) fn column_memory(&mut self, part: &CollectionPart, collection: &CollectionDeclaration) -> Option<PlannedColumnMemory> {
        let list = DeclaredRef::Part(part.id);
        if offered(collection).any(|column| is_sortable(&column)) {
            self.record(list, &self.rules.sorting.rule);
        }
        if !offered(collection).any(|column| can_be_chosen(&column)) {
            return None;
        }
        let memory = self.rules.column_memory;
        for rule in [self.rules.column_choice.rule, memory.rule] {
            self.record(list, &rule);
        }
        Some(PlannedColumnMemory { remembered_as: columns_remembered_as(part.id).into(), widths: memory.widths, reset: wording::words(memory.reset), because: memory.rule.because() })
    }
}
