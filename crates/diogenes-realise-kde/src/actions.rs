//! The plan's actions in a window's own `KActionCollection` (0004 D1.2, D5.1).

use std::cell::Cell;
use std::rc::Rc;

use diogenes_kde_toolkit::{KdeActionCategoryMethods, KdeActionCollectionMethods, KdeActionMenuMethods, KdeActionMethods, KdeMenuButtonOpens, KdeMenuMethods, KdeQtObjectGone, KdeQtParented, KdeSidePanelMethods, KdeStandardKeys, KdeUiThread, one_of_them_checked, qt};
use diogenes_plan::kde::{KdeActionEffect, KdeActionMaker, KdeActionName, KdeCatalogActionMaker, KdeCustomAction, KdeMenuButton, KdeMenuItem, KdeStandardAction, KdeStandardShortcut, KdeWithoutASelectionPlan};
use diogenes_store::{ChangeSet, DocumentId, StoreView};
use diogenes_ui_model::{ActionAvailability, ActionId, Observable};

use crate::column_commands::KdeColumnActions;
use crate::shell::KdeShell;
use crate::window::KdeWindowNumber;
use crate::wording::{report, report_not_written};

/// The actions of ours in one window, to be enabled and disabled: what the store says of each
/// and of the document shown there (0025 item 3).
#[derive(Debug)]
pub(crate) struct KdeWindowActions {
    conditional: Vec<KdeConditionalAction>,
    /// Which of them follow whether anything is selected.
    on_the_selection: Vec<KdeSelectionAction>,
    /// Of which document they were last read. The outer `None`: they are to be read again.
    read_of: Cell<Option<Option<DocumentId>>>,
}

/// An action that cannot always be used.
#[derive(Debug)]
struct KdeConditionalAction {
    action: KdeQtParented<qt::QAction>,
    id: ActionId,
    /// What it waits for beside a document; if that is all, `None`.
    follows: Option<Observable<bool>>,
}

/// An action on the selection that does another while nothing is selected
/// (`KdeWithoutASelectionPlan`).
#[derive(Debug)]
struct KdeSelectionAction {
    action: KdeQtParented<qt::QAction>,
    id: ActionId,
    without: &'static KdeWithoutASelectionPlan,
    /// Which of the two it does now, and is enabled for.
    does_now: Rc<Cell<ActionId>>,
}

impl KdeSelectionAction {
    fn apply(&self, ui: KdeUiThread, view: StoreView<'_>, shown: Option<DocumentId>) -> Result<(), KdeQtObjectGone> {
        let is_anything_selected = shown.is_some_and(|document| view.selection_summary(document, self.without.collection).rows > 0);
        let does = if is_anything_selected { self.id } else { self.without.does };
        self.does_now.set(does);
        self.action.set_enabled(ui, view.is_available(does, shown))
    }
}

/// The catalog's actions that can be used or not by what tabs and windows there are, with what
/// each does.
pub(crate) type KdeActionsOnTabs = Vec<(KdeActionEffect, KdeQtParented<qt::QAction>)>;

/// The catalog's actions that a window has to be joined with once it has menus.
#[derive(Debug, Default)]
pub(crate) struct KdeMenuBarActions {
    pub(crate) show_menu_bar: Option<KdeQtParented<qt::QAction>>,
    pub(crate) hamburger_menu: Option<KdeQtParented<qt::KHamburgerMenu>>,
}

impl KdeWindowActions {
    /// Makes every action that the plan has the realiser make, for a window that has no document
    /// yet. KDE makes the others in `setupGUI`.
    pub(crate) fn make(
        ui: KdeUiThread,
        shell: &KdeShell,
        collection: &KdeQtParented<qt::KActionCollection>,
        window: KdeWindowNumber,
        view: StoreView<'_>,
    ) -> Result<Self, KdeQtObjectGone> {
        let (mut conditional, mut menus, mut on_the_selection) = (Vec::new(), Vec::new(), Vec::new());
        for planned in &*shell.plan.actions {
            let action = match &planned.made_by {
                KdeActionMaker::HelpMenu => continue,
                KdeActionMaker::KStandardAction(standard) => match add_standard(ui, collection, *standard, &planned.name)? {
                    Some(action) => action,
                    None => continue,
                },
                KdeActionMaker::Custom(custom) => {
                    let action = match &custom.tool_bar_menu {
                        Some(tool_bar_menu) => {
                            let (action, menu) = collection.add_popup_action(ui, &planned.name.0)?;
                            menus.push((menu, tool_bar_menu));
                            action
                        }
                        None => collection.add_action(ui, &planned.name.0)?,
                    };
                    action.set_text(ui, &shell.wording.with_mnemonic(&custom.label))?;
                    if let Some(icon) = &custom.icon {
                        action.set_icon_name(ui, &icon.0)?;
                    }
                    let keys: Vec<&str> = custom.default_shortcuts.iter().map(|keys| &*keys.0).collect();
                    action.set_default_shortcuts(ui, &keys)?;
                    action
                }
            };

            if let Some(description) = &planned.description {
                let text = shell.wording.plain(description);
                action.set_tool_tip(ui, &text)?;
                action.set_whats_this(ui, &text)?;
            }

            // The store decides, and hands back what is the platform's to do (0017 item 4).
            let does_now = Rc::new(Cell::new(planned.action));
            if planned.effect != KdeActionEffect::FrameworkHandles {
                let (shell, does_now) = (shell.weak(), Rc::clone(&does_now));
                action.on_triggered(ui, move |ui| {
                    if let Some(shell) = shell.upgrade() {
                        shell.invoke(ui, does_now.get(), window);
                    }
                })?;
            }
            if let KdeActionMaker::Custom(KdeCustomAction { without_a_selection: Some(without), .. }) = &planned.made_by {
                let follows = KdeSelectionAction { action, id: planned.action, without, does_now };
                follows.apply(ui, view, None)?;
                on_the_selection.push(follows);
                continue;
            }
            let follows = match shell.availability(planned.action) {
                Some(ActionAvailability::Always) | None => continue,
                Some(ActionAvailability::InADocument) => None,
                Some(ActionAvailability::When(condition)) => Some(condition),
            };
            action.set_enabled(ui, view.is_available(planned.action, None))?;
            conditional.push(KdeConditionalAction { action, id: planned.action, follows });
        }
        // Once there are all, for what drops down from one may come after it.
        for (menu, planned) in menus {
            for name in &*planned.actions {
                match collection.action(ui, &name.0)? {
                    Some(action) => menu.add_action(ui, &action)?,
                    None => report(format_args!("`{}` is to drop down from a button, and the window has no such action", name.0)),
                }
            }
        }
        Ok(Self { conditional, on_the_selection, read_of: Cell::new(Some(None)) })
    }

    /// Something that no observable tells of may have changed what can be used.
    pub(crate) fn read_again(&self) {
        self.read_of.set(None);
    }

    /// `shown` is the document they would act on. If that is another than it was, all are read
    /// again, whatever has `changed` in the store; `None`: nothing has since the last turn.
    pub(crate) fn apply(
        &self,
        ui: KdeUiThread,
        view: StoreView<'_>,
        shown: Option<DocumentId>,
        changed: Option<&ChangeSet>,
    ) -> Result<(), KdeQtObjectGone> {
        let is_another = self.read_of.replace(Some(shown)) != Some(shown);
        for KdeConditionalAction { action, id, follows } in &self.conditional {
            if is_another || follows.zip(changed).is_some_and(|(condition, changed)| changed.contains(condition, shown)) {
                action.set_enabled(ui, view.is_available(*id, shown))?;
            }
        }
        // No observable says what is selected; it costs little to ask.
        self.on_the_selection.iter().try_for_each(|action| action.apply(ui, view, shown))
    }
}

/// Makes the actions nobody declared. `carry_out` does what the plan says one of them does
/// in this window: no store knows of them.
pub(crate) fn make_catalog_actions(
    ui: KdeUiThread,
    shell: &KdeShell,
    collection: &KdeQtParented<qt::KActionCollection>,
    panel: Option<&KdeQtParented<qt::QDockWidget>>,
    carry_out: impl Fn(KdeUiThread, KdeActionEffect) + Clone + 'static,
) -> Result<(KdeMenuBarActions, KdeActionsOnTabs, KdeColumnActions), KdeQtObjectGone> {
    let (mut for_the_menu_bar, mut on_tabs) = (KdeMenuBarActions::default(), KdeActionsOnTabs::new());
    let (mut on_columns, mut menus, mut categories) = (Vec::new(), Vec::new(), Vec::new());
    for planned in &*shell.plan.catalog_actions {
        let (made, standard) = match &planned.made_by {
            KdeCatalogActionMaker::KStandardAction(standard) => (add_standard(ui, collection, *standard, &planned.name)?, Some(*standard)),
            KdeCatalogActionMaker::Custom(custom) => {
                let action = match (planned.effect, panel) {
                    (KdeActionEffect::ToggleInfoPanel, None) => {
                        report(format_args!("`{}` is to show and hide a panel, and the window has none. This is a mistake in the resolver.", planned.name.0));
                        continue;
                    }
                    // It is KDE's own, and has a check mark while the panel is there.
                    (KdeActionEffect::ToggleInfoPanel, Some(panel)) => {
                        let action = panel.toggle_action(ui)?;
                        collection.add_action_of_another(ui, &planned.name.0, &action)?;
                        action
                    }
                    _ => collection.add_action(ui, &planned.name.0)?,
                };
                action.set_text(ui, &shell.wording.with_mnemonic(&custom.label))?;
                if let Some(icon) = &custom.icon {
                    action.set_icon_name(ui, &icon.0)?;
                }
                let keys: Vec<&str> = custom.default_shortcuts.iter().map(|keys| &*keys.0).collect();
                match custom.keys_of {
                    Some(KdeStandardShortcut::TabNext) => action.set_default_shortcuts_like(ui, KdeStandardKeys::NextTab, &keys)?,
                    Some(KdeStandardShortcut::TabPrev) => action.set_default_shortcuts_like(ui, KdeStandardKeys::PreviousTab, &keys)?,
                    None => action.set_default_shortcuts(ui, &keys)?,
                }
                (Some(action), None)
            }
            KdeCatalogActionMaker::ActionMenu { label, icon, items, button } => {
                let opens = match button {
                    KdeMenuButton::OpensOnAClick => KdeMenuButtonOpens::OnAClick,
                    KdeMenuButton::OpensIfHeld => KdeMenuButtonOpens::IfHeld,
                };
                let menu = collection.add_action_menu(ui, &planned.name.0, opens)?;
                let action: KdeQtParented<qt::QAction> = menu.upcast();
                action.set_text(ui, &shell.wording.with_mnemonic(label))?;
                if let Some(icon) = icon {
                    action.set_icon_name(ui, &icon.0)?;
                }
                menus.push((menu, items));
                continue;
            }
            KdeCatalogActionMaker::SetupGuiKeys
            | KdeCatalogActionMaker::SetupGuiToolBar
            | KdeCatalogActionMaker::SetupGuiStatusBar
            | KdeCatalogActionMaker::HelpMenu
            | KdeCatalogActionMaker::MainWindow => continue,
        };
        let Some(action) = made else { continue };
        if let Some(category) = &planned.category {
            // One heading for all that are planned under the same words.
            let at = match categories.iter().position(|(planned, _)| *planned == category) {
                Some(at) => at,
                None => {
                    categories.push((category, collection.add_category(ui, &shell.wording.plain(category))?));
                    categories.len() - 1
                }
            };
            categories[at].1.take_action(ui, &planned.name.0, &action)?;
        }
        match (planned.effect, standard) {
            (KdeActionEffect::FrameworkHandles, Some(KdeStandardAction::ShowMenubar)) => for_the_menu_bar.show_menu_bar = Some(action),
            (KdeActionEffect::FrameworkHandles, Some(KdeStandardAction::HamburgerMenu)) => for_the_menu_bar.hamburger_menu = action.downcast(ui)?,
            (KdeActionEffect::FrameworkHandles, _) => report_not_written(format_args!("what KDE means by `{}`", planned.name.0)),
            (KdeActionEffect::ToggleInfoPanel, _) => {}
            (effect, _) => {
                let carry_out = carry_out.clone();
                action.on_triggered(ui, move |ui| carry_out(ui, effect))?;
                if matches!(effect, KdeActionEffect::DetachTab | KdeActionEffect::MergeAllWindows | KdeActionEffect::ShowNextTab | KdeActionEffect::ShowPreviousTab) {
                    on_tabs.push((effect, action));
                } else if KdeColumnActions::are_for(effect) {
                    on_columns.push((effect, action));
                }
            }
        }
    }
    // Once there are all, as for what drops down from a button.
    for (menu, items) in menus {
        for item in &**items {
            match item {
                KdeMenuItem::Separator => menu.add_line_to_menu(ui)?,
                KdeMenuItem::Action(name) => match collection.action(ui, &name.0)? {
                    Some(action) => menu.add_to_menu(ui, &action)?,
                    None => report(format_args!("`{}` is to be in the menu of an action, and the window has no such action. This is a mistake in the resolver.", name.0)),
                },
                KdeMenuItem::Submenu(submenu) => report_not_written(format_args!("the menu `{}` in the menu of an action", submenu.name)),
            }
        }
    }
    be_checked_while_they_are_so(ui, collection, &on_columns)?;
    Ok((for_the_menu_bar, on_tabs, KdeColumnActions::of(on_columns)))
}

/// By which column a list is sorted, and in which direction, is one of several; whether a column is there is a matter of its own.
fn be_checked_while_they_are_so(ui: KdeUiThread, collection: &KdeQtParented<qt::KActionCollection>, on_columns: &KdeActionsOnTabs) -> Result<(), KdeQtObjectGone> {
    let (mut columns, mut directions) = (Vec::new(), Vec::new());
    for (effect, action) in on_columns {
        match effect {
            KdeActionEffect::SortBy(..) => columns.push(action.clone()),
            KdeActionEffect::SortDirection(..) => directions.push(action.clone()),
            KdeActionEffect::ShowColumn(..) => {}
            _ => continue,
        }
        action.set_checkable(ui, true)?;
    }
    one_of_them_checked(ui, collection, &columns)?;
    one_of_them_checked(ui, collection, &directions)
}

/// `None`, and a report, if KDE makes none or calls it something else than the plan does:
/// then `ui_standards.rc` would not place it.
fn add_standard(
    ui: KdeUiThread,
    collection: &KdeQtParented<qt::KActionCollection>,
    standard: KdeStandardAction,
    planned: &KdeActionName,
) -> Result<Option<KdeQtParented<qt::QAction>>, KdeQtObjectGone> {
    let Some(action) = collection.add_standard_action(ui, id_of(standard))? else {
        report(format_args!("KDE makes no standard action for {standard:?}, which the plan calls `{}`", planned.0));
        return Ok(None);
    };
    let name = action.name(ui)?;
    if name != planned.0 {
        report(format_args!("KDE calls its {standard:?} `{name}`, and the plan `{}`; it may be missing from the menus", planned.0));
    }
    Ok(Some(action))
}

/// Whether the command does something in the store as well is for the caller to know; this
/// is only what KDE calls it.
const fn id_of(standard: KdeStandardAction) -> qt::KStandardAction__StandardAction {
    match standard {
        KdeStandardAction::New => qt::KSTANDARDACTION_STANDARDACTION_NEW,
        KdeStandardAction::Open => qt::KSTANDARDACTION_STANDARDACTION_OPEN,
        KdeStandardAction::OpenRecent => qt::KSTANDARDACTION_STANDARDACTION_OPENRECENT,
        KdeStandardAction::Close => qt::KSTANDARDACTION_STANDARDACTION_CLOSE,
        KdeStandardAction::Quit => qt::KSTANDARDACTION_STANDARDACTION_QUIT,
        KdeStandardAction::Cut => qt::KSTANDARDACTION_STANDARDACTION_CUT,
        KdeStandardAction::Copy => qt::KSTANDARDACTION_STANDARDACTION_COPY,
        KdeStandardAction::Paste => qt::KSTANDARDACTION_STANDARDACTION_PASTE,
        KdeStandardAction::SelectAll => qt::KSTANDARDACTION_STANDARDACTION_SELECTALL,
        KdeStandardAction::Find => qt::KSTANDARDACTION_STANDARDACTION_FIND,
        KdeStandardAction::ShowMenubar => qt::KSTANDARDACTION_STANDARDACTION_SHOWMENUBAR,
        KdeStandardAction::Preferences => qt::KSTANDARDACTION_STANDARDACTION_PREFERENCES,
        KdeStandardAction::HelpContents => qt::KSTANDARDACTION_STANDARDACTION_HELPCONTENTS,
        KdeStandardAction::DeleteFile => qt::KSTANDARDACTION_STANDARDACTION_DELETEFILE,
        KdeStandardAction::RenameFile => qt::KSTANDARDACTION_STANDARDACTION_RENAMEFILE,
        KdeStandardAction::MoveToTrash => qt::KSTANDARDACTION_STANDARDACTION_MOVETOTRASH,
        KdeStandardAction::HamburgerMenu => qt::KSTANDARDACTION_STANDARDACTION_HAMBURGERMENU,
    }
}

impl KdeShell {
    /// `None`: the definition does not declare it.
    fn availability(&self, action: ActionId) -> Option<ActionAvailability> {
        self.definition.actions.iter().find(|declared| declared.id == action).map(|declared| declared.enabled)
    }
}
