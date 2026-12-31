//! Applying an app's overrides to the plan the rules made (0001 D5.2–D5.3).

use diogenes_plan::kde::{
    KdeActionMaker, KdeActionName, KdeActionPlan, KdeGatheringDialog, KdeMenuEntry, KdeMenuItem, KdeMenuPlan, KdePartPlan, KdePartRealisation, KdePlan, KdeRcFile,
    KdeToolBarEntry, KdeToolBarItem, KdeToolBarPriority, KdeWindowFrame, KdeWindowPlan, KdeXmlGuiPlan,
};
use diogenes_plan::{Because, IdiomDiagnostic, IdiomRuleId, PlanLabel};
use diogenes_ui_model::{ActionGroupId, ActionId, DeclaredRef, PartId, SceneId};

use crate::overrides::{KdeAuthoredFragment, KdeOverride, KdeOverrideChange, KdeSurface};
use crate::resolve::{KdeResolver, collection_of, our_menu_entry, our_tool_bar_action};
use crate::standards::{merge, our_menus, our_tool_bar_entries, tidy};

/// Why a change could not be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refused {
    /// There is nothing of the subject's that this kind of change is about.
    NothingToChange,
    /// There is, and it cannot be done.
    Impossible(&'static str),
}

const NOT_THERE: Refused = Refused::Impossible("the action it should stand in front of is not something our file puts there: name one that is, or none");
const KDE_PLACES_IT: Refused = Refused::Impossible(
    "KXmlGui's own file puts this action there by its name, and ours can neither move it nor take it away (docs/research/kde-idiom-rules.md): \
     only its user can",
);
const KDE_NAMES_IT: Refused = Refused::Impossible(
    "KDE makes this action, and names, draws and binds it as in every app; the plan has no noun for changing that yet \
     (docs/research/kde-idiom-rules.md)",
);

impl KdeResolver<'_> {
    pub(crate) fn supersede(&mut self, plan: &mut KdePlan, change: &KdeOverride) {
        let KdeOverride { subject, supersedes, .. } = *change;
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
                    KdeOverrideChange::Authored(_) => Because::Authored { reason: change.reason },
                    _ => Because::Override { supersedes, reason: change.reason, cites: change.cites },
                };
                self.make(plan, change, Some(because)).expect("what could be tried can be done");
            }
        }
    }

    /// Makes the change. Without a reason, whatever is changed keeps the one it has.
    fn make(&self, plan: &mut KdePlan, change: &KdeOverride, because: Option<Because>) -> Result<(), Refused> {
        match (&change.change, change.subject) {
            (KdeOverrideChange::Place { on, before }, DeclaredRef::Action(id)) => {
                self.place(plan, change.supersedes, id, (*on, *before), because)
            }
            (KdeOverrideChange::WithholdFrom(surface), DeclaredRef::Action(id)) => {
                let action = action_in(plan, id)?.clone();
                if *surface == KdeSurface::MainToolBar && leave_drop_downs(plan, &action.name) {
                    return Ok(());
                }
                self.on_our_surfaces(plan, |surfaces| match surfaces.take_off(*surface, &action.name) {
                    Some(_) => Ok(()),
                    None if surfaces.kde_has(*surface, &action.name) => Err(KDE_PLACES_IT),
                    None => Err(Refused::NothingToChange),
                })
            }
            (KdeOverrideChange::TopLevelMenu { name, title }, DeclaredRef::Group(group)) => {
                if self.rules.standards.menu(name).is_some() {
                    return Err(Refused::Impossible("KDE has a menu of that name, which this one would be merged into: give it another name"));
                }
                let members = self.names_of(plan, group);
                self.on_our_surfaces(plan, |surfaces| surfaces.gather_in_a_menu(name, title, &members, because))
            }
            (KdeOverrideChange::DefaultShortcuts(keys), DeclaredRef::Action(id)) => {
                let action = action_in(plan, id)?;
                let KdeActionMaker::Custom(custom) = &mut action.made_by else { return Err(KDE_NAMES_IT) };
                custom.default_shortcuts = keys.clone();
                set(&mut action.because, because);
                Ok(())
            }
            (KdeOverrideChange::ToolBarPriority(wanted), DeclaredRef::Action(id)) => {
                let action = action_in(plan, id)?.clone();
                self.on_our_surfaces(plan, |surfaces| surfaces.give_priority(&action.name, *wanted, because))
            }
            (KdeOverrideChange::RelabelJob { activity, act }, DeclaredRef::Operation(id)) => {
                let job = plan.jobs.to_mut().iter_mut().find(|job| job.operation == id).ok_or(Refused::NothingToChange)?;
                // Neither is on a button: one is beside a job that runs, the other in a title.
                job.activity = PlanLabel { access_key: None, ..activity.clone() };
                job.act = PlanLabel { access_key: None, ..act.clone() };
                set(&mut job.because, because);
                Ok(())
            }
            (KdeOverrideChange::Relabel(label), subject) => relabel(plan, subject, label, because),
            (KdeOverrideChange::RelabelDialog(label), DeclaredRef::Action(id)) => {
                let planned = plan.gathering.to_mut().iter_mut().find(|planned| planned.action == id).ok_or(Refused::NothingToChange)?;
                let (KdeGatheringDialog::FileDialog(file) | KdeGatheringDialog::FileWidgetWithOptions { file, .. }) = &mut planned.dialog else {
                    return Err(Refused::NothingToChange);
                };
                // Not the button: that is the operation's verb, whatever the action is called.
                file.title = PlanLabel { access_key: None, ..label.clone() };
                set(&mut planned.because, because);
                Ok(())
            }
            // Whether it can be that is for C17, which sees every default.
            (KdeOverrideChange::SettingDefault(value), DeclaredRef::Setting(id)) => {
                let default = plan.setting_defaults.to_mut().iter_mut().find(|default| default.setting == id).ok_or(Refused::NothingToChange)?;
                default.value = *value;
                set(&mut default.because, because);
                Ok(())
            }
            (KdeOverrideChange::Authored(fragment), subject) => self.author(plan, subject, fragment, because),
            _ => Err(Refused::NothingToChange),
        }
    }

    fn place(
        &self,
        plan: &mut KdePlan,
        supersedes: IdiomRuleId,
        id: ActionId,
        (on, before): (KdeSurface, Option<ActionId>),
        because: Option<Because>,
    ) -> Result<(), Refused> {
        let action = action_in(plan, id)?.clone();
        let before = match before {
            None => None,
            Some(other) => Some(plan.actions.iter().find(|action| action.action == other).ok_or(NOT_THERE)?.name.clone()),
        };
        if let KdeSurface::Menu(name) = on {
            let is_there = self.rules.standards.menu(name).is_some() || windows_with_menus(plan).any(|gui| gui.menu_bar.iter().any(|menu| menu.name == name));
            if !is_there {
                return Err(Refused::Impossible("there is no menu of that name: give the action's group one of its own with `TopLevelMenu`"));
            }
        }
        self.on_our_surfaces(plan, |surfaces| {
            if surfaces.kde_has(on, &action.name) {
                return Err(KDE_PLACES_IT);
            }
            // It leaves where the superseded rule put it, if that is a place, and
            // where it is going, if it is there already.
            let mut old = None;
            for surface in surfaces.everywhere() {
                let is_superseded = surfaces.reason_there(surface, &action.name).is_some_and(|reason| rule_of(&reason) == Some(supersedes));
                if is_superseded || surface == on {
                    old = surfaces.take_off(surface, &action.name).or(old);
                }
            }
            surfaces.put(on, action.name.clone(), before.as_ref(), because.or(old).unwrap_or(action.because))
        })?;
        if on == KdeSurface::MainToolBar {
            leave_drop_downs(plan, &action.name);
        }
        Ok(())
    }

    /// What the actions of a group are called that our file has to place.
    fn names_of(&self, plan: &KdePlan, group: ActionGroupId) -> Vec<KdeActionName> {
        plan.actions
            .iter()
            .filter(|planned| self.action(planned.action).is_some_and(|declared| declared.group == group))
            .map(|planned| planned.name.clone())
            .filter(|name| !self.rules.standards.puts_in_a_menu(name))
            .collect()
    }

    /// Changes what is ours on the surfaces of every window with menus, and merges
    /// it with what is KDE's again.
    fn on_our_surfaces(&self, plan: &mut KdePlan, mut change: impl FnMut(&mut OurSurfaces) -> Result<(), Refused>) -> Result<(), Refused> {
        let collection = collection_of(&plan.actions, &plan.catalog_actions);
        let mut outcome = Err(Refused::NothingToChange);
        for window in plan.windows.to_mut() {
            let KdeWindowFrame::XmlGuiWindow(gui) = &mut window.frame else { continue };
            let standards = &self.rules.standards;
            let mut surfaces = OurSurfaces {
                menus: our_menus(gui),
                tool_bar: gui.tool_bars.first().map(|bar| our_tool_bar_entries(&bar.entries)).unwrap_or_default(),
                context_menu: window.parts.iter().find_map(|part| match &part.realised_as {
                    KdePartRealisation::TreeView(view) => Some(view.context_menu.clone()),
                    _ => None,
                }),
                as_merged: gui.clone(),
            };
            match change(&mut surfaces) {
                Ok(()) => outcome = Ok(()),
                Err(refused) => {
                    if outcome.is_err() {
                        outcome = Err(refused);
                    }
                    continue;
                }
            }

            for menu in &mut surfaces.menus {
                menu.entries = tidy(menu.entries.to_vec()).into();
            }
            surfaces.menus.retain(|menu| !menu.entries.is_empty());
            gui.menu_bar = standards.merged_menu_bar(&surfaces.menus, &collection).into();
            if let Some(bar) = gui.tool_bars.to_mut().first_mut() {
                let merged = merge(&standards.tool_bar, &surfaces.tool_bar, &collection, standards.placed.because());
                // What is KDE's keeps the priority it has.
                let kept = |entry: KdeToolBarEntry| match &entry.item {
                    KdeToolBarItem::Action { name, .. } if entry.placed_by == KdeRcFile::Standards => {
                        surfaces.kdes_tool_bar_action(name).cloned().unwrap_or(entry)
                    }
                    _ => entry,
                };
                bar.entries = merged.into_iter().map(kept).collect::<Vec<_>>().into();
            }
            if let Some(changed) = surfaces.context_menu {
                for part in window.parts.to_mut() {
                    if let KdePartRealisation::TreeView(view) = &mut part.realised_as {
                        view.context_menu = changed.clone().filter(|menu| !menu.entries.is_empty());
                    }
                }
            }
        }
        outcome
    }

    fn author(&self, plan: &mut KdePlan, subject: DeclaredRef, fragment: &KdeAuthoredFragment, because: Option<Because>) -> Result<(), Refused> {
        match (subject, fragment) {
            (DeclaredRef::Scene(id), KdeAuthoredFragment::Window(written)) => {
                if written.scene != id {
                    return Err(Refused::Impossible("the window written for it says that it shows another scene"));
                }
                let window = window_mut(plan, id)?;
                *window = KdeWindowPlan { because: because.unwrap_or(window.because), ..written.clone() };
                Ok(())
            }
            (DeclaredRef::Group(group), KdeAuthoredFragment::Menu(written)) => {
                let members = self.names_of(plan, group);
                self.on_our_surfaces(plan, |surfaces| {
                    for surface in surfaces.menus_of_the_bar() {
                        for name in &members {
                            surfaces.take_off(surface, name);
                        }
                    }
                    surfaces.menus.retain(|menu| menu.name != written.name);
                    surfaces.menus.push(KdeMenuPlan { because: because.unwrap_or(written.because), ..written.clone() });
                    Ok(())
                })
            }
            (DeclaredRef::Part(id), KdeAuthoredFragment::Part(written)) => {
                let part = part_mut(plan, id)?;
                part.realised_as = written.clone();
                set(&mut part.because, because);
                Ok(())
            }
            _ => Err(Refused::NothingToChange),
        }
        // Whether what was written names things that exist is for the conformance
        // check, which sees the whole plan.
    }
}

/// What our file places in one window, taken out of the merged result so that it
/// can be changed.
#[derive(Debug)]
struct OurSurfaces {
    menus: Vec<KdeMenuPlan>,
    tool_bar: Vec<KdeToolBarEntry>,
    /// `None` if there is no list; `Some(None)` if the list has no menu.
    context_menu: Option<Option<KdeMenuPlan>>,
    /// As it was before the change, to see what is KDE's.
    as_merged: KdeXmlGuiPlan,
}

impl OurSurfaces {
    fn menus_of_the_bar(&self) -> Vec<KdeSurface> {
        // A menu's name is borrowed by the surface, which an app writes as a constant.
        self.menus
            .iter()
            .filter_map(|menu| match &menu.name {
                std::borrow::Cow::Borrowed(name) => Some(KdeSurface::Menu(name)),
                std::borrow::Cow::Owned(_) => None,
            })
            .collect()
    }

    fn everywhere(&self) -> Vec<KdeSurface> {
        let mut surfaces = self.menus_of_the_bar();
        surfaces.extend([KdeSurface::MainToolBar, KdeSurface::ContextMenu]);
        surfaces
    }

    fn menu_mut(&mut self, surface: KdeSurface) -> Option<&mut KdeMenuPlan> {
        match surface {
            KdeSurface::Menu(name) => self.menus.iter_mut().find(|menu| menu.name == name),
            KdeSurface::ContextMenu => self.context_menu.as_mut()?.as_mut(),
            KdeSurface::MainToolBar => None,
        }
    }

    /// Whether KDE's file has put the action there.
    fn kde_has(&self, surface: KdeSurface, action: &KdeActionName) -> bool {
        match surface {
            KdeSurface::Menu(name) => self.as_merged.menu_bar.iter().filter(|menu| menu.name == name).any(|menu| {
                menu.entries.iter().any(|entry| entry.placed_by == KdeRcFile::Standards && is_menu_action(entry, action))
            }),
            KdeSurface::MainToolBar => self.kdes_tool_bar_action(action).is_some(),
            KdeSurface::ContextMenu => false,
        }
    }

    fn kdes_tool_bar_action(&self, action: &KdeActionName) -> Option<&KdeToolBarEntry> {
        let entries = &self.as_merged.tool_bars.first()?.entries;
        entries.iter().find(|entry| entry.placed_by == KdeRcFile::Standards && is_tool_bar_action(entry, action))
    }

    /// Why our file has the action on that surface, if it has.
    fn reason_there(&mut self, surface: KdeSurface, action: &KdeActionName) -> Option<Because> {
        if surface == KdeSurface::MainToolBar {
            return self.tool_bar.iter().find(|entry| is_tool_bar_action(entry, action)).map(|entry| entry.because);
        }
        self.menu_mut(surface)?.entries.iter().find(|entry| is_menu_action(entry, action)).map(|entry| entry.because)
    }

    /// Removes the action from that surface, and says why it was there.
    fn take_off(&mut self, surface: KdeSurface, action: &KdeActionName) -> Option<Because> {
        let reason = self.reason_there(surface, action)?;
        if surface == KdeSurface::MainToolBar {
            self.tool_bar.retain(|entry| !is_tool_bar_action(entry, action));
            self.tool_bar = tidy(std::mem::take(&mut self.tool_bar));
        } else if let Some(menu) = self.menu_mut(surface) {
            let left = menu.entries.iter().filter(|entry| !is_menu_action(entry, action)).cloned().collect();
            menu.entries = tidy(left).into();
        }
        Some(reason)
    }

    fn put(&mut self, surface: KdeSurface, action: KdeActionName, before: Option<&KdeActionName>, because: Because) -> Result<(), Refused> {
        if surface == KdeSurface::MainToolBar {
            let entry = our_tool_bar_action(action, KdeToolBarPriority::Normal, because);
            let index = match before {
                Some(other) => self.tool_bar.iter().position(|entry| is_tool_bar_action(entry, other)).ok_or(NOT_THERE)?,
                // The hamburger button stays at the far end.
                None => self.tool_bar.iter().position(|entry| entry.item == KdeToolBarItem::Spacer).unwrap_or(self.tool_bar.len()),
            };
            self.tool_bar.insert(index, entry);
            return Ok(());
        }

        let new_menu = |name: &'static str| KdeMenuPlan { name: name.into(), title: None, entries: Vec::new().into(), because };
        let menu = match surface {
            KdeSurface::Menu(name) => {
                let index = self.menus.iter().position(|menu| menu.name == name).unwrap_or_else(|| {
                    self.menus.push(new_menu(name));
                    self.menus.len() - 1
                });
                &mut self.menus[index]
            }
            KdeSurface::ContextMenu | KdeSurface::MainToolBar => match &mut self.context_menu {
                Some(menu) => menu.get_or_insert_with(|| new_menu("context_menu")),
                None => return Err(Refused::Impossible("its window has no list, and so no context menu")),
            },
        };
        let index = match before {
            Some(other) => menu.entries.iter().position(|entry| is_menu_action(entry, other)).ok_or(NOT_THERE)?,
            None => menu.entries.len(),
        };
        menu.entries.to_mut().insert(index, our_menu_entry(action, because));
        Ok(())
    }

    /// Takes a group's actions out of the menus they are in and gives them their own.
    fn gather_in_a_menu(&mut self, name: &'static str, title: &PlanLabel, members: &[KdeActionName], because: Option<Because>) -> Result<(), Refused> {
        let mut entries: Vec<KdeMenuEntry> = Vec::new();
        for action in members {
            let mut old = None;
            for surface in self.menus_of_the_bar() {
                old = self.take_off(surface, action).or(old);
            }
            entries.extend(old.map(|old| our_menu_entry(action.clone(), because.unwrap_or(old))));
        }
        let Some(first) = entries.first() else {
            return Err(Refused::Impossible("every action of this group is one that KXmlGui's own file puts in a menu, so there is nothing to put in its own"));
        };
        let because = first.because;
        self.menus.retain(|menu| menu.name != name && !menu.entries.is_empty());
        self.menus.push(KdeMenuPlan { name: name.into(), title: Some(title.clone()), entries: entries.into(), because });
        Ok(())
    }

    fn give_priority(&mut self, action: &KdeActionName, wanted: KdeToolBarPriority, new: Option<Because>) -> Result<(), Refused> {
        let kdes = self.as_merged.tool_bars.to_mut().first_mut().map(|bar| bar.entries.to_mut());
        let mut outcome = Err(Refused::NothingToChange);
        for entry in kdes.into_iter().flatten().chain(self.tool_bar.iter_mut()) {
            if let KdeToolBarItem::Action { name, priority } = &mut entry.item
                && name == action
            {
                *priority = wanted;
                set(&mut entry.because, new);
                outcome = Ok(());
            }
        }
        outcome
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

fn is_menu_action(entry: &KdeMenuEntry, action: &KdeActionName) -> bool {
    matches!(&entry.item, KdeMenuItem::Action(name) if name == action)
}

fn is_tool_bar_action(entry: &KdeToolBarEntry, action: &KdeActionName) -> bool {
    matches!(&entry.item, KdeToolBarItem::Action { name, .. } if name == action)
}

fn windows_with_menus(plan: &KdePlan) -> impl Iterator<Item = &KdeXmlGuiPlan> {
    plan.windows.iter().filter_map(|window| match &window.frame {
        KdeWindowFrame::XmlGuiWindow(gui) => Some(gui),
        KdeWindowFrame::Dialog { .. } => None,
    })
}

fn action_in(plan: &mut KdePlan, id: ActionId) -> Result<&mut KdeActionPlan, Refused> {
    plan.actions.to_mut().iter_mut().find(|action| action.action == id).ok_or(Refused::NothingToChange)
}

/// Takes the action out of what drops down from another on the toolbar, and says whether
/// it was there.
fn leave_drop_downs(plan: &mut KdePlan, action: &KdeActionName) -> bool {
    let mut was_there = false;
    for planned in plan.actions.to_mut() {
        let KdeActionMaker::Custom(custom) = &mut planned.made_by else { continue };
        let Some(menu) = &mut custom.tool_bar_menu else { continue };
        if menu.actions.contains(action) {
            was_there = true;
            menu.actions.to_mut().retain(|name| name != action);
        }
        if menu.actions.is_empty() {
            custom.tool_bar_menu = None;
        }
    }
    was_there
}

fn part_mut(plan: &mut KdePlan, id: PartId) -> Result<&mut KdePartPlan, Refused> {
    plan.windows.to_mut().iter_mut().flat_map(|window| window.parts.to_mut().iter_mut()).find(|part| part.part == id).ok_or(Refused::NothingToChange)
}

fn window_mut(plan: &mut KdePlan, id: SceneId) -> Result<&mut KdeWindowPlan, Refused> {
    plan.windows.to_mut().iter_mut().find(|window| window.scene == id).ok_or(Refused::NothingToChange)
}

fn relabel(plan: &mut KdePlan, subject: DeclaredRef, label: &PlanLabel, because: Option<Because>) -> Result<(), Refused> {
    match subject {
        DeclaredRef::Action(id) => {
            let action = action_in(plan, id)?;
            let KdeActionMaker::Custom(custom) = &mut action.made_by else { return Err(KDE_NAMES_IT) };
            custom.label = label.clone();
            set(&mut action.because, because);
        }
        DeclaredRef::Scene(id) => {
            let window = window_mut(plan, id)?;
            let KdeWindowFrame::Dialog { title } = &mut window.frame else {
                return Err(Refused::Impossible("a KDE main window is titled with its document's name: nothing else can be written there"));
            };
            *title = label.clone();
            set(&mut window.because, because);
        }
        DeclaredRef::Part(id) => {
            let part = part_mut(plan, id)?;
            match &mut part.realised_as {
                KdePartRealisation::WelcomePage(page) => page.heading = label.clone(),
                KdePartRealisation::Unreadable(widget) => widget.heading = label.clone(),
                KdePartRealisation::FilterBar { placeholder, .. } => *placeholder = label.clone(),
                KdePartRealisation::InfoPanel { title, .. } => *title = label.clone(),
                _ => return Err(Refused::NothingToChange),
            }
            set(&mut part.because, because);
        }
        DeclaredRef::Question(id) => {
            let question = plan.questions.to_mut().iter_mut().find(|question| question.question == id).ok_or(Refused::NothingToChange)?;
            question.message_box.title = label.clone();
            set(&mut question.because, because);
        }
        DeclaredRef::Operation(id) => {
            if !plan.jobs.iter().any(|job| job.operation == id) {
                return Err(Refused::NothingToChange);
            }
            return Err(Refused::Impossible("a job is called by what it does and, if it fails, by what it could not do (0059): give both words, with `RelabelJob`"));
        }
        // A parameter's row is found by its id alone, and two operations may each
        // have such a one; the plan does not say whose it is.
        DeclaredRef::Param { .. } => {
            return Err(Refused::Impossible("the KDE plan cannot tell this parameter from another of the same id: change its phrase"));
        }
        DeclaredRef::Group(_) => {
            return Err(Refused::Impossible("a group is called what its menu is: give it one with `TopLevelMenu`"));
        }
        DeclaredRef::Setting(_) => return Err(Refused::NothingToChange),
    }
    Ok(())
}
