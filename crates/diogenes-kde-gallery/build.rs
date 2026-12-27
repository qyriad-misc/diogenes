//! Resolves the gallery's definition into its `KdePlan`, and writes that as a `static` for the program to include
//! (`ARCHITECTURE.md`, G7).
//!
//! The archiver's plans are checked in, since people review what a change does to a product (0001 D3.3). Nobody
//! ships the gallery, and it is to show what the rules make of a definition *today*, so nothing of it is checked
//! in that could be stale. The other parts of 0001 hold here too: it is resolved before the program is compiled, by
//! `resolve_kde` with KDE's standard rules, the program has no edge to those, and a plan with anything wrong with
//! it does not build.
//!
//! KXmlGui looks for its file under a data directory, so that is laid out in `OUT_DIR` as an installed app has it.

use std::fmt::Write as _;
use std::path::PathBuf;

use databake::{Bake, CrateEnv};
use diogenes_idiom_kde::{KdeIdiomRules, emit_kde_xmlgui_rc, kde_conformance, resolve_kde};
use diogenes_plan::kde::KdeWindowFrame;

#[path = "src/definition.rs"]
#[allow(dead_code, reason = "the program uses the rest")]
mod definition;

use definition::GALLERY;

/// Of the `.rc`. It is written anew with each build, so no older one is ever compared with it.
const ONLY_VERSION: u32 = 1;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src/definition.rs");

    // No overrides: an app that needs none is what the rules are for.
    let resolution = resolve_kde(&GALLERY, &KdeIdiomRules::STANDARD, &[]);
    let faults: Vec<String> = GALLERY
        .problems()
        .map(|problem| format!("the definition: {problem}"))
        .chain(resolution.diagnostics.iter().map(ToString::to_string))
        .chain(kde_conformance(&resolution.plan, &GALLERY).iter().map(|failure| format!("{} (conformance property {})", failure.problem, failure.property)))
        .collect();
    for fault in &faults {
        println!("cargo::error=The gallery's plan: {}", fault.replace('\n', " "));
    }
    if !faults.is_empty() {
        println!("cargo::error=Correct crates/diogenes-kde-gallery/src/definition.rs, or the row in crates/diogenes-idiom-kde that led to it.");
        return;
    }

    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo says where a build script writes"));
    let plan = &resolution.plan;
    let sealed = emit_kde_xmlgui_rc(plan, &GALLERY, ONLY_VERSION);
    for window in &*plan.windows {
        if let KdeWindowFrame::XmlGuiWindow(gui) = &window.frame {
            let directory = out.join("share/kxmlgui5").join(GALLERY.component);
            write(directory.join(&*gui.xml_file), &sealed.text);
        }
    }

    let mut source = String::new();
    let digest = &sealed.digest.0;
    writeln!(source, "pub static GALLERY_PLAN: diogenes_plan::kde::KdePlan = {};", plan.bake(&CrateEnv::default())).expect("a String takes everything");
    writeln!(source, "pub const GALLERY_RC_DIGEST: diogenes_plan::PlanDigest = diogenes_plan::PlanDigest(::std::borrow::Cow::Borrowed({digest:?}));").expect("a String takes everything");
    write(out.join("plan.rs"), &source);
}

fn write(file: PathBuf, text: &str) {
    let directory = file.parent().expect("it is in a directory");
    std::fs::create_dir_all(directory).unwrap_or_else(|problem| panic!("“{}” could not be made: {problem}", directory.display()));
    std::fs::write(&file, text).unwrap_or_else(|problem| panic!("“{}” could not be written: {problem}", file.display()));
}
