//! What it costs to find out what is hidden in a name that somebody has made to be expensive (0071 section 1). The caller is the UI thread, and a name can
//! have 65,535 bytes.

use std::hint::black_box;
use std::time::{Duration, Instant};

use diogenes_store::spelled_text;

/// Eight times as long a name may take eight times as long, and not sixty-four. The names are those that made an earlier form look back,
/// or ahead, over all of the name for each character.
#[test]
fn the_time_is_linear_in_the_length_of_a_name() {
    type Named = fn(usize) -> String;
    let hostile: [(&str, Named); 6] = [
        ("one mark", |length| "\u{200f}".repeat(length)),
        ("marks that are at work", |length| "ا ".to_owned() + &"\u{200f}".repeat(length)),
        ("gaps and marks at work", |length| "ا".to_owned() + &" \u{200f}".repeat(length / 2)),
        ("selectors", |length| "é".to_owned() + &"\u{fe0f}".repeat(length)),
        ("joiners after selectors", |length| "é".to_owned() + &"\u{fe0f}\u{200d}".repeat(length / 2)),
        ("letters and marks", |length| "a\u{200f}".repeat(length / 2)),
    ];
    // The least of several: what else the machine does can only add to one.
    let least = |name: &str| (0..15).map(|_| { let began = Instant::now(); black_box(black_box(spelled_text(black_box(name))).map(|spelled| spelled.to_string())); began.elapsed() }).min().unwrap();
    for (what, named) in hostile {
        let (short, long) = (least(&named(21_845 / 8)), least(&named(21_845)));
        assert!(long < short.max(Duration::from_micros(5)) * 24, "{what}: {short:?}, and eight times as long {long:?}");
    }
}
