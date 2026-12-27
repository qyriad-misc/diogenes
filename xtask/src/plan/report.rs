//! `cargo xtask plan --report`: what the four plans come to, and what they rest on
//! (0001 D3.4, D5; 0002 D10.3).

use std::fmt::Write;

use diogenes_ui_model::AppDefinition;

use super::explain::rules_on_nodes;
use super::platforms::{PlatformRule, ResolvedPlatform};
use super::surfaces::{PlacedCommand, surfaces_of};
use super::tree::PlanValue;

pub fn report(resolved: &[ResolvedPlatform], definition: &AppDefinition) -> String {
    let mut report = summary(resolved);
    for platform in resolved {
        report.push('\n');
        report.push_str(&of_platform(platform, definition));
    }
    report.push_str(
        "\n\
         A rule \"without a source\" is our own choice, and says what it follows instead.\n\
         A rule that \"no node names\" has not been called for by anything declared, or it left something out, or it decided a\n\
         detail (wording, a key) of a node that names another rule. The plan cannot say which. Ask about any rule by its id:\n\
         `cargo xtask plan --explain <platform> <rule-id>`.\n",
    );
    report
}

/// The numbers side by side.
fn summary(resolved: &[ResolvedPlatform]) -> String {
    type Count = fn(&ResolvedPlatform) -> usize;
    let rows: &[(&str, Count)] = &[
        ("rules", |platform| platform.rules.len()),
        ("  without a source", |platform| unsourced(platform).len()),
        ("  named by a node", |platform| rules_on_nodes(&platform.tree).len()),
        ("    of these, without a source", |platform| {
            let named = rules_on_nodes(&platform.tree);
            unsourced(platform).iter().filter(|rule| named.iter().any(|named| named == rule.id)).count()
        }),
        ("overrides", |platform| platform.overrides.iter().filter(|change| !change.is_authored).count()),
        ("authored fragments", |platform| platform.overrides.iter().filter(|change| change.is_authored).count()),
        ("hand-written regions", |platform| parts_realised_as(platform, "HandWritten").len()),
        ("parts not realised there", |platform| parts_realised_as(platform, "NotRealisedHere").len()),
        ("items with no action behind them", |platform| catalog_items(platform)),
    ];

    let mut summary = format!("{:<34}", "");
    resolved.iter().for_each(|platform| summary.push_str(&format!("{:>12}", platform.name)));
    summary.push('\n');
    for (what, count) in rows {
        let _ = write!(summary, "{what:<34}");
        resolved.iter().for_each(|platform| summary.push_str(&format!("{:>12}", count(platform))));
        summary.push('\n');
    }
    summary
}

fn of_platform(platform: &ResolvedPlatform, definition: &AppDefinition) -> String {
    let mut report = format!("{}\n", platform.name);

    let offered = |is_offered: bool| -> Vec<&str> {
        definition.actions.iter().filter(|action| action.offered_on.contains(platform.platform) == is_offered).map(|action| action.id.0).collect()
    };
    let _ = writeln!(report, "  offers {} of {} actions: {}", offered(true).len(), definition.actions.len(), offered(true).join(", "));
    if !offered(false).is_empty() {
        let _ = writeln!(report, "    not these, by the definition: {}", offered(false).join(", "));
    }

    let _ = writeln!(report, "  where they are:");
    let surfaces = surfaces_of(platform);
    let width = surfaces.iter().map(|surface| surface.kind.name.chars().count()).max().unwrap_or(0);
    for surface in &surfaces {
        let declared: Vec<&str> = surface
            .commands
            .iter()
            .filter_map(|command| match command {
                PlacedCommand::Declared(action) => Some(action.as_str()),
                PlacedCommand::Catalog(_) => None,
            })
            .collect();
        let supplied = surface.commands.len() - declared.len();
        let supplied = match supplied {
            0 => String::new(),
            some => format!("{}{some} the platform wants there", if declared.is_empty() { "" } else { ", and " }),
        };
        let said = format!("{}{supplied}", declared.join(", "));
        let _ = writeln!(report, "    {:<width$}  {}", surface.kind.name, if said.is_empty() { "nothing" } else { &said });
    }

    if !platform.overrides.is_empty() {
        let _ = writeln!(report, "  where the app knows better:");
        for change in &platform.overrides {
            let kind = if change.is_authored { "written by hand" } else { "override" };
            let _ = writeln!(report, "    {kind} of {}, for {:?}: {}", change.supersedes, change.subject, change.reason);
        }
    }
    for (what, realised_as) in [("not realised there", "NotRealisedHere"), ("hand-written regions", "HandWritten")] {
        let parts = parts_realised_as(platform, realised_as);
        if !parts.is_empty() {
            let _ = writeln!(report, "  {what}: {}", parts.join(", "));
        }
    }

    let named = rules_on_nodes(&platform.tree);
    let (in_use, idle): (Vec<_>, Vec<_>) = unsourced(platform).into_iter().partition(|rule| named.iter().any(|named| named == rule.id));
    for (heading, rules) in [("without a source, and named by a node:", in_use), ("without a source, and no node names them:", idle)] {
        if rules.is_empty() {
            continue;
        }
        let _ = writeln!(report, "  rules {heading}");
        let width = rules.iter().map(|rule| rule.id.len()).max().unwrap_or(0);
        for rule in rules {
            let _ = writeln!(report, "    {:<width$}  {}", rule.id, without_preamble(rule.cites));
        }
    }

    // For a role the app gives to nothing, `<platform>.action.role-find` cannot apply, so it is not a riddle.
    let silent: Vec<&str> =
        platform.rules.iter().map(|rule| rule.id).filter(|id| !named.iter().any(|named| named == id) && !id.contains(".action.role-")).collect();
    let _ = writeln!(report, "  rules that no node names, roles apart ({}):", silent.len());
    let prefix = format!("{}.", platform.key);
    let mut line = String::new();
    for id in silent {
        let id = id.strip_prefix(&prefix).unwrap_or(id);
        if line.len() + id.len() > 108 {
            let _ = writeln!(report, "    {}", line.trim_end());
            line.clear();
        }
        line.push_str(id);
        line.push_str("  ");
    }
    if !line.is_empty() {
        let _ = writeln!(report, "    {}", line.trim_end());
    }
    report
}

fn unsourced(platform: &ResolvedPlatform) -> Vec<&PlatformRule> {
    platform.rules.iter().filter(|rule| !rule.is_sourced).collect()
}

/// How the idiom crates begin such a citation. Under a heading that says it already.
fn without_preamble(cites: &str) -> &str {
    cites.strip_prefix("no source found; ").unwrap_or(cites)
}

/// The parts that became this.
fn parts_realised_as(platform: &ResolvedPlatform, realisation: &str) -> Vec<String> {
    let mut parts = Vec::new();
    platform.tree.every_node(&mut |node| {
        if node.field("realised_as") == Some(&PlanValue::Word(realisation.to_owned())) {
            parts.extend(node.field("part").and_then(PlanValue::as_name).map(str::to_owned));
        }
    });
    parts
}

/// What the plan has and nobody declared (0001 D4.6; 0002 D10.3).
fn catalog_items(platform: &ResolvedPlatform) -> usize {
    let mut items = 0;
    platform.tree.every_node(&mut |node| {
        let is_one = matches!(node.type_name.as_str(), "GnomeCatalogActionPlan" | "KdeCatalogActionPlan" | "MacosCatalogItemPlan" | "WindowsCatalogCommandPlan");
        items += usize::from(is_one);
    });
    items
}
