//! What the settings schema says, tried on the toy, which has a setting of every type. That `glib-compile-schemas` takes it
//! is tried in `xtask/tests/gnome_settings_schema.rs`.

#[path = "../../diogenes-ui-model/tests/toy/mod.rs"]
mod toy;

use diogenes_idiom_gnome::{GnomeIdiomRules, emit_gnome_gsettings_schema, resolve_gnome};
use diogenes_plan::PlanDigest;
use diogenes_ui_model::*;
use toy::HERBARIUM_APP;
use toy::ids::*;

/// The text of one key, without the lines around it.
fn key<'a>(schema: &'a str, name: &str) -> &'a str {
    let (_, after) = schema.split_once(&format!("<key name=\"{name}\"")).unwrap_or_else(|| panic!("no key `{name}` in\n{schema}"));
    after.split_once("</key>").expect("a key ends").0
}

#[test]
fn every_setting_offered_has_a_key_of_its_type() {
    let plan = resolve_gnome(&HERBARIUM_APP, &GnomeIdiomRules::STANDARD, &[]).plan;
    let schema = emit_gnome_gsettings_schema(&plan, &HERBARIUM_APP).text;
    assert!(schema.contains("<schema id=\"org.example.Herbarium\" path=\"/org/example/Herbarium/\">"), "{schema}");
    for declared in HERBARIUM_APP.settings.offered_on(Platform::Gnome) {
        key(&schema, declared.id.0);
    }
    assert_eq!(schema.matches("<key ").count(), HERBARIUM_APP.settings.offered_on(Platform::Gnome).count() + 3, "and one for the digest, one for the pane and one for the columns");
    assert!(key(&schema, "specimen-list-columns").starts_with(" type=\"as\">") && key(&schema, "specimen-list-columns").contains("<default>[]</default>"));
    assert!(key(&schema, "side-pane-shown").contains("type=\"b\"") && key(&schema, "side-pane-shown").contains("<default>false</default>"));

    let resolution = key(&schema, SETTING_RESOLUTION.id().0);
    assert!(resolution.starts_with(" type=\"x\">") && resolution.contains("<range min=\"72\" max=\"1200\"/>") && resolution.contains("<default>300</default>"), "{resolution}");
    let content = key(&schema, SETTING_CONTENT.0);
    assert!(content.contains("<choice value=\"scans\"/>") && content.contains("<default>'scans'</default>"), "{content}");
    assert!(key(&schema, SETTING_WITH_NOTES.id().0).contains("<default>false</default>"));
    // No folder has been chosen; and one that no page shows is there too.
    assert!(key(&schema, SETTING_FOLDER.0).contains("<default>''</default>"));
    assert!(key(&schema, SETTING_TRUSTED_SOURCES.0).contains("type=\"s\""));
}

/// 0048 section 3: never what is declared.
#[test]
fn a_default_is_the_plans() {
    let mut plan = resolve_gnome(&HERBARIUM_APP, &GnomeIdiomRules::STANDARD, &[]).plan;
    let as_declared = emit_gnome_gsettings_schema(&plan, &HERBARIUM_APP);
    let planned = plan.setting_defaults.to_mut().iter_mut().find(|planned| planned.setting == SETTING_WITH_NOTES.id()).expect("it is offered");
    planned.value = ParamConstant::Flag(true);
    let schema = emit_gnome_gsettings_schema(&plan, &HERBARIUM_APP);
    assert!(key(&schema.text, SETTING_WITH_NOTES.id().0).contains("<default>true</default>"));
    assert_ne!(schema.digest, as_declared.digest, "an installed file with the old default is another file");
}

/// 0018 item 5.
#[test]
fn the_schema_carries_its_own_digest() {
    let mut plan = resolve_gnome(&HERBARIUM_APP, &GnomeIdiomRules::STANDARD, &[]).plan;
    let schema = emit_gnome_gsettings_schema(&plan, &HERBARIUM_APP);
    let digest = schema.digest.to_string();
    assert!(key(&schema.text, "plan-digest").contains(&format!("<default>'{digest}'</default>")), "{}", schema.text);
    assert_eq!(PlanDigest::seal(&schema.text.replace(&digest, PlanDigest::BLANK)), schema, "it is of the text with a blank in its place");

    // What the file does not say changes nothing in it.
    plan.windows.to_mut()[0].default_width += 1;
    assert_eq!(emit_gnome_gsettings_schema(&plan, &HERBARIUM_APP), schema);
}

#[test]
fn what_an_author_writes_is_text_and_no_markup() {
    const CAPTION: SettingDeclaration = SettingDeclaration {
        value: SettingType::Text,
        default: ParamConstant::Text("Ann's \\ \"R&D\" <b>\n\u{1}"),
        ..SettingDeclaration::new(SETTING_CAPTION)
    };
    let definition = AppDefinition { settings: SettingsDeclaration { pages: &[], without_page: &[CAPTION] }, ..HERBARIUM_APP };
    let plan = resolve_gnome(&definition, &GnomeIdiomRules::STANDARD, &[]).plan;
    let schema = emit_gnome_gsettings_schema(&plan, &definition).text;
    assert!(key(&schema, SETTING_CAPTION.0).contains(r"<default>'Ann\'s \\ &quot;R&amp;D&quot; &lt;b&gt;\n\u0001'</default>"), "{schema}");
}
