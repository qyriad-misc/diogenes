//! What is not written yet says so. Roadmap package M1.D deletes this file.

#[path = "../../diogenes-ui-model/tests/toy/mod.rs"]
mod toy;

/// A made-up plan would look like a decision.
#[test]
#[should_panic(expected = "roadmap package M1.D")]
fn the_unwritten_resolver_names_its_package() {
    let _ = diogenes_idiom_windows::resolve_windows(&toy::HERBARIUM_APP, &diogenes_idiom_windows::WindowsIdiomRules::STANDARD, &[]);
}
