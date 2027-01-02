//! A `KdeMessageBoxPlan` as a `KMessageDialog`: before something is destroyed, for the app's own
//! questions, and before a Quit that would cut a job off.

use diogenes_kde_toolkit::{
    KdeDialogParent, KdeGuiItemOf, KdeGuiItemText, KdeMessageDialogAnswer, KdeMessageDialogButtons, KdeMessageDialogKind, KdeMessageDialogReturn, KdeMessageDialogMethods, KdeQtObjectGone, KdeQtParented, KdeUiThread,
    new_message_dialog, qt,
};
use diogenes_plan::kde::{KdeGuiItem, KdeMessageBoxAnswer, KdeMessageBoxButton, KdeMessageBoxKind, KdeMessageBoxPlan, KdeMessageBoxPosition, KdeMessageBoxText};
use diogenes_plan::PlanLabel;
use diogenes_store::PromptAnswer;

use crate::wording::{KdeWording, fill_by_name, report};

/// The box, not shown yet. `value_of` has what stands for each `{name}` in its text; `answered`
/// runs once.
pub(super) fn new_message_box(
    ui: KdeUiThread,
    wording: KdeWording,
    plan: &'static KdeMessageBoxPlan,
    parent: KdeDialogParent<'_>,
    value_of: impl Fn(&str) -> Option<String>,
    answered: impl FnOnce(PromptAnswer) + 'static,
) -> Result<KdeQtParented<qt::QDialog>, KdeQtObjectGone> {
    let text = match &plan.text {
        KdeMessageBoxText::Message(message) => wording.message(message),
        KdeMessageBoxText::Heading(heading) => wording.plain(heading),
    };
    new_message_box_saying(ui, wording, plan, [&wording.plain(&plan.title), &fill_by_name(&text, value_of)], None, parent, answered)
}

/// The same with this title and this text, both ready, in place of the plan's, and with these words on the button that
/// goes on, if it is another's to say what they are.
pub(super) fn new_message_box_saying(
    ui: KdeUiThread,
    wording: KdeWording,
    plan: &'static KdeMessageBoxPlan,
    [title, text]: [&str; 2],
    go_on: Option<&'static PlanLabel>,
    parent: KdeDialogParent<'_>,
    answered: impl FnOnce(PromptAnswer) + 'static,
) -> Result<KdeQtParented<qt::QDialog>, KdeQtObjectGone> {
    let button_at = |position: KdeMessageBoxPosition| plan.buttons.iter().find(|button| button.position == position);
    let words = |button: &'static KdeMessageBoxButton| match (KdeButtonWords::of(wording, &button.gui_item), go_on) {
        (KdeButtonWords::App { icon, .. }, Some(go_on)) if button.answer == KdeMessageBoxAnswer::Proceed => KdeButtonWords::App { text: wording.with_mnemonic(go_on), icon },
        (planned, _) => planned,
    };
    let [primary, secondary, cancel] = [KdeMessageBoxPosition::Primary, KdeMessageBoxPosition::Secondary, KdeMessageBoxPosition::Cancel].map(|position| button_at(position).map(words));
    // Without a primary there is nothing to say yes to. `conformance.rs` in the idiom crate asks for one.
    if primary.is_none() {
        report("the plan has a question without a button to go on with. This is a mistake in the resolver or in an override.");
    }
    let buttons = KdeMessageDialogButtons {
        primary: primary.as_ref().map_or(KdeGuiItemOf::KdeCancel, KdeButtonWords::item),
        secondary: secondary.as_ref().map(KdeButtonWords::item),
        cancel: cancel.as_ref().map(KdeButtonWords::item),
    };
    let kind = match plan.kind {
        KdeMessageBoxKind::Question => KdeMessageDialogKind::Question,
        KdeMessageBoxKind::Warning => KdeMessageDialogKind::Warning,
    };
    let on_return = if plan.dangerous { KdeMessageDialogReturn::DoesNothing } else { KdeMessageDialogReturn::GoesAhead };
    let dialog = new_message_dialog(ui, parent, kind, on_return, text, buttons)?;
    dialog.set_message_caption(ui, title)?;
    dialog.on_answered(ui, move |_ui, pressed| {
        let button = match pressed {
            KdeMessageDialogAnswer::Primary => button_at(KdeMessageBoxPosition::Primary),
            // The second of two is what Escape means where there is no Cancel, and the other way round.
            KdeMessageDialogAnswer::Secondary => button_at(KdeMessageBoxPosition::Secondary).or_else(|| button_at(KdeMessageBoxPosition::Cancel)),
            KdeMessageDialogAnswer::Cancel => button_at(KdeMessageBoxPosition::Cancel).or_else(|| button_at(KdeMessageBoxPosition::Secondary)),
        };
        answered(match button.map(|button| button.answer) {
            Some(KdeMessageBoxAnswer::Proceed) => PromptAnswer::Proceed,
            Some(KdeMessageBoxAnswer::Choose(choice)) => PromptAnswer::Chose(choice),
            Some(KdeMessageBoxAnswer::Dismiss) | None => PromptAnswer::Dismissed,
        });
    })?;
    Ok(dialog.upcast())
}

/// What a planned button says, rendered.
#[derive(Debug)]
pub(crate) enum KdeButtonWords {
    Standard(KdeGuiItemOf<'static>),
    App { text: String, icon: Option<&'static str> },
}

impl KdeButtonWords {
    pub(crate) fn of(wording: KdeWording, item: &'static KdeGuiItem) -> Self {
        match item {
            KdeGuiItem::StandardDelete => Self::Standard(KdeGuiItemOf::KdeDelete),
            KdeGuiItem::StandardCancel => Self::Standard(KdeGuiItemOf::KdeCancel),
            KdeGuiItem::Custom { label, icon } => Self::App { text: wording.with_mnemonic(label), icon: icon.as_ref().map(|icon| &*icon.0) },
        }
    }

    pub(crate) fn item(&self) -> KdeGuiItemOf<'_> {
        match self {
            Self::Standard(item) => *item,
            Self::App { text, icon } => KdeGuiItemOf::App(KdeGuiItemText { text, icon: *icon }),
        }
    }
}
