//! Where the archiver knows better than KDE's rules.

use archiver_definition::ArchiverAction;
use diogenes_idiom_kde::{DeclaredRef, IdiomRuleId, KdeOverride, KdeOverrideChange, PlanLabel};

/// An override here names the rule it supersedes, says why that rule is wrong for this app and
/// cites what shows it (0001 D5.2).
///
/// Both are about one action. The definition calls it "Extract To", on every platform; only on KDE
/// does it extract everything while nothing is selected.
pub const KDE_OVERRIDES: &[KdeOverride] = &[
    KdeOverride {
        subject: DeclaredRef::Action(ArchiverAction::ExtractTo.id()),
        supersedes: IdiomRuleId("kde.action.selection-else-everything"),
        change: KdeOverrideChange::Relabel(PlanLabel::platform("Extract").with_ellipsis().with_access_key('e')),
        reason: "It extracts the selection or else everything, as Ark's \"Extract\" does, and has that one's name.",
        cites: "https://invent.kde.org/utilities/ark/-/blob/v26.12.0/part/part.cpp#L395-400",
    },
    KdeOverride {
        subject: DeclaredRef::Action(ArchiverAction::ExtractTo.id()),
        supersedes: IdiomRuleId("kde.gather.destination-named-after-action"),
        change: KdeOverrideChange::RelabelDialog(PlanLabel::platform("Extract Selection").with_access_key('e')),
        reason: "The command's name does not say whether the selection is extracted or everything, and here it is the selection. Ark's \
                 dialog says so beside the folders, where ours has nothing.",
        cites: "docs/decisions/0019-owner-directions-2026-12-25.md D16; \
                https://invent.kde.org/utilities/ark/-/blob/v26.12.0/kerfuffle/extractiondialog.cpp#L207-221",
    },
];
