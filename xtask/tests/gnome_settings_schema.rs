//! That GLib's own compiler takes the settings schema that is emitted: the archiver's, which is checked in, and one with a
//! setting of every type and with texts that need escaping.
//!
//! `glib-compile-schemas` is there in `nix develop`, and on most Linux hosts. Where it is not, this says so and tries nothing.

#[path = "../../crates/diogenes-ui-model/tests/toy/mod.rs"]
mod toy;

use std::path::Path;
use std::process::Command;

use diogenes_idiom_gnome::{GnomeIdiomRules, emit_gnome_gsettings_schema, gnome_gsettings_schema_file, resolve_gnome};
use diogenes_ui_model::{AppDefinition, ParamConstant, SettingDeclaration, SettingType, SettingsDeclaration};
use toy::HERBARIUM_APP;

/// `None`: there is no such program here.
fn compiled(directory: &Path) -> Option<Result<(), String>> {
    let run = Command::new("glib-compile-schemas").args(["--strict", "--dry-run"]).arg(directory).output();
    let output = match run {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            println!("not tried: there is no `glib-compile-schemas` on this host");
            return None;
        }
        Err(error) => panic!("`glib-compile-schemas` could not be run: {error}"),
    };
    let said = String::from_utf8_lossy(&output.stderr).into_owned();
    Some(if output.status.success() && said.is_empty() { Ok(()) } else { Err(said) })
}

#[test]
fn the_checked_in_schema_compiles() {
    let plans = Path::new(env!("CARGO_MANIFEST_DIR")).join("../plans/gnome");
    assert!(matches!(compiled(&plans), None | Some(Ok(()))), "{:?}", compiled(&plans));
}

#[test]
fn every_type_of_setting_compiles() {
    const CAPTION: SettingDeclaration = SettingDeclaration {
        value: SettingType::Text,
        default: ParamConstant::Text("Ann's \\ \"R&D\" <b>\n\u{1}"),
        ..SettingDeclaration::new(diogenes_ui_model::SettingId("awkward"))
    };
    let settings = SettingsDeclaration { without_page: &[CAPTION], ..HERBARIUM_APP.settings };
    let definition = AppDefinition { settings, ..HERBARIUM_APP };
    let plan = resolve_gnome(&definition, &GnomeIdiomRules::STANDARD, &[]).plan;
    let schema = emit_gnome_gsettings_schema(&plan, &definition).text;

    // Cargo's own place for a test's files, which no other test of this crate uses under this name.
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("gnome-settings-schema");
    std::fs::create_dir_all(&directory).expect("there is room for a file");
    let file = directory.join(gnome_gsettings_schema_file(&definition));
    std::fs::write(&file, &schema).expect("it can be written");
    let Some(outcome) = compiled(&directory) else { return };
    assert_eq!(outcome, Ok(()), "{schema}");

    // That the compiler is heard at all, and that the bounds are among what it looks at.
    let resolution = schema.replacen("<default>300<", "<default>71<", 1);
    assert_ne!(resolution, schema);
    std::fs::write(&file, resolution).expect("it can be written");
    assert!(compiled(&directory).is_some_and(|outcome| outcome.is_err()));
}
