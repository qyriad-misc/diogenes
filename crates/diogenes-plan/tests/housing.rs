//! Which window a new document takes: every row of 0021 item 4's table, and its two tables of
//! what comes of one file and of three.

use diogenes_plan::{DocumentPlacement, DocumentPlacementPlan, DocumentToPlace, HousedWindow, PlacedIn, place_document};

/// What KDE's plan is to say when its windows have tabs. No plan says it yet.
const TABS: DocumentPlacementPlan =
    DocumentPlacementPlan { asked_in_a_window: DocumentPlacement::SameWindow, rest_of_a_request: DocumentPlacement::SameWindow };
const ONE_EACH: DocumentPlacementPlan = DocumentPlacementPlan::ONE_EACH;

const ASKED_FROM_OUTSIDE: DocumentToPlace<'static, u32> = DocumentToPlace { instead_of: None, asked_beside: None, asked_with: &[] };

fn holding(documents: &[u32]) -> HousedWindow<'_, u32> {
    HousedWindow { documents, is_asking: false }
}

fn asking(documents: &[u32]) -> HousedWindow<'_, u32> {
    HousedWindow { documents, is_asking: true }
}

// ---- the rows ---------------------------------------------------------------------

/// Each case is decided by the row it is under, and would come out otherwise if that row were
/// missing or came later.
#[test]
fn the_first_row_that_applies_decides() {
    let (one, beside, with) = (ASKED_FROM_OUTSIDE, Some(1), &[2][..]);
    let asked = DocumentToPlace { instead_of: Some(1), asked_beside: beside, asked_with: with };
    type Case<'a> = (&'a str, DocumentPlacementPlan, DocumentToPlace<'a, u32>, &'a [HousedWindow<'a, u32>], PlacedIn<u32>);
    let cases: [Case<'_>; 13] = [
        // 1. In the place of the one that was given up, wherever else it could go.
        ("1, tabs", TABS, asked, &[holding(&[]), holding(&[2]), holding(&[5, 1])], PlacedIn::InsteadOf { window: 2, document: 1 }),
        ("1, one each", ONE_EACH, asked, &[holding(&[]), holding(&[1])], PlacedIn::InsteadOf { window: 1, document: 1 }),
        ("1, its window has gone", ONE_EACH, asked, &[holding(&[2]), holding(&[])], PlacedIn::Empty { window: 1 }),
        // 2. Where it was asked for, though there is an empty window, and one with its fellows.
        ("2, tabs", TABS, DocumentToPlace { instead_of: None, ..asked }, &[holding(&[]), holding(&[2]), holding(&[1])], PlacedIn::AddedTo { window: 2 }),
        ("2, one each", ONE_EACH, DocumentToPlace { instead_of: None, ..asked }, &[holding(&[1]), holding(&[])], PlacedIn::Empty { window: 1 }),
        ("2, a window that asks is still where it was asked for", TABS, DocumentToPlace { asked_beside: beside, ..one }, &[asking(&[1])], PlacedIn::AddedTo { window: 0 }),
        // 3. With its fellows, though there is an empty window.
        ("3, tabs", TABS, DocumentToPlace { asked_with: with, ..one }, &[holding(&[]), holding(&[2])], PlacedIn::AddedTo { window: 1 }),
        ("3, one each", ONE_EACH, DocumentToPlace { asked_with: with, ..one }, &[holding(&[]), holding(&[2])], PlacedIn::Empty { window: 0 }),
        ("3, the first has been closed since", TABS, DocumentToPlace { asked_with: &[7, 2], ..one }, &[holding(&[2])], PlacedIn::AddedTo { window: 0 }),
        // 4. The empty window in front, and none that is asking.
        ("4, the frontmost", TABS, one, &[holding(&[1]), holding(&[]), holding(&[])], PlacedIn::Empty { window: 1 }),
        ("4, not one that asks", ONE_EACH, one, &[asking(&[]), holding(&[1]), holding(&[])], PlacedIn::Empty { window: 2 }),
        // 5. Otherwise.
        ("5, only one that asks is empty", TABS, one, &[asking(&[]), holding(&[1])], PlacedIn::NewWindow),
        ("5, there is none", ONE_EACH, one, &[], PlacedIn::NewWindow),
    ];
    for (row, plan, new, windows, expected) in cases {
        assert_eq!(place_document(plan, &new, windows), expected, "row {row}");
    }
}

/// The two halves of a plan are two choices.
#[test]
fn a_plan_can_say_one_thing_of_a_window_and_another_of_a_request() {
    let beside_1_and_with_2 = DocumentToPlace { instead_of: None, asked_beside: Some(1), asked_with: &[2] };
    let windows = [holding(&[1]), holding(&[2])];
    let only_in_a_window = DocumentPlacementPlan { rest_of_a_request: DocumentPlacement::WindowOfItsOwn, ..TABS };
    let only_with_the_rest = DocumentPlacementPlan { asked_in_a_window: DocumentPlacement::WindowOfItsOwn, ..TABS };
    assert_eq!(place_document(only_in_a_window, &beside_1_and_with_2, &windows), PlacedIn::AddedTo { window: 0 });
    assert_eq!(place_document(only_with_the_rest, &beside_1_and_with_2, &windows), PlacedIn::AddedTo { window: 1 });
}

// ---- one file and three -------------------------------------------------------------

/// A window as a realiser keeps it. The first of the list is in front.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Window {
    documents: Vec<u32>,
    is_asking: bool,
}

/// Asks for these documents in one request and carries each answer out, as a realiser does,
/// and then takes away what was given up. A new window comes in front.
fn asked_for(plan: DocumentPlacementPlan, mut windows: Vec<Window>, new: &[u32], beside: Option<u32>, given_up: Option<u32>) -> Vec<Vec<u32>> {
    let mut placed: Vec<u32> = Vec::new();
    for (nth, document) in new.iter().enumerate() {
        let to_place = DocumentToPlace { instead_of: given_up.filter(|_| nth == 0), asked_beside: beside, asked_with: &placed };
        let housed: Vec<_> = windows.iter().map(|window| HousedWindow { documents: &window.documents, is_asking: window.is_asking }).collect();
        match place_document(plan, &to_place, &housed) {
            PlacedIn::InsteadOf { window, document: old } => {
                let place = windows[window].documents.iter().position(|held| *held == old).expect("it was found there");
                windows[window].documents[place] = *document;
            }
            PlacedIn::AddedTo { window } | PlacedIn::Empty { window } => windows[window].documents.push(*document),
            PlacedIn::NewWindow => windows.insert(0, Window { documents: vec![*document], is_asking: false }),
        }
        placed.push(*document);
    }
    windows.into_iter().map(|window| window.documents).collect()
}

fn with(documents: &[u32]) -> Window {
    Window { documents: documents.to_vec(), is_asking: false }
}

/// 0021's second table, a line for each of its rows, for one file and for three. The files are
/// 11, 12 and 13.
#[test]
fn one_file_and_three() {
    type Case<'a> = (&'a str, Vec<Window>, Option<u32>, Option<u32>, [&'a [&'a [u32]]; 2], [&'a [&'a [u32]]; 2]);
    let asks = Window { documents: vec![], is_asking: true };
    let cases: [Case<'_>; 8] = [
        ("in an occupied window", vec![with(&[1])], Some(1), None,
            [&[&[1, 11]], &[&[1, 11, 12, 13]]],
            [&[&[11], &[1]], &[&[13], &[12], &[11], &[1]]]),
        ("in an occupied window, with an empty one", vec![with(&[1]), with(&[])], Some(1), None,
            [&[&[1, 11], &[]], &[&[1, 11, 12, 13], &[]]],
            [&[&[1], &[11]], &[&[13], &[12], &[1], &[11]]]),
        ("in an empty window", vec![with(&[])], None, None,
            [&[&[11]], &[&[11, 12, 13]]],
            [&[&[11]], &[&[13], &[12], &[11]]]),
        ("from outside, with an empty window", vec![with(&[1]), with(&[])], None, None,
            [&[&[1], &[11]], &[&[1], &[11, 12, 13]]],
            [&[&[1], &[11]], &[&[13], &[12], &[1], &[11]]]),
        ("from outside, with none", vec![with(&[1])], None, None,
            [&[&[11], &[1]], &[&[11, 12, 13], &[1]]],
            [&[&[11], &[1]], &[&[13], &[12], &[11], &[1]]]),
        // The opposition's case B: its dialog is not to have a document put under it.
        ("from outside, with an empty window that asks", vec![asks], None, None,
            [&[&[11], &[]], &[&[11, 12, 13], &[]]],
            [&[&[11], &[]], &[&[13], &[12], &[11], &[]]]),
        ("in the window of a failed open", vec![with(&[1])], Some(1), Some(1),
            [&[&[11]], &[&[11, 12, 13]]],
            [&[&[11]], &[&[13], &[12], &[11]]]),
        // The rest go beside the first, for the one they were asked beside has gone.
        ("in the tab of a failed open, between others", vec![with(&[2, 1, 3])], Some(1), Some(1),
            [&[&[2, 11, 3]], &[&[2, 11, 3, 12, 13]]],
            [&[&[2, 11, 3]], &[&[13], &[12], &[2, 11, 3]]]),
    ];
    for (asked, windows, beside, given_up, tabs, one_each) in cases {
        for (plan, expected) in [(TABS, tabs), (ONE_EACH, one_each)] {
            for (new, expected) in [&[11][..], &[11, 12, 13]].into_iter().zip(expected) {
                assert_eq!(asked_for(plan, windows.clone(), new, beside, given_up), expected, "{} asked for {asked}, by {plan:?}", new.len());
            }
        }
    }
}
