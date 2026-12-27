//! The examples are what `cargo xtask verify` holds to the plan where the program itself cannot be brought to do a thing. So they have to do
//! as the program does (0048 amendment 20).

use std::fs;
use std::path::Path;

/// Everything under `examples/`, by name.
fn sources(folder: &Path) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(sources(&path));
        } else {
            found.push((path.display().to_string(), fs::read_to_string(&path).unwrap()));
        }
    }
    found
}

#[test]
fn a_setting_begins_in_an_example_as_the_plan_has_it() {
    let sources = sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("examples"));
    let composed: Vec<_> = sources.iter().filter(|(_, source)| source.contains("ArchiverComposition::new(")).collect();
    assert_eq!(composed.len(), 2, "two of them are the app with something else about it");
    for (path, source) in composed {
        assert!(!source.contains("as_declared"), "{path} begins with what the definition declares");
        assert!(source.contains("GNOME_PLAN.setting_defaults"), "{path} does not begin with what the plan has");
    }
}
