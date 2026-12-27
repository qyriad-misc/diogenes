//! What a person can do to the columns of a list without a pointer (0056).

use diogenes_plan::macos::{
    MacosCatalogItem, MacosCatalogItemPlan, MacosMenuItem, MacosMenuItemMaker, MacosMenuItemPlan, MacosMenuPlan, MacosMenuRole,
};
use diogenes_plan::{Because, PlanLabel, PlannedColumnMemory};
use diogenes_ui_hints::ColumnStanding;
use diogenes_ui_model::{CollectionDeclaration, CollectionPart, ColumnDeclaration, ColumnSort, DeclaredRef, SortDirection};

use super::{MacosResolver, is_offered};
use crate::wording;

/// The columns of a collection that there are on macOS.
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

fn item(item: MacosCatalogItem, label: PlanLabel, because: Because) -> MacosMenuItemPlan {
    MacosMenuItemPlan { item: MacosMenuItem::Catalog(MacosCatalogItemPlan { item, label, key_equivalent: None }), made_by: MacosMenuItemMaker::Realiser, because }
}

impl<'a> MacosResolver<'a> {
    /// The two submenus with which the list of a window is arranged.
    pub(super) fn column_menus(&self) -> Vec<MacosMenuItemPlan> {
        let mut collections: Vec<&'a CollectionDeclaration> = Vec::new();
        for part in self.browsers().map(|browser| browser.collection).filter(|part| is_offered(part.offered_on)) {
            let declared = self.definition.collections.iter().find(|collection| collection.id == part.collection);
            collections.extend(declared.filter(|declared| !collections.iter().any(|other| other.id == declared.id)));
        }

        let submenu = |title: &'static str, sections: [Vec<MacosMenuItemPlan>; 2], because| MacosMenuItemPlan {
            item: MacosMenuItem::Submenu(MacosMenuPlan {
                role: MacosMenuRole::Ordinary,
                title: wording::words(title),
                items: self.with_separators(sections.into()).into(),
                because,
            }),
            made_by: MacosMenuItemMaker::Realiser,
            because,
        };
        let mut menus = Vec::new();
        for collection in collections {
            let (sorting, choice, memory) = (self.rules.sorting, self.rules.column_choice, self.rules.column_memory);
            let because = sorting.rule.because();
            let by_column: Vec<_> = offered(collection).filter(is_sortable).map(|column| item(MacosCatalogItem::SortBy(collection.id, column.id), self.title(column.title), because)).collect();
            if !by_column.is_empty() {
                let direction = |direction, words| item(MacosCatalogItem::SortDirection(collection.id, direction), wording::words(words), because);
                let directions = vec![direction(SortDirection::Ascending, sorting.ascending), direction(SortDirection::Descending, sorting.descending)];
                menus.push(submenu(sorting.menu, [by_column, directions], because));
            }
            let because = choice.rule.because();
            let shows: Vec<_> = offered(collection).filter(can_be_chosen).map(|column| item(MacosCatalogItem::ShowColumn(collection.id, column.id), self.title(column.title), because)).collect();
            if !shows.is_empty() {
                let reset = item(MacosCatalogItem::ResetColumns(collection.id), wording::words(memory.reset), memory.rule.because());
                menus.push(submenu(choice.menu, [shows, vec![reset]], because));
            }
        }
        menus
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
        Some(PlannedColumnMemory { remembered_as: part.id.0.into(), widths: memory.widths, reset: wording::words(memory.reset), because: memory.rule.because() })
    }
}
