//! Applying an app's overrides to the plan the rules made (0001 D5.2–D5.3).

use diogenes_plan::windows::{
    WindowsActionPlan, WindowsBandPlan, WindowsCaption, WindowsClassicMenu, WindowsClassicMenuItem, WindowsCommandBandPlan, WindowsCommandBarItem,
    WindowsContextFlyoutPlan, WindowsPartPlan, WindowsPartRealisation, WindowsPlacement, WindowsPlan, WindowsScenePlan,
};
use diogenes_plan::{Because, IdiomDiagnostic, PlanLabel};
use diogenes_ui_model::{ActionId, DeclaredRef, PartId, SceneId};

use crate::overrides::{WindowsAuthoredFragment, WindowsOverride, WindowsOverrideChange};
use crate::resolve::{WindowsResolver, role_of};
use crate::wording::actions_in;

/// Why a change could not be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refused {
    /// There is nothing of the subject's that this kind of change is about.
    NothingToChange,
    /// There is, and it cannot be done.
    Impossible(&'static str),
}

impl WindowsResolver<'_> {
    pub(crate) fn supersede(&mut self, plan: &mut WindowsPlan, change: &WindowsOverride) {
        let WindowsOverride { subject, supersedes, .. } = *change;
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
                    WindowsOverrideChange::Authored(_) => Because::Authored { reason: change.reason },
                    _ => Because::Override { supersedes, reason: change.reason, cites: change.cites },
                };
                self.make(plan, change, Some(because)).expect("what could be tried can be done");
            }
        }
    }

    /// Makes the change. Without a reason, whatever is changed keeps the one it has.
    fn make(&self, plan: &mut WindowsPlan, change: &WindowsOverride, because: Option<Because>) -> Result<(), Refused> {
        match (&change.change, change.subject) {
            (WindowsOverrideChange::Place(placements), DeclaredRef::Action(id)) => self.place(plan, id, placements, because),
            (WindowsOverrideChange::Before(other), DeclaredRef::Action(id)) => {
                let mut has_moved = false;
                for scene in plan.scenes.to_mut() {
                    for items in item_lists(scene) {
                        has_moved |= move_before(items, id, *other);
                    }
                }
                if !has_moved {
                    return Err(Refused::Impossible("the two actions are on no surface together: name one that is beside it"));
                }
                set(&mut action_mut(plan, id)?.placed.because, because);
                Ok(())
            }
            (WindowsOverrideChange::Accelerator(accelerator), DeclaredRef::Action(id)) => {
                let action = action_mut(plan, id)?;
                action.placed.accelerator = *accelerator;
                set(&mut action.placed.because, because);
                Ok(())
            }
            (WindowsOverrideChange::AccessKey(key), DeclaredRef::Action(id)) => {
                let action = action_mut(plan, id)?;
                action.placed.access_key = *key;
                set(&mut action.placed.because, because);
                Ok(())
            }
            (WindowsOverrideChange::SettingDefault(value), DeclaredRef::Setting(id)) => {
                let default = plan.setting_defaults.to_mut().iter_mut().find(|default| default.setting == id).ok_or(Refused::NothingToChange)?;
                default.value = *value;
                set(&mut default.because, because);
                Ok(())
            }
            (WindowsOverrideChange::Relabel(label), subject) => self.relabel(plan, subject, label, because),
            (WindowsOverrideChange::Authored(fragment), subject) => author(plan, subject, fragment, because),
            _ => Err(Refused::NothingToChange),
        }
    }

    /// Exactly there and nowhere else. A place it already has keeps its position; a new
    /// one is at the end, in front of the standard commands.
    fn place(&self, plan: &mut WindowsPlan, id: ActionId, placements: &[WindowsPlacement], because: Option<Because>) -> Result<(), Refused> {
        let has_glyph = action_mut(plan, id)?.glyph.is_some();
        let on = |wanted: fn(&WindowsPlacement) -> bool| placements.iter().any(wanted);
        let is_primary = on(|placement| matches!(placement, WindowsPlacement::CommandBarPrimary { .. }));
        let is_in_icon_row = on(|placement| *placement == WindowsPlacement::ContextFlyoutPrimary);
        if (is_primary || is_in_icon_row) && !has_glyph {
            return Err(Refused::Impossible("it has no glyph that a button without its words could show: place it in the overflow or the flyout's list"));
        }

        let is_tail = |item: &WindowsCommandBarItem| {
            let WindowsCommandBarItem::Action(action) = item else { return false };
            let role = self.action(*action).and_then(role_of);
            role.is_some_and(|role| self.rules.overflow_tail.sections.iter().any(|section| section.contains(&role)))
        };
        for scene in plan.scenes.to_mut() {
            for band in scene.frame.bands.to_mut() {
                match band {
                    WindowsBandPlan::Commands(WindowsCommandBandPlan { primary, secondary, .. }) => {
                        // What Windows supplies stays behind it.
                        put(primary.to_mut(), id, is_primary, |item| matches!(item, WindowsCommandBarItem::Catalog(_) | WindowsCommandBarItem::Menu(_)));
                        put(secondary.to_mut(), id, on(|placement| *placement == WindowsPlacement::CommandBarSecondary), is_tail);
                    }
                    WindowsBandPlan::Collection(collection) => {
                        let in_list = on(|placement| *placement == WindowsPlacement::ContextFlyoutSecondary);
                        if collection.context_flyout.is_none() && (is_in_icon_row || in_list) {
                            let because = because.unwrap_or(self.rules.flyout.because());
                            collection.context_flyout = Some(WindowsContextFlyoutPlan { primary: Vec::new().into(), secondary: Vec::new().into(), because });
                        }
                        if let Some(flyout) = &mut collection.context_flyout {
                            put(flyout.primary.to_mut(), id, is_in_icon_row, |_| false);
                            put(flyout.secondary.to_mut(), id, in_list, |_| false);
                        }
                    }
                    WindowsBandPlan::WholeClient | WindowsBandPlan::Status(_) => {}
                }
            }
        }
        let action = action_mut(plan, id)?;
        action.placed.placements = placements.to_vec().into();
        set(&mut action.placed.because, because);
        Ok(())
    }

    fn relabel(&self, plan: &mut WindowsPlan, subject: DeclaredRef, label: &PlanLabel, because: Option<Because>) -> Result<(), Refused> {
        match subject {
            DeclaredRef::Action(id) => {
                let action = action_mut(plan, id)?;
                action.label = PlanLabel { access_key: None, ..label.clone() };
                set(&mut action.because, because);
            }
            DeclaredRef::Group(id) => {
                let (_, title) = self.group_menus.iter().find(|(group, _)| *group == id).ok_or(Refused::NothingToChange)?;
                let mut found = Err(Refused::NothingToChange);
                let menus = plan.scenes.to_mut().iter_mut().flat_map(|scene| scene.frame.classic_menu_bar.to_mut().iter_mut());
                for menu in menus.filter(|menu: &&mut WindowsClassicMenu| menu.title.text == title.text) {
                    menu.title = label.clone();
                    set(&mut menu.because, because);
                    found = Ok(());
                }
                return found;
            }
            DeclaredRef::Scene(id) => {
                let scene = scene_mut(plan, id)?;
                scene.caption = WindowsCaption::Fixed(label.clone());
                set(&mut scene.because, because);
            }
            DeclaredRef::Part(id) => {
                let part = part_mut(plan, id)?;
                match &mut part.realised_as {
                    WindowsPartRealisation::Placeholder(page) => page.heading = label.clone(),
                    WindowsPartRealisation::SearchBox { placeholder, .. } => *placeholder = label.clone(),
                    WindowsPartRealisation::Unreadable(bar) => bar.heading = label.clone(),
                    _ => return Err(Refused::NothingToChange),
                }
                set(&mut part.because, because);
            }
            DeclaredRef::Question(id) => {
                let question = plan.questions.to_mut().iter_mut().find(|question| question.question == id).ok_or(Refused::NothingToChange)?;
                question.prompt.heading = label.clone();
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
                    "a relabelled parameter is not something the Windows plan can tell from others like it: change its phrase, or relabel the action",
                ));
            }
            DeclaredRef::Setting(_) => return Err(Refused::NothingToChange),
        }
        Ok(())
    }
}

fn author(plan: &mut WindowsPlan, subject: DeclaredRef, fragment: &WindowsAuthoredFragment, because: Option<Because>) -> Result<(), Refused> {
    match (subject, fragment) {
        (DeclaredRef::Scene(id), WindowsAuthoredFragment::Scene(written)) => {
            if written.scene != id {
                return Err(Refused::Impossible("the frame written for it says that it shows another scene"));
            }
            let scene = scene_mut(plan, id)?;
            *scene = WindowsScenePlan { because: because.unwrap_or(scene.because), ..written.clone() };
        }
        (DeclaredRef::Part(id), WindowsAuthoredFragment::Part(written)) => {
            let part = part_mut(plan, id)?;
            part.realised_as = written.clone();
            set(&mut part.because, because);
        }
        _ => return Err(Refused::NothingToChange),
    }
    // Whether what was written names things that exist, and agrees with the actions'
    // placements, is for the conformance check, which sees the whole plan.
    Ok(())
}

fn set(because: &mut Because, new: Option<Because>) {
    *because = new.unwrap_or(*because);
}

fn action_mut(plan: &mut WindowsPlan, id: ActionId) -> Result<&mut WindowsActionPlan, Refused> {
    plan.actions.to_mut().iter_mut().find(|action| action.placed.action == id).ok_or(Refused::NothingToChange)
}

fn scene_mut(plan: &mut WindowsPlan, id: SceneId) -> Result<&mut WindowsScenePlan, Refused> {
    plan.scenes.to_mut().iter_mut().find(|scene| scene.scene == id).ok_or(Refused::NothingToChange)
}

fn part_mut(plan: &mut WindowsPlan, id: PartId) -> Result<&mut WindowsPartPlan, Refused> {
    plan.scenes.to_mut().iter_mut().flat_map(|scene| scene.parts.to_mut().iter_mut()).find(|part| part.part == id).ok_or(Refused::NothingToChange)
}

/// A list in which one item can stand in front of another.
trait Item: Clone + PartialEq {
    const SEPARATOR: Self;
    fn is(&self, action: ActionId) -> bool;
}

impl Item for WindowsCommandBarItem {
    const SEPARATOR: Self = Self::Separator;

    fn is(&self, action: ActionId) -> bool {
        *self == Self::Action(action)
    }
}

impl Item for WindowsClassicMenuItem {
    const SEPARATOR: Self = Self::Separator;

    fn is(&self, action: ActionId) -> bool {
        matches!(self, Self::Action { action: other, .. } if *other == action)
    }
}

/// Every list of commands of a frame but its classic menus.
fn item_lists(scene: &mut WindowsScenePlan) -> Vec<&mut Vec<WindowsCommandBarItem>> {
    let mut lists = Vec::new();
    for band in scene.frame.bands.to_mut() {
        match band {
            WindowsBandPlan::Commands(commands) => lists.extend([commands.primary.to_mut(), commands.secondary.to_mut()]),
            WindowsBandPlan::Collection(collection) => {
                lists.extend(collection.context_flyout.iter_mut().flat_map(|flyout| [flyout.primary.to_mut(), flyout.secondary.to_mut()]));
            }
            WindowsBandPlan::WholeClient | WindowsBandPlan::Status(_) => {}
        }
    }
    lists
}

/// Removes the action, and a line that then has nothing on one of its sides.
fn take_out<I: Item>(items: &mut Vec<I>, id: ActionId) -> Option<I> {
    let index = items.iter().position(|item| item.is(id))?;
    let taken = items.remove(index);
    let is_line = |item: Option<&I>| item.is_none_or(|item| *item == I::SEPARATOR);
    let above = index.checked_sub(1).and_then(|above| items.get(above));
    if is_line(above) && is_line(items.get(index)) && !items.is_empty() {
        items.remove(index.min(items.len() - 1));
    }
    Some(taken)
}

fn move_before<I: Item>(items: &mut Vec<I>, id: ActionId, other: ActionId) -> bool {
    let has = |id: ActionId| items.iter().any(|item| item.is(id));
    if id == other || !has(id) || !has(other) {
        return false;
    }
    let Some(item) = take_out(items, id) else { return false };
    let index = items.iter().position(|item| item.is(other)).unwrap_or(items.len());
    items.insert(index, item);
    true
}

/// Sees to it that the action is in the list, or is not.
fn put(items: &mut Vec<WindowsCommandBarItem>, id: ActionId, is_wanted: bool, is_tail: impl Fn(&WindowsCommandBarItem) -> bool) {
    if !is_wanted {
        take_out(items, id);
    } else if !actions_in(items).any(|action| action == id) {
        // Behind the last that is not a standard command.
        let last = items.iter().rposition(|item| *item != WindowsCommandBarItem::Separator && !is_tail(item));
        match last {
            Some(last) => items.insert(last + 1, WindowsCommandBarItem::Action(id)),
            None => {
                if !items.is_empty() {
                    items.insert(0, WindowsCommandBarItem::Separator);
                }
                items.insert(0, WindowsCommandBarItem::Action(id));
            }
        }
    }
}
