//! The command bar, and the context menu of an item.

use diogenes_plan::windows::{
    WindowsActionPlan, WindowsCatalogCommand, WindowsCommandBandPlan, WindowsCommandBarItem, WindowsContextFlyoutPlan, WindowsLabelPosition, WindowsPlacement,
};
use diogenes_ui_hints::{ActionProminence, StandardActionRole};
use diogenes_ui_model::{ActionDeclaration, ActionId, ActionRelevance, BrowserSceneDeclaration, CollectionPart, DeclaredRef, OperationDeclaration};

use super::{WindowsResolver, is_offered, lists, role_of};
use crate::rules::{WindowsCatalogOccasion, WindowsRule};

/// A command that is on the bar, before it is known how many there are.
#[derive(Debug)]
struct Primary<'a> {
    action: &'a ActionDeclaration,
    label: WindowsLabelPosition,
    prominence: ActionProminence,
    rule: WindowsRule,
}

impl<'a> WindowsResolver<'a> {
    pub(super) fn command_band(&mut self, scene: &BrowserSceneDeclaration, actions: &[WindowsActionPlan]) -> WindowsCommandBandPlan {
        let of_selection: &[ActionRelevance] = if is_offered(scene.collection.offered_on) { scene.collection.selection_actions } else { &[] };
        // What a page or a notice in this frame offers can be had without it as well.
        let ways_out = scene.placeholders.iter().filter(|part| is_offered(part.offered_on)).filter_map(|part| part.way_out);
        let remedies = scene.notices.iter().filter(|part| is_offered(part.offered_on)).filter_map(|part| part.remedy);
        let out_of_a_refusal = scene.unreadable.filter(|part| is_offered(part.offered_on)).and_then(|part| part.way_out);
        let on_buttons = ways_out.chain(remedies).chain(out_of_a_refusal).map(|action| ActionRelevance { action, prominence: ActionProminence::Reachable });

        let mut primary: Vec<Primary<'a>> = Vec::new();
        let mut overflow: Vec<(&'a ActionDeclaration, WindowsRule)> = Vec::new();
        let mut seen: Vec<ActionId> = Vec::new();
        for relevance in self.definition.app_actions.iter().chain(scene.actions).chain(of_selection).copied().chain(on_buttons) {
            let Some(action) = self.action(relevance.action) else { continue };
            if seen.contains(&action.id) {
                continue;
            }
            seen.push(action.id);

            let subject = DeclaredRef::Action(action.id);
            if role_of(action).is_some_and(|role| self.rules.keys_only.roles.contains(&role)) {
                self.put(action.id, WindowsPlacement::AcceleratorOnly, &self.rules.keys_only.rule);
                continue;
            }
            let Some(row) = self.rules.command_bar.iter().find(|row| row.prominence == relevance.prominence).copied() else {
                self.unanswered(subject, "the table of prominences has no row for how much it matters: restore the row");
                continue;
            };
            let has_glyph = actions.iter().any(|planned| planned.placed.action == action.id && planned.glyph.is_some());
            match row.primary {
                Some(label) if has_glyph => primary.push(Primary { action, label, prominence: relevance.prominence, rule: row.rule }),
                Some(_) => overflow.push((action, self.rules.command_bar_glyphs)),
                None if lists(of_selection, action.id) => {
                    let rule = self.rules.selection_in_flyout_only;
                    self.record(subject, &rule);
                }
                None => overflow.push((action, row.rule)),
            }
        }

        // One picture twice says nothing: the one without words gets them.
        let glyph_of = |id: ActionId| actions.iter().find(|planned| planned.placed.action == id).and_then(|planned| planned.glyph);
        let glyphs: Vec<_> = primary.iter().map(|command| glyph_of(command.action.id)).collect();
        for (command, glyph) in primary.iter_mut().zip(&glyphs) {
            if command.label == WindowsLabelPosition::Collapsed && glyphs.iter().filter(|other| *other == glyph).count() > 1 {
                (command.label, command.rule) = (WindowsLabelPosition::Default, self.rules.command_bar_twins);
            }
        }

        // Stable: among equals, as the definition has them.
        primary.sort_by_key(|command| command.prominence != ActionProminence::InView);
        let supplied = self.supplied_here(scene);
        let (on_the_bar, in_the_overflow): (Vec<_>, Vec<_>) = supplied.into_iter().partition(|(_, primary)| primary.is_some());
        let sort_menu = self.sort_menu(scene);
        let count = u16::try_from(primary.len() + on_the_bar.len() + usize::from(sort_menu.is_some())).unwrap_or(u16::MAX);
        for ((command, label), dynamic_overflow_order) in on_the_bar.iter().rev().zip(1..=count) {
            let on = WindowsPlacement::CommandBarPrimary { label: label.unwrap_or(WindowsLabelPosition::Default), dynamic_overflow_order: Some(dynamic_overflow_order) };
            self.supply(*command, on);
        }
        for (command, dynamic_overflow_order) in primary.iter().zip((1..=count).rev()) {
            // "Lower goes into the overflow sooner": the last command first.
            let on = WindowsPlacement::CommandBarPrimary { label: command.label, dynamic_overflow_order: Some(dynamic_overflow_order) };
            self.put(command.action.id, on, &command.rule);
        }
        let mut last_group = None;
        let mut primary_items = Vec::new();
        for Primary { action, .. } in &primary {
            if last_group.is_some_and(|last| last != action.group) {
                primary_items.push(WindowsCommandBarItem::Separator);
            }
            last_group = Some(action.group);
            primary_items.push(WindowsCommandBarItem::Action(action.id));
        }
        if !primary_items.is_empty() && !(on_the_bar.is_empty() && sort_menu.is_none()) {
            primary_items.push(WindowsCommandBarItem::Separator);
        }
        // It goes into the overflow after what stands behind it, and before the app's own.
        primary_items.extend(sort_menu.map(|menu| menu.on_the_bar(u16::try_from(on_the_bar.len() + 1).ok())));
        primary_items.extend(on_the_bar.iter().map(|(command, _)| WindowsCommandBarItem::Catalog(*command)));

        let mut secondary: Vec<WindowsCommandBarItem> = in_the_overflow.iter().map(|(command, _)| WindowsCommandBarItem::Catalog(*command)).collect();
        for (command, _) in in_the_overflow {
            self.supply(command, WindowsPlacement::CommandBarSecondary);
        }
        let of_the_app = self.overflow(overflow);
        if !secondary.is_empty() && !of_the_app.is_empty() {
            secondary.push(WindowsCommandBarItem::Separator);
        }
        secondary.extend(of_the_app);
        // How the list is arranged stands before what is told of it.
        if let Some(menu) = self.columns_menu(scene) {
            let properties = self.action_with_role(StandardActionRole::Properties).map(|action| WindowsCommandBarItem::Action(action.id));
            let place = secondary.iter().position(|item| Some(item) == properties.as_ref()).or_else(|| secondary.iter().position(|item| *item == WindowsCommandBarItem::Separator));
            secondary.insert(place.unwrap_or(secondary.len()), menu.on_the_bar(None));
        }

        let labels = self.rules.command_bar_labels;
        self.record(DeclaredRef::Scene(scene.id), &labels.1);
        WindowsCommandBandPlan { labels: labels.0, primary: primary_items.into(), secondary: secondary.into() }
    }

    /// What Windows supplies in this frame, and how it is among the primary commands, if it is.
    fn supplied_here(&self, scene: &BrowserSceneDeclaration) -> Vec<(WindowsCatalogCommand, Option<WindowsLabelPosition>)> {
        let is_here = |occasion| match occasion {
            WindowsCatalogOccasion::WhereThereIsABrowser => true,
            WindowsCatalogOccasion::WhereThereIsADetailsPane => scene.detail.is_some_and(|detail| is_offered(detail.offered_on)),
        };
        self.rules.catalog.iter().filter(|row| is_here(row.supplied)).map(|row| (row.command, row.primary)).collect()
    }

    /// A section for each group, and the standard commands at the end.
    fn overflow(&mut self, commands: Vec<(&'a ActionDeclaration, WindowsRule)>) -> Vec<WindowsCommandBarItem> {
        let tail = self.rules.overflow_tail.clone();
        let tail_place = |action: &ActionDeclaration| {
            let role = role_of(action)?;
            tail.sections.iter().position(|section| section.contains(&role))
        };

        let mut sections: Vec<Vec<ActionId>> = Vec::new();
        for group in self.definition.groups {
            let here = commands.iter().filter(|(action, _)| action.group == group.id && tail_place(action).is_none());
            sections.push(here.map(|(action, _)| action.id).collect());
        }
        for section in tail.sections.iter() {
            let here = section.iter().filter_map(|role| commands.iter().find(|(action, _)| role_of(action) == Some(*role)));
            sections.push(here.map(|(action, _)| action.id).collect());
        }
        for (action, rule) in &commands {
            let rule = if tail_place(action).is_some() { &tail.rule } else { rule };
            self.put(action.id, WindowsPlacement::CommandBarSecondary, rule);
        }
        with_separators(sections)
    }

    /// Everything that can be done to an item, whether or not the definition thought of
    /// a menu: what opens it is one.
    pub(super) fn context_flyout(&mut self, part: &CollectionPart, actions: &[WindowsActionPlan]) -> Option<WindowsContextFlyoutPlan> {
        let mut icon_row: Vec<(usize, ActionId)> = Vec::new();
        let (mut opening, mut middle, mut destroying, mut last) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());

        let mut seen: Vec<ActionId> = Vec::new();
        for id in [part.activation].into_iter().chain(part.selection_actions.iter().map(|relevance| relevance.action)) {
            let Some(action) = self.action(id).filter(|action| !seen.contains(&action.id)) else { continue };
            seen.push(action.id);
            let role = role_of(action);
            let has_glyph = actions.iter().any(|planned| planned.placed.action == action.id && planned.glyph.is_some());

            let common = role.and_then(|role| self.rules.flyout_icon_row.roles.iter().position(|other| *other == role)).filter(|_| has_glyph);
            if let Some(place) = common {
                icon_row.push((place, action.id));
                self.put(action.id, WindowsPlacement::ContextFlyoutPrimary, &self.rules.flyout_icon_row.rule);
                continue;
            }
            let (section, rule) = if action.id == part.activation {
                (&mut opening, self.rules.flyout)
            } else if role.is_some_and(|role| self.rules.flyout_last.roles.contains(&role)) {
                (&mut last, self.rules.flyout_last.rule)
            } else if self.performed(action).is_some_and(OperationDeclaration::is_destructive) {
                (&mut destroying, self.rules.flyout)
            } else {
                (&mut middle, self.rules.flyout)
            };
            section.push(action.id);
            self.put(action.id, WindowsPlacement::ContextFlyoutSecondary, &rule);
        }

        if seen.is_empty() {
            return None;
        }
        icon_row.sort_by_key(|(place, _)| *place);
        let rule = self.rules.flyout;
        self.record(DeclaredRef::Part(part.id), &rule);
        Some(WindowsContextFlyoutPlan {
            primary: icon_row.into_iter().map(|(_, action)| WindowsCommandBarItem::Action(action)).collect::<Vec<_>>().into(),
            secondary: with_separators(vec![opening, middle, destroying, last]).into(),
            because: rule.because(),
        })
    }
}

/// The commands of all sections, a line between one and the next.
fn with_separators(sections: Vec<Vec<ActionId>>) -> Vec<WindowsCommandBarItem> {
    let mut items = Vec::new();
    for section in sections.into_iter().filter(|section| !section.is_empty()) {
        if !items.is_empty() {
            items.push(WindowsCommandBarItem::Separator);
        }
        items.extend(section.into_iter().map(WindowsCommandBarItem::Action));
    }
    items
}
