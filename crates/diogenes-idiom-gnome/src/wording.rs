//! What the resolver does with words: the plan's label for a declared phrase, the
//! full stop GNOME leaves out, and access keys.

use diogenes_plan::gnome::{GnomeCommand, GnomeMenuEntry, GnomeMenuPlan, GnomePartRealisation, GnomePlan, GnomeSubmenuPlan, GnomeWindowPlan};
use diogenes_plan::{PlanLabel, PlanLabelText, PlanMessage, PlanMessageText, render_label};
use diogenes_ui_model::{MessageDeclaration, MessageKey, PhraseDeclaration};
use std::borrow::Cow;

/// GNOME's words, already in its capitals.
pub(crate) fn words(text: impl Into<Cow<'static, str>>) -> PlanLabel {
    PlanLabel { text: PlanLabelText::Platform { text: text.into() }, ellipsis: false, access_key: None }
}

/// The same words with nothing after them: a tooltip, a heading, a dialog's
/// button, where the ellipsis of the command has nothing left to announce.
pub(crate) fn without_ellipsis(label: &PlanLabel) -> PlanLabel {
    PlanLabel { ellipsis: false, access_key: None, ..label.clone() }
}

/// Whether a text is more than one sentence, by 0015 D2.3's heuristic: some
/// sentence ends before the last one does.
fn is_several_sentences(text: &str) -> bool {
    ['.', '!', '?'].iter().any(|end| text.contains(&format!("{end} ")))
}

/// A declared message as GNOME shows it.
pub(crate) fn told(key: MessageKey, messages: &[MessageDeclaration]) -> PlanMessage {
    let text = messages.iter().find(|message| message.key == key).map_or("", |message| message.text);
    PlanMessage { text: PlanMessageText::Declared(key), shows_final_full_stop: is_several_sentences(text) }
}

/// Something GNOME says of its own accord.
pub(crate) fn platform_tells(text: &'static str) -> PlanMessage {
    PlanMessage { text: PlanMessageText::Platform { text: Cow::Borrowed(text) }, shows_final_full_stop: is_several_sentences(text) }
}

/// The access key of a label among others whose keys are `taken`: the preferred
/// one if it can be had, else by the guidelines' order of choice
/// (`guidelines/keyboard.html`, "Access Keys"): the first letter of a word, a
/// consonant, a vowel; and, only when none of those is left, a letter whose
/// underline is hard to see.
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
            _ if !in_argument && letter.is_alphanumeric() => letters.extend(letter.to_lowercase().map(|letter| (letter, begins_word))),
            _ => {}
        }
        begins_word = !letter.is_alphanumeric();
    }

    // Thin ones, and ones with a descender. Not "p", which the guidelines
    // themselves recommend.
    let is_hard_to_see = |letter: char| matches!(letter, 'i' | 'l' | 'g' | 'y' | 'j' | 'q');
    let is_vowel = |letter: char| matches!(letter, 'a' | 'e' | 'i' | 'o' | 'u');
    let is_free = |letter: char| !taken.contains(&letter);

    preferred
        .map(|letter| letter.to_ascii_lowercase())
        .filter(|&letter| is_free(letter) && letters.iter().any(|(other, _)| *other == letter))
        .or_else(|| {
            let mut free: Vec<(char, bool)> = letters.into_iter().filter(|&(letter, _)| is_free(letter)).collect();
            // Stable: among equals, the first in the label.
            free.sort_by_key(|&(letter, begins_word)| (is_hard_to_see(letter), !begins_word, !begins_word && is_vowel(letter)));
            free.first().map(|&(letter, _)| letter)
        })
}

/// Gives the buttons of one dialog an access key each, the first having first pick.
pub(crate) fn give_access_keys(labels: &mut [&mut PlanLabel], phrases: &[PhraseDeclaration]) {
    let mut taken = Vec::new();
    for label in labels {
        label.access_key = choose_access_key(&render_label(label, phrases), label.access_key, &taken);
        taken.extend(label.access_key);
    }
}

/// Settles the access keys of commands. Until now each has the one it would like.
///
/// A command has one label in every menu it is in, so its key must be free in all
/// of them. One that is in no menu and on no button has none: nothing shows it.
pub(crate) fn settle_access_keys(plan: &mut GnomePlan, phrases: &[PhraseDeclaration]) {
    let menus: Vec<Vec<GnomeCommand>> = menus_of(plan).into_iter().flat_map(seen_together).collect();
    let in_submenus: Vec<GnomeCommand> =
        menus_of(plan).into_iter().flat_map(submenus_of).flat_map(|submenu| submenu.sections.iter()).flat_map(|section| section.items.iter()).map(|item| item.command).collect();
    let on_buttons = commands_on_buttons(plan);

    let commands: Vec<GnomeCommand> = (plan.actions.iter().map(|action| GnomeCommand::Action(action.name)))
        .chain(plan.catalog_actions.iter().map(|action| GnomeCommand::Catalog(action.action)))
        .collect();
    let mut labels: Vec<&mut PlanLabel> = (plan.actions.to_mut().iter_mut().map(|action| &mut action.label))
        .chain(plan.catalog_actions.to_mut().iter_mut().map(|action| &mut action.label))
        .collect();

    // Those that get what they would like first, and then the others: so that a
    // label without a preference does not take the letter of one that has it.
    let mut settled: Vec<Option<char>> = vec![None; commands.len()];
    // What is in a submenu comes after everything else, and yields to what opens it: that has few letters left to choose from, and
    // while it is open GTK has it at the top of the submenu, with its letter, as the way back.
    let mut openers: Vec<(GnomeCommand, char)> = Vec::new();
    for (in_a_submenu, only_preferred) in [(false, true), (false, false), (true, true), (true, false)] {
        if (in_a_submenu, only_preferred) == (true, true) {
            openers = settle_openers(plan.windows.to_mut(), phrases, |command| commands.iter().position(|other| *other == command).and_then(|index| settled[index]));
        }
        for index in 0..commands.len() {
            let command = commands[index];
            let its_menus: Vec<&Vec<GnomeCommand>> = menus.iter().filter(|menu| menu.contains(&command)).collect();
            if settled[index].is_some() || (its_menus.is_empty() && !on_buttons.contains(&command)) || in_submenus.contains(&command) != in_a_submenu {
                continue;
            }

            let taken: Vec<char> = (0..commands.len())
                .filter(|&other| its_menus.iter().any(|menu| menu.contains(&commands[other])))
                .filter_map(|other| settled[other])
                .chain(openers.iter().filter(|(inside, _)| *inside == command).map(|(_, key)| *key))
                .collect();
            let preferred = labels[index].access_key;
            let chosen = choose_access_key(&render_label(labels[index], phrases), preferred, &taken);
            if !only_preferred || (chosen.is_some() && chosen == preferred) {
                settled[index] = chosen;
            }
        }
    }
    for (label, key) in labels.iter_mut().zip(&settled) {
        label.access_key = *key;
    }
}

/// What opens a submenu has the words of no command, and yields to the other items beside it. Answers with each command that is in
/// one, and the letter of what opens that.
fn settle_openers(windows: &mut [GnomeWindowPlan], phrases: &[PhraseDeclaration], key_of: impl Fn(GnomeCommand) -> Option<char>) -> Vec<(GnomeCommand, char)> {
    let mut openers = Vec::new();
    for menu in windows.iter_mut().filter_map(|window| window.primary_menu.as_mut()) {
        let mut taken: Vec<char> = seen_together(menu).remove(0).into_iter().filter_map(&key_of).collect();
        for entry in menu.sections.to_mut().iter_mut().flat_map(|section| section.items.to_mut()) {
            let GnomeMenuEntry::Submenu(submenu) = entry else { continue };
            submenu.label.access_key = choose_access_key(&render_label(&submenu.label, phrases), submenu.label.access_key, &taken);
            let Some(key) = submenu.label.access_key else { continue };
            taken.push(key);
            openers.extend(submenu.sections.iter().flat_map(|section| section.items.iter()).map(|item| (item.command, key)));
        }
    }
    openers
}

/// Every menu of the plan.
pub(crate) fn menus_of(plan: &GnomePlan) -> Vec<&GnomeMenuPlan> {
    let mut menus = Vec::new();
    for window in plan.windows.iter() {
        menus.extend(window.primary_menu.as_ref());
        menus.extend(window.parts.iter().filter_map(|part| match &part.realised_as {
            GnomePartRealisation::ColumnView(view) => view.context_menu.as_ref(),
            _ => None,
        }));
    }
    menus
}

/// What a menu offers, from top to bottom, and in its submenus.
pub(crate) fn commands_in(menu: &GnomeMenuPlan) -> Vec<GnomeCommand> {
    menu.every_item().map(|item| item.command).collect()
}

pub(crate) fn submenus_of(menu: &GnomeMenuPlan) -> impl Iterator<Item = &GnomeSubmenuPlan> {
    menu.sections.iter().flat_map(|section| section.items.iter()).filter_map(|entry| match entry {
        GnomeMenuEntry::Submenu(submenu) => Some(submenu),
        GnomeMenuEntry::Item(_) => None,
    })
}

/// The commands that are in sight at one time, and so may not share a letter: the menu's own, first, and those of each submenu, which
/// takes the menu's place while it is open. What opens that is in sight with both.
pub(crate) fn seen_together(menu: &GnomeMenuPlan) -> Vec<Vec<GnomeCommand>> {
    let own = menu.sections.iter().flat_map(|section| section.items.iter()).filter_map(GnomeMenuEntry::as_item).map(|item| item.command).collect();
    let nested = submenus_of(menu).map(|submenu| submenu.sections.iter().flat_map(|section| section.items.iter()).map(|item| item.command).collect());
    std::iter::once(own).chain(nested).collect()
}

/// The commands whose words are on a button of a page or a banner.
fn commands_on_buttons(plan: &GnomePlan) -> Vec<GnomeCommand> {
    plan.windows
        .iter()
        .flat_map(|window| window.parts.iter())
        .filter_map(|part| match &part.realised_as {
            GnomePartRealisation::StatusPage(page) => page.button.as_ref().map(|button| GnomeCommand::Action(button.action)),
            GnomePartRealisation::Banner(banner) => banner.button.map(GnomeCommand::Action),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_access_key_is_chosen_as_the_guidelines_say() {
        assert_eq!(choose_access_key("Extract To", Some('x'), &[]), Some('x'));
        assert_eq!(choose_access_key("Extract To", Some('x'), &['x']), Some('e'), "the first letter");
        assert_eq!(choose_access_key("Extract To", None, &['e']), Some('t'), "another word's first letter");
        assert_eq!(choose_access_key("Rename", None, &['r']), Some('n'), "a consonant");
        assert_eq!(choose_access_key("Label", None, &[]), Some('b'), "anything before a thin letter");
        assert_eq!(choose_access_key("Lily", None, &[]), Some('l'), "a thin letter before none");
        assert_eq!(choose_access_key("{lamp} Off", None, &[]), Some('o'), "never one out of an argument's name");
        assert_eq!(choose_access_key("Add", Some('z'), &[]), Some('a'), "a wish that the words cannot fulfil is not one");
        assert_eq!(choose_access_key("A", None, &['a']), None);
    }

    #[test]
    fn one_sentence_is_told_from_two() {
        assert!(!is_several_sentences("It is locked."));
        assert!(!is_several_sentences("notes.txt is locked."));
        assert!(is_several_sentences("It is locked. Unlock it?"));
    }
}
