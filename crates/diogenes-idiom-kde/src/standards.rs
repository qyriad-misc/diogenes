//! What KXmlGui makes of two files: its `ui_standards.rc` and ours.
//!
//! The plan says what the *merged* menu bar and toolbar are; the emitter writes
//! what is ours in them. Both come from here, so that they cannot disagree. How
//! KXmlGui does it was read in `KXMLGUIClientPrivate::mergeXML`
//! (<https://invent.kde.org/frameworks/kxmlgui/-/blob/v6.33.0/src/kxmlguiclient.cpp>)
//! and tried in a window (`docs/research/kde-idiom-rules.md`, "Tried").

use diogenes_plan::Because;
use diogenes_plan::kde::{
    KdeActionName, KdeMenuEntry, KdeMenuItem, KdeMenuPlan, KdePlanCondition, KdeRcFile, KdeToolBarEntry, KdeToolBarItem, KdeToolBarPriority, KdeXmlGuiPlan,
};

use crate::rules::{KdeStandardContainer, KdeStandardEntry, KdeStandardsFile};

/// Something that stands in a row with others and is sometimes a line.
pub(crate) trait KdeRowEntry: Clone {
    fn is_separator(&self) -> bool;
    fn placed_by(&self) -> KdeRcFile;
    fn is_ours(&self) -> bool {
        self.placed_by() != KdeRcFile::Standards
    }
    fn standard(name: &'static str, because: Because) -> Self;
    fn separator(placed_by: KdeRcFile, because: Because) -> Self;
}

impl KdeRowEntry for KdeMenuEntry {
    fn is_separator(&self) -> bool {
        self.item == KdeMenuItem::Separator
    }

    fn placed_by(&self) -> KdeRcFile {
        self.placed_by
    }

    fn standard(name: &'static str, because: Because) -> Self {
        Self { item: KdeMenuItem::Action(KdeActionName(name.into())), placed_by: KdeRcFile::Standards, because }
    }

    fn separator(placed_by: KdeRcFile, because: Because) -> Self {
        Self { item: KdeMenuItem::Separator, placed_by, because }
    }
}

impl KdeRowEntry for KdeToolBarEntry {
    fn is_separator(&self) -> bool {
        self.item == KdeToolBarItem::Separator
    }

    fn placed_by(&self) -> KdeRcFile {
        self.placed_by
    }

    fn standard(name: &'static str, because: Because) -> Self {
        Self {
            item: KdeToolBarItem::Action { name: KdeActionName(name.into()), priority: KdeToolBarPriority::Normal },
            placed_by: KdeRcFile::Standards,
            shown_when: KdePlanCondition::Always,
            because,
        }
    }

    fn separator(placed_by: KdeRcFile, because: Because) -> Self {
        Self { item: KdeToolBarItem::Separator, placed_by, shown_when: KdePlanCondition::Always, because }
    }
}

/// No line at either end, and never two together.
pub(crate) fn tidy<Entry: KdeRowEntry>(entries: Vec<Entry>) -> Vec<Entry> {
    let mut tidied: Vec<Entry> = Vec::new();
    for entry in entries {
        if entry.is_separator() && tidied.last().is_none_or(Entry::is_separator) {
            continue;
        }
        tidied.push(entry);
    }
    if tidied.last().is_some_and(Entry::is_separator) {
        tidied.pop();
    }
    tidied
}

/// A standard container with what is in the window's collection, and with `ours` at
/// its merge points.
pub(crate) fn merge<Entry: KdeRowEntry>(container: &KdeStandardContainer, ours: &[Entry], collection: &[KdeActionName], because: Because) -> Vec<Entry> {
    let ours_at = |place: KdeRcFile| ours.iter().filter(move |entry| entry.placed_by() == place).cloned();
    let mut merged = Vec::new();
    for entry in container.entries {
        match *entry {
            KdeStandardEntry::Action(name) if collection.iter().any(|action| action.0 == name) => merged.push(Entry::standard(name, because)),
            KdeStandardEntry::Action(_) => {}
            KdeStandardEntry::Separator => merged.push(Entry::separator(KdeRcFile::Standards, because)),
            KdeStandardEntry::OwnEntries => merged.extend(ours_at(KdeRcFile::Ours)),
            KdeStandardEntry::OwnEntriesAt(point) => merged.extend(ours_at(KdeRcFile::OursAt(point))),
        }
    }
    tidy(merged)
}

fn ours_in<Entry: KdeRowEntry>(entries: &[Entry]) -> Vec<Entry> {
    tidy(entries.iter().filter(|entry| entry.is_ours()).cloned().collect())
}

impl KdeStandardsFile {
    pub(crate) fn menu(&self, name: &str) -> Option<&KdeStandardContainer> {
        self.menus.iter().find(|menu| menu.name == name)
    }

    /// Whether KXmlGui puts an action of this name into a menu by itself.
    pub(crate) fn puts_in_a_menu(&self, action: &KdeActionName) -> bool {
        self.menus.iter().any(|menu| places(menu, action))
    }

    /// Whether KXmlGui puts an action of this name on the toolbar by itself.
    pub(crate) fn puts_on_the_tool_bar(&self, action: &KdeActionName) -> bool {
        places(&self.tool_bar, action)
    }

    /// The merged menu bar, from the menus that hold what is ours.
    ///
    /// A menu with nothing in it is not there. One of ours that no standard menu has
    /// the name of stands where KDE's file lets an app's own menus in.
    pub(crate) fn merged_menu_bar(&self, ours: &[KdeMenuPlan], collection: &[KdeActionName]) -> Vec<KdeMenuPlan> {
        let mut bar = Vec::new();
        for standard in self.menus.iter() {
            if standard.name == self.own_menus_before {
                bar.extend(ours.iter().filter(|menu| self.menu(&menu.name).is_none()).cloned());
            }
            let additions = ours.iter().find(|menu| menu.name == standard.name).map_or(&[][..], |menu| &menu.entries);
            let entries = merge(standard, additions, collection, self.placed.because());
            bar.push(KdeMenuPlan { name: standard.name.into(), title: None, entries: entries.into(), because: self.placed.because() });
        }
        bar.retain(|menu| !menu.entries.is_empty());
        bar
    }
}

fn places(container: &KdeStandardContainer, action: &KdeActionName) -> bool {
    container.entries.iter().any(|entry| matches!(entry, KdeStandardEntry::Action(name) if action.0 == *name))
}

/// The menus of the menu bar with only what our file places in them.
pub(crate) fn our_menus(gui: &KdeXmlGuiPlan) -> Vec<KdeMenuPlan> {
    let mut menus: Vec<KdeMenuPlan> = gui.menu_bar.iter().map(|menu| KdeMenuPlan { entries: ours_in(&menu.entries).into(), ..menu.clone() }).collect();
    menus.retain(|menu| !menu.entries.is_empty());
    menus
}

/// What our file places on a toolbar.
pub(crate) fn our_tool_bar_entries(entries: &[KdeToolBarEntry]) -> Vec<KdeToolBarEntry> {
    ours_in(entries)
}
