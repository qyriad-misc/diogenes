//! Every label and message of a plan, to find the ones whose words nobody wrote.

use diogenes_plan::macos::{
    MacosAlertPlan, MacosBeforeConsequence, MacosGatheringPanel, MacosMenuItem, MacosMenuPlan, MacosPartRealisation, MacosPlan, MacosWindowKind,
};
use diogenes_plan::{IdiomDiagnostic, PlanLabel, PlanMessage};
use diogenes_ui_model::AppDefinition;

/// A diagnostic for each phrase and message that is named and not declared.
pub(crate) fn wording_in(plan: &MacosPlan, definition: &AppDefinition) -> Vec<IdiomDiagnostic> {
    let (labels, messages) = everything_said(plan);
    let phrases = labels.iter().filter_map(|label| label.undeclared_phrase(definition.phrases)).map(|key| IdiomDiagnostic::UndeclaredPhrase { key });
    let messages = messages.iter().filter_map(|told| told.undeclared_message(definition.messages)).map(|key| IdiomDiagnostic::UndeclaredMessage { key });

    let mut missing = Vec::new();
    for diagnostic in phrases.chain(messages) {
        if !missing.contains(&diagnostic) {
            missing.push(diagnostic);
        }
    }
    missing
}

pub(crate) fn everything_said(plan: &MacosPlan) -> (Vec<&PlanLabel>, Vec<&PlanMessage>) {
    let mut labels: Vec<&PlanLabel> = Vec::new();
    let mut messages: Vec<&PlanMessage> = Vec::new();

    labels.extend(plan.actions.iter().map(|action| &action.label));
    labels.extend(plan.jobs.iter().map(|job| &job.activity));
    labels.extend(plan.automation.app_intents.iter().map(|intent| &intent.title));
    for menu in plan.menu_bar.menus.iter() {
        in_menu(menu, &mut labels);
    }

    for window in plan.windows.iter() {
        if let MacosWindowKind::Auxiliary { title } = &window.kind {
            labels.push(title);
        }
        labels.extend(window.toolbar.iter().flat_map(|toolbar| toolbar.allowed_items.iter()).map(|item| &item.label));
        for part in window.parts.iter() {
            match &part.realised_as {
                MacosPartRealisation::Table(table) => labels.extend(table.columns.iter().map(|column| &column.title)),
                MacosPartRealisation::Placeholder(page) => {
                    labels.push(&page.heading);
                    messages.extend(&page.explanation);
                }
                MacosPartRealisation::Notice(notice) => messages.push(&notice.message),
                MacosPartRealisation::ToolbarSearchField
                | MacosPartRealisation::PathBar
                | MacosPartRealisation::Inspector
                | MacosPartRealisation::FactGrid
                | MacosPartRealisation::HandWritten
                | MacosPartRealisation::NotRealisedHere => {}
            }
        }
    }

    for gathering in plan.gathering.iter() {
        let rows = match &gathering.panel {
            MacosGatheringPanel::OpenPanel { prompt, accessory_rows, .. } | MacosGatheringPanel::SavePanel { prompt, accessory_rows, .. } => {
                labels.push(prompt);
                accessory_rows
            }
            MacosGatheringPanel::Form { heading, rows, accept_label, cancel_label } => {
                labels.extend([heading, accept_label, cancel_label]);
                rows
            }
        };
        labels.extend(rows.iter().map(|row| &row.label));
    }

    for (_, alert) in alerts_of(plan) {
        labels.push(&alert.message_text);
        labels.extend(alert.buttons.iter().map(|button| &button.label));
        messages.extend(&alert.informative_text);
    }

    (labels, messages)
}

fn in_menu<'a>(menu: &'a MacosMenuPlan, labels: &mut Vec<&'a PlanLabel>) {
    labels.push(&menu.title);
    for item in menu.items.iter() {
        match &item.item {
            MacosMenuItem::Catalog(catalog) => labels.push(&catalog.label),
            MacosMenuItem::Submenu(menu) => in_menu(menu, labels),
            MacosMenuItem::Action(_) | MacosMenuItem::Separator => {}
        }
    }
}

/// Every alert, and the wire id of what it is about.
pub(crate) fn alerts_of(plan: &MacosPlan) -> Vec<(&'static str, &MacosAlertPlan)> {
    let questions = plan.questions.iter().map(|question| (question.question.0, &question.alert));
    let consequences = plan.consequences.iter().filter_map(|consequence| match &consequence.before {
        MacosBeforeConsequence::Ask(alert) => Some((consequence.action.0, alert)),
        MacosBeforeConsequence::ProceedWithoutAsking => None,
    });
    questions.chain(consequences).collect()
}
