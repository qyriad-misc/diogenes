//! The header bar and the primary menu (0010 D1, D2.2).

use adw::prelude::*;
use diogenes_plan::gnome::{
    GnomeActionName, GnomeHeaderControl, GnomeHeaderFace, GnomeHeaderItem, GnomeMenuEntry, GnomeMenuItem, GnomeMenuPlan, GnomePlan, GnomePlanCondition, GnomeWhenDisabled, GnomeWindowPlan, GnomeWindowTitle,
};
use diogenes_store::StoreHandle;
use gtk::{gio, glib};

use crate::actions::resolve_command;
use crate::job::{GnomeJobReports, GnomeJobWords, GnomeJobsButton};
use crate::width::GnomeWindowWidth;
use crate::wording::GnomeWording;

/// A window's header bar.
#[derive(Debug)]
pub(crate) struct GnomeHeaderBar {
    pub(crate) widget: adw::HeaderBar,
    /// The `AdwWindowTitle`, whose words change with the document.
    pub(crate) title: adw::WindowTitle,
    /// The button for running jobs, if the plan puts one there.
    pub(crate) jobs: Option<GnomeJobsButton>,
    /// The button that opens and closes the search bar, and what it invokes.
    pub(crate) search: Option<(gtk::ToggleButton, GnomeActionName)>,
}

impl GnomeHeaderBar {
    pub(crate) fn new(plan: &'static GnomePlan, window: &GnomeWindowPlan, wording: GnomeWording, store: &StoreHandle, reports: &GnomeJobReports, width: &GnomeWindowWidth) -> Self {
        let mut header = Self { widget: adw::HeaderBar::new(), title: adw::WindowTitle::new("", ""), jobs: None, search: None };
        header.widget.set_title_widget(Some(&header.title));

        // Both ends are planned outermost first, which is how both are packed.
        for item in &*window.header_bar.start {
            if let Some(control) = header.control(plan, window, item, wording, store, reports, width) {
                header.widget.pack_start(&control);
            }
        }
        for item in &*window.header_bar.end {
            if let Some(control) = header.control(plan, window, item, wording, store, reports, width) {
                header.widget.pack_end(&control);
            }
        }
        header
    }

    /// The title, for a window that shows `document` or nothing.
    pub(crate) fn title_of(plan: &GnomeWindowPlan, document: Option<&str>, application: &str, wording: GnomeWording) -> String {
        match &plan.header_bar.title {
            GnomeWindowTitle::DocumentElseApplication => document.unwrap_or(application).to_owned(),
            GnomeWindowTitle::Fixed(label) | GnomeWindowTitle::OverTheDocument { title: label, .. } => wording.plain(label),
        }
    }

    #[expect(clippy::too_many_arguments, reason = "what a window has, handed through")]
    fn control(&mut self, plan: &'static GnomePlan, window: &GnomeWindowPlan, item: &GnomeHeaderItem, wording: GnomeWording, store: &StoreHandle, reports: &GnomeJobReports, width: &GnomeWindowWidth) -> Option<gtk::Widget> {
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
                let jobs = GnomeJobsButton::new(menu_button(item, &words), GnomeJobWords { plan, wording }, store, reports);
                let button = jobs.widget().clone();
                self.jobs = Some(jobs);
                button.upcast()
            }
            GnomeHeaderControl::SearchToggle { action, part: _ } => {
                // It names no action: GTK would press it for the click, and not for the bar that opens by typing.
                let button = gtk::ToggleButton::builder().sensitive(false).build();
                match item.face {
                    GnomeHeaderFace::Icon => button.set_icon_name(&item.icon.0),
                    GnomeHeaderFace::IconAndLabel => button.set_child(Some(&icon_and_label(item, &words))),
                }
                self.search = Some((button.clone(), action));
                button.upcast()
            }
        };
        control.set_tooltip_text(Some(&words));
        control.update_property(&[gtk::accessible::Property::Label(&words)]);

        // Who else shows and hides it is the button for jobs, which is there at every width and always sensitive.
        let (shown_when, goes) = (item.shown_when, item.when_disabled == GnomeWhenDisabled::Hidden);
        if goes || shown_when != GnomePlanCondition::Always {
            let width_now = width.clone();
            let show = move |control: &gtk::Widget| {
                // GTK makes a button as sensitive as its action, whether or not it is shown.
                control.set_visible(width_now.holds(shown_when) && (!goes || control.get_sensitive()));
            };
            let (weak, again) = (control.downgrade(), show.clone());
            width.follow(move |_| {
                if let Some(control) = weak.upgrade() {
                    again(&control);
                }
            });
            control.connect_sensitive_notify(show);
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
            match planned {
                GnomeMenuEntry::Item(planned) => append_item(&section, plan, planned, wording),
                GnomeMenuEntry::Submenu(planned) => {
                    let submenu = gio::Menu::new();
                    for planned in &*planned.sections {
                        let section = gio::Menu::new();
                        planned.items.iter().for_each(|item| append_item(&section, plan, item, wording));
                        submenu.append_section(None, &section);
                    }
                    let opener = gio::MenuItem::new_submenu(Some(&wording.with_mnemonic(&planned.label)), &submenu);
                    // GTK makes what opens a submenu as sensitive as its action, if it has one, and does nothing else with that
                    // (`gtk_menu_tracker_item_new`, `gtk_menu_section_box_insert_func`, 4.24.1).
                    let stays = planned.sections.iter().flat_map(|section| section.items.iter()).find(|item| item.when_disabled == GnomeWhenDisabled::Insensitive);
                    if let Some((name, _)) = stays.and_then(|item| resolve_command(plan, item.command)) {
                        opener.set_detailed_action(&name);
                    }
                    section.append_item(&opener);
                }
            }
        }
        let label = planned.label.as_ref().map(|label| wording.plain(label));
        model.append_section(label.as_deref(), &section);
    }
    model
}

fn append_item(section: &gio::Menu, plan: &GnomePlan, planned: &GnomeMenuItem, wording: GnomeWording) {
    let Some((name, label)) = resolve_command(plan, planned.command) else { return };
    let item = gio::MenuItem::new(Some(&wording.with_mnemonic(label)), Some(&name));
    match planned.when_disabled {
        GnomeWhenDisabled::Insensitive => {}
        GnomeWhenDisabled::Hidden => item.set_attribute_value("hidden-when", Some(&"action-disabled".to_variant())),
    }
    section.append_item(&item);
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
        let named = |item: &GnomeMenuItem| {
            let (name, label) = resolve_command(plan, item.command).expect("planned");
            // GIO takes a detailed name apart.
            (name.split("::").next().unwrap_or_default().to_owned(), wording.with_mnemonic(label))
        };
        let entry = |entry: &GnomeMenuEntry| match entry {
            GnomeMenuEntry::Item(item) => named(item),
            // It has an action to be as sensitive as.
            GnomeMenuEntry::Submenu(submenu) => ("win.sort-direction".to_owned(), wording.with_mnemonic(&submenu.label)),
        };
        let expected: Vec<Vec<_>> = planned.sections.iter().map(|section| section.items.iter().map(entry).collect()).collect();
        assert_eq!(made, expected);
        assert_eq!(made[0][0].0, "app.open");
    }

    /// An item is marked by what it gives, and goes with its column.
    #[test]
    fn a_submenu_has_its_sections_and_each_item_its_target() {
        let plan = &toy_plans::written::GNOME_PLAN;
        let planned = plan.windows[0].primary_menu.as_ref().expect("the toy's browser has a primary menu");
        let menu = menu_model(plan, planned, GnomeWording { phrases: &[], messages: &[] });
        let sections = (0..menu.n_items()).filter_map(|at| menu.item_link(at, "section"));
        let submenu = sections.flat_map(|section| (0..section.n_items()).filter_map(|at| section.item_link(at, "submenu")).collect::<Vec<_>>()).next().expect("there is one");

        let text = |model: &gio::MenuModel, at, attribute| model.item_attribute_value(at, attribute, None).and_then(|value| value.get::<String>()).unwrap_or_default();
        let read: Vec<Vec<_>> = (0..submenu.n_items())
            .map(|at| submenu.item_link(at, "section").expect("it is made of sections"))
            .map(|section| (0..section.n_items()).map(|at| ["action", "target", "hidden-when"].map(|attribute| text(&section, at, attribute))).collect())
            .collect();
        let expected = [
            vec![["win.sort-by-name", "name", "action-disabled"], ["win.sort-by-scan-size", "scan-size", "action-disabled"]],
            vec![["win.sort-direction", "ascending", ""], ["win.sort-direction", "descending", ""]],
        ];
        assert_eq!(read, expected);

        // What opens it can be used when the directions can, which stay in it otherwise: the columns go.
        let opener = (0..menu.n_items()).filter_map(|at| menu.item_link(at, "section")).find_map(|section| (0..section.n_items()).find(|at| section.item_link(*at, "submenu").is_some()).map(|at| (section, at)));
        let (section, at) = opener.expect("something opens it");
        assert_eq!(["action", "target"].map(|attribute| text(&section, at, attribute)), ["win.sort-direction", "ascending"]);
    }
}
