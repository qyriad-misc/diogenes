//! Applying an app's overrides to the plan the rules made (0001 D5.2–D5.3).

use diogenes_plan::gnome::{
    GnomeActionName, GnomeCommand, GnomeHeaderControl, GnomeMenuEntry, GnomeMenuPlan, GnomeMenuSection, GnomePartPlan, GnomePartRealisation,
    GnomePlan, GnomePlanCondition, GnomeWindowPlan, GnomeWindowShape, GnomeWindowTitle,
};
use diogenes_plan::{Because, IdiomDiagnostic, PlanLabel};
use diogenes_ui_model::{ActionId, DeclaredRef, PartId, SceneId};

use crate::overrides::{GnomeAuthoredFragment, GnomeOverride, GnomeOverrideChange, GnomeSurface};
use crate::resolve::{GnomeResolver, role_of};
use crate::rules::GnomeTailItem;
use crate::wording;

/// Why a change could not be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refused {
    /// There is nothing of the subject's that this kind of change is about.
    NothingToChange,
    /// There is, and it cannot be done.
    Impossible(&'static str),
}

impl GnomeResolver<'_> {
    pub(crate) fn supersede(&mut self, plan: &mut GnomePlan, change: &GnomeOverride) {
        let GnomeOverride { subject, supersedes, .. } = *change;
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
                    GnomeOverrideChange::Authored(_) => Because::Authored { reason: change.reason },
                    _ => Because::Override { supersedes, reason: change.reason, cites: change.cites },
                };
                self.make(plan, change, Some(because)).expect("what could be tried can be done");
            }
        }
    }

    /// Makes the change. Without a reason, whatever is changed keeps the one it has.
    fn make(&self, plan: &mut GnomePlan, change: &GnomeOverride, because: Option<Because>) -> Result<(), Refused> {
        match (&change.change, change.subject) {
            (GnomeOverrideChange::Place { on, before, shown_when }, DeclaredRef::Action(action)) => {
                self.place(plan, change, action, Place { on: *on, before: *before, shown_when: *shown_when }, because)
            }
            (GnomeOverrideChange::WithholdFrom(surface), DeclaredRef::Action(action)) => {
                let mut was_there = false;
                for window in plan.windows.to_mut() {
                    was_there |= take_off(window, *surface, action).is_some();
                }
                if was_there { Ok(()) } else { Err(Refused::NothingToChange) }
            }
            (GnomeOverrideChange::Accelerators(keys), DeclaredRef::Action(id)) => {
                let action = plan.actions.to_mut().iter_mut().find(|action| action.name.id == id).ok_or(Refused::NothingToChange)?;
                action.accelerators = keys.clone();
                set(&mut action.because, because);
                Ok(())
            }
            (GnomeOverrideChange::RelabelJob { activity, act }, DeclaredRef::Operation(id)) => {
                let job = plan.jobs.to_mut().iter_mut().find(|job| job.operation == id).ok_or(Refused::NothingToChange)?;
                job.activity = activity.clone();
                job.act = act.clone();
                set(&mut job.because, because);
                Ok(())
            }
            (GnomeOverrideChange::Relabel(label), subject) => relabel(plan, subject, label, because),
            (GnomeOverrideChange::Selection(idiom), DeclaredRef::Part(id)) => {
                let part = part_mut(plan, id)?;
                let GnomePartRealisation::ColumnView(view) = &mut part.realised_as else { return Err(Refused::NothingToChange) };
                view.selection = *idiom;
                set(&mut part.because, because);
                Ok(())
            }
            // Whether it can be that is for C17, which sees every default.
            (GnomeOverrideChange::SettingDefault(value), DeclaredRef::Setting(id)) => {
                let default = plan.setting_defaults.to_mut().iter_mut().find(|default| default.setting == id).ok_or(Refused::NothingToChange)?;
                default.value = *value;
                set(&mut default.because, because);
                Ok(())
            }
            (GnomeOverrideChange::Authored(fragment), subject) => author(plan, subject, fragment, because),
            _ => Err(Refused::NothingToChange),
        }
    }

    fn place(&self, plan: &mut GnomePlan, change: &GnomeOverride, id: ActionId, place: Place, because: Option<Because>) -> Result<(), Refused> {
        let action = plan.actions.iter().find(|action| action.name.id == id).ok_or(Refused::NothingToChange)?.clone();
        let mut refused = Refused::NothingToChange;
        let mut is_placed = false;

        for window in plan.windows.to_mut().iter_mut().filter(|window| window.shape == GnomeWindowShape::ApplicationWindow) {
            // It leaves where the superseded rule put it, if that is a place, and
            // where it is going, if it is there already.
            let mut old = None;
            for surface in [GnomeSurface::HeaderBarStart, GnomeSurface::HeaderBarEnd, GnomeSurface::PrimaryMenu, GnomeSurface::ContextMenu] {
                let is_superseded = reason_there(window, surface, id).is_some_and(|reason| rule_of(&reason) == Some(change.supersedes));
                if is_superseded || surface == place.on {
                    old = take_off(window, surface, id).or(old);
                }
            }
            let reason = because.or(old).unwrap_or(action.because);

            let outcome = match place.on {
                GnomeSurface::HeaderBarStart | GnomeSurface::HeaderBarEnd => match self.header_item(&action, place.shown_when, reason) {
                    None => Err("it has no icon that a header bar button could show: place it in a menu"),
                    Some(item) => {
                        let bar = &mut window.header_bar;
                        let items = if place.on == GnomeSurface::HeaderBarStart { bar.start.to_mut() } else { bar.end.to_mut() };
                        let index = match place.before {
                            None => Some(items.len()),
                            Some(other) => items.iter().position(|item| action_of(item.control) == Some(other)),
                        };
                        index.map(|index| items.insert(index, item)).ok_or(NOT_THERE)
                    }
                },
                GnomeSurface::PrimaryMenu => {
                    let item = self.menu_item(GnomeCommand::Action(action.name), reason);
                    match &mut window.primary_menu {
                        Some(menu) => insert_in_menu(menu, item, place.before, |section| self.is_standard_tail(section)),
                        None => Err("its window has no primary menu"),
                    }
                }
                GnomeSurface::ContextMenu => {
                    let item = self.menu_item(GnomeCommand::Action(action.name), reason);
                    match window.parts.to_mut().iter_mut().find_map(|part| match &mut part.realised_as {
                        GnomePartRealisation::ColumnView(view) => Some(&mut view.context_menu),
                        _ => None,
                    }) {
                        Some(menu) => {
                            let menu = menu.get_or_insert_with(|| GnomeMenuPlan { sections: Vec::new().into(), because: reason });
                            insert_in_menu(menu, item, place.before, |_| false)
                        }
                        None => Err("its window has no list, and so no context menu"),
                    }
                }
            };
            match outcome {
                Ok(()) => is_placed = true,
                Err(problem) => refused = Refused::Impossible(problem),
            }
        }
        if is_placed { Ok(()) } else { Err(refused) }
    }

    /// Whether a section is the one of standard items, before which an app's own
    /// end.
    fn is_standard_tail(&self, section: &GnomeMenuSection) -> bool {
        section.items.iter().filter_map(GnomeMenuEntry::as_item).any(|item| match item.command {
            GnomeCommand::Catalog(command) => self.rules.menu_tail.items.contains(&GnomeTailItem::Catalog(command)),
            GnomeCommand::Action(name) => self
                .action(name.id)
                .and_then(role_of)
                .is_some_and(|role| self.rules.menu_tail.items.contains(&GnomeTailItem::Role(role))),
        })
    }
}

/// `GnomeOverrideChange::Place`, by itself.
#[derive(Debug, Clone, Copy)]
struct Place {
    on: GnomeSurface,
    before: Option<ActionId>,
    shown_when: GnomePlanCondition,
}

const NOT_THERE: &str = "the action it should stand in front of is not on that surface: name one that is, or none";

fn set(because: &mut Because, new: Option<Because>) {
    *because = new.unwrap_or(*because);
}

fn rule_of(because: &Because) -> Option<diogenes_plan::IdiomRuleId> {
    match because {
        Because::Rule { rule, .. } => Some(*rule),
        // So that a second override of the same thing finds what the first one
        // placed.
        Because::Override { supersedes, .. } => Some(*supersedes),
        Because::Authored { .. } => None,
    }
}

fn action_of(control: GnomeHeaderControl) -> Option<ActionId> {
    match control {
        GnomeHeaderControl::ActionButton(name) | GnomeHeaderControl::SearchToggle { action: name, .. } => Some(name.id),
        GnomeHeaderControl::PrimaryMenuButton | GnomeHeaderControl::JobsButton => None,
    }
}

fn is_action(command: GnomeCommand, id: ActionId) -> bool {
    matches!(command, GnomeCommand::Action(GnomeActionName { id: other, .. }) if other == id)
}

/// No declared action is in a submenu by any rule, so none is looked for there.
fn entry_is_action(entry: &GnomeMenuEntry, id: ActionId) -> bool {
    entry.as_item().is_some_and(|item| is_action(item.command, id))
}

fn menu_mut(window: &mut GnomeWindowPlan, surface: GnomeSurface) -> Option<&mut GnomeMenuPlan> {
    match surface {
        GnomeSurface::HeaderBarStart | GnomeSurface::HeaderBarEnd => None,
        GnomeSurface::PrimaryMenu => window.primary_menu.as_mut(),
        GnomeSurface::ContextMenu => window.parts.to_mut().iter_mut().find_map(|part| match &mut part.realised_as {
            GnomePartRealisation::ColumnView(view) => view.context_menu.as_mut(),
            _ => None,
        }),
    }
}

/// Why the action is on that surface, if it is.
fn reason_there(window: &mut GnomeWindowPlan, surface: GnomeSurface, id: ActionId) -> Option<Because> {
    let items = match surface {
        GnomeSurface::HeaderBarStart => &window.header_bar.start,
        GnomeSurface::HeaderBarEnd => &window.header_bar.end,
        GnomeSurface::PrimaryMenu | GnomeSurface::ContextMenu => {
            let menu = menu_mut(window, surface)?;
            return menu.sections.iter().flat_map(|section| section.items.iter()).filter_map(GnomeMenuEntry::as_item).find(|item| is_action(item.command, id)).map(|item| item.because);
        }
    };
    items.iter().find(|item| action_of(item.control) == Some(id)).map(|item| item.because)
}

/// Removes the action from that surface, and says why it was there.
fn take_off(window: &mut GnomeWindowPlan, surface: GnomeSurface, id: ActionId) -> Option<Because> {
    let reason = reason_there(window, surface, id)?;
    match surface {
        GnomeSurface::HeaderBarStart => window.header_bar.start.to_mut().retain(|item| action_of(item.control) != Some(id)),
        GnomeSurface::HeaderBarEnd => window.header_bar.end.to_mut().retain(|item| action_of(item.control) != Some(id)),
        GnomeSurface::PrimaryMenu | GnomeSurface::ContextMenu => {
            if let Some(menu) = menu_mut(window, surface) {
                for section in menu.sections.to_mut() {
                    section.items.to_mut().retain(|entry| !entry_is_action(entry, id));
                }
                menu.sections.to_mut().retain(|section| !section.items.is_empty());
            }
        }
    }
    Some(reason)
}

fn insert_in_menu(
    menu: &mut GnomeMenuPlan,
    item: diogenes_plan::gnome::GnomeMenuItem,
    before: Option<ActionId>,
    is_tail: impl Fn(&GnomeMenuSection) -> bool,
) -> Result<(), &'static str> {
    let sections = menu.sections.to_mut();
    if let Some(other) = before {
        for section in sections.iter_mut() {
            if let Some(index) = section.items.iter().position(|entry| entry_is_action(entry, other)) {
                section.items.to_mut().insert(index, GnomeMenuEntry::Item(item));
                return Ok(());
            }
        }
        return Err(NOT_THERE);
    }
    // At the end of what is the app's own.
    match sections.iter().rposition(|section| !is_tail(section)) {
        Some(index) => sections[index].items.to_mut().push(GnomeMenuEntry::Item(item)),
        None => sections.insert(0, GnomeMenuSection { label: None, items: vec![GnomeMenuEntry::Item(item)].into() }),
    }
    Ok(())
}

fn part_mut(plan: &mut GnomePlan, id: PartId) -> Result<&mut GnomePartPlan, Refused> {
    plan.windows.to_mut().iter_mut().flat_map(|window| window.parts.to_mut().iter_mut()).find(|part| part.part == id).ok_or(Refused::NothingToChange)
}

fn window_mut(plan: &mut GnomePlan, id: SceneId) -> Result<&mut GnomeWindowPlan, Refused> {
    plan.windows.to_mut().iter_mut().find(|window| window.scene == id).ok_or(Refused::NothingToChange)
}

fn relabel(plan: &mut GnomePlan, subject: DeclaredRef, label: &PlanLabel, because: Option<Because>) -> Result<(), Refused> {
    match subject {
        DeclaredRef::Action(id) => {
            let action = plan.actions.to_mut().iter_mut().find(|action| action.name.id == id).ok_or(Refused::NothingToChange)?;
            action.label = label.clone();
            set(&mut action.because, because);
            for window in plan.windows.to_mut() {
                let bar = &mut window.header_bar;
                for item in bar.start.to_mut().iter_mut().chain(bar.end.to_mut().iter_mut()).filter(|item| action_of(item.control) == Some(id)) {
                    item.tooltip = wording::without_ellipsis(label);
                }
            }
        }
        DeclaredRef::Scene(id) => {
            let window = window_mut(plan, id)?;
            window.header_bar.title = match &window.header_bar.title {
                GnomeWindowTitle::OverTheDocument { subtitle, .. } => GnomeWindowTitle::OverTheDocument { title: label.clone(), subtitle: subtitle.clone() },
                GnomeWindowTitle::Fixed(_) | GnomeWindowTitle::DocumentElseApplication => GnomeWindowTitle::Fixed(label.clone()),
            };
            set(&mut window.header_bar.because, because);
        }
        DeclaredRef::Part(id) => {
            let part = part_mut(plan, id)?;
            match &mut part.realised_as {
                GnomePartRealisation::StatusPage(page) => page.title = label.clone(),
                GnomePartRealisation::Unreadable(page) => page.title = label.clone(),
                GnomePartRealisation::SearchBar { placeholder, .. } => *placeholder = label.clone(),
                _ => return Err(Refused::NothingToChange),
            }
            set(&mut part.because, because);
        }
        DeclaredRef::Question(id) => {
            let question = plan.questions.to_mut().iter_mut().find(|question| question.question == id).ok_or(Refused::NothingToChange)?;
            question.dialog.heading = label.clone();
            set(&mut question.because, because);
        }
        DeclaredRef::Operation(id) => {
            if !plan.jobs.iter().any(|job| job.operation == id) {
                return Err(Refused::NothingToChange);
            }
            return Err(Refused::Impossible("a job is called by what it does and, if it fails, by what it failed to do (0057): give both words, with `RelabelJob`"));
        }
        // A parameter's row is found by its id alone, and two operations may each
        // have such a one; the plan does not say whose it is. A group's words are
        // a section title that several groups share.
        DeclaredRef::Param { .. } | DeclaredRef::Group(_) => {
            return Err(Refused::Impossible(
                "a relabelled parameter or group is not something the GNOME plan can tell from others like it: change its phrase, or relabel the action",
            ));
        }
        DeclaredRef::Setting(_) => return Err(Refused::NothingToChange),
    }
    Ok(())
}

fn author(plan: &mut GnomePlan, subject: DeclaredRef, fragment: &GnomeAuthoredFragment, because: Option<Because>) -> Result<(), Refused> {
    match (subject, fragment) {
        (DeclaredRef::Scene(id), GnomeAuthoredFragment::Window(written)) => {
            if written.scene != id {
                return Err(Refused::Impossible("the window written for it says that it shows another scene"));
            }
            let window = window_mut(plan, id)?;
            *window = GnomeWindowPlan { because: because.unwrap_or(window.because), ..written.clone() };
        }
        (DeclaredRef::Scene(id), GnomeAuthoredFragment::PrimaryMenu(written)) => {
            let window = window_mut(plan, id)?;
            let old = window.primary_menu.as_ref().map(|menu| menu.because);
            window.primary_menu = Some(GnomeMenuPlan { because: because.or(old).unwrap_or(written.because), ..written.clone() });
        }
        (DeclaredRef::Part(id), GnomeAuthoredFragment::Part(written)) => {
            let part = part_mut(plan, id)?;
            part.realised_as = written.clone();
            set(&mut part.because, because);
        }
        _ => return Err(Refused::NothingToChange),
    }
    // Whether what was written names things that exist is for the conformance check,
    // which sees the whole plan.
    Ok(())
}
