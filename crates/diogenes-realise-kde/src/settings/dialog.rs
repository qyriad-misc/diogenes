//! The settings as a form, a `KConfigDialog`: a `KdeSettingsPlan` (0045 section 5).
//!
//! What is typed into it holds once somebody says "Apply" or "OK", and is then one intent. The store decides what comes of it, as
//! of every other gesture. What the form was filled with, and so what in it is somebody's edit, is `SettingsForm`'s to know.

use std::cell::RefCell;

use diogenes_kde_toolkit::{
    KdeButtonMethods, KdeColumnMethods, KdeConfigDialogFace, KdeConfigDialogMethods, KdeConfigSkeletonMethods, KdeFormControlMethods, KdeFormMethods, KdeFormValue, KdeLabelMethods, KdeMessagePosition,
    KdeMessageWidgetMethods, KdeQtObjectGone, KdeQtOwned, KdeQtParented, KdeRowFill, KdeUiThread, KdeWidgetMethods, lay_out_as_column, lay_out_as_form, new_check_box, new_config_dialog, new_label,
    new_message_widget, new_radio_buttons, new_widget, qt,
};
use diogenes_plan::kde::{KdePageDialogFace, KdeSettingControl, KdeSettingRowPlan, KdeSettingsPagePlan, KdeSettingsPlan, KdeSettingsTaken};
use diogenes_store::{Intent, SettingChangeable, SettingChanger, SettingFormRow, SettingValue, SettingsForm, StoreView};
use diogenes_ui_model::{ChoiceId, SettingId};

use crate::failure::kind_of;
use crate::shell::KdeShell;
use crate::window::KdeSceneWindow;
use crate::wording::{KdeWording, report, report_not_written};

/// By which `KConfigDialog` knows its own.
const NAME: &str = "settings";
/// Between groups that no line parts, as in Dolphin's pages (`Dolphin::VERTICAL_SPACER_HEIGHT`,
/// <https://invent.kde.org/system/dolphin/-/blob/v26.12.0/src/global.h#L55>), of which the plan's says that it is one.
const ROOM_BETWEEN_GROUPS: i32 = 12;

/// The app's one dialog, while it is open. It is over the window that it was asked for in, and goes with that.
#[derive(Debug)]
pub(crate) struct KdeSettingsDialog {
    pub(crate) dialog: KdeQtParented<qt::KConfigDialog>,
    rows: Vec<KdeSettingRow>,
    /// One on each page.
    no_storage: Vec<KdeQtParented<qt::KMessageWidget>>,
    /// What it was last filled with.
    form: RefCell<SettingsForm>,
}

#[derive(Debug)]
struct KdeSettingRow {
    setting: SettingId,
    control: KdeSettingWidget,
    /// What stands in front of it.
    label: Option<KdeQtParented<qt::QLabel>>,
    /// The line under it, which says what it changes, or who has decided it.
    note: KdeQtParented<qt::QLabel>,
    explanation: Option<String>,
    locked: String,
}

/// A control, and what the dialog compares it with.
#[derive(Debug)]
enum KdeSettingWidget {
    CheckBox { widget: KdeQtParented<qt::QCheckBox>, item: KdeFormValue<bool> },
    RadioButtons { group: KdeQtParented<qt::QGroupBox>, buttons: Vec<KdeQtParented<qt::QRadioButton>>, choices: Vec<ChoiceId>, item: KdeFormValue<i32> },
}

impl KdeSettingWidget {
    /// What "Apply" has last taken from it, or it was filled with. `None`: none of what is offered.
    fn applied(&self) -> Option<SettingValue> {
        match self {
            Self::CheckBox { item, .. } => Some(SettingValue::Flag(item.get())),
            Self::RadioButtons { choices, item, .. } => usize::try_from(item.get()).ok().and_then(|at| choices.get(at)).map(|choice| SettingValue::Choice(*choice)),
        }
    }

    /// Somebody has changed it since.
    fn is_edited(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        match self {
            Self::CheckBox { widget, item } => Ok(widget.is_on(ui)? != item.get()),
            Self::RadioButtons { buttons, item, .. } => {
                let mut on = None;
                for (at, button) in buttons.iter().enumerate() {
                    if button.is_on(ui)? {
                        on = Some(at);
                    }
                }
                Ok(on != usize::try_from(item.get()).ok().filter(|at| *at < buttons.len()))
            }
        }
    }

    /// The dialog is told by the control that there is nothing to apply.
    fn fill(&self, ui: KdeUiThread, value: &SettingValue) -> Result<(), KdeQtObjectGone> {
        match (self, value) {
            (Self::CheckBox { widget, item }, SettingValue::Flag(flag)) => {
                item.set(*flag);
                widget.set_on(ui, *flag)
            }
            (Self::RadioButtons { buttons, choices, item, .. }, SettingValue::Choice(choice)) => {
                item.set(position(choices, *choice));
                match usize::try_from(item.get()).ok().and_then(|at| buttons.get(at)) {
                    Some(button) => button.set_on(ui, true),
                    None => Ok(()),
                }
            }
            // The plan gives a setting a control for its type (its conformance, C10).
            _ => Ok(()),
        }
    }

    fn set_usable(&self, ui: KdeUiThread, usable: bool) -> Result<(), KdeQtObjectGone> {
        match self {
            Self::CheckBox { widget, .. } => widget.set_usable(ui, usable),
            Self::RadioButtons { group, .. } => group.set_usable(ui, usable),
        }
    }
}

/// -1: it is none of them.
fn position(choices: &[ChoiceId], choice: ChoiceId) -> i32 {
    choices.iter().position(|other| *other == choice).and_then(|at| i32::try_from(at).ok()).unwrap_or(-1)
}

impl KdeSettingsDialog {
    fn new(ui: KdeUiThread, wording: KdeWording, plan: &'static KdeSettingsPlan, window: &KdeSceneWindow, view: StoreView<'_>) -> Result<Self, KdeQtObjectGone> {
        // The one way that there is. A second does not compile until this knows it.
        let KdeSettingsTaken::OnApply = plan.taken;
        let form = SettingsForm::filled_from(view);
        let face = match plan.face {
            KdePageDialogFace::Auto => KdeConfigDialogFace::Auto,
            KdePageDialogFace::List => KdeConfigDialogFace::List,
        };
        let (dialog, skeleton) = new_config_dialog(ui, &window.widget, NAME, face, plan.has_help)?;
        dialog.set_least_width(ui, i32::try_from(plan.least_width).unwrap_or(i32::MAX))?;
        let (mut rows, mut no_storage) = (Vec::new(), Vec::new());
        for page in &*plan.pages {
            let widget = new_widget(ui);
            let column = lay_out_as_column(ui, &widget)?;
            let message = column.add_row(ui, new_message_widget(ui, KdeMessagePosition::Inline), 0, KdeRowFill::FullWidth)?;
            message.set_message(ui, kind_of(plan.no_storage_type), None, &wording.message(&plan.no_storage))?;
            // Now, for the dialog is as high as what it finds on a page that is added.
            message.set_visible(ui, nothing_can_be_stored(view))?;
            no_storage.push(message);
            let area = column.add_row(ui, new_widget(ui), 0, KdeRowFill::FullWidth)?;
            column.add_empty(ui, 1)?;
            rows.extend(fill_page(ui, wording, plan, page, &area, &skeleton, &form)?);
            // Once everything is in it, for the dialog looks for the controls now.
            dialog.add_settings_page(ui, widget, &wording.plain(&page.title), &page.icon.0, &wording.plain(&page.title))?;
        }
        let made = Self { dialog, rows, no_storage, form: RefCell::new(form) };
        made.fill(ui, view)?;
        made.dialog.share_out_access_keys(ui)?;
        Ok(made)
    }

    /// Every row says what is in force, and there is nothing to apply.
    fn fill(&self, ui: KdeUiThread, view: StoreView<'_>) -> Result<(), KdeQtObjectGone> {
        let form = SettingsForm::filled_from(view);
        for row in &self.rows {
            if let Some(SettingFormRow { value, .. }) = form.rows().iter().find(|filled| filled.setting == row.setting) {
                row.control.fill(ui, value)?;
            }
        }
        *self.form.borrow_mut() = form;
        self.show_who_decides(ui, view)
    }

    /// Which can be changed, and by whom if not by the person.
    fn show_who_decides(&self, ui: KdeUiThread, view: StoreView<'_>) -> Result<(), KdeQtObjectGone> {
        for row in &self.rows {
            let Some(state) = view.setting_state(row.setting) else { continue };
            let usable = state.can_be_changed();
            row.control.set_usable(ui, usable)?;
            if let Some(label) = &row.label {
                label.set_usable(ui, usable)?;
            }
            let says = if state.seen().changeable == SettingChangeable::LockedByAdministrator { Some(&row.locked) } else { row.explanation.as_ref() };
            if let Some(says) = says {
                row.note.set_label_text(ui, says)?;
            }
            row.note.set_visible(ui, says.is_some())?;
        }
        self.no_storage.iter().try_for_each(|message| message.set_visible(ui, nothing_can_be_stored(view)))
    }

    fn has_open_edits(&self, ui: KdeUiThread) -> Result<bool, KdeQtObjectGone> {
        for row in &self.rows {
            if row.control.is_edited(ui)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The check boxes and radio buttons that are on, by the words of their setting's id. For whoever drives the app from its own process.
    pub(crate) fn controls(&self) -> Vec<(SettingId, KdeSettingControls)> {
        let controls = self.rows.iter().map(|row| {
            let control = match &row.control {
                KdeSettingWidget::CheckBox { widget, .. } => KdeSettingControls::CheckBox(widget.clone()),
                KdeSettingWidget::RadioButtons { buttons, .. } => KdeSettingControls::RadioButtons(buttons.clone()),
            };
            (row.setting, control)
        });
        controls.collect()
    }
}

fn nothing_can_be_stored(view: StoreView<'_>) -> bool {
    view.setting_states().any(|state| matches!(state.seen().changeable, SettingChangeable::NoStorage { .. }))
}

/// What a setting is set with.
#[derive(Debug, Clone)]
pub enum KdeSettingControls {
    /// It is on, or not.
    CheckBox(KdeQtParented<qt::QCheckBox>),
    /// One for each choice, in the plan's order.
    RadioButtons(Vec<KdeQtParented<qt::QRadioButton>>),
}

fn fill_page(
    ui: KdeUiThread,
    wording: KdeWording,
    plan: &'static KdeSettingsPlan,
    page: &'static KdeSettingsPagePlan,
    area: &KdeQtParented<qt::QWidget>,
    skeleton: &KdeQtParented<qt::KCoreConfigSkeleton>,
    filled: &SettingsForm,
) -> Result<Vec<KdeSettingRow>, KdeQtObjectGone> {
    let form = lay_out_as_form(ui, area)?;
    let mut rows = Vec::new();
    for (nth, group) in page.groups.iter().enumerate() {
        if nth > 0 {
            form.add_across(ui, new_spacer(ui, ROOM_BETWEEN_GROUPS))?;
        }
        let mut title = group.title.as_ref().map(|title| new_label(ui, &format!("{}:", wording.plain(title))));
        if !matches!(group.rows.first(), Some(KdeSettingRowPlan { control: KdeSettingControl::CheckBox, .. }))
            && let Some(title) = title.take()
        {
            form.add_across(ui, title)?;
        }
        for row in &*group.rows {
            let Some(SettingFormRow { value, default, .. }) = filled.rows().iter().find(|filled| filled.setting == row.setting) else {
                report(format_args!("the plan has a control for the setting `{}`, which does not exist here. Regenerate the plan.", row.setting.0));
                continue;
            };
            let id = row.setting.0;
            let (label, control) = match (&row.control, value, default) {
                (KdeSettingControl::CheckBox, SettingValue::Flag(value), SettingValue::Flag(default)) => {
                    let item = skeleton.add_flag(ui, id, *value, *default)?;
                    let widget = new_check_box(ui, &wording.with_mnemonic(&row.label));
                    widget.be_the_control_of(ui, id)?;
                    let (label, widget) = form.add_field(ui, title.take(), widget)?;
                    (label, KdeSettingWidget::CheckBox { widget, item })
                }
                (KdeSettingControl::RadioButtons { choices }, SettingValue::Choice(value), SettingValue::Choice(default)) => {
                    let ids: Vec<ChoiceId> = choices.iter().map(|choice| choice.choice).collect();
                    let item = skeleton.add_position(ui, id, position(&ids, *value), position(&ids, *default))?;
                    let (group, buttons) = new_radio_buttons(ui, &choices.iter().map(|choice| wording.with_mnemonic(&choice.label)).collect::<Vec<_>>())?;
                    group.be_the_control_of(ui, id)?;
                    group.set_accessible_name(ui, &wording.plain(&row.label))?;
                    let label = new_label(ui, &format!("{}:", wording.plain(&row.label)));
                    let (label, group) = form.add_field(ui, Some(label), group)?;
                    (label, KdeSettingWidget::RadioButtons { group, buttons, choices: ids, item })
                }
                (control, ..) => {
                    report_not_written(format_args!("the setting `{id}` as {control:?}"));
                    continue;
                }
            };
            // It says it now, for the dialog takes its size from what is on the page as it gets it. In one line, as KDE's own have it: one that
            // breaks has no width of its own in a form, and would be a column of single words.
            let explanation = row.explanation.as_ref().map(|says| wording.message(says));
            let (_, note) = form.add_field(ui, None, new_label(ui, explanation.as_deref().unwrap_or_default()))?;
            note.set_visible(ui, explanation.is_some())?;
            rows.push(KdeSettingRow { setting: row.setting, control, label, note, explanation, locked: wording.message(&plan.locked) });
        }
    }
    Ok(rows)
}

fn new_spacer(ui: KdeUiThread, height: i32) -> KdeQtOwned<qt::QWidget> {
    let spacer = new_widget(ui);
    let _ = spacer.set_fixed_height(ui, height); // It is ours, and so there.
    spacer
}

impl KdeShell {
    /// The dialog for the settings: over this window, or in front if it is open already.
    pub(crate) fn show_settings(&self, ui: KdeUiThread, window: &KdeSceneWindow) {
        let Some(plan) = &self.plan.settings else {
            return report("an action is to show the settings, and the plan has no dialog for them. This is a mistake in the resolver.");
        };
        if self.settings_dialog().is_some_and(|open| open.dialog.bring_to_front(ui).is_ok()) {
            return;
        }
        // What comes of it is a turn's, which fills the dialog again.
        self.store.read_settings_again();
        let made = self.store.with(|store| KdeSettingsDialog::new(ui, self.wording, plan, window, store.view())).and_then(|made| {
            let made = std::rc::Rc::new(made);
            *self.settings.borrow_mut() = Some(std::rc::Rc::clone(&made));
            let shell = self.weak();
            made.dialog.on_settings_applied(ui, move |ui| {
                if let Some(shell) = shell.upgrade() {
                    shell.settings_applied(ui);
                }
            })?;
            made.dialog.show(ui)
        });
        if let Err(gone) = made {
            report(format_args!("the settings could not be shown: {gone}"));
        }
    }

    /// While it is open.
    pub(crate) fn settings_dialog(&self) -> Option<std::rc::Rc<KdeSettingsDialog>> {
        let ui = KdeUiThread::current()?;
        let kept = self.settings.borrow().clone();
        // Gone, or closing: `KConfigDialog` is hidden first and deleted later.
        kept.filter(|kept| kept.dialog.is_wanted_visible(ui) == Ok(true))
    }

    /// All that was changed in the form is one request (0045 section 5, rule 3).
    fn settings_applied(&self, ui: KdeUiThread) {
        let Some(open) = self.settings.borrow().clone() else { return };
        // A control that an administrator has taken over meanwhile says nothing that is the person's, and would have all of it refused.
        let is_theirs = |setting: &SettingId| self.store.with(|store| store.view().setting_state(*setting).is_some_and(|state| state.can_be_changed()));
        let shown = open.rows.iter().filter(|row| is_theirs(&row.setting)).filter_map(|row| Some((row.setting, row.control.applied()?)));
        let changes = open.form.borrow().changes(shown.collect::<Vec<_>>());
        if !changes.is_empty() {
            self.store.dispatch(Intent::SettingsChangeRequested { changes, by: SettingChanger::SettingsPage });
        }
        // In force by now, or refused, and then as it was.
        let _ = self.store.with(|store| open.fill(ui, store.view())); // Gone: with "OK".
    }

    /// Something else has changed a setting, or what became of a change is known. Edits that nobody has applied stay (rule 4).
    pub(crate) fn settings_changed(&self, ui: KdeUiThread, view: StoreView<'_>) {
        let Some(open) = self.settings_dialog() else { return };
        let shown = open.has_open_edits(ui).and_then(|has_edits| if has_edits { open.show_who_decides(ui, view) } else { open.fill(ui, view) });
        let _ = shown; // Gone: closed just now.
    }
}
