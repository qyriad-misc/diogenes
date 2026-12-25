//! Every label and message of a plan, to find the ones whose words nobody wrote.

use diogenes_plan::windows::{
    WindowsBandPlan, WindowsBeforeConsequence, WindowsCaption, WindowsFileTypes, WindowsGatheringStep, WindowsPartRealisation, WindowsPlan,
    WindowsPromptPlan,
};
use diogenes_plan::{IdiomDiagnostic, PlanLabel, PlanMessage};
use diogenes_ui_model::AppDefinition;

/// A diagnostic for each phrase and message that is named and not declared.
pub(crate) fn wording_in(plan: &WindowsPlan, definition: &AppDefinition) -> Vec<IdiomDiagnostic> {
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

fn everything_said(plan: &WindowsPlan) -> (Vec<&PlanLabel>, Vec<&PlanMessage>) {
    let mut labels: Vec<&PlanLabel> = Vec::new();
    let mut messages: Vec<&PlanMessage> = Vec::new();

    labels.extend(plan.actions.iter().map(|action| &action.label));
    labels.extend(plan.jobs.iter().map(|job| &job.activity));

    for scene in plan.scenes.iter() {
        if let WindowsCaption::Fixed(title) = &scene.caption {
            labels.push(title);
        }
        labels.extend(scene.frame.classic_menu_bar.iter().map(|menu| &menu.title));
        for band in scene.frame.bands.iter() {
            match band {
                WindowsBandPlan::Collection(collection) => labels.extend(collection.columns.iter().map(|column| &column.title)),
                WindowsBandPlan::Status(status) => {
                    labels.extend([&status.items.one, &status.items.other, &status.selected.one, &status.selected.other]);
                }
                WindowsBandPlan::Commands(_) | WindowsBandPlan::WholeClient => {}
            }
        }
        for part in scene.parts.iter() {
            match &part.realised_as {
                WindowsPartRealisation::SearchBox { placeholder } => labels.push(placeholder),
                WindowsPartRealisation::Placeholder(page) => {
                    labels.push(&page.heading);
                    messages.extend(&page.explanation);
                }
                WindowsPartRealisation::InfoBar(bar) => messages.push(&bar.message),
                WindowsPartRealisation::CollectionBand
                | WindowsPartRealisation::BreadcrumbBar
                | WindowsPartRealisation::DetailsPane { .. }
                | WindowsPartRealisation::FactRows
                | WindowsPartRealisation::HandWritten
                | WindowsPartRealisation::NotRealisedHere => {}
            }
        }
    }

    for step in plan.gathering.iter().flat_map(|gathering| gathering.steps.iter()) {
        match step {
            WindowsGatheringStep::FileDialog(dialog) => {
                labels.extend([&dialog.title, &dialog.accept_label]);
                if let WindowsFileTypes::Documents { label, all_files_label, .. } = &dialog.offers {
                    labels.extend([label, all_files_label]);
                }
            }
            WindowsGatheringStep::Form(form) => {
                labels.extend([&form.heading, &form.accept_label, &form.cancel_label]);
                labels.extend(form.rows.iter().map(|row| &row.label));
            }
        }
    }

    for (_, prompt) in prompts_of(plan) {
        labels.push(&prompt.heading);
        labels.extend(prompt.buttons.iter().map(|button| &button.label));
        messages.extend(&prompt.body);
    }

    (labels, messages)
}

/// Every prompt, and the wire id of what it is about.
pub(crate) fn prompts_of(plan: &WindowsPlan) -> Vec<(&'static str, &WindowsPromptPlan)> {
    let questions = plan.questions.iter().map(|question| (question.question.0, &question.prompt));
    let consequences = plan.consequences.iter().filter_map(|consequence| match &consequence.before {
        WindowsBeforeConsequence::Ask(prompt) => Some((consequence.action.0, prompt)),
        WindowsBeforeConsequence::ProceedWithoutAsking => None,
    });
    questions.chain(consequences).collect()
}
