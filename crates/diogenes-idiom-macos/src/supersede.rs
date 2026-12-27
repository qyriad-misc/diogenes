//! Applying an app's overrides to the plan the rules made (0001 D5.2–D5.3).

use diogenes_plan::macos::{
    MacosActionPlan, MacosMenuItem, MacosMenuItemMaker, MacosMenuItemPlan, MacosMenuPlan, MacosPartPlan, MacosPartRealisation, MacosPlan, MacosTablePlan,
    MacosToolbarControl, MacosToolbarItemIdentifier, MacosToolbarPlan, MacosVisibilityPriority, MacosWindowKind, MacosWindowPlan,
};
use diogenes_plan::{Because, IdiomDiagnostic, IdiomRuleId, PlanLabel};
use diogenes_ui_model::{ActionGroupId, ActionId, DeclaredRef, PartId};

use crate::overrides::{MacosAuthoredFragment, MacosOverride, MacosOverrideChange, MacosSurface};
use crate::resolve::MacosResolver;
use crate::wording;

/// Why a change could not be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refused {
    /// There is nothing of the subject's that this kind of change is about.
    NothingToChange,
    /// There is, and it cannot be done.
    Impossible(&'static str),
}

const NOT_THERE: Refused = Refused::Impossible("the action it should stand in front of is not on that surface: name one that is, or none");

impl MacosResolver<'_> {
    pub(crate) fn supersede(&mut self, plan: &mut MacosPlan, change: &MacosOverride) {
        let MacosOverride { subject, supersedes, .. } = *change;
        if !self.has_decided(subject, supersedes) {
            self.diagnostics.push(IdiomDiagnostic::OverrideDidNotApply { subject, supersedes });
            return;
        }

        // Once without a new reason, to see whether it changes anything but that.
        let mut tried = plan.clone();
        match self.make(&mut tried, change, None) {
            Err(Refused::NothingToChange) => self.diagnostics.push(IdiomDiagnostic::OverrideDidNotApply { subject, supersedes }),
            Err(Refused::Impossible(problem)) => self.diagnostics.push(IdiomDiagnostic::Unanswered { subject, problem }),
            Ok(()) if tried == *plan => self.diagnostics.push(IdiomDiagnostic::RedundantOverride { subject, supersedes }),
            Ok(()) => {
                let because = match change.change {
                    MacosOverrideChange::Authored(_) => Because::Authored { reason: change.reason },
                    _ => Because::Override { supersedes, reason: change.reason, cites: change.cites },
                };
                self.make(plan, change, Some(because)).expect("what could be tried can be done");
            }
        }
    }

    /// Makes the change. Without a reason, whatever is changed keeps the one it has.
    fn make(&self, plan: &mut MacosPlan, change: &MacosOverride, because: Option<Because>) -> Result<(), Refused> {
        match (&change.change, change.subject) {
            (MacosOverrideChange::Place { on, before }, DeclaredRef::Action(action)) => match on {
                MacosSurface::MenuOf(group) => self.place_in_menu_bar(plan, action, *group, *before, because),
                MacosSurface::ToolbarDefault | MacosSurface::ToolbarAllowed => {
                    place_in_toolbars(plan, action, *on == MacosSurface::ToolbarDefault, *before, because)
                }
                MacosSurface::ContextMenu => place_in_context_menus(plan, action, *before, because),
            },
            (MacosOverrideChange::WithholdFrom(surface), DeclaredRef::Action(action)) => withhold(plan, *surface, action),
            (MacosOverrideChange::Relabel(label), subject) => self.relabel(plan, subject, label, because),
            (MacosOverrideChange::KeyEquivalent(key), DeclaredRef::Action(id)) => {
                let action = action_mut(plan, id)?;
                action.key_equivalent = *key;
                set(&mut action.because, because);
                Ok(())
            }
            (MacosOverrideChange::VisibilityPriority(priority), DeclaredRef::Action(id)) => {
                let mut found = Err(Refused::NothingToChange);
                for toolbar in toolbars(plan) {
                    for item in toolbar.allowed_items.to_mut().iter_mut().filter(|item| item.control == MacosToolbarControl::Button(id)) {
                        item.visibility_priority = *priority;
                        set(&mut item.because, because);
                        found = Ok(());
                    }
                }
                found
            }
            (MacosOverrideChange::SettingDefault(value), DeclaredRef::Setting(id)) => {
                let default = plan.setting_defaults.to_mut().iter_mut().find(|default| default.setting == id).ok_or(Refused::NothingToChange)?;
                default.value = *value;
                set(&mut default.because, because);
                Ok(())
            }
            (MacosOverrideChange::Authored(fragment), subject) => self.author(plan, subject, fragment, because),
            _ => Err(Refused::NothingToChange),
        }
    }

    /// The menu that holds the actions of a group: found by one of them, since a
    /// plan does not say which groups a menu is of.
    fn menu_of(&self, plan: &MacosPlan, group: ActionGroupId) -> Result<usize, Refused> {
        // The place the rules gave the group itself comes first: an action of it may
        // have been put elsewhere by its role.
        let decided = self.rules.groups.iter().map(|row| row.rule.id).chain([self.rules.menu_title_is_taken.id]);
        let by_group: Vec<IdiomRuleId> = decided.filter(|rule| self.has_decided(DeclaredRef::Group(group), *rule)).collect();
        let is_of_group = |id: ActionId| self.action(id).is_some_and(|action| action.group == group);

        let menus = &plan.menu_bar.menus;
        let holds = |menu: &MacosMenuPlan, only_by_group: bool| {
            menu.items.iter().any(|item| {
                matches!(item.item, MacosMenuItem::Action(id) if is_of_group(id))
                    && (!only_by_group || rule_of(&item.because).is_some_and(|rule| by_group.contains(&rule)))
            })
        };
        let index = menus.iter().position(|menu| holds(menu, true)).or_else(|| menus.iter().position(|menu| holds(menu, false)));
        index.ok_or(Refused::Impossible("no menu holds an action of that group: name another group"))
    }

    /// The menu bar has every action once, so this moves it.
    fn place_in_menu_bar(
        &self,
        plan: &mut MacosPlan,
        id: ActionId,
        group: ActionGroupId,
        before: Option<ActionId>,
        because: Option<Because>,
    ) -> Result<(), Refused> {
        // Asked for before the action leaves, which may be the only one of its group.
        let index = self.menu_of(plan, group)?;
        let mut old = None;
        for menu in plan.menu_bar.menus.to_mut() {
            old = old.or(take_out(menu.items.to_mut(), id));
        }
        let mut item = old.ok_or(Refused::NothingToChange)?;
        set(&mut item.because, because);

        insert(plan.menu_bar.menus.to_mut()[index].items.to_mut(), item, before)?;
        // A menu of the app's own that is empty now is nobody's.
        plan.menu_bar.menus.to_mut().retain(|menu| !menu.items.is_empty());
        Ok(())
    }

    fn relabel(&self, plan: &mut MacosPlan, subject: DeclaredRef, label: &PlanLabel, because: Option<Because>) -> Result<(), Refused> {
        match subject {
            DeclaredRef::Action(id) => {
                let action = action_mut(plan, id)?;
                action.label = label.clone();
                set(&mut action.because, because);
                for toolbar in toolbars(plan) {
                    for item in toolbar.allowed_items.to_mut().iter_mut().filter(|item| item.control == MacosToolbarControl::Button(id)) {
                        item.label = wording::without_ellipsis(label);
                    }
                }
            }
            DeclaredRef::Group(id) => {
                let index = self.menu_of(plan, id)?;
                let menu = &mut plan.menu_bar.menus.to_mut()[index];
                menu.title = label.clone();
                set(&mut menu.because, because);
            }
            DeclaredRef::Scene(id) => {
                let window = plan.windows.to_mut().iter_mut().find(|window| window.scene == id).ok_or(Refused::NothingToChange)?;
                let MacosWindowKind::Auxiliary { title } = &mut window.kind else {
                    return Err(Refused::Impossible("its window is a document's, which AppKit titles with the document's name"));
                };
                *title = label.clone();
                set(&mut window.because, because);
            }
            DeclaredRef::Part(id) => {
                let part = part_mut(plan, id)?;
                match &mut part.realised_as {
                    MacosPartRealisation::Placeholder(page) => page.heading = label.clone(),
                    MacosPartRealisation::Unreadable(alert) => alert.heading = label.clone(),
                    _ => return Err(Refused::NothingToChange),
                }
                set(&mut part.because, because);
            }
            DeclaredRef::Question(id) => {
                let question = plan.questions.to_mut().iter_mut().find(|question| question.question == id).ok_or(Refused::NothingToChange)?;
                question.alert.message_text = label.clone();
                set(&mut question.because, because);
            }
            DeclaredRef::Operation(id) => {
                let job = plan.jobs.to_mut().iter_mut().find(|job| job.operation == id).ok_or(Refused::NothingToChange)?;
                job.activity = label.clone();
                set(&mut job.because, because);
            }
            // A parameter's row is found by its id alone, and two operations may each
            // have such a one; the plan does not say whose it is.
            DeclaredRef::Param { .. } => {
                return Err(Refused::Impossible(
                    "a relabelled parameter is not something the macOS plan can tell from others like it: change its phrase, or relabel the action",
                ));
            }
            DeclaredRef::Setting(_) => return Err(Refused::NothingToChange),
        }
        Ok(())
    }

    fn author(&self, plan: &mut MacosPlan, subject: DeclaredRef, fragment: &MacosAuthoredFragment, because: Option<Because>) -> Result<(), Refused> {
        match (subject, fragment) {
            (DeclaredRef::Scene(id), MacosAuthoredFragment::Window(written)) => {
                if written.scene != id {
                    return Err(Refused::Impossible("the window written for it says that it shows another scene"));
                }
                let window = plan.windows.to_mut().iter_mut().find(|window| window.scene == id).ok_or(Refused::NothingToChange)?;
                *window = MacosWindowPlan { because: because.unwrap_or(window.because), ..written.clone() };
            }
            (DeclaredRef::Group(id), MacosAuthoredFragment::Menu(written)) => {
                let index = self.menu_of(plan, id)?;
                let menu = &mut plan.menu_bar.menus.to_mut()[index];
                *menu = MacosMenuPlan { because: because.unwrap_or(menu.because), ..written.clone() };
            }
            (DeclaredRef::Part(id), MacosAuthoredFragment::Part(written)) => {
                let part = part_mut(plan, id)?;
                part.realised_as = written.clone();
                set(&mut part.because, because);
            }
            _ => return Err(Refused::NothingToChange),
        }
        // Whether what was written names things that exist is for the conformance
        // check, which sees the whole plan.
        Ok(())
    }
}

fn set(because: &mut Because, new: Option<Because>) {
    *because = new.unwrap_or(*because);
}

fn rule_of(because: &Because) -> Option<IdiomRuleId> {
    match because {
        Because::Rule { rule, .. } => Some(*rule),
        // So that a second override of the same thing finds what the first one
        // placed.
        Because::Override { supersedes, .. } => Some(*supersedes),
        Because::Authored { .. } => None,
    }
}

fn action_mut(plan: &mut MacosPlan, id: ActionId) -> Result<&mut MacosActionPlan, Refused> {
    plan.actions.to_mut().iter_mut().find(|action| action.action == id).ok_or(Refused::NothingToChange)
}

fn part_mut(plan: &mut MacosPlan, id: PartId) -> Result<&mut MacosPartPlan, Refused> {
    plan.windows.to_mut().iter_mut().flat_map(|window| window.parts.to_mut().iter_mut()).find(|part| part.part == id).ok_or(Refused::NothingToChange)
}

fn toolbars(plan: &mut MacosPlan) -> impl Iterator<Item = &mut MacosToolbarPlan> {
    plan.windows.to_mut().iter_mut().filter_map(|window| window.toolbar.as_mut())
}

fn tables(plan: &mut MacosPlan) -> impl Iterator<Item = &mut MacosTablePlan> {
    plan.windows.to_mut().iter_mut().flat_map(|window| window.parts.to_mut().iter_mut()).filter_map(|part| match &mut part.realised_as {
        MacosPartRealisation::Table(table) => Some(table),
        _ => None,
    })
}

fn is_action(item: &MacosMenuItemPlan, id: ActionId) -> bool {
    matches!(item.item, MacosMenuItem::Action(other) if other == id)
}

fn is_separator(item: Option<&MacosMenuItemPlan>) -> bool {
    item.is_none_or(|item| item.item == MacosMenuItem::Separator)
}

/// Removes the action, and a line that then has nothing on one of its sides.
fn take_out(items: &mut Vec<MacosMenuItemPlan>, id: ActionId) -> Option<MacosMenuItemPlan> {
    let index = items.iter().position(|item| is_action(item, id))?;
    let taken = items.remove(index);
    let above = index.checked_sub(1).and_then(|above| items.get(above));
    if is_separator(above) && is_separator(items.get(index)) && !items.is_empty() {
        items.remove(index.min(items.len() - 1));
    }
    Some(taken)
}

fn insert(items: &mut Vec<MacosMenuItemPlan>, item: MacosMenuItemPlan, before: Option<ActionId>) -> Result<(), Refused> {
    let index = match before {
        None => items.len(),
        Some(other) => items.iter().position(|item| is_action(item, other)).ok_or(NOT_THERE)?,
    };
    items.insert(index, item);
    Ok(())
}

fn place_in_context_menus(plan: &mut MacosPlan, id: ActionId, before: Option<ActionId>, because: Option<Because>) -> Result<(), Refused> {
    let reason = action_mut(plan, id)?.because;
    let mut outcome = Err(Refused::Impossible("no window has a list, and so there is no context menu"));
    for table in tables(plan) {
        let items = table.context_menu.to_mut();
        let old = take_out(items, id).map(|item| item.because);
        let because = because.or(old).unwrap_or(reason);
        outcome = insert(items, MacosMenuItemPlan { item: MacosMenuItem::Action(id), made_by: MacosMenuItemMaker::Realiser, because }, before);
    }
    outcome
}

/// Into the default set, or into the customisation sheet only.
fn place_in_toolbars(plan: &mut MacosPlan, id: ActionId, in_default_set: bool, before: Option<ActionId>, because: Option<Because>) -> Result<(), Refused> {
    let action = action_mut(plan, id)?.clone();
    let is_it = |identifier: &MacosToolbarItemIdentifier, id: ActionId| matches!(identifier, MacosToolbarItemIdentifier::Own(own) if own == id.0);
    let new = crate::resolve::toolbar_item(&action, MacosVisibilityPriority::Standard, because.unwrap_or(action.because))
        .ok_or(Refused::Impossible("it has no symbol that a toolbar could show: place it in a menu"))?;

    let mut outcome = Err(Refused::Impossible("no window has a toolbar"));
    for toolbar in toolbars(plan) {
        let allowed = toolbar.allowed_items.to_mut();
        match allowed.iter_mut().find(|item| is_it(&item.identifier, id)) {
            Some(item) => set(&mut item.because, because),
            None => allowed.push(new.clone()),
        }
        let default = toolbar.default_items.to_mut();
        default.retain(|identifier| !is_it(identifier, id));
        if in_default_set {
            let index = match before {
                // At the end of what is not the search field's side.
                None => default.iter().position(|item| *item == MacosToolbarItemIdentifier::FlexibleSpace).unwrap_or(default.len()),
                Some(other) => default.iter().position(|item| is_it(item, other)).ok_or(NOT_THERE)?,
            };
            default.insert(index, new.identifier.clone());
        }
        outcome = Ok(());
    }
    outcome
}

fn withhold(plan: &mut MacosPlan, surface: MacosSurface, id: ActionId) -> Result<(), Refused> {
    let is_it = |identifier: &MacosToolbarItemIdentifier| matches!(identifier, MacosToolbarItemIdentifier::Own(own) if own == id.0);
    let mut was_there = false;
    match surface {
        MacosSurface::MenuOf(_) => {
            return Err(Refused::Impossible("the menu bar has every command, so none can be kept out of it: move it, or do not offer it here"));
        }
        MacosSurface::ContextMenu => {
            for table in tables(plan) {
                was_there |= take_out(table.context_menu.to_mut(), id).is_some();
            }
        }
        MacosSurface::ToolbarDefault | MacosSurface::ToolbarAllowed => {
            for toolbar in toolbars(plan) {
                was_there |= toolbar.default_items.iter().any(is_it);
                toolbar.default_items.to_mut().retain(|identifier| !is_it(identifier));
                if surface == MacosSurface::ToolbarAllowed {
                    was_there |= toolbar.allowed_items.iter().any(|item| is_it(&item.identifier));
                    toolbar.allowed_items.to_mut().retain(|item| !is_it(&item.identifier));
                }
            }
        }
    }
    if was_there { Ok(()) } else { Err(Refused::NothingToChange) }
}
