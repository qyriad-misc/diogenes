//! The dialogs that show something and ask nothing.

use adw::prelude::*;
use diogenes_plan::gnome::GnomePlan;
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
/// action, which has them from the plan.
pub(crate) fn present_shortcuts(plan: &GnomePlan, wording: GnomeWording, parent: Option<&adw::ApplicationWindow>) {
    let dialog = adw::ShortcutsDialog::new();
    for planned in &*plan.shortcuts_dialog.sections {
        let section = adw::ShortcutsSection::new(Some(&wording.plain(&planned.title)));
        for command in &*planned.items {
            if let Some((name, label)) = resolve_command(plan, *command) {
                section.add(adw::ShortcutsItem::from_action(&wording.plain(label), &name));
            }
        }
        dialog.add(section);
    }
    dialog.present(parent);
}
