//! The header bar and the primary menu (0010 D1, D2.2).

use adw::prelude::*;
use diogenes_plan::gnome::{
    GnomeHeaderControl, GnomeHeaderFace, GnomeHeaderItem, GnomeMenuPlan, GnomePlan, GnomePlanCondition, GnomeWhenDisabled, GnomeWindowPlan, GnomeWindowTitle,
};
use diogenes_store::StoreHandle;
use gtk::{gio, glib};

use crate::actions::resolve_command;
use crate::job::GnomeJobsButton;
use crate::wording::{GnomeWording, warn_not_written};

/// A window's header bar.
#[derive(Debug)]
pub(crate) struct GnomeHeaderBar {
    pub(crate) widget: adw::HeaderBar,
    /// The `AdwWindowTitle`, whose words change with the document.
    pub(crate) title: adw::WindowTitle,
    /// The button for running jobs, if the plan puts one there.
    pub(crate) jobs: Option<GnomeJobsButton>,
}

impl GnomeHeaderBar {
    pub(crate) fn new(plan: &'static GnomePlan, window: &GnomeWindowPlan, wording: GnomeWording, store: &StoreHandle) -> Self {
        let mut header = Self { widget: adw::HeaderBar::new(), title: adw::WindowTitle::new("", ""), jobs: None };
        header.widget.set_title_widget(Some(&header.title));

        // Both ends are planned outermost first, which is how both are packed.
        for item in &*window.header_bar.start {
            if let Some(control) = header.control(plan, window, item, wording, store) {
                header.widget.pack_start(&control);
            }
        }
        for item in &*window.header_bar.end {
            if let Some(control) = header.control(plan, window, item, wording, store) {
                header.widget.pack_end(&control);
            }
        }
        header
    }

    /// The title, for a window that shows `document` or nothing.
    pub(crate) fn title_of(plan: &GnomeWindowPlan, document: Option<&str>, application: &str, wording: GnomeWording) -> String {
        match &plan.header_bar.title {
            GnomeWindowTitle::DocumentElseApplication => document.unwrap_or(application).to_owned(),
            GnomeWindowTitle::Fixed(label) => wording.plain(label),
        }
    }

    fn control(&mut self, plan: &'static GnomePlan, window: &GnomeWindowPlan, item: &GnomeHeaderItem, wording: GnomeWording, store: &StoreHandle) -> Option<gtk::Widget> {
        let words = wording.plain(&item.tooltip);
        let control: gtk::Widget = match item.control {
            GnomeHeaderControl::ActionButton(action) => {
                let button = gtk::Button::builder().action_name(action.detailed()).build();
                match item.face {
                    GnomeHeaderFace::Icon => button.set_icon_name(&item.icon.0),
                    GnomeHeaderFace::IconAndLabel => button.set_child(Some(&icon_and_label(item, &words))),
                }
                button.upcast()
            }
            GnomeHeaderControl::PrimaryMenuButton => {
                let button = menu_button(item, &words);
                button.set_primary(true);
                match &window.primary_menu {
                    Some(menu) => button.set_menu_model(Some(&menu_model(plan, menu, wording))),
                    None => glib::g_critical!("diogenes", "the plan has a button for the primary menu of `{}` and no such menu. This is a mistake in the resolver.", window.scene.0),
                }
                button.upcast()
            }
            GnomeHeaderControl::JobsButton => {
                let jobs = GnomeJobsButton::new(menu_button(item, &words), plan, wording, store.clone());
                let button = jobs.widget().clone();
                self.jobs = Some(jobs);
                button.upcast()
            }
            GnomeHeaderControl::SearchToggle { part, .. } => {
                warn_not_written(format_args!("a button in the header bar for the search `{}`", part.0));
                return None;
            }
        };
        control.set_tooltip_text(Some(&words));
        control.update_property(&[gtk::accessible::Property::Label(&words)]);

        match item.when_disabled {
            // GTK does it, as it does for whatever names an action.
            GnomeWhenDisabled::Insensitive => {}
            // GTK makes a button as sensitive as its action, whether or not it is shown.
            GnomeWhenDisabled::Hidden => {
                control.bind_property("sensitive", &control, "visible").sync_create().build();
            }
        }
        match item.shown_when {
            GnomePlanCondition::Always => {}
            // An `AdwBreakpoint` (0010 D1.3). An `AdwApplicationWindow` may become 360×200 of
            // itself, which is all that one needs (0020 item 5).
            GnomePlanCondition::WindowNarrowerThan { .. } | GnomePlanCondition::WindowAtLeast { .. } => {
                warn_not_written(format_args!("“{words}” in the header bar only at some widths"));
            }
        }
        Some(control)
    }
}

fn menu_button(item: &GnomeHeaderItem, words: &str) -> gtk::MenuButton {
    let button = gtk::MenuButton::new();
    match item.face {
        GnomeHeaderFace::Icon => button.set_icon_name(&item.icon.0),
        GnomeHeaderFace::IconAndLabel => button.set_child(Some(&icon_and_label(item, words))),
    }
    button
}

fn icon_and_label(item: &GnomeHeaderItem, words: &str) -> adw::ButtonContent {
    adw::ButtonContent::builder().icon_name(&*item.icon.0).label(words).build()
}

/// A planned menu as the `GMenu` it is.
pub(crate) fn menu_model(plan: &GnomePlan, menu: &GnomeMenuPlan, wording: GnomeWording) -> gio::Menu {
    let model = gio::Menu::new();
    for planned in &*menu.sections {
        let section = gio::Menu::new();
        for planned in &*planned.items {
            let Some((name, label)) = resolve_command(plan, planned.command) else { continue };
            let item = gio::MenuItem::new(Some(&wording.with_mnemonic(label)), Some(&name));
            match planned.when_disabled {
                GnomeWhenDisabled::Insensitive => {}
                GnomeWhenDisabled::Hidden => item.set_attribute_value("hidden-when", Some(&"action-disabled".to_variant())),
            }
            section.append_item(&item);
        }
        let label = planned.label.as_ref().map(|label| wording.plain(label));
        model.append_section(label.as_deref(), &section);
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toy_plans;

    /// The label, if there is one, and the detailed name of every item, by section.
    fn read(menu: &gio::Menu) -> Vec<Vec<(String, String)>> {
        let text = |model: &gio::MenuModel, item, attribute| {
            model.item_attribute_value(item, attribute, None).and_then(|value| value.get::<String>()).unwrap_or_default()
        };
        let section = |at| {
            let section = menu.item_link(at, "section").expect("a planned menu is made of sections");
            (0..section.n_items()).map(|item| (text(&section, item, "action"), text(&section, item, "label"))).collect()
        };
        (0..menu.n_items()).map(section).collect()
    }

    /// Order, division and words are the plan's. (GIO's menus need no display.)
    #[test]
    fn a_menu_is_the_one_planned() {
        let plan = &toy_plans::written::GNOME_PLAN;
        let planned = plan.windows[0].primary_menu.as_ref().expect("the toy's browser has a primary menu");
        // A phrase shows as its key, which tells them apart as well as its words would.
        let wording = GnomeWording { phrases: &[], messages: &[] };

        let made = read(&menu_model(plan, planned, wording));
        let expected: Vec<Vec<_>> = planned
            .sections
            .iter()
            .map(|section| section.items.iter().map(|item| resolve_command(plan, item.command).expect("planned")).map(|(name, label)| (name, wording.with_mnemonic(label))).collect())
            .collect();
        assert_eq!(made, expected);
        assert_eq!(made[0][0].0, "app.open");
    }
}
