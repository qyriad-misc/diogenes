//! The dialog in which settings are changed: `GnomeSettingsPlan`, an `AdwPreferencesDialog` (0045 section 5).
//!
//! There is one for the application, as in Files: asked for in another window, it goes there.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use diogenes_plan::gnome::{GnomeSettingControl, GnomeSettingRowPlan, GnomeSettingsPagePlan, GnomeSettingsPlan, GnomeSettingsTaken};
use diogenes_plan::{PlanArgument, PlanMessage};
use diogenes_store::{Intent, SettingChange, SettingChangeable, SettingChanger, SettingTarget, SettingValue, StoreHandle, StoreView};
use diogenes_ui_model::{AppDefinition, ChoiceId, SettingId, SettingType};
use gtk::{gdk, gio, glib};

use crate::shell::GnomeShell;
use crate::wording::{GnomeWording, fill, warn_not_written};

/// The dialog, while it is open.
///
/// As in the shell, no cell is borrowed while GTK is called.
#[derive(Debug, Default)]
pub(crate) struct GnomeSettingsSurface {
    open: Rc<RefCell<Option<Rc<GnomeSettingsDialog>>>>,
}

#[derive(Debug)]
struct GnomeSettingsDialog {
    plan: &'static GnomeSettingsPlan,
    wording: GnomeWording,
    dialog: adw::PreferencesDialog,
    /// The one it is on. `None`: it is by itself, asked for over the bus of an app that has no window.
    window: Option<adw::ApplicationWindow>,
    rows: Vec<GnomeSettingRow>,
    /// One on each page, for when nothing can be stored.
    banners: Vec<adw::Banner>,
    /// A window that libadwaita makes for a dialog does not keep the app.
    _held: Option<gio::ApplicationHoldGuard>,
}

impl GnomeSettingsSurface {
    /// `GnomeActionEffect::PresentPreferencesDialog`.
    pub(crate) fn present(&self, shell: &GnomeShell, window: Option<adw::ApplicationWindow>) {
        let Some(plan) = &shell.plan.settings else {
            glib::g_critical!("diogenes", "an action presents the settings, and the plan has no dialog for them. This is a mistake in the resolver.");
            return;
        };
        let already = self.open.borrow().as_ref().filter(|open| open.window == window).map(|open| open.dialog.clone());
        if let Some(dialog) = already {
            dialog.grab_focus();
            return;
        }
        self.close();

        // What somebody else has changed is told of as it happens. This is for whoever wants to be sure (0045, the motion's point 2).
        shell.store.read_settings_again();
        let held = window.is_none().then(|| shell.app.hold());
        let open = Rc::new(GnomeSettingsDialog::new(plan, shell.definition, &shell.store, window, held));
        shell.store.with(|store| open.show(store.view()));
        let (dialog, parent) = (open.dialog.clone(), open.window.clone());
        let surface = Rc::downgrade(&self.open);
        dialog.connect_closed(move |closed| {
            if let Some(surface) = surface.upgrade() {
                let gone = surface.borrow_mut().take_if(|open| open.dialog == *closed);
                drop(gone);
            }
        });
        self.open.replace(Some(open));
        dialog.present(parent.as_ref());
    }

    /// Brings its rows up to date, whoever has changed what.
    pub(crate) fn apply(&self, view: StoreView<'_>, changed: &[SettingId]) {
        let open = self.open.borrow().clone();
        if let Some(open) = open
            && !changed.is_empty()
        {
            open.show(view);
        }
    }

    /// The dialog and its window, for what has to be said over it.
    pub(crate) fn shown(&self) -> Option<(adw::PreferencesDialog, Option<adw::ApplicationWindow>)> {
        self.open.borrow().as_ref().map(|open| (open.dialog.clone(), open.window.clone()))
    }

    /// `window` is about to go, and the dialog with it if it is there.
    pub(crate) fn leave(&self, window: &adw::ApplicationWindow) {
        let gone = self.open.borrow_mut().take_if(|open| open.window.as_ref() == Some(window));
        drop(gone);
    }

    pub(crate) fn close(&self) {
        let open = self.open.take();
        if let Some(open) = open {
            open.dialog.force_close();
        }
    }
}

impl GnomeSettingsDialog {
    fn new(plan: &'static GnomeSettingsPlan, definition: &'static AppDefinition, store: &StoreHandle, window: Option<adw::ApplicationWindow>, held: Option<gio::ApplicationHoldGuard>) -> Self {
        // The one way that there is. A second does not compile until this knows it.
        let GnomeSettingsTaken::AtOnce = plan.taken;
        let wording = GnomeWording::of(definition);
        let dialog = adw::PreferencesDialog::builder().search_enabled(plan.searchable).build();
        let (mut rows, mut banners) = (Vec::new(), Vec::new());
        for planned in &*plan.pages {
            let page = page(planned, definition, store, &mut rows);
            let banner = adw::Banner::new("");
            banner.set_use_markup(false);
            page.set_banner(Some(&banner));
            dialog.add(&page);
            banners.push(banner);
        }
        step_over_what_cannot_be_used(&dialog, rows.iter().map(|row| row.control.widget().clone()).collect());
        Self { plan, wording, dialog, window, rows, banners, _held: held }
    }

    fn show(&self, view: StoreView<'_>) {
        let mut nothing_is_stored = None;
        for row in &self.rows {
            let Some(state) = view.setting_state(row.plan.setting) else { continue };
            let changeable = &state.seen().changeable;
            if let SettingChangeable::NoStorage { because } = changeable {
                nothing_is_stored = Some(because.as_str());
            }
            row.control.show(state.in_force());
            row.control.widget().set_sensitive(state.can_be_changed());
            let is_locked = *changeable == SettingChangeable::LockedByAdministrator;
            row.explain(if is_locked { Some(&self.plan.locked) } else { None }, self.wording);
        }
        for banner in &self.banners {
            if let Some(because) = nothing_is_stored {
                banner.set_title(&that_nothing_can_be_changed(self.plan, self.wording, because));
            }
            banner.set_revealed(nothing_is_stored.is_some());
            // One that is not revealed is still told of by a screen reader.
            banner.set_visible(nothing_is_stored.is_some());
        }
        // The row that had the keyboard may be one that cannot be used any more. Then nothing has it, and Escape would close nothing.
        if self.dialog.root().is_some_and(|root| root.focus().is_none()) {
            self.dialog.child_focus(gtk::DirectionType::TabForward);
        }
    }
}

/// The arrow keys in a `GtkListBox` go to the next row that is *visible*, and stop short of one that is insensitive: what lies behind a locked
/// row could be reached by its access key alone. So they go to the next that can be used.
fn step_over_what_cannot_be_used(dialog: &adw::PreferencesDialog, rows: Vec<adw::PreferencesRow>) {
    let rows: Vec<_> = rows.iter().map(ObjectExt::downgrade).collect();
    let keys = gtk::EventControllerKey::builder().propagation_phase(gtk::PropagationPhase::Capture).build();
    keys.connect_key_pressed(move |keys, key, _, modifiers| {
        let is_down = match key {
            gdk::Key::Down | gdk::Key::KP_Down => true,
            gdk::Key::Up | gdk::Key::KP_Up => false,
            _ => return glib::Propagation::Proceed,
        };
        let rows: Vec<_> = rows.iter().filter_map(glib::WeakRef::upgrade).collect();
        // Only where a row itself has the keyboard: in a menu that a row has opened, or in a text, the keys are theirs.
        let focus = keys.widget().and_then(|dialog| dialog.root()).and_then(|root| root.focus());
        let at = rows.iter().position(|row| focus.as_ref() == Some(row.upcast_ref()));
        let (Some(at), true) = (at, (modifiers & gtk::accelerator_get_default_mod_mask()).is_empty()) else { return glib::Propagation::Proceed };
        let next = if is_down { rows[at + 1..].iter().find(|row| row.is_sensitive()) } else { rows[..at].iter().rev().find(|row| row.is_sensitive()) };
        match next {
            Some(next) => {
                next.grab_focus();
                glib::Propagation::Stop
            }
            None => glib::Propagation::Proceed,
        }
    });
    dialog.add_controller(keys);
}

fn page(plan: &'static GnomeSettingsPagePlan, definition: &'static AppDefinition, store: &StoreHandle, rows: &mut Vec<GnomeSettingRow>) -> adw::PreferencesPage {
    let wording = GnomeWording::of(definition);
    let page = adw::PreferencesPage::builder().title(wording.plain(&plan.title)).icon_name(&*plan.icon.0).name(plan.page.0).build();
    for planned in &*plan.groups {
        let group = adw::PreferencesGroup::new();
        if let Some(title) = &planned.title {
            group.set_title(&glib::markup_escape_text(&wording.plain(title)));
        }
        let is_alone = planned.rows.len() == 1;
        let above = planned.description.as_ref();
        for planned in &*planned.rows {
            if let Some(mut row) = GnomeSettingRow::new(planned, definition, store.clone()) {
                group.add(row.control.widget());
                row.group = is_alone.then(|| (group.clone(), above));
                rows.push(row);
            }
        }
        page.add(&group);
    }
    page
}

/// One setting. It is bound to nothing: it asks the store, and shows what the store has.
#[derive(Debug)]
struct GnomeSettingRow {
    plan: &'static GnomeSettingRowPlan,
    /// If it is alone in it: the group, and what stands there of the setting.
    group: Option<(adw::PreferencesGroup, Option<&'static PlanMessage>)>,
    control: Rc<GnomeSettingControlShown>,
}

#[derive(Debug)]
struct GnomeSettingControlShown {
    row: GnomeSettingWidget,
    /// It is being brought up to date, and nobody has touched it.
    is_told: Cell<bool>,
    /// What it was brought up to last.
    shown: RefCell<Option<SettingValue>>,
}

#[derive(Debug)]
enum GnomeSettingWidget {
    Switch(adw::SwitchRow),
    Combo { row: adw::ComboRow, choices: Vec<ChoiceId> },
    Spin(adw::SpinRow),
    Entry(adw::EntryRow),
}

impl GnomeSettingRow {
    fn new(plan: &'static GnomeSettingRowPlan, definition: &'static AppDefinition, store: StoreHandle) -> Option<Self> {
        let wording = GnomeWording::of(definition);
        let row = match &plan.control {
            GnomeSettingControl::SwitchRow => GnomeSettingWidget::Switch(adw::SwitchRow::new()),
            GnomeSettingControl::ComboRow { choices } => {
                let labels: Vec<_> = choices.iter().map(|choice| wording.plain(&choice.label)).collect();
                let labels: Vec<_> = labels.iter().map(String::as_str).collect();
                let row = adw::ComboRow::builder().model(&gtk::StringList::new(&labels)).use_subtitle(true).build();
                GnomeSettingWidget::Combo { row, choices: choices.iter().map(|choice| choice.choice).collect() }
            }
            GnomeSettingControl::SpinRow => {
                let Some(SettingType::Number { min, max }) = definition.settings.find(plan.setting).map(|declared| declared.value) else {
                    glib::g_critical!("diogenes", "the plan has a number for the setting `{}`, which is none; it has no row. Regenerate the plan.", plan.setting.0);
                    return None;
                };
                GnomeSettingWidget::Spin(adw::SpinRow::with_range(min as f64, max as f64, 1.0))
            }
            GnomeSettingControl::EntryRow => GnomeSettingWidget::Entry(adw::EntryRow::builder().show_apply_button(true).build()),
            GnomeSettingControl::FolderRow { .. } => {
                warn_not_written(format_args!("a row that chooses a folder, for the setting `{}`", plan.setting.0));
                return None;
            }
        };
        let control = Rc::new(GnomeSettingControlShown { row, is_told: Cell::new(false), shown: RefCell::default() });
        let row = control.widget();
        row.set_use_markup(false);
        row.set_use_underline(true);
        row.set_title(&wording.with_mnemonic(&plan.title));
        control.listen(plan.setting, store);
        Some(Self { plan, group: None, control })
    }

    /// Says `instead`, or what the plan has to say of the setting.
    fn explain(&self, instead: Option<&PlanMessage>, wording: GnomeWording) {
        let says = |told: Option<&PlanMessage>| told.map(|told| wording.message(told)).unwrap_or_default();
        match (&self.control.row, &self.group) {
            // Its subtitle is what it is set to.
            (GnomeSettingWidget::Combo { .. }, Some((group, planned))) => {
                let text = says(instead.or(*planned));
                group.set_description(Some(&*glib::markup_escape_text(&text)).filter(|text| !text.is_empty()));
                if let GnomeSettingWidget::Combo { row, .. } = &self.control.row {
                    show_the_value_below(row);
                }
            }
            // Below that, what else there is to say: a row that nobody can change is there to be read.
            (GnomeSettingWidget::Combo { row, .. }, None) => {
                show_the_value_below(row);
                if let (Some(_), Some(value)) = (instead, row.subtitle()) {
                    row.set_subtitle(&format!("{value}\n{}", says(instead)));
                }
            }
            _ => self.control.explain(&says(instead.or(self.plan.subtitle.as_ref()))),
        }
    }
}

/// What `use-subtitle` means. libadwaita does it when another item is chosen, and not when a row is told to or for the item that it has from the
/// beginning (1.10.0, `adw_combo_row_set_use_subtitle`).
fn show_the_value_below(row: &adw::ComboRow) {
    let value = row.selected_item().and_downcast::<gtk::StringObject>().map(|item| item.string());
    row.set_subtitle(value.as_deref().unwrap_or_default());
}

impl GnomeSettingControlShown {
    fn widget(&self) -> &adw::PreferencesRow {
        match &self.row {
            GnomeSettingWidget::Switch(row) => row.upcast_ref(),
            GnomeSettingWidget::Combo { row, .. } => row.upcast_ref(),
            GnomeSettingWidget::Spin(row) => row.upcast_ref(),
            GnomeSettingWidget::Entry(row) => row.upcast_ref(),
        }
    }

    /// Has the store told as soon as somebody changes it.
    fn listen(self: &Rc<Self>, setting: SettingId, store: StoreHandle) {
        let this = Rc::downgrade(self);
        let has_changed = move || {
            if let Some(this) = this.upgrade()
                && !this.is_told.get()
                && let Some(value) = this.value()
            {
                let changes = vec![SettingChange { setting, to: SettingTarget::Value(value) }];
                store.dispatch(Intent::SettingsChangeRequested { changes, by: SettingChanger::SettingsPage });
                // If it was refused nothing has changed, and no turn will say so.
                let in_force = store.with(|store| store.view().setting_state(setting).map(|state| state.in_force().clone()));
                if let Some(in_force) = in_force {
                    this.show(&in_force);
                }
            }
        };
        match &self.row {
            GnomeSettingWidget::Switch(row) => row.connect_active_notify(move |_| has_changed()),
            GnomeSettingWidget::Combo { row, .. } => row.connect_selected_notify(move |_| has_changed()),
            GnomeSettingWidget::Spin(row) => row.connect_value_notify(move |_| has_changed()),
            GnomeSettingWidget::Entry(row) => row.connect_apply(move |_| has_changed()),
        };
    }

    fn value(&self) -> Option<SettingValue> {
        Some(match &self.row {
            GnomeSettingWidget::Switch(row) => SettingValue::Flag(row.is_active()),
            GnomeSettingWidget::Combo { row, choices } => SettingValue::Choice(*choices.get(row.selected() as usize)?),
            GnomeSettingWidget::Spin(row) => SettingValue::Number(row.value().round() as i64),
            GnomeSettingWidget::Entry(row) => SettingValue::Text(row.text().into()),
        })
    }

    fn show(&self, value: &SettingValue) {
        // Before anything that calls back.
        let before = self.shown.replace(Some(value.clone()));
        self.is_told.set(true);
        match (&self.row, value) {
            (GnomeSettingWidget::Switch(row), SettingValue::Flag(flag)) => row.set_active(*flag),
            (GnomeSettingWidget::Combo { row, choices }, SettingValue::Choice(choice)) => {
                let at = choices.iter().position(|offered| offered == choice);
                row.set_selected(at.and_then(|at| u32::try_from(at).ok()).unwrap_or(gtk::INVALID_LIST_POSITION));
            }
            (GnomeSettingWidget::Spin(row), SettingValue::Number(number)) => row.set_value(*number as f64),
            // Somebody may be in the middle of typing another.
            (GnomeSettingWidget::Entry(row), SettingValue::Text(text)) if before.as_ref() != Some(value) => row.set_text(text),
            (GnomeSettingWidget::Entry(_), SettingValue::Text(_)) => {}
            (row, value) => glib::g_critical!("diogenes", "the plan's row {row:?} cannot show {value}. Regenerate the plan."),
        }
        self.is_told.set(false);
    }

    /// The line under its title, or none. A combo box has another there ([`GnomeSettingRow::explain`]).
    fn explain(&self, text: &str) {
        match &self.row {
            GnomeSettingWidget::Entry(row) => row.set_tooltip_text(Some(text).filter(|text| !text.is_empty())),
            GnomeSettingWidget::Switch(row) => row.set_subtitle(text),
            GnomeSettingWidget::Combo { .. } => {}
            GnomeSettingWidget::Spin(row) => row.set_subtitle(text),
        }
    }
}

fn that_nothing_can_be_changed(plan: &GnomeSettingsPlan, wording: GnomeWording, because: &str) -> String {
    fill(&wording.message(&plan.no_storage), &[(PlanArgument::Because, because)])
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::sync::Arc;

    use diogenes_plan::gnome::{GnomeIconName, GnomeSettingChoicePlan, GnomeSettingsGroupPlan, GnomeSettingsTaken};
    use diogenes_plan::{Because, PlanLabel, PlanMessage, PlanMessageText};
    use diogenes_store::testing::{
        CountingWaker, RecordingApplication, RecordingExecutor, RecordingSettingStorage, RecordingSink, SETTING_COPIES, SETTING_FOLDERS_FIRST, SETTING_NOTE, SETTING_OPENS_AS, SYNTHETIC_APP,
    };
    use diogenes_store::{AppState, ObservedSetting, Store, StoreInbox, StoreInstanceNonce, StoreState, StoreTuning, StoredSetting};
    use diogenes_ui_model::{Platform, SettingsPageId};

    use super::*;

    const fn says(text: &'static str) -> PlanMessage {
        PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed(text) }, shows_final_full_stop: false }
    }

    const fn row(setting: SettingId, control: GnomeSettingControl) -> GnomeSettingRowPlan {
        GnomeSettingRowPlan { setting, control, title: PlanLabel::platform("It"), subtitle: Some(says("What it is for.")), because: Because::Authored { reason: "a test" } }
    }

    const fn choice(id: &'static str) -> GnomeSettingChoicePlan {
        GnomeSettingChoicePlan { choice: ChoiceId(id), label: PlanLabel::platform(id) }
    }

    const CHOICES: &[GnomeSettingChoicePlan] = &[choice("extract"), choice("show")];

    const COMBO: GnomeSettingRowPlan = GnomeSettingRowPlan {
        setting: SETTING_OPENS_AS.id(),
        control: GnomeSettingControl::ComboRow { choices: Cow::Borrowed(CHOICES) },
        title: PlanLabel::platform("It"),
        subtitle: None,
        because: Because::Authored { reason: "a test" },
    };

    static PLAN: GnomeSettingsPlan = GnomeSettingsPlan {
        taken: GnomeSettingsTaken::AtOnce,
        searchable: false,
        pages: Cow::Borrowed(&[GnomeSettingsPagePlan {
            page: SettingsPageId("general"),
            title: PlanLabel::platform("General"),
            icon: GnomeIconName(Cow::Borrowed("")),
            groups: Cow::Borrowed(&[GnomeSettingsGroupPlan {
                title: None,
                description: None,
                rows: Cow::Borrowed(&[
                    row(SETTING_FOLDERS_FIRST.id(), GnomeSettingControl::SwitchRow),
                    // Not in the order declared.
                    COMBO,
                    row(SETTING_COPIES.id(), GnomeSettingControl::SpinRow),
                    row(SETTING_NOTE.id(), GnomeSettingControl::EntryRow),
                ]),
            }]),
        }]),
        locked: says("Somebody else has set this."),
        no_storage: says("Nothing can be set: {because}."),
        because: Because::Authored { reason: "a test" },
    };

    #[derive(Debug)]
    struct Open {
        storage: RecordingSettingStorage,
        store: StoreHandle,
        dialog: GnomeSettingsDialog,
        sink: RecordingSink,
    }

    impl Open {
        fn over(storage: RecordingSettingStorage) -> Self {
            Self::over_any(storage.clone(), Box::new(storage))
        }

        fn over_any(storage: RecordingSettingStorage, given: Box<dyn diogenes_store::SettingStorage>) -> Self {
            let state = AppState { store: StoreState::new(&SYNTHETIC_APP, Platform::Gnome, StoreInstanceNonce(0)), application: RecordingApplication::default() };
            let inbox = StoreInbox::new(Arc::new(CountingWaker::default()));
            let store = StoreHandle::new(Store::new(state, Box::new(RecordingExecutor::default()), given, inbox, StoreTuning::default()));
            let dialog = GnomeSettingsDialog::new(&PLAN, &SYNTHETIC_APP, &store, None, None);
            store.with(|store| dialog.show(store.view()));
            Self { storage, store, dialog, sink: RecordingSink::default() }
        }

        fn row(&self, at: usize) -> &GnomeSettingControlShown {
            &self.dialog.rows[at].control
        }

        fn asked_for(&self) -> Vec<(SettingId, SettingTarget)> {
            self.storage.underway().into_iter().flat_map(|write| write.changes).map(|change| (change.setting, change.to)).collect()
        }

        fn values(&self) -> Vec<Option<SettingValue>> {
            self.dialog.rows.iter().map(|row| row.control.value()).collect()
        }

        fn is_changed_outside(&mut self, setting: SettingId, to: ObservedSetting) {
            self.store.inbox().post(self.storage.is_changed_outside(setting, to));
            self.store.run_turn(&mut self.sink);
            assert!(self.sink.turns.last().is_some_and(|turn| turn.settings_changed == [setting]));
            self.store.with(|store| self.dialog.show(store.view()));
        }
    }

    fn stored(value: SettingValue) -> ObservedSetting {
        ObservedSetting { stored: StoredSetting::Value(value), ..ObservedSetting::NEVER_SET }
    }

    #[gtk::test]
    fn a_row_asks_for_what_somebody_makes_it_and_for_nothing_when_it_is_told() {
        let mut open = Open::over(RecordingSettingStorage::default());
        let (flag, number, text) = (SettingValue::Flag, SettingValue::Number, |text: &str| SettingValue::Text(text.to_owned()));
        let chosen = |choice| SettingValue::Choice(ChoiceId(choice));
        assert_eq!(open.values(), [flag(false), chosen("show"), number(1), text("none")].map(Some));
        assert_eq!(open.asked_for(), [], "to open it changes nothing");

        let news = [(SETTING_FOLDERS_FIRST.id(), flag(true)), (SETTING_OPENS_AS.id(), chosen("extract")), (SETTING_COPIES.id(), number(4)), (SETTING_NOTE.id(), text("theirs"))];
        for (setting, value) in news {
            open.is_changed_outside(setting, stored(value));
        }
        assert_eq!(open.values(), [flag(true), chosen("extract"), number(4), text("theirs")].map(Some));
        assert_eq!(open.asked_for(), [], "what somebody else has set is not set again");

        let GnomeSettingWidget::Switch(switch) = &open.row(0).row else { panic!() };
        switch.set_active(false);
        let GnomeSettingWidget::Combo { row: combo, .. } = &open.row(1).row else { panic!() };
        combo.set_selected(1);
        let GnomeSettingWidget::Spin(spin) = &open.row(2).row else { panic!() };
        spin.set_value(9.0);
        let asked = [(SETTING_FOLDERS_FIRST.id(), flag(false)), (SETTING_OPENS_AS.id(), chosen("show")), (SETTING_COPIES.id(), number(9))];
        assert_eq!(open.asked_for(), asked.map(|(setting, value)| (setting, SettingTarget::Value(value))));
    }

    /// The text that somebody is typing is asked for when they say that it is done, and stays while anything else changes.
    #[gtk::test]
    fn what_is_being_typed_is_left_alone() {
        let mut open = Open::over(RecordingSettingStorage::default());
        let GnomeSettingWidget::Entry(entry) = &open.row(3).row else { panic!() };
        let entry = entry.clone();
        entry.set_text("half a wo");
        assert_eq!(open.asked_for(), []);
        open.is_changed_outside(SETTING_COPIES.id(), stored(SettingValue::Number(2)));
        assert_eq!(entry.text(), "half a wo");
        entry.emit_by_name::<()>("apply", &[]);
        assert_eq!(open.asked_for(), [(SETTING_NOTE.id(), SettingTarget::Value(SettingValue::Text("half a wo".to_owned())))]);
    }

    #[gtk::test]
    fn a_row_that_an_administrator_has_set_says_so_and_cannot_be_used() {
        let mut open = Open::over(RecordingSettingStorage::default());
        let GnomeSettingWidget::Switch(switch) = &open.row(0).row else { panic!() };
        let switch = switch.clone();
        assert_eq!((switch.is_sensitive(), switch.subtitle().as_deref()), (true, Some("What it is for")));

        let theirs = ObservedSetting { stored: StoredSetting::Nothing, beneath: StoredSetting::Value(SettingValue::Flag(true)), changeable: SettingChangeable::LockedByAdministrator };
        open.is_changed_outside(SETTING_FOLDERS_FIRST.id(), theirs);
        assert_eq!((switch.is_sensitive(), switch.is_active(), switch.subtitle().as_deref()), (false, true, Some("Somebody else has set this")));
        assert!(open.row(1).widget().is_sensitive() && !open.dialog.banners[0].is_visible());

        // Whoever was quicker than the lock sees their switch go back.
        switch.set_active(false);
        assert!(switch.is_active());
        assert_eq!(open.asked_for(), []);
    }

    /// Its value is its subtitle, so that it has room (0045 amendment by M3.AA). Whatever else is to be said stands over it if it is alone.
    #[gtk::test]
    fn a_combo_box_has_its_value_under_its_title() {
        adw::init().unwrap();
        let store = Open::over(RecordingSettingStorage::default()).store;
        let wording = GnomeWording::of(&SYNTHETIC_APP);
        let above = says("What it is <for>.");
        let locked = says("Somebody else has set this.");
        let mut row = GnomeSettingRow::new(Box::leak(Box::new(COMBO)), &SYNTHETIC_APP, store).unwrap();
        let GnomeSettingWidget::Combo { row: combo, .. } = &row.control.row else { panic!() };
        let combo = combo.clone();
        row.control.show(&SettingValue::Choice(ChoiceId("show")));
        row.explain(None, wording);
        assert_eq!((combo.uses_subtitle(), combo.subtitle().as_deref()), (true, Some("show")));
        // Among others it has no other place for that than its own, and its value stays above it: at the end of the row three letters are left
        // of one at 360 pixels.
        row.explain(Some(&locked), wording);
        assert_eq!((combo.uses_subtitle(), combo.subtitle().as_deref()), (true, Some("show\nSomebody else has set this")));
        assert_eq!(combo.subtitle_lines(), 0, "it has as many lines as it needs");
        row.control.show(&SettingValue::Choice(ChoiceId("extract")));
        row.explain(Some(&locked), wording);
        assert_eq!(combo.subtitle().as_deref(), Some("extract\nSomebody else has set this"), "an administrator can think again");
        row.control.show(&SettingValue::Choice(ChoiceId("show")));
        row.explain(None, wording);
        assert_eq!((combo.uses_subtitle(), combo.subtitle().as_deref()), (true, Some("show")));

        let group = adw::PreferencesGroup::new();
        row.group = Some((group.clone(), Some(Box::leak(Box::new(above)))));
        row.explain(None, wording);
        assert_eq!(group.description().as_deref(), Some("What it is &lt;for&gt;"));
        row.explain(Some(&locked), wording);
        assert_eq!((group.description().as_deref(), combo.subtitle().as_deref()), (Some("Somebody else has set this"), Some("show")));
    }

    #[gtk::test]
    fn the_dialog_keeps_the_keyboard_when_every_row_is_locked() {
        let mut open = Open::over(RecordingSettingStorage::default());
        let window = adw::Window::builder().default_width(700).default_height(500).content(&gtk::Box::default()).build();
        window.present();
        open.dialog.dialog.present(Some(&window));
        let context = glib::MainContext::default();
        let focus = || gtk::prelude::RootExt::focus(&window);
        while !focus().is_some_and(|focus| focus.is_ancestor(open.row(0).widget()) || focus == *open.row(0).widget()) {
            context.iteration(true);
        }
        for setting in [SETTING_FOLDERS_FIRST.id(), SETTING_OPENS_AS.id(), SETTING_COPIES.id(), SETTING_NOTE.id()] {
            open.is_changed_outside(setting, ObservedSetting { changeable: SettingChangeable::LockedByAdministrator, ..ObservedSetting::NEVER_SET });
        }
        let focus = focus().expect("something has it");
        assert!(focus.is_ancestor(&open.dialog.dialog), "{focus:?}");
        window.destroy();
    }

    /// `GtkListBox` by itself stops in front of it.
    #[gtk::test]
    fn the_arrow_keys_go_past_a_row_that_is_locked() {
        let mut open = Open::over(RecordingSettingStorage::default());
        let window = adw::Window::builder().default_width(700).default_height(500).content(&gtk::Box::default()).build();
        window.present();
        open.dialog.dialog.present(Some(&window));
        open.is_changed_outside(SETTING_OPENS_AS.id(), ObservedSetting { changeable: SettingChangeable::LockedByAdministrator, ..ObservedSetting::NEVER_SET });
        let rows: Vec<_> = open.dialog.rows.iter().map(|row| row.control.widget().clone()).collect();
        let context = glib::MainContext::default();
        let focus = || gtk::prelude::RootExt::focus(&window);
        while focus().as_ref() != Some(rows[0].upcast_ref()) {
            context.iteration(true);
        }
        let controllers = open.dialog.dialog.observe_controllers();
        let keys = (0..controllers.n_items()).filter_map(|at| controllers.item(at)?.downcast::<gtk::EventControllerKey>().ok()).find(|keys| keys.propagation_phase() == gtk::PropagationPhase::Capture);
        let keys = keys.expect("it listens to the keys");
        let press = |key: gdk::Key| keys.emit_by_name::<bool>("key-pressed", &[&glib::translate::IntoGlib::into_glib(key), &0u32, &gdk::ModifierType::empty()]);
        assert!(!press(gdk::Key::Up), "GTK leads out of the group");
        assert!(press(gdk::Key::Down));
        assert!(focus().is_some_and(|focus| focus.is_ancestor(&rows[2])), "{:?}", focus());
        assert!(!press(gdk::Key::Down), "in a number the keys are its own");
        window.destroy();
    }

    #[gtk::test]
    fn where_nothing_can_be_stored_the_page_says_so_once() {
        let open = Open::over_any(RecordingSettingStorage::default(), Box::new(diogenes_store::NoSettingStorage::new("it is not there")));
        let [banner] = &open.dialog.banners[..] else { panic!() };
        assert_eq!((banner.is_revealed(), banner.is_visible(), &*banner.title()), (true, true, "Nothing can be set: it is not there"));
        for row in &open.dialog.rows {
            assert!(!row.control.widget().is_sensitive());
        }
        let GnomeSettingWidget::Switch(switch) = &open.row(0).row else { panic!() };
        assert_eq!(switch.subtitle().as_deref(), Some("What it is for"), "and no administrator is blamed");
    }

    /// 0065 section 4.
    #[test]
    fn whatever_the_banner_takes_is_filled() {
        use diogenes_plan::PlanTextSlot as Slot;
        use crate::wording::in_slots::{assert_filled, message_of};

        let plan = GnomeSettingsPlan { no_storage: message_of(&Slot::GNOME_NO_SETTING_CAN_BE_CHANGED), ..PLAN.clone() };
        assert_filled(&Slot::GNOME_NO_SETTING_CAN_BE_CHANGED, &that_nothing_can_be_changed(&plan, GnomeWording { phrases: &[], messages: &[] }, "it is broken"));
    }
}
