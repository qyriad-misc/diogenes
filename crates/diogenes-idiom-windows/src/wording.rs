//! What the resolver does with words, and with the letters of them that are pressed
//! after Alt.

use std::borrow::Cow;

use diogenes_plan::windows::{
    WindowsAccessKey, WindowsBandPlan, WindowsClassicMenu, WindowsClassicMenuItem, WindowsCommandBarItem, WindowsPartRealisation, WindowsPlan, WindowsScenePlan,
};
use diogenes_plan::{PlanLabel, PlanLabelText, PlanMessage, PlanMessageText, render_label};
use diogenes_ui_model::{ActionId, MessageKey, PhraseDeclaration};

/// Windows's words, already in its capitals.
pub(crate) fn words(text: impl Into<Cow<'static, str>>) -> PlanLabel {
    PlanLabel { text: PlanLabelText::Platform { text: text.into() }, ellipsis: false, access_key: None }
}

/// The same words with nothing after them: a dialog's title, a heading, the button
/// that finally does it.
pub(crate) fn without_ellipsis(label: &PlanLabel) -> PlanLabel {
    PlanLabel { ellipsis: false, access_key: None, ..label.clone() }
}

/// A declared message: "use periods to end full sentences in tooltips, error messages,
/// and dialogs" (`design/style/writing-style`).
pub(crate) fn told(key: MessageKey) -> PlanMessage {
    PlanMessage { text: PlanMessageText::Declared(key), shows_final_full_stop: true }
}

/// Something Windows says of its own accord.
pub(crate) fn platform_tells(text: &'static str) -> PlanMessage {
    PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed(text) }, shows_final_full_stop: true }
}

/// The access key of a label among others whose keys are `taken`, in upper case: the
/// preferred one if it can be had, else by the guidelines' order of choice ("Choose
/// access keys" in `develop/input/access-keys`, and "Access keys" in
/// `uxguide/cmd-menus`): the first letter of the command, then of another word; a
/// consonant; a vowel; and last a letter whose underline is hard to see.
///
/// This looks at the letters of a label because an access key *is* one of them.
/// Nothing else in this crate reads what a label says.
pub(crate) fn choose_access_key(words: &str, preferred: Option<char>, taken: &[char]) -> Option<char> {
    let mut letters: Vec<(char, bool)> = Vec::new();
    let (mut in_argument, mut begins_word) = (false, true);
    for letter in words.chars() {
        match letter {
            '{' => in_argument = true,
            '}' => in_argument = false,
            _ if !in_argument && letter.is_alphanumeric() => letters.extend(letter.to_uppercase().map(|letter| (letter, begins_word))),
            _ => {}
        }
        begins_word = !letter.is_alphanumeric();
    }

    // "From most problematic to least": thin ones, and ones with a descender.
    let is_hard_to_see = |letter: char| matches!(letter, 'I' | 'L' | 'G' | 'J' | 'P' | 'Q' | 'Y');
    let is_vowel = |letter: char| matches!(letter, 'A' | 'E' | 'I' | 'O' | 'U');
    let is_free = |letter: char| !taken.contains(&letter);

    preferred
        .map(|letter| letter.to_ascii_uppercase())
        .filter(|&letter| is_free(letter) && letters.iter().any(|(other, _)| *other == letter))
        .or_else(|| {
            let mut free: Vec<(char, bool)> = letters.into_iter().filter(|&(letter, _)| is_free(letter)).collect();
            // Stable: among equals, the first in the label.
            free.sort_by_key(|&(letter, begins_word)| (!begins_word && is_hard_to_see(letter), !begins_word, !begins_word && is_vowel(letter)));
            free.first().map(|&(letter, _)| letter)
        })
}

/// Gives each its key: first those that can have the one they would like, so that a
/// label without a preference does not take the letter of one that has it.
///
/// `surfaces`: which of them must differ. A command has one key wherever it is. Who
/// comes first on the first surface chooses first, so that "Exit" at the end of the
/// overflow does not take the "x" of a button in plain view.
fn settle(wishes: &[(String, Option<char>)], surfaces: &[Vec<usize>]) -> Vec<Option<char>> {
    let mut settled: Vec<Option<char>> = vec![None; wishes.len()];
    for only_preferred in [true, false] {
        for &index in surfaces.iter().flatten() {
            if settled[index].is_some() {
                continue;
            }
            let (words, preferred) = &wishes[index];
            let its_surfaces = surfaces.iter().filter(|surface| surface.contains(&index));
            let taken: Vec<char> = its_surfaces.flatten().filter_map(|&other| settled[other]).collect();
            let chosen = choose_access_key(words, *preferred, &taken);
            let is_the_wish = chosen.is_some() && chosen == preferred.map(|letter| letter.to_ascii_uppercase());
            if !only_preferred || is_the_wish {
                settled[index] = chosen;
            }
        }
    }
    settled
}

/// Gives the buttons of one prompt an access key each. A plain "Cancel" of ours is not
/// handed in: "OK, Cancel, and Close buttons. Enter and Esc are used for their access
/// keys" (`uxguide/inter-keyboard`).
pub(crate) fn give_access_keys(labels: &mut [&mut PlanLabel], wishes: &[Option<char>], phrases: &[PhraseDeclaration]) {
    let wanted: Vec<(String, Option<char>)> =
        labels.iter().zip(wishes).map(|(label, wish)| (render_label(label, phrases), *wish)).collect();
    let everything = (0..labels.len()).collect();
    for (label, key) in labels.iter_mut().zip(settle(&wanted, &[everything])) {
        label.access_key = key;
    }
}

/// What can be invoked on each WinUI surface of a frame, without the lines between. The primary commands and the
/// overflow are one: a command moves from one to the other as the frame gets narrow.
/// An `InfoBar` is in the same island. That surface is the first.
pub(crate) fn surfaces_of(scene: &WindowsScenePlan) -> Vec<Vec<WindowsCommandBarItem>> {
    let mut surfaces = vec![Vec::new()];
    let mut in_band: Vec<WindowsCommandBarItem> = Vec::new();
    for band in scene.frame.bands.iter() {
        match band {
            WindowsBandPlan::Commands(commands) => in_band.extend(commands_in(&commands.primary).chain(commands_in(&commands.secondary))),
            WindowsBandPlan::Collection(collection) => {
                let flyout = collection.context_flyout.iter();
                surfaces.extend(flyout.map(|flyout| commands_in(&flyout.primary).chain(commands_in(&flyout.secondary)).collect()));
            }
            WindowsBandPlan::WholeClient | WindowsBandPlan::Status(_) => {}
        }
    }
    for part in scene.parts.iter() {
        match &part.realised_as {
            WindowsPartRealisation::InfoBar(bar) => on_bars(&mut in_band, bar.button),
            WindowsPartRealisation::Unreadable(bar) => on_bars(&mut in_band, bar.button.into_iter().chain(bar.way_past)),
            WindowsPartRealisation::Placeholder(page) => surfaces.extend(page.button.map(|button| vec![WindowsCommandBarItem::Action(button.action)])),
            _ => {}
        }
    }
    surfaces[0] = in_band;
    surfaces
}

/// The buttons of info bars, of which one may be on the command bar as well.
fn on_bars(in_band: &mut Vec<WindowsCommandBarItem>, buttons: impl IntoIterator<Item = ActionId>) {
    for button in buttons.into_iter().map(WindowsCommandBarItem::Action) {
        if !in_band.contains(&button) {
            in_band.push(button);
        }
    }
}

pub(crate) fn commands_in(items: &[WindowsCommandBarItem]) -> impl Iterator<Item = WindowsCommandBarItem> {
    items.iter().copied().filter(|item| *item != WindowsCommandBarItem::Separator)
}

pub(crate) fn actions_in(items: &[WindowsCommandBarItem]) -> impl Iterator<Item = ActionId> {
    items.iter().filter_map(|item| match item {
        WindowsCommandBarItem::Action(action) => Some(*action),
        WindowsCommandBarItem::Catalog(_) | WindowsCommandBarItem::Separator => None,
    })
}

/// Settles every access key of commands and of the classic menu bar. `wish` is the
/// letter a command would like.
pub(crate) fn settle_access_keys(plan: &mut WindowsPlan, phrases: &[PhraseDeclaration], wish: impl Fn(WindowsCommandBarItem) -> Option<char>) {
    let ids: Vec<WindowsCommandBarItem> = (plan.actions.iter().map(|action| WindowsCommandBarItem::Action(action.placed.action)))
        .chain(plan.catalog.iter().map(|supplied| WindowsCommandBarItem::Catalog(supplied.command)))
        .collect();
    let wishes: Vec<(String, Option<char>)> = (plan.actions.iter().map(|action| (render_label(&action.label, phrases), wish(WindowsCommandBarItem::Action(action.placed.action)))))
        .chain(plan.catalog.iter().map(|supplied| (render_label(&supplied.label, phrases), wish(WindowsCommandBarItem::Catalog(supplied.command)))))
        .collect();
    let index_of = |command: &WindowsCommandBarItem| ids.iter().position(|other| other == command);

    let surfaces: Vec<Vec<usize>> =
        plan.scenes.iter().flat_map(surfaces_of).map(|surface| surface.iter().filter_map(index_of).collect()).collect();
    let access_keys = (plan.actions.to_mut().iter_mut().map(|action| &mut action.placed.access_key)).chain(plan.catalog.to_mut().iter_mut().map(|supplied| &mut supplied.access_key));
    for (access_key, key) in access_keys.zip(settle(&wishes, &surfaces)) {
        *access_key = key.map(WindowsAccessKey);
    }

    for scene in plan.scenes.to_mut() {
        let menus: &mut Vec<WindowsClassicMenu> = scene.frame.classic_menu_bar.to_mut();
        let titles: Vec<(String, Option<char>)> = menus.iter().map(|menu| (render_label(&menu.title, phrases), menu.title.access_key)).collect();
        let everything = (0..menus.len()).collect();
        for (menu, key) in menus.iter_mut().zip(settle(&titles, &[everything])) {
            menu.title.access_key = key;

            let mut items: Vec<(&mut Option<WindowsAccessKey>, usize)> = (menu.items.to_mut().iter_mut())
                .filter_map(|item| match item {
                    WindowsClassicMenuItem::Action { action, access_key } => index_of(&WindowsCommandBarItem::Action(*action)).map(|index| (access_key, index)),
                    WindowsClassicMenuItem::Catalog { command, access_key } => index_of(&WindowsCommandBarItem::Catalog(*command)).map(|index| (access_key, index)),
                    WindowsClassicMenuItem::Separator => None,
                })
                .collect();
            let wanted: Vec<_> = items.iter().map(|(_, index)| wishes[*index].clone()).collect();
            let everything = (0..items.len()).collect();
            for ((access_key, _), key) in items.iter_mut().zip(settle(&wanted, &[everything])) {
                **access_key = key.map(WindowsAccessKey);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_access_key_is_chosen_as_the_guidelines_say() {
        assert_eq!(choose_access_key("Extract to", Some('x'), &[]), Some('X'));
        assert_eq!(choose_access_key("Extract to", Some('x'), &['X']), Some('E'), "the first letter");
        assert_eq!(choose_access_key("Extract to", None, &['E']), Some('T'), "another word's first letter");
        assert_eq!(choose_access_key("Rename", None, &['R']), Some('N'), "a consonant");
        assert_eq!(choose_access_key("Play", None, &['P']), Some('A'), "anything before a letter with a descender");
        assert_eq!(choose_access_key("{lamp} off", None, &[]), Some('O'), "never one out of an argument's name");
        assert_eq!(choose_access_key("Add", Some('z'), &[]), Some('A'), "a wish that the words cannot fulfil is not one");
        assert_eq!(choose_access_key("A", None, &['A']), None);
    }

    #[test]
    fn who_has_a_wish_goes_first() {
        let wishes = [("Open".to_owned(), None), ("Other".to_owned(), Some('O'))];
        assert_eq!(settle(&wishes, &[vec![0, 1]]), [Some('N'), Some('O')]);
        assert_eq!(settle(&wishes, &[vec![0], vec![1]]), [Some('O'), Some('O')], "they are never seen together");
        assert_eq!(settle(&wishes, &[vec![1]]), [None, Some('O')], "nothing shows the first");
    }
}
