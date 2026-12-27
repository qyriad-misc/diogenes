//! The plan's actions as `GAction`s (0010 D2). GTK exports them on the session bus by
//! itself, which is why there are neither more nor fewer than the plan has.

use std::cell::Cell;

use diogenes_plan::gnome::{GnomeActionEffect, GnomeActionGroup, GnomeActionName, GnomeActionPlan, GnomeCatalogAction, GnomeCatalogActionPlan, GnomeCommand, GnomePlan};
use diogenes_plan::PlanLabel;
use diogenes_store::{ActionContext, DocumentId, Intent, RequestAttendance, SettingValue, StoreTurn, StoreView};
use diogenes_ui_model::{ActionAvailability, ActionDeclaration, ActionEffect, ActionId, AppDefinition, Observable, Setting};
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::shell::GnomeShell;
use crate::wording::warn_not_written;

/// The declared actions of one group, exported in one place: the application, or a window.
///
/// Its only task is their sensitivity and their ticks, which are what the store says of each and of the
/// document shown there (0025 item 3), through `set_enabled` and `set_state` and nothing else; what shows an
/// action follows the action (0010 D2.1).
#[derive(Debug)]
pub(crate) struct GnomeExportedActions {
    conditional: Vec<GnomeConditionalAction>,
    /// Of which document they were last read.
    read_of: Cell<Option<DocumentId>>,
}

/// An action that cannot always be used, or that has a tick.
#[derive(Debug)]
struct GnomeConditionalAction {
    action: gio::SimpleAction,
    id: ActionId,
    /// What it waits for beside a document; if that is all, `None`.
    follows: Option<Observable<bool>>,
    tick: Option<GnomeActionTick>,
}

/// What an action flips, and so shows.
#[derive(Debug, Clone, Copy)]
enum GnomeActionTick {
    Observable(Observable<bool>),
    /// The action also waits for the setting to be changeable.
    Setting(Setting<bool>),
}

impl GnomeActionTick {
    fn of(declared: &ActionDeclaration) -> Option<Self> {
        match declared.effect {
            ActionEffect::Toggles(observable) => Some(Self::Observable(observable)),
            ActionEffect::TogglesSetting(setting) => Some(Self::Setting(setting)),
            ActionEffect::Performs { .. } | ActionEffect::Presents(_) | ActionEffect::RoleDefined => None,
        }
    }

    fn is_on(self, view: StoreView<'_>, shown: Option<DocumentId>) -> bool {
        match self {
            Self::Observable(observable) => view.get(observable, shown),
            Self::Setting(setting) => matches!(view.setting_state(setting.id()).map(|state| state.in_force()), Some(SettingValue::Flag(true))),
        }
    }

    fn is_another_after(self, turn: &StoreTurn, shown: Option<DocumentId>) -> bool {
        match self {
            Self::Observable(observable) => turn.changed.contains(observable, shown),
            Self::Setting(setting) => turn.settings_changed.contains(&setting.id()),
        }
    }
}

impl GnomeExportedActions {
    /// Exports in `map` what the plan puts in `group`. `document` says, at the time of the
    /// gesture, which document it is about.
    pub(crate) fn export(
        map: &impl IsA<gio::ActionMap>,
        group: GnomeActionGroup,
        shell: &GnomeShell,
        document: impl Fn(&GnomeShell) -> Option<DocumentId> + Clone + 'static,
        view: StoreView<'_>,
    ) -> Self {
        // Nothing is shown yet: a window is made empty, and the application has none.
        let shown = None;
        let mut conditional = Vec::new();
        for planned in shell.plan.actions.iter().filter(|planned| planned.name.group == group) {
            let declared = declared(shell.definition, planned.name.id);
            let tick = declared.and_then(GnomeActionTick::of);
            let action = match tick {
                Some(tick) => gio::SimpleAction::new_stateful(planned.name.id.0, None, &tick.is_on(view, shown).to_variant()),
                None => gio::SimpleAction::new(planned.name.id.0, None),
            };
            let (shell_then, document, id) = (shell.weak(), document.clone(), planned.name.id);
            // The gesture only dispatches. What the toolkit has to do besides comes back in
            // the turn, once the store has agreed (0017 item 4).
            action.connect_activate(move |_, _| {
                if let Some(shell) = shell_then.upgrade() {
                    let context = ActionContext { document: document(&shell), locations: Vec::new() };
                    shell.store.dispatch(Intent::ActionInvoked { action: id, context });
                }
            });
            map.add_action(&action);
            let follows = match declared.map(|declared| declared.enabled) {
                Some(ActionAvailability::Always) | None if tick.is_none() => continue,
                Some(ActionAvailability::Always | ActionAvailability::InADocument) | None => None,
                Some(ActionAvailability::When(condition)) => Some(condition),
            };
            action.set_enabled(view.is_available(id, shown));
            conditional.push(GnomeConditionalAction { action, id, follows, tick });
        }
        Self { conditional, read_of: Cell::new(shown) }
    }

    /// `shown` is the document they would act on. If that is another than it was, all are read
    /// again, whatever has changed in the store.
    pub(crate) fn apply(&self, view: StoreView<'_>, shown: Option<DocumentId>, turn: &StoreTurn) {
        let is_another = self.read_of.replace(shown) != shown;
        for GnomeConditionalAction { action, id, follows, tick } in &self.conditional {
            let ticks = tick.filter(|tick| is_another || tick.is_another_after(turn, shown));
            if is_another || ticks.is_some() || follows.is_some_and(|condition| turn.changed.contains(condition, shown)) {
                action.set_enabled(view.is_available(*id, shown));
            }
            if let Some(tick) = ticks {
                action.set_state(&tick.is_on(view, shown).to_variant());
            }
        }
    }
}

fn declared(definition: &'static AppDefinition, action: ActionId) -> Option<&'static ActionDeclaration> {
    let declared = definition.actions.iter().find(|declared| declared.id == action);
    if declared.is_none() {
        glib::g_critical!("diogenes", "the plan has an action `{}` that the definition does not declare. Regenerate the plan.", action.0);
    }
    declared
}

/// Exports the catalog's actions of `group` in `map`. They are the toolkit's own business from
/// beginning to end, so the store is not asked; `carry_out` does them. Answers with each, for whoever knows when one cannot be used.
pub(crate) fn export_catalog_actions(
    map: &impl IsA<gio::ActionMap>,
    group: GnomeActionGroup,
    shell: &GnomeShell,
    carry_out: impl Fn(&GnomeShell, GnomeCatalogAction) + Clone + 'static,
) -> Vec<(GnomeCatalogAction, gio::SimpleAction)> {
    let mut exported = Vec::new();
    let in_group: Vec<&GnomeCatalogActionPlan> = shell.plan.catalog_actions.iter().filter(|planned| planned.group == group).collect();
    // Several commands may be one action, each with a target of its own.
    for (index, planned) in in_group.iter().enumerate().filter(|(index, planned)| !in_group[..*index].iter().any(|other| other.name == planned.name)) {
        let commands: Vec<GnomeCatalogAction> = in_group[index..].iter().filter(|other| other.name == planned.name).map(|other| other.action).collect();
        let action = match planned.action {
            // It has a tick. Whose pane it is keeps it.
            GnomeCatalogAction::ToggleUtilityPane => gio::SimpleAction::new_stateful(&planned.name, None, &false.to_variant()),
            // Its state is the target of the item that is marked. Whose list it is keeps it (`GnomeColumnCommands`).
            _ if planned.action.target().is_some() => gio::SimpleAction::new_stateful(&planned.name, Some(glib::VariantTy::STRING), &"".to_variant()),
            _ => gio::SimpleAction::new(&planned.name, None),
        };
        let (shell, carry_out, meant) = (shell.weak(), carry_out.clone(), commands.clone());
        action.connect_activate(move |_, target| {
            // The bus may give one that no item has, and then nothing is meant.
            let target = target.and_then(glib::Variant::str);
            if let Some(shell) = shell.upgrade()
                && let Some(command) = meant.iter().find(|command| command.target() == target)
            {
                carry_out(&shell, *command);
            }
        });
        map.add_action(&action);
        exported.extend(commands.into_iter().map(|command| (command, action.clone())));
    }
    exported
}

/// Every key of the plan, those of the windows' actions too: GTK resolves them in whichever
/// window has the focus.
pub(crate) fn set_accelerators(app: &impl IsA<gtk::Application>, plan: &GnomePlan) {
    let declared = plan.actions.iter().map(|planned| (planned.name.detailed(), &planned.accelerators));
    let catalog = plan.catalog_actions.iter().map(|planned| (planned.detailed_name(), &planned.accelerators));
    for (name, accelerators) in declared.chain(catalog) {
        let keys: Vec<&str> = accelerators.iter().map(|accelerator| &*accelerator.0).collect();
        app.set_accels_for_action(&name, &keys);
    }
}

/// A command as a menu or a list of shortcuts names it: its detailed name and its words.
///
/// `None`, and a critical, if the plan names a command that it does not have.
pub(crate) fn resolve_command(plan: &GnomePlan, command: GnomeCommand) -> Option<(String, &PlanLabel)> {
    let found = match command {
        GnomeCommand::Action(name) => planned_action(plan, name).map(|planned| (name.detailed(), &planned.label)),
        GnomeCommand::Catalog(action) => planned_catalog_action(plan, action).map(|planned| (planned.detailed_name(), &planned.label)),
    };
    if found.is_none() {
        glib::g_critical!("diogenes", "the plan names {command:?} and does not say what it is; it is left out. This is a mistake in the resolver.");
    }
    found
}

pub(crate) fn planned_action(plan: &GnomePlan, name: GnomeActionName) -> Option<&GnomeActionPlan> {
    plan.actions.iter().find(|planned| planned.name == name)
}

fn planned_catalog_action(plan: &GnomePlan, action: GnomeCatalogAction) -> Option<&GnomeCatalogActionPlan> {
    plan.catalog_actions.iter().find(|planned| planned.action == action)
}

/// Does what the plan's node for `action` says, now that the store has agreed (0017 item 4).
pub(crate) fn carry_out(shell: &GnomeShell, action: ActionId, document: Option<DocumentId>) {
    let Some(planned) = shell.plan.actions.iter().find(|planned| planned.name.id == action) else {
        glib::g_critical!("diogenes", "the store agreed to the action `{}`, which the plan does not have; nothing is done. Regenerate the plan.", action.0);
        return;
    };
    match planned.effect {
        GnomeActionEffect::StoreOnly => {}
        GnomeActionEffect::PresentAboutDialog => crate::dialogs::present_about(shell.definition, shell.window_for(document).as_ref()),
        GnomeActionEffect::CloseWindow => {
            if let Some(window) = shell.window_for(document) {
                shell.close_by_command(&window);
            }
        }
        GnomeActionEffect::CloseEveryWindow => shell.close_every_window(),
        GnomeActionEffect::QuitApplication => shell.store.dispatch(Intent::QuitRequested { attendance: RequestAttendance::Attended }),
        GnomeActionEffect::RevealSearch(_) => {
            if let Some(window) = document.and_then(|document| shell.scene_window_of(document)) {
                window.search();
            }
        }
        GnomeActionEffect::PresentPreferencesDialog => shell.settings.present(shell, shell.window_for(document)),
        GnomeActionEffect::PresentWindow(scene) => {
            if let (Some(plan), Some(document)) = (shell.planned_window(scene), document) {
                shell.facts.present(shell, plan, document);
            }
        }
        GnomeActionEffect::OfferRecentDocuments
        | GnomeActionEffect::SelectAll(_) => warn_not_written(format_args!("{:?} of the action `{}`", planned.effect, action.0)),
    }
}
