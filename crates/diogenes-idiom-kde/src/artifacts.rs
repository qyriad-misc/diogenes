//! KDE's static artifacts (0001 D6; 0004 D1.3, D5.5).
//!
//! Each is a pure function of the plan and the definition, written beside
//! `plans/kde/plan.rs` from the same plan in memory (0001 D6.1). The one a
//! realiser loads, the KXMLGUI file, carries its own digest (0018 item 5).

use diogenes_plan::kde::{
    KdeActionName, KdeMenuItem, KdeMenuPlan, KdeMergePoint, KdePartRealisation, KdePlan, KdeRcFile, KdeToolBarItem, KdeToolBarPlan, KdeToolBarPriority, KdeWindowFrame,
    KdeXmlGuiPlan,
};
use diogenes_plan::{PlanDigest, PlanLabel, PlanMnemonicMarker, PlanSealedArtifact, render_label_with_mnemonic};
use diogenes_ui_model::{AppDefinition, PhraseDeclaration};

use crate::standards::{our_menus, our_tool_bar_entries};

/// `<component>ui.rc`: the menus and toolbars that KXmlGui merges into its own.
///
/// Holds only the entries the plan says are placed by our file
/// ([`KdeRcFile::Ours`](diogenes_plan::kde::KdeRcFile::Ours)): what `ui_standards.rc` places must not be placed twice
/// (0004 "Consequences").
///
/// `version` is the `version` attribute. It is neither in the definition nor in
/// the plan, but only in the checked-in file (0001 D6.4), so it has to be given,
/// and this is the one emitter with a third parameter (0018 item 3). `--check`
/// passes the checked-in file's version and compares the whole text. `--write`
/// does the same, and only if the two differ emits again with that version plus
/// one. The first version is 1.
///
/// The digest is in [`PlanDigest::XML_COMMENT`](diogenes_plan::PlanDigest::XML_COMMENT), put there by [`seal`](diogenes_plan::PlanDigest::seal),
/// so the realiser finds it with [`found_in_xml`](diogenes_plan::PlanDigest::found_in_xml).
///
/// A second window with menus is not in the file: there is one for each component,
/// and `resolve_kde` reports that.
pub fn emit_kde_xmlgui_rc(plan: &KdePlan, definition: &AppDefinition, version: u32) -> PlanSealedArtifact {
    PlanDigest::seal(&KdeRcWriter::new(definition.phrases).file(plan, definition.component, version))
}

/// `<component>.categories`: what KDebugSettings reads to offer the app's log by a name (`KdeLogPlan`). The form is that of
/// `ecm_qt_install_logging_categories`: the category, what it is called, and from which level on it writes if nobody has said.
///
/// Without a digest: nothing of ours reads it, and there is no more in it than two names.
pub fn emit_kde_logging_categories(plan: &KdePlan, definition: &AppDefinition) -> String {
    let (category, name) = (&plan.log.category, definition.identity.display_name);
    format!("# Generated from the application's definition by `cargo xtask plan`. Do not edit.\n\n{category} {name} DEFAULT_SEVERITY [INFO]\n")
}

/// Writes the file. The form is Ark's and Dolphin's: a `DOCTYPE`, a tab for each
/// level (<https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/ark_part.rc>).
#[derive(Debug)]
struct KdeRcWriter {
    phrases: &'static [PhraseDeclaration],
    lines: String,
    depth: usize,
}

impl KdeRcWriter {
    fn new(phrases: &'static [PhraseDeclaration]) -> Self {
        Self { phrases, lines: String::new(), depth: 0 }
    }

    fn file(mut self, plan: &KdePlan, component: &str, version: u32) -> String {
        let window = plan.windows.iter().find_map(|window| match &window.frame {
            KdeWindowFrame::XmlGuiWindow(gui) => Some((window, gui)),
            KdeWindowFrame::Dialog { .. } => None,
        });

        self.line(r#"<?xml version="1.0" encoding="UTF-8"?>"#);
        self.line(r#"<!DOCTYPE gui SYSTEM "kpartgui.dtd">"#);
        self.line("<!-- Generated from the application's definition by `cargo xtask plan`. Do not edit. -->");
        self.line(PlanDigest::XML_COMMENT);
        self.open(&format!(r#"gui name="{}" version="{version}""#, escaped(component)));
        if let Some((window, gui)) = window {
            let menus = our_menus(gui);
            if !menus.is_empty() {
                self.open("MenuBar");
                menus.iter().for_each(|menu| self.menu(menu));
                self.close("MenuBar");
            }
            for bar in gui.tool_bars.iter() {
                self.tool_bar(bar);
            }
            for part in window.parts.iter() {
                if let KdePartRealisation::TreeView(view) = &part.realised_as {
                    view.context_menu.iter().for_each(|menu| self.menu(menu));
                }
            }
            self.action_properties(gui);
        }
        self.close("gui");
        self.lines
    }

    fn line(&mut self, text: &str) {
        self.lines.extend(std::iter::repeat_n('\t', self.depth));
        self.lines.push_str(text);
        self.lines.push('\n');
    }

    fn open(&mut self, element: &str) {
        self.line(&format!("<{element}>"));
        self.depth += 1;
    }

    fn close(&mut self, element: &str) {
        self.depth -= 1;
        self.line(&format!("</{element}>"));
    }

    fn title(&mut self, title: Option<&PlanLabel>) {
        if let Some(title) = title {
            let text = render_label_with_mnemonic(title, self.phrases, PlanMnemonicMarker::Ampersand);
            self.line(&format!("<text>{}</text>", escaped(&text)));
        }
    }

    fn menu(&mut self, menu: &KdeMenuPlan) {
        self.open(&format!(r#"Menu name="{}""#, escaped(&menu.name)));
        self.title(menu.title.as_ref());
        for entry in menu.entries.iter() {
            match &entry.item {
                KdeMenuItem::Action(name) => match entry.placed_by {
                    KdeRcFile::OursAt(point) => self.action_at(name, point),
                    KdeRcFile::Ours | KdeRcFile::Standards => self.action(name),
                },
                KdeMenuItem::Separator => self.line("<Separator/>"),
                KdeMenuItem::Submenu(submenu) => self.menu(submenu),
            }
        }
        self.close("Menu");
    }

    fn action(&mut self, name: &KdeActionName) {
        self.line(&format!(r#"<Action name="{}"/>"#, escaped(&name.0)));
    }

    fn action_at(&mut self, name: &KdeActionName, point: KdeMergePoint) {
        let point = match point {
            KdeMergePoint::New => "new_merge",
        };
        self.line(&format!(r#"<Action name="{}" append="{point}"/>"#, escaped(&name.0)));
    }

    fn tool_bar(&mut self, bar: &KdeToolBarPlan) {
        let ours = our_tool_bar_entries(&bar.entries);
        if ours.is_empty() {
            return;
        }
        self.open(&format!(r#"ToolBar name="{}""#, escaped(&bar.name)));
        self.title(bar.title.as_ref());
        for entry in &ours {
            match &entry.item {
                KdeToolBarItem::Action { name, .. } => self.action(name),
                KdeToolBarItem::Separator => self.line("<Separator/>"),
                KdeToolBarItem::Spacer => self.line("<Spacer/>"),
            }
        }
        self.close("ToolBar");
    }

    /// `priority="0"` is `QAction::LowPriority`. Said of KDE's placements too: it is
    /// a property of the action, wherever it is.
    fn action_properties(&mut self, gui: &KdeXmlGuiPlan) {
        let entries = gui.tool_bars.iter().flat_map(|bar| bar.entries.iter());
        let of_low_priority: Vec<&KdeActionName> = entries
            .filter_map(|entry| match &entry.item {
                KdeToolBarItem::Action { name, priority: KdeToolBarPriority::Low } => Some(name),
                _ => None,
            })
            .collect();
        if of_low_priority.is_empty() {
            return;
        }
        self.open(r#"ActionProperties scheme="Default""#);
        for name in of_low_priority {
            self.line(&format!(r#"<Action name="{}" priority="0"/>"#, escaped(&name.0)));
        }
        self.close("ActionProperties");
    }
}

/// A text as it is written between tags or in a quoted attribute.
fn escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The introspection XML of the designed D-Bus interface, which a
/// `QDBusVirtualObject` returns (0004 D5.5).
///
/// # Panics
///
/// Always, until roadmap package M4.C writes it.
pub fn emit_kde_introspection_xml(plan: &KdePlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_kde_introspection_xml` is not written yet: roadmap package M4.C (docs/roadmap.md)")
}

/// The `.desktop` file: what Plasma shows, and which files the app opens.
///
/// A file it opens is announced as coming from the file manager, so the command
/// line in it says so (0012 C7.2).
///
/// # Panics
///
/// Always, until roadmap package M4.H writes it.
pub fn emit_kde_desktop_entry(plan: &KdePlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_kde_desktop_entry` is not written yet: roadmap package M4.H (docs/roadmap.md)")
}

/// The D-Bus activation `.service` file: how the bus starts the app.
///
/// # Panics
///
/// Always, until roadmap package M4.H writes it.
pub fn emit_kde_dbus_service(plan: &KdePlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_kde_dbus_service` is not written yet: roadmap package M4.H (docs/roadmap.md)")
}

/// The AppStream metainfo: what Discover shows, from the declared identity.
///
/// # Panics
///
/// Always, until roadmap package M4.H writes it.
pub fn emit_kde_metainfo(plan: &KdePlan, definition: &AppDefinition) -> String {
    let _ = (plan, definition);
    unimplemented!("`emit_kde_metainfo` is not written yet: roadmap package M4.H (docs/roadmap.md)")
}
