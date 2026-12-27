//! Where in each plan an action can be put, and which are there.
//!
//! The one thing here that has to be told about the plan types: that
//! `GnomeHeaderBarPlan::start` is "the start of the header bar". A test holds every
//! row to a field that exists; a new surface needs a row, and until it has one
//! `--explain` still lists its nodes and only leaves it out of the first sentence.

use diogenes_ui_model::Platform;

use super::platforms::ResolvedPlatform;
use super::tree::{PlanNode, PlanValue};

#[derive(Debug)]
pub struct SurfaceKind {
    pub platform: Platform,
    /// The struct it is a field of, and the field.
    pub of: &'static str,
    pub field: &'static str,
    /// As in prose, after "in" or "on".
    pub name: &'static str,
    /// The second part of the ids of the rules about it: `kde.<this>.…`.
    pub rules: &'static str,
}

impl SurfaceKind {
    /// Whether it holds as many commands as there are, so that one not being there is
    /// worth a word. A placeholder has the one button it was declared with.
    pub fn is_a_list(&self) -> bool {
        !matches!(self.field, "activation" | "button" | "way_past" | "empty_start" | "tool_bar_menu" | "allowed_items")
    }
}

const fn surface(platform: Platform, of: &'static str, field: &'static str, name: &'static str, rules: &'static str) -> SurfaceKind {
    SurfaceKind { platform, of, field, name, rules }
}

const SURFACES: &[SurfaceKind] = &[
    surface(Platform::Gnome, "GnomeHeaderBarPlan", "start", "the header bar, at its start", "header"),
    surface(Platform::Gnome, "GnomeHeaderBarPlan", "end", "the header bar, at its end", "header"),
    surface(Platform::Gnome, "GnomeWindowPlan", "primary_menu", "the primary menu", "menu"),
    surface(Platform::Gnome, "GnomeColumnViewPlan", "context_menu", "the context menu", "context-menu"),
    surface(Platform::Gnome, "GnomeColumnViewPlan", "activation", "what opening an item of the list does", "collection"),
    surface(Platform::Gnome, "GnomeStatusPagePlan", "button", "the button of a placeholder page", "placeholder"),
    surface(Platform::Gnome, "GnomeUnreadablePlan", "button", "the button of the page for a document that could not be read", "placeholder"),
    surface(Platform::Gnome, "GnomeUnreadablePlan", "way_past", "the second button of the page for a document that could not be read, if there is a way past", "placeholder"),
    surface(Platform::Gnome, "GnomeBannerPlan", "button", "the button of a banner", "part"),
    surface(Platform::Gnome, "GnomePlan", "shortcuts_dialog", "the shortcuts dialog", "shortcuts"),

    surface(Platform::Kde, "KdeXmlGuiPlan", "menu_bar", "the menu bar", "menu"),
    surface(Platform::Kde, "KdeXmlGuiPlan", "tool_bars", "the toolbar", "toolbar"),
    surface(Platform::Kde, "KdeCustomAction", "tool_bar_menu", "what drops down from a button of the toolbar", "toolbar"),
    surface(Platform::Kde, "KdeXmlGuiPlan", "hamburger_menu", "the hamburger menu", "hamburger"),
    surface(Platform::Kde, "KdeTreeViewPlan", "context_menu", "the context menu", "context-menu"),
    surface(Platform::Kde, "KdeTreeViewPlan", "activation", "what opening an item of the list does", "collection"),
    surface(Platform::Kde, "KdeWelcomePagePlan", "button", "the button of the welcome page", "placeholder"),
    surface(Platform::Kde, "KdeUnreadablePlan", "button", "the button of the message about a document that could not be read", "part"),
    surface(Platform::Kde, "KdeUnreadablePlan", "way_past", "the second button of the message about a document that could not be read, if there is a way past", "part"),
    surface(Platform::Kde, "KdeMessageWidgetPlan", "button", "the button of a message widget", "part"),

    surface(Platform::Macos, "MacosPlan", "menu_bar", "the menu bar", "menu"),
    surface(Platform::Macos, "MacosToolbarPlan", "default_items", "the toolbar", "toolbar"),
    surface(Platform::Macos, "MacosToolbarPlan", "allowed_items", "what somebody can put on the toolbar", "toolbar"),
    surface(Platform::Macos, "MacosTablePlan", "context_menu", "the context menu", "context"),
    surface(Platform::Macos, "MacosTablePlan", "activation", "what opening an item of the list does", "collection"),
    surface(Platform::Macos, "MacosPlaceholderPlan", "button", "the button of a placeholder", "part"),
    surface(Platform::Macos, "MacosNoticePlan", "button", "the button of a notice", "part"),
    surface(Platform::Macos, "MacosUnreadablePlan", "way_past", "the second button of the alert about a document that could not be read, if there is a way past", "part"),
    surface(Platform::Macos, "MacosPlan", "empty_start", "what the app starts with when nothing is open", "start"),

    surface(Platform::Windows, "WindowsCommandBandPlan", "primary", "the command bar", "command-bar"),
    surface(Platform::Windows, "WindowsCommandBandPlan", "secondary", "the command bar's overflow", "command-bar"),
    surface(Platform::Windows, "WindowsCollectionBandPlan", "context_flyout", "the context menu", "flyout"),
    surface(Platform::Windows, "WindowsCollectionBandPlan", "activation", "what opening an item of the list does", "collection"),
    surface(Platform::Windows, "WindowsPlaceholderPlan", "button", "the button of a placeholder", "placeholder"),
    surface(Platform::Windows, "WindowsInfoBarPlan", "button", "the button of an InfoBar", "part"),
    surface(Platform::Windows, "WindowsUnreadablePlan", "button", "the button of the InfoBar about a document that could not be read", "part"),
    surface(Platform::Windows, "WindowsUnreadablePlan", "way_past", "the button of the InfoBar about a document that could not be read, if there is a way past", "part"),
    surface(Platform::Windows, "WindowsFramePlan", "classic_menu_bar", "the classic menu bar (only with --windows-chrome=classic)", "classic-menu"),
];

/// What an entry of a surface is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlacedCommand {
    /// A declared action.
    Declared(String),
    /// Something the platform supplies and nobody declared (0001 D4.6).
    Catalog(String),
}

/// One surface of one plan, with what is on it in its order.
#[derive(Debug)]
pub struct PlannedSurface {
    pub kind: &'static SurfaceKind,
    pub commands: Vec<PlacedCommand>,
}

/// Every surface the plan has, those of a kind taken together, in the table's order.
pub fn surfaces_of(resolved: &ResolvedPlatform) -> Vec<PlannedSurface> {
    let names = PlacedNames { kde: KdeNames::of(&resolved.tree), macos_toolbar: macos_toolbar_items(&resolved.tree) };
    let of_platform = SURFACES.iter().filter(|kind| kind.platform == resolved.platform);
    of_platform
        .filter_map(|kind| {
            let mut is_there = false;
            let mut commands = Vec::new();
            resolved.tree.every_node(&mut |node| {
                if node.type_name == kind.of && let Some(surface) = node.field(kind.field) {
                    is_there = true;
                    // An item that is allowed has its name and its action, and is one.
                    let is_named_twice = |node: &PlanNode| kind.field == "allowed_items" && node.type_name == "MacosToolbarItemIdentifier";
                    surface.every_node(&mut |node| commands.extend(command_named(node, &names).filter(|_| !is_named_twice(node))));
                }
            });
            is_there.then_some(PlannedSurface { kind, commands })
        })
        .collect()
}

/// The command this node names, if naming one is what it does.
fn command_named(node: &PlanNode, names: &PlacedNames) -> Option<PlacedCommand> {
    let name = || node.newtype().and_then(PlanValue::as_name).map(str::to_owned);
    match node.type_name.as_str() {
        "ActionId" => name().map(PlacedCommand::Declared),
        // By default a toolbar has only what is named here, and what is allowed besides says what each name is.
        "MacosToolbarItemIdentifier" if node.variant.as_deref() == Some("Own") => {
            let identifier = node.fields.first()?.1.as_name()?;
            names.macos_toolbar.iter().find(|(known, _)| known == identifier).map(|(_, action)| PlacedCommand::Declared(action.clone()))
        }
        "KdeActionName" => name().map(|name| match names.kde.action_called(&name) {
            Some(action) => PlacedCommand::Declared(action.to_owned()),
            None => PlacedCommand::Catalog(name),
        }),
        "GnomeCommand" if node.variant.as_deref() == Some("Catalog") => catalog_word(&node.fields.first()?.1),
        "MacosCatalogItemPlan" => catalog_word(node.field("item")?),
        "WindowsCommandBarItem" if node.variant.as_deref() == Some("Catalog") => catalog_word(&node.fields.first()?.1),
        "WindowsCommandMenuItem" if node.variant.as_deref() == Some("Catalog") => catalog_word(&node.fields.first()?.1),
        "WindowsClassicMenuItem" if node.variant.as_deref() == Some("Catalog") => catalog_word(node.field("command")?),
        _ => None,
    }
}

/// `SortBy size`: a command about a list, without which list, since a window has one.
pub fn command_with_its_column(node: &PlanNode) -> Option<String> {
    let about = match node.fields.get(1).map(|(_, value)| value) {
        Some(PlanValue::Word(word)) => Some(word.as_str()),
        Some(value) => value.as_name(),
        None => None,
    };
    Some([node.variant.as_deref(), about].into_iter().flatten().collect::<Vec<_>>().join(" ")).filter(|command| !command.is_empty())
}

fn catalog_word(value: &PlanValue) -> Option<PlacedCommand> {
    match value {
        PlanValue::Word(word) => Some(PlacedCommand::Catalog(word.clone())),
        PlanValue::Node(node) => command_with_its_column(node).map(PlacedCommand::Catalog),
        _ => None,
    }
}

/// What stands for an action where that is not its wire id.
#[derive(Debug)]
struct PlacedNames {
    kde: KdeNames,
    /// The identifier of an item, and its action. The search field has none.
    macos_toolbar: Vec<(String, String)>,
}

fn macos_toolbar_items(plan: &PlanValue) -> Vec<(String, String)> {
    let mut items = Vec::new();
    plan.every_node(&mut |node| {
        if node.type_name == "MacosToolbarItemPlan"
            && let Some(identifier) = node.field("identifier").and_then(PlanValue::as_node).and_then(|identifier| identifier.fields.first()?.1.as_name())
            && let Some(control) = node.field("control").and_then(PlanValue::as_node).filter(|control| control.variant.as_deref() == Some("Button"))
            && let Some(action) = control.fields.first().and_then(|(_, action)| action.as_name())
        {
            items.push((identifier.to_owned(), action.to_owned()));
        }
    });
    items
}

/// KDE's menus and toolbars name an action as its collection does, `file_open`; the
/// other three plans use its wire id throughout.
#[derive(Debug, Default)]
pub struct KdeNames {
    /// The wire id, and the name.
    of: Vec<(String, String)>,
}

impl KdeNames {
    pub fn of(plan: &PlanValue) -> Self {
        let mut names = Self::default();
        plan.every_node(&mut |node| {
            if node.type_name == "KdeActionPlan"
                && let Some(action) = node.field("action").and_then(PlanValue::as_name)
                && let Some(name) = node.field("name").and_then(PlanValue::as_name)
            {
                names.of.push((action.to_owned(), name.to_owned()));
            }
        });
        names
    }

    fn action_called(&self, name: &str) -> Option<&str> {
        self.of.iter().find(|(_, called)| called == name).map(|(action, _)| action.as_str())
    }

    pub fn name_of(&self, action: &str) -> Option<&str> {
        self.of.iter().find(|(wire_id, _)| wire_id == action).map(|(_, name)| name.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_surface_is_a_field_of_a_plan_type() {
        for kind in SURFACES {
            let module = match kind.platform {
                Platform::Gnome => include_str!("../../../crates/diogenes-plan/src/gnome.rs"),
                Platform::Kde => include_str!("../../../crates/diogenes-plan/src/kde.rs"),
                Platform::Macos => include_str!("../../../crates/diogenes-plan/src/macos.rs"),
                Platform::Windows => include_str!("../../../crates/diogenes-plan/src/windows.rs"),
            };
            let module = syn::parse_file(module).expect("the plan types are Rust");
            let has_it = module.items.iter().any(|item| match item {
                syn::Item::Struct(declared) if declared.ident == kind.of => {
                    declared.fields.iter().any(|field| field.ident.as_ref().is_some_and(|name| name == kind.field))
                }
                _ => false,
            });
            assert!(has_it, "{}::{} is not in the plan types any more: correct its row in `SURFACES`", kind.of, kind.field);
        }
    }

    /// It has no button of its own on KDE's toolbar, and is one click away from it all the same.
    #[test]
    fn what_drops_down_from_a_button_is_somewhere() {
        let dropped = PlacedCommand::Declared("extract-to".to_owned());
        let places: Vec<_> = surfaces_of(&ResolvedPlatform::of(Platform::Kde)).into_iter().filter(|surface| surface.commands.contains(&dropped)).map(|surface| surface.kind.field).collect();
        assert_eq!(places, ["menu_bar", "tool_bar_menu", "context_menu"]);
    }

    /// What somebody could put there is not there.
    #[test]
    fn a_toolbar_of_macos_has_what_it_has_by_default() {
        let on = |field| {
            let surfaces = surfaces_of(&ResolvedPlatform::of(Platform::Macos));
            surfaces.into_iter().find(|surface| surface.kind.field == field).expect("the plan has a toolbar").commands
        };
        let declared = |action: &str| PlacedCommand::Declared(action.to_owned());
        let (shown, allowed) = (on("default_items"), on("allowed_items"));
        assert_eq!(shown, [declared("extract-all")]);
        assert!(allowed.contains(&declared("properties")) && allowed.contains(&declared("extract-all")), "{allowed:?}");
        let mut each = allowed.clone();
        each.dedup();
        assert_eq!(each, allowed, "each is told once");
    }

    /// The question the whole project turns on, asked of the plans.
    #[test]
    fn open_is_where_each_platform_wants_it() {
        let places = |platform| -> Vec<&str> {
            let open = PlacedCommand::Declared("open".to_owned());
            surfaces_of(&ResolvedPlatform::of(platform)).iter().filter(|surface| surface.commands.contains(&open)).map(|surface| surface.kind.name).collect()
        };
        assert!(places(Platform::Gnome).contains(&"the header bar, at its start"));
        assert!(places(Platform::Kde).contains(&"the toolbar") && places(Platform::Kde).contains(&"the menu bar"));
        assert!(places(Platform::Macos).contains(&"the menu bar") && !places(Platform::Macos).contains(&"the toolbar"));
        assert!(places(Platform::Windows).contains(&"the command bar"));
    }
}
