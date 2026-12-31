//! The dialogs that show something and ask nothing.

use adw::prelude::*;
use diogenes_plan::gnome::{GnomePlan, GnomeShortcutKeys};
use diogenes_ui_model::AppDefinition;
use gtk::glib;

use crate::actions::resolve_command;
use crate::wording::GnomeWording;

/// The `AdwAboutDialog`, from the declared identity (0002 D6.1).
///
/// The licence is shown as the SPDX expression it is declared as. GTK knows some licences by
/// name and has text for them; which of those the expression means would be a guess, and
/// the EUPL is not one of them.
pub(crate) fn present_about(definition: &AppDefinition, parent: Option<&adw::ApplicationWindow>) {
    let identity = definition.identity;
    let dialog = adw::AboutDialog::builder()
        .application_name(identity.display_name)
        .application_icon(identity.id)
        .version(identity.version)
        .comments(glib::markup_escape_text(identity.summary))
        .website(identity.website)
        .issue_url(identity.issue_tracker)
        .copyright(identity.copyright)
        .license(glib::markup_escape_text(identity.licence))
        .developers(identity.credits)
        .build();
    dialog.present(parent);
}

/// The `AdwShortcutsDialog`, from the plan (0010 D1.3). Each item takes its keys from its
/// action, which has them from the plan; those of a list have none.
pub(crate) fn present_shortcuts(plan: &GnomePlan, wording: GnomeWording, parent: Option<&adw::ApplicationWindow>) {
    let dialog = adw::ShortcutsDialog::new();
    for planned in &*plan.shortcuts_dialog.sections {
        let section = adw::ShortcutsSection::new(Some(&wording.plain(&planned.title)));
        for item in &*planned.items {
            let title = wording.plain(&item.title);
            match &item.keys {
                GnomeShortcutKeys::OfCommand(command) => {
                    if let Some((name, _)) = resolve_command(plan, *command) {
                        section.add(adw::ShortcutsItem::from_action(&title, &name));
                    }
                }
                GnomeShortcutKeys::OfTheList { accelerators, because: _ } => {
                    let keys: Vec<&str> = accelerators.iter().map(|accelerator| &*accelerator.0).collect();
                    // As it reads several.
                    section.add(adw::ShortcutsItem::new(&title, &keys.join(" ")));
                }
            }
        }
        dialog.add(section);
    }
    dialog.present(parent);
}
