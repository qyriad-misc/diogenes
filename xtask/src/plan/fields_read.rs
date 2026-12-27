//! Whether every field of a plan is read by whoever realises it.
//!
//! A field that no code reads says something about the app that is not so, and nothing else finds it: rustc does not warn, since the fields are public,
//! and `verify` sees no more than words. So the sources are read. A field counts as read
//!
//! - of a **variant**, if a pattern of that variant binds it. There is no other way to it, so this is exact;
//! - of a **struct**, if a pattern of that struct binds it, or `.field` stands somewhere behind something that can be one: behind a field of the plan which
//!   holds that struct, or behind something of which this does not know what it is, as a parameter.
//!
//! `field: _` reads nothing, and neither do `..` and a test. What the plan's own crate reads for its callers, in a method of a plan type, is read.
//!
//! **What it cannot see.** Where several structs have a field of one name, `x.name` may be any of theirs. Such a field is taken for read, and
//! is counted ([`FieldsRead::by_name_alone`]): of each there may be a reader, and of some there may be none. That a field is read does not
//! say that anything is done with it. And only GNOME and KDE have a realiser that this can look at.
//!
//! A field that nobody is to read, or not yet, says so in its own documentation, or in that of the type or the field that it is part of, by the words [`EXCUSED`].

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use syn::visit::{self, Visit};

use crate::failure::CommandFailure;

/// In the documentation of a field or a type of a plan, and then why, or which package will.
const EXCUSED: &str = "No realiser reads";

/// Why a thing is so, on nearly every node: for `plan --explain` and for whoever reads the plan.
const REASON: &str = "Because";

/// What was found out about one platform.
#[derive(Debug, Default)]
pub struct FieldsRead {
    pub fields: usize,
    /// `KdeMessageBoxPlan::dangerous`, `KdePartRealisation::InfoPanel::host`.
    pub unread: Vec<String>,
    /// Read by a name that other types have too, behind something of which nothing is known.
    pub by_name_alone: Vec<String>,
}

/// `KdeMessageBoxPlan`, or `KdePartRealisation` and `InfoPanel`.
type Holder = (String, Option<String>);

#[derive(Debug, Default)]
struct PlanTypes {
    /// Each field, with the types that are named in its own type.
    fields: BTreeMap<(Holder, String), BTreeSet<String>>,
    excused: BTreeSet<(Holder, String)>,
}

fn documentation(attributes: &[syn::Attribute]) -> String {
    let line = |attribute: &syn::Attribute| match &attribute.meta {
        syn::Meta::NameValue(pair) if pair.path.is_ident("doc") => match &pair.value {
            syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) => Some(text.value()),
            _ => None,
        },
        _ => None,
    };
    attributes.iter().filter_map(line).collect::<Vec<_>>().join(" ").split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_for_tests(attributes: &[syn::Attribute]) -> bool {
    attributes.iter().any(|attribute| attribute.path().is_ident("cfg") && attribute.parse_args::<syn::Path>().is_ok_and(|on| on.is_ident("test")))
}

/// Every name in a type: of `Cow<'static, [KdeMenuPlan]>` both.
fn names_in(written: &syn::Type) -> BTreeSet<String> {
    #[derive(Default)]
    struct Names(BTreeSet<String>);
    impl Visit<'_> for Names {
        fn visit_path_segment(&mut self, segment: &syn::PathSegment) {
            self.0.insert(segment.ident.to_string());
            visit::visit_path_segment(self, segment);
        }
    }
    let mut names = Names::default();
    names.visit_type(written);
    names.0
}

impl PlanTypes {
    fn add_file(&mut self, file: &syn::File) {
        for item in &file.items {
            match item {
                syn::Item::Struct(one) => self.add((one.ident.to_string(), None), &one.fields, documentation(&one.attrs).contains(EXCUSED)),
                syn::Item::Enum(one) => {
                    let is_excused = documentation(&one.attrs).contains(EXCUSED);
                    for variant in &one.variants {
                        self.add((one.ident.to_string(), Some(variant.ident.to_string())), &variant.fields, is_excused || documentation(&variant.attrs).contains(EXCUSED));
                    }
                }
                _ => {}
            }
        }
    }

    fn add(&mut self, holder: Holder, fields: &syn::Fields, is_excused: bool) {
        for field in fields {
            let Some(name) = &field.ident else { continue };
            let names = names_in(&field.ty);
            if names.contains(REASON) {
                continue;
            }
            let at = (holder.clone(), name.to_string());
            if is_excused || documentation(&field.attrs).contains(EXCUSED) {
                self.excused.insert(at.clone());
            }
            self.fields.insert(at, names);
        }
    }

    /// Those types that only something excused leads to are excused too.
    fn excuse_what_is_below(&mut self) {
        loop {
            let leads_to = |excused: bool| -> BTreeSet<&String> { self.fields.iter().filter(|(at, _)| self.excused.contains(at) == excused).flat_map(|(_, names)| names).collect() };
            let (from_excused, from_others) = (leads_to(true), leads_to(false));
            let below: Vec<_> = self.fields.keys().filter(|at| !self.excused.contains(at) && from_excused.contains(&at.0.0) && !from_others.contains(&at.0.0)).cloned().collect();
            if below.is_empty() {
                return;
            }
            self.excused.extend(below);
        }
    }
}

/// What some sources read, whatever of it is a plan's.
#[derive(Debug, Default)]
struct Reads {
    /// By a pattern: the last name of its path, and the field.
    bound: BTreeSet<(String, String)>,
    /// `.field`, and the field that it stands behind, if it does.
    behind: BTreeSet<(String, Option<String>)>,
}

/// The field that an expression ends with: `buttons` of `&*plan.buttons.iter()`, as far as that is known.
fn ends_with(expression: &syn::Expr) -> Option<String> {
    match expression {
        syn::Expr::Field(field) => match &field.member {
            syn::Member::Named(name) => Some(name.to_string()),
            syn::Member::Unnamed(_) => None,
        },
        syn::Expr::Reference(inner) => ends_with(&inner.expr),
        syn::Expr::Paren(inner) => ends_with(&inner.expr),
        syn::Expr::Unary(inner) => ends_with(&inner.expr),
        syn::Expr::Index(inner) => ends_with(&inner.expr),
        _ => None,
    }
}

impl Visit<'_> for Reads {
    fn visit_item_mod(&mut self, module: &syn::ItemMod) {
        if !is_for_tests(&module.attrs) {
            visit::visit_item_mod(self, module);
        }
    }

    fn visit_expr_field(&mut self, field: &syn::ExprField) {
        if let syn::Member::Named(name) = &field.member {
            self.behind.insert((name.to_string(), ends_with(&field.base)));
        }
        visit::visit_expr_field(self, field);
    }

    /// `plan.pages = …` writes.
    fn visit_expr_assign(&mut self, assignment: &syn::ExprAssign) {
        self.visit_expr(&assignment.right);
        if let syn::Expr::Field(field) = &*assignment.left {
            self.visit_expr(&field.base);
        }
    }

    fn visit_pat_struct(&mut self, pattern: &syn::PatStruct) {
        let of = pattern.path.segments.last().map(|last| last.ident.to_string()).unwrap_or_default();
        for field in &pattern.fields {
            if let syn::Member::Named(name) = &field.member
                && !matches!(&*field.pat, syn::Pat::Wild(_))
            {
                self.bound.insert((of.clone(), name.to_string()));
            }
        }
        visit::visit_pat_struct(self, pattern);
    }

    /// What is in a macro is no expression to `syn`. Most are lists of them, and `matches!` has a pattern.
    fn visit_macro(&mut self, macro_call: &syn::Macro) {
        use syn::parse::Parser as _;
        use syn::punctuated::Punctuated;
        let expressions = Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated;
        let matching = |input: syn::parse::ParseStream<'_>| {
            let asked: syn::Expr = input.parse()?;
            let _: syn::Token![,] = input.parse()?;
            let pattern = syn::Pat::parse_multi_with_leading_vert(input)?;
            let guard = if input.parse::<Option<syn::Token![if]>>()?.is_some() { Some(input.parse::<syn::Expr>()?) } else { None };
            let _: Option<syn::Token![,]> = input.parse()?;
            Ok((asked, pattern, guard))
        };
        if macro_call.path.segments.last().is_some_and(|name| name.ident == "matches") {
            if let Ok((asked, pattern, guard)) = matching.parse2(macro_call.tokens.clone()) {
                self.visit_expr(&asked);
                self.visit_pat(&pattern);
                guard.iter().for_each(|guard| self.visit_expr(guard));
            }
        } else if let Ok(all) = expressions.parse2(macro_call.tokens.clone()) {
            all.iter().for_each(|one| self.visit_expr(one));
        }
    }
}

fn judge(types: &PlanTypes, reads: &Reads) -> FieldsRead {
    let mut found = FieldsRead { fields: types.fields.len(), ..FieldsRead::default() };
    for at @ ((type_name, variant), field) in types.fields.keys() {
        let last = variant.as_ref().unwrap_or(type_name);
        let is_bound = reads.bound.contains(&(last.clone(), field.clone())) || (variant.is_none() && reads.bound.contains(&("Self".to_owned(), field.clone())));
        if is_bound || types.excused.contains(at) {
            continue;
        }
        let called = || format!("{type_name}::{}{field}", variant.as_ref().map(|variant| format!("{variant}::")).unwrap_or_default());
        if variant.is_some() {
            found.unread.push(called());
            continue;
        }
        let holds = |name: &String| types.fields.iter().filter(move |((_, other), _)| other == name).any(|(_, names)| names.contains(type_name));
        let is_of_the_plan = |name: &String| types.fields.keys().any(|(_, other)| other == name);
        let behind: Vec<&Option<String>> = reads.behind.iter().filter(|(name, _)| name == field).map(|(_, behind)| behind).collect();
        if behind.iter().any(|behind| behind.as_ref().is_some_and(holds)) {
            continue;
        }
        // Behind a field that holds something else it is something else's.
        if !behind.iter().any(|behind| behind.as_ref().is_none_or(|name| !is_of_the_plan(name))) {
            found.unread.push(called());
        } else if types.fields.keys().any(|((other, variant), name)| name == field && variant.is_none() && other != type_name) {
            found.by_name_alone.push(called());
        }
    }
    found
}

fn sources_below(directory: &Path, found: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            sources_below(&path, found)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
    Ok(())
}

fn read(path: &Path) -> Result<syn::File, CommandFailure> {
    let could_not = |problem: String| CommandFailure::CouldNotRun {
        doing: "looking for fields of a plan that nobody reads".to_owned(),
        problem: format!("{}: {problem}", path.display()),
        remedy: "see that the file is there and compiles".to_owned(),
    };
    let text = std::fs::read_to_string(path).map_err(|error| could_not(error.to_string()))?;
    syn::parse_file(&text).map_err(|error| could_not(error.to_string()))
}

/// `platform`: `gnome` or `kde`. `root`: the repository.
pub fn of_platform(platform: &str, root: &Path) -> Result<FieldsRead, CommandFailure> {
    let plan_crate = root.join("crates/diogenes-plan/src");
    let mut types = PlanTypes::default();
    let its_own = read(&plan_crate.join(format!("{platform}.rs")))?;
    types.add_file(&its_own);
    types.excuse_what_is_below();

    let mut reads = Reads::default();
    // Its methods, not the types; and what the types of all platforms do with one.
    reads.visit_file(&its_own);
    let mut sources = Vec::new();
    for directory in [format!("crates/diogenes-realise-{platform}/src"), format!("apps/archiver/{platform}/src")] {
        sources_below(&root.join(&directory), &mut sources).map_err(|error| CommandFailure::CouldNotRun {
            doing: "looking for fields of a plan that nobody reads".to_owned(),
            problem: format!("{directory}: {error}"),
            remedy: "run it from a whole checkout".to_owned(),
        })?;
    }
    for source in sources {
        reads.visit_file(&read(&source)?);
    }
    Ok(judge(&types, &reads))
}

/// How far that goes, for whoever takes a check that passes for more than it is.
pub fn how_far(root: &Path) -> Result<String, CommandFailure> {
    let [gnome, kde] = [of_platform("gnome", root)?, of_platform("kde", root)?];
    let of = |found: &FieldsRead| format!("{} of {}", found.by_name_alone.len(), found.fields);
    Ok(format!(
        "Every field of a plan is read by its realiser, or says that it is not. It is not certain of {} on GNOME and {} on KDE, which are read by a name that other types have too; and on macOS and Windows nothing reads any yet.",
        of(&gnome),
        of(&kde)
    ))
}

/// What `plan --check` says of it.
pub fn unread_fields(root: &Path) -> Result<Vec<String>, CommandFailure> {
    let mut problems = Vec::new();
    for platform in ["gnome", "kde"] {
        let found = of_platform(platform, root)?;
        problems.extend(found.unread.into_iter().map(|field| {
            format!("{platform}: nobody reads `{field}`, so the plan says it and the app does not do it. Read it in crates/diogenes-realise-{platform}, take it out of the plan, or write “{EXCUSED} it” and why in its documentation")
        }));
    }
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage::repository_root;

    /// What is said of `reader`, of these types.
    fn judged(reader: &str) -> FieldsRead {
        const PLAN: &str = r#"
            pub struct ToyPlan { pub windows: Cow<'static, [ToyWindow]>, pub dialog: ToyDialog, pub automation: ToyAutomation, pub because: Because }
            pub struct ToyWindow { pub title: Label, pub part: ToyPart }
            pub struct ToyDialog { pub title: Label, pub dangerous: bool }
            pub enum ToyPart { Panel { host: ToyHost, width: u32 }, Nothing }
            /// No realiser reads it: M4.
            pub struct ToyAutomation { pub methods: Cow<'static, [ToyMethod]> }
            pub struct ToyMethod { pub member: Label }
        "#;
        let mut types = PlanTypes::default();
        types.add_file(&syn::parse_file(PLAN).unwrap());
        types.excused.insert((("ToyPlan".to_owned(), None), "automation".to_owned()));
        types.excuse_what_is_below();
        let mut reads = Reads::default();
        reads.visit_file(&syn::parse_file(reader).unwrap());
        judge(&types, &reads)
    }

    const WHOLE: &str = r#"
        fn show(plan: &ToyPlan) {
            for window in &*plan.windows {
                say(window.title);
                match &window.part { ToyPart::Panel { host, width } => put(host, width), ToyPart::Nothing => {} }
            }
            let ToyDialog { title, dangerous } = &plan.dialog;
        }
    "#;

    #[test]
    fn a_field_that_nobody_reads_is_named() {
        let whole = judged(WHOLE);
        assert_eq!((whole.fields, whole.unread), (11, Vec::<String>::new()));
        // Nobody can say whose title it is that stands behind `window`.
        assert_eq!(whole.by_name_alone, ["ToyWindow::title"]);

        for (from, to, unread) in [
            ("host, width }", "host: _, width }", "ToyPart::Panel::host"),
            ("host, width }", "width, .. }", "ToyPart::Panel::host"),
            ("{ title, dangerous }", "{ title, .. }", "ToyDialog::dangerous"),
            ("&*plan.windows", "nothing", "ToyPlan::windows"),
        ] {
            assert_eq!(judged(&WHOLE.replace(from, to)).unread, [unread], "with `{to}`");
        }
        // Behind a field that is known to hold something else, a name is no other's.
        let of_the_dialog = WHOLE.replace("say(window.title)", "say(plan.dialog.title)");
        assert_eq!(judged(&of_the_dialog).unread, ["ToyWindow::title"]);
    }

    #[test]
    fn what_only_writes_or_tests_reads_nothing_and_a_macro_reads() {
        let without = WHOLE.replace("{ title, dangerous }", "{ title, .. }");
        let with = |more: &str| judged(&format!("{without}\n{more}")).unread;
        assert_eq!(with("#[cfg(test)] mod tests { fn f() { plan.dialog.dangerous; } }"), ["ToyDialog::dangerous"]);
        assert_eq!(with("fn f() { plan.dialog.dangerous = true; }"), ["ToyDialog::dangerous"]);
        assert_eq!(with("fn f() { report(format_args!(\"{:?}\", plan.dialog.dangerous)); }"), Vec::<String>::new());
        assert_eq!(with("fn f() { matches!(plan.dialog, ToyDialog { dangerous: true, .. }); }"), Vec::<String>::new());
    }

    #[test]
    fn every_field_of_a_plan_is_read_by_its_realiser_or_says_that_it_is_not() {
        let mut unread = Vec::new();
        for platform in ["gnome", "kde"] {
            let found = of_platform(platform, repository_root()).unwrap();
            println!("observed: of {} fields of {platform}'s plan {} are read by a name that others have too: {:?}", found.fields, found.by_name_alone.len(), found.by_name_alone);
            unread.extend(found.unread);
        }
        assert_eq!(unread, Vec::<String>::new());
    }
}
