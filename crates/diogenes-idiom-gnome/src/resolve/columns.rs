//! What a person can do to the columns of a list without a pointer (0056).

use std::borrow::Cow;

use diogenes_plan::gnome::{
    GnomeActionGroup, GnomeCatalogAction, GnomeCatalogActionPlan, GnomeColumnChooserPlan, GnomeCommand, GnomeMenuEntry, GnomeMenuItem, GnomeSubmenuPlan,
    GnomeSubmenuSection,
};
use diogenes_plan::{PlanLabel, PlannedColumnMemory, columns_remembered_as};
use diogenes_ui_hints::ColumnStanding;
use diogenes_ui_model::{BrowserSceneDeclaration, CollectionDeclaration, ColumnDeclaration, ColumnSort, DeclaredRef, SortDirection};

use super::{GnomeResolver, is_offered};
use crate::wording;

const DIRECTIONS: [SortDirection; 2] = [SortDirection::Ascending, SortDirection::Descending];

/// The columns of a collection that there are on GNOME.
fn offered(collection: &CollectionDeclaration) -> impl Iterator<Item = &ColumnDeclaration> {
    collection.columns.iter().filter(|column| is_offered(column.offered_on))
}

fn is_sortable(column: &ColumnDeclaration) -> bool {
    column.sort != ColumnSort::NotSortable
}

/// Whether there is anything to choose among.
fn can_be_chosen(collection: &CollectionDeclaration) -> bool {
    offered(collection).any(|column| column.standing != ColumnStanding::Identifying)
}

impl<'a> GnomeResolver<'a> {
    fn shown_collection(&self, scene: &BrowserSceneDeclaration) -> Option<&'a CollectionDeclaration> {
        let part = Some(scene.collection).filter(|part| is_offered(part.offered_on))?;
        self.definition.collections.iter().find(|collection| collection.id == part.collection)
    }

    /// A command for each column that can be sorted by, one for each direction, and one for the dialog: of every list in a window with
    /// a menu to have them in.
    pub(super) fn column_commands(&self) -> Vec<GnomeCatalogActionPlan> {
        let mut commands: Vec<GnomeCatalogActionPlan> = Vec::new();
        for collection in self.browsers().filter_map(|browser| self.shown_collection(browser)) {
            let (sorting, chooser) = (self.rules.sorting, self.rules.column_chooser);
            let command = |action, name: Cow<'static, str>, label, rule: crate::rules::GnomeRule| GnomeCatalogActionPlan {
                action,
                group: GnomeActionGroup::Win,
                name,
                label,
                accelerators: Cow::Borrowed(&[]),
                because: rule.because(),
            };

            let mut of_this = Vec::new();
            for column in offered(collection).filter(|column| is_sortable(column)) {
                let label = PlanLabel { access_key: None, ..self.heading(column.title) };
                of_this.push(command(GnomeCatalogAction::SortBy(collection.id, column.id), format!("sort-by-{}", column.id.0).into(), label, sorting.rule));
            }
            if !of_this.is_empty() {
                for (direction, words) in DIRECTIONS.into_iter().zip([sorting.ascending, sorting.descending]) {
                    of_this.push(command(GnomeCatalogAction::SortDirection(collection.id, direction), "sort-direction".into(), wording::words(words), sorting.rule));
                }
            }
            if can_be_chosen(collection) {
                let (words, access_key) = chooser.words;
                // It asks which, before anything is done.
                let label = PlanLabel { access_key: Some(access_key), ..wording::words(words).with_ellipsis() };
                of_this.push(command(GnomeCatalogAction::ChooseColumns(collection.id), "visible-columns".into(), label, chooser.rule));
            }
            // Two windows may show one collection.
            commands.extend(of_this.into_iter().filter(|command| !commands.iter().any(|other| other.action == command.action)).collect::<Vec<_>>());
        }
        commands
    }

    /// The section of the primary menu with which a list is arranged.
    pub(super) fn column_menu(&self, scene: &BrowserSceneDeclaration, catalog: &[GnomeCatalogActionPlan]) -> Vec<GnomeMenuEntry> {
        let Some(collection) = self.shown_collection(scene) else { return Vec::new() };
        let (sorting, chooser) = (self.rules.sorting, self.rules.column_chooser);
        let items = |is_wanted: &dyn Fn(GnomeCatalogAction) -> bool, when_disabled| -> Vec<GnomeMenuItem> {
            let wanted = catalog.iter().map(|command| command.action).filter(|action| is_wanted(*action));
            wanted.map(|action| GnomeMenuItem { command: GnomeCommand::Catalog(action), when_disabled, because: sorting.rule.because() }).collect()
        };
        let when_disabled = self.rules.menu_when_disabled.does;
        let by_column = items(&|action| matches!(action, GnomeCatalogAction::SortBy(of, _) if of == collection.id), sorting.when_not_there);
        let directions = items(&|action| matches!(action, GnomeCatalogAction::SortDirection(of, _) if of == collection.id), when_disabled);

        let mut entries = Vec::new();
        if !by_column.is_empty() {
            let (words, access_key) = sorting.words;
            entries.push(GnomeMenuEntry::Submenu(GnomeSubmenuPlan {
                label: wording::words(words).with_access_key(access_key),
                sections: [by_column, directions].into_iter().map(|items| GnomeSubmenuSection { items: items.into() }).collect::<Vec<_>>().into(),
                because: sorting.rule.because(),
            }));
        }
        let choose = GnomeCatalogAction::ChooseColumns(collection.id);
        if catalog.iter().any(|command| command.action == choose) {
            entries.push(GnomeMenuEntry::Item(self.menu_item(GnomeCommand::Catalog(choose), chooser.rule.because())));
        }
        entries
    }

    /// The dialog, and what is kept of what is done in it.
    pub(super) fn chosen_columns(&mut self, scene: &BrowserSceneDeclaration, collection: &CollectionDeclaration) -> (Option<GnomeColumnChooserPlan>, Option<PlannedColumnMemory>) {
        let list = DeclaredRef::Part(scene.collection.id);
        if offered(collection).any(is_sortable) {
            self.record(list, &self.rules.sorting.rule);
        }
        if !can_be_chosen(collection) {
            return (None, None);
        }
        let (chooser, memory) = (self.rules.column_chooser, self.rules.column_memory);
        for rule in [chooser.rule, memory.rule] {
            self.record(list, &rule);
        }
        let dialog = GnomeColumnChooserPlan {
            title: wording::words(chooser.words.0),
            move_up: wording::words(chooser.move_up),
            move_down: wording::words(chooser.move_down),
            because: chooser.rule.because(),
        };
        let kept = PlannedColumnMemory {
            remembered_as: columns_remembered_as(scene.collection.id).into(),
            widths: memory.widths,
            reset: wording::words(memory.reset),
            because: memory.rule.because(),
        };
        (Some(dialog), Some(kept))
    }
}
