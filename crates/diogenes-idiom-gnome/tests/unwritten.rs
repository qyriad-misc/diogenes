//! What is not written yet says so. Roadmap package M1.B deletes this file.

#[path = "../../diogenes-ui-model/tests/toy/mod.rs"]
mod toy;

/// A made-up plan would look like a decision.
#[test]
#[should_panic(expected = "roadmap package M1.B")]
fn the_unwritten_resolver_names_its_package() {
    let _ = diogenes_idiom_gnome::resolve_gnome(&toy::HERBARIUM_APP, &diogenes_idiom_gnome::GnomeIdiomRules::STANDARD, &[]);
}
