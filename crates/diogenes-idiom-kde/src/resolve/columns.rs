//! What a person can do to the columns of a list without a pointer (0056).

use std::borrow::Cow;

use diogenes_plan::kde::{
    KdeActionEffect, KdeActionName, KdeCatalogActionMaker, KdeCatalogActionPlan, KdeCatalogCustomAction, KdeIconName, KdeMenuEntry, KdeMenuItem, KdeMenuPlan,
    KdeRcFile, KdeSortWords,
};
use diogenes_plan::{Because, PlanLabel, PlannedColumnMemory, columns_remembered_as};
use diogenes_ui_hints::ColumnStanding;
use diogenes_ui_model::{BrowserSceneDeclaration, CollectionDeclaration, ColumnDeclaration, ColumnSort, DeclaredRef, SortDirection};

use super::window::our_menu_entry;
use super::{KdeResolver, is_offered};
use crate::rules::{KdeActionMenuWords, KdeCatalogOccasion};
use crate::standards::KdeRowEntry;
use crate::wording;

/// The menu they are in, as in Dolphin.
const VIEW: &str = "view";

/// The columns of a collection that there are on KDE.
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

fn named(name: impl Into<Cow<'static, str>>) -> KdeActionName {
    KdeActionName(name.into())
}

fn command(name: KdeActionName, label: PlanLabel, effect: KdeActionEffect, category: &'static str, because: Because) -> KdeCatalogActionPlan {
    KdeCatalogActionPlan {
        name,
        made_by: KdeCatalogActionMaker::Custom(KdeCatalogCustomAction { label, icon: None, keys_of: None, default_shortcuts: Cow::Borrowed(&[]) }),
        effect,
        category: Some(wording::words(category)),
        because,
    }
}

/// The menu of these groups of actions, with lines between them, and after it the actions.
fn action_menu(words: KdeActionMenuWords, groups: [Vec<KdeCatalogActionPlan>; 2], because: Because) -> Vec<KdeCatalogActionPlan> {
    let of_group = |group: &[KdeCatalogActionPlan]| group.iter().map(|action| KdeMenuItem::Action(action.name.clone())).collect::<Vec<_>>();
    let items = groups.iter().filter(|group| !group.is_empty()).map(|group| of_group(group)).collect::<Vec<_>>().join(&KdeMenuItem::Separator);
    let menu = KdeCatalogActionPlan {
        name: named(words.name),
        made_by: KdeCatalogActionMaker::ActionMenu { label: wording::words(words.text), icon: Some(KdeIconName(words.icon.into())), items: items.into(), button: words.button },
        effect: KdeActionEffect::FrameworkHandles,
        category: None,
        because,
    };
    std::iter::once(menu).chain(groups.into_iter().flatten()).collect()
}

impl<'a> KdeResolver<'a> {
    /// That of the window with menus, of which there is one (`windows`).
    fn arranged_collection(&self) -> Option<&'a CollectionDeclaration> {
        let part = self.browsers().next().map(|browser| browser.collection).filter(|part| is_offered(part.offered_on))?;
        self.definition.collections.iter().find(|collection| collection.id == part.collection)
    }

    /// The two menus with which a list is arranged, and what is in them.
    pub(super) fn column_commands(&self) -> Vec<KdeCatalogActionPlan> {
        let Some(collection) = self.arranged_collection() else { return Vec::new() };
        let mut commands = Vec::new();

        let sorting = self.rules.sorting;
        let because = sorting.rule.because();
        let by_column: Vec<_> = offered(collection)
            .filter(is_sortable)
            .map(|column| command(named(format!("sort_by_{}", column.id.0)), self.plain_title(column.title), KdeActionEffect::SortBy(collection.id, column.id), sorting.menu.category, because))
            .collect();
        if !by_column.is_empty() {
            let direction = |name, words, direction| command(named(name), wording::words(words), KdeActionEffect::SortDirection(collection.id, direction), sorting.menu.category, because);
            let directions = vec![
                direction("ascending", sorting.ascending, SortDirection::Ascending),
                direction("descending", sorting.descending, SortDirection::Descending),
            ];
            commands.extend(action_menu(sorting.menu, [by_column, directions], because));
        }

        let choice = self.rules.column_choice;
        let because = choice.rule.because();
        let shows: Vec<_> = offered(collection)
            .filter(can_be_chosen)
            .map(|column| command(named(format!("show_{}", column.id.0)), self.plain_title(column.title), KdeActionEffect::ShowColumn(collection.id, column.id), choice.menu.category, because))
            .collect();
        if !shows.is_empty() {
            let memory = self.rules.column_memory;
            let reset = command(named("reset_columns"), wording::words(memory.reset), KdeActionEffect::ResetColumns(collection.id), choice.menu.category, memory.rule.because());
            commands.extend(action_menu(choice.menu, [shows, vec![reset]], because));
        }
        commands
    }

    /// Puts those two menus into View, before what is about tabs.
    pub(super) fn add_column_menus(&self, menus: &mut Vec<KdeMenuPlan>, collection: &[KdeActionName]) {
        let ours = [(self.rules.sorting.menu.name, self.rules.sorting.rule), (self.rules.column_choice.menu.name, self.rules.column_choice.rule)];
        let ours: Vec<KdeMenuEntry> = ours.into_iter().filter(|(name, _)| collection.contains(&named(*name))).map(|(name, rule)| our_menu_entry(named(name), rule.because())).collect();
        let Some(first) = ours.first() else { return };
        let index = menus.iter().position(|menu| menu.name == VIEW).unwrap_or_else(|| {
            menus.push(KdeMenuPlan { name: VIEW.into(), title: None, entries: Cow::Borrowed(&[]), because: first.because });
            menus.len() - 1
        });
        let entries = menus[index].entries.to_mut();
        let is_about_tabs = |entry: &KdeMenuEntry| {
            matches!(&entry.item, KdeMenuItem::Action(name) if self.rules.catalog.iter().any(|row| row.name == name.0 && row.supplied == KdeCatalogOccasion::WithTabs))
        };
        let place = entries.iter().position(is_about_tabs).unwrap_or(entries.len());
        // The line that stands there already, if there is one, comes to stand above them.
        let line = || KdeMenuEntry::separator(KdeRcFile::Ours, self.rules.groups_apart.because());
        let has_line_above = place == 0 || entries[place - 1].is_separator();
        let is_last = place == entries.len();
        let above = (!has_line_above).then(line);
        let below = (!is_last).then(line);
        entries.splice(place..place, above.into_iter().chain(ours).chain(below));
    }

    pub(super) fn sort_words(&mut self, list: DeclaredRef, column: &ColumnDeclaration) -> Option<KdeSortWords> {
        if !is_sortable(&column) {
            return None;
        }
        let Some(row) = self.rules.sort_words.iter().find(|row| row.value == column.value).copied() else {
            self.unanswered(list, "the table of words for the direction of a sort has no row for what one of its columns holds: restore the row");
            return None;
        };
        Some(KdeSortWords { ascending: wording::words(row.ascending), descending: wording::words(row.descending) })
    }

    pub(super) fn column_memory(&mut self, scene: &BrowserSceneDeclaration, collection: &CollectionDeclaration) -> Option<PlannedColumnMemory> {
        let list = DeclaredRef::Part(scene.collection.id);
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
        Some(PlannedColumnMemory {
            remembered_as: columns_remembered_as(scene.collection.id).into(),
            widths: memory.widths,
            reset: wording::words(memory.reset),
            because: memory.rule.because(),
        })
    }
}
