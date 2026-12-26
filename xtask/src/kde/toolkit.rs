//! What `kde-check` holds `diogenes-kde-toolkit` to in place of a size (0038).
//!
//! A size said only that something had been built. These say that something is wrong,
//! whatever the size: an argument that C++ may keep, a wrapper nobody calls, `unsafe`
//! outside the one crate that answers for it, more generated units than anybody has
//! argued for. The figures are printed and limit nothing.
//!
//! All of it reads source text: the vendored headers and our Rust. So it needs neither
//! Qt nor libclang, and the bare suite runs it on every push.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
use syn::visit::Visit;

use super::check::{rust_files_below, without_comments};
use super::read_text;
use super::wrappers::{SysCrate, Wrapper, Wrappers};
use crate::failure::CommandFailure;

/// 0004 "Revisit if", as 0038 item 1 words it. Passing it needs a recorded comparison.
const UNITS_BEFORE_A_COMPARISON: usize = 150;

/// The files of the `-sys` crate that declare what can be called.
const DECLARATIONS: &[&str] = &["bindings.rs", "supplement.rs", "callback_signatures.rs"];

/// The crates that use the toolkit in a program, each with its root: these may call the
/// wrappers, and hold no `unsafe` of their own (0038 items 5.1 and 5.2).
const PRODUCT_ROOTS: &[&str] =
    &["crates/diogenes-realise-kde/src/lib.rs", "crates/diogenes-kde-gallery/src/main.rs", "apps/archiver/kde/src/main.rs"];

/// How a wrapper that only tests call says so, at the start of a line of its documentation.
const FOR_TESTS: &str = "For tests:";

/// Printed by `kde-check`, and limited by nothing but `units` (0038 item 2).
#[derive(Debug)]
pub struct ToolkitFigures {
    /// Functions of the generated ABI, the supplement and the callback registrations that the
    /// toolkit names: the C++ contracts somebody here has read and vouches for.
    crossings: usize,
    units: usize,
    code_lines: usize,
    comment_lines: usize,
    unsafe_blocks: usize,
}

impl fmt::Display for ToolkitFigures {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ToolkitFigures { crossings, units, code_lines, comment_lines, unsafe_blocks } = self;
        write!(
            f,
            "the toolkit names {crossings} functions of the C interface, from {units} generated units (a comparison is due above \
             {UNITS_BEFORE_A_COMPARISON}), in {code_lines} lines of code and {comment_lines} of comments, with {unsafe_blocks} unsafe blocks."
        )
    }
}

/// One of our Rust files.
#[derive(Debug)]
struct RustSource {
    path: PathBuf,
    text: String,
}

impl RustSource {
    fn read(path: PathBuf) -> Result<Self, CommandFailure> {
        Ok(RustSource { text: read_text(&path)?, path })
    }

    fn tokens(&self) -> Result<TokenStream, CommandFailure> {
        self.text.parse().map_err(|error: proc_macro2::LexError| self.unreadable(&error.to_string()))
    }

    fn syntax(&self) -> Result<syn::File, CommandFailure> {
        syn::parse_file(&self.text).map_err(|error| self.unreadable(&format!("line {}: {error}", error.span().start().line)))
    }

    fn unreadable(&self, problem: &str) -> CommandFailure {
        CommandFailure::CouldNotRun {
            doing: format!("reading {} as Rust", self.path.display()),
            problem: problem.to_owned(),
            remedy: "make the file compile first".to_owned(),
        }
    }
}

/// Everything these checks look at, so that a test can change one thing in it.
#[derive(Debug)]
pub struct ToolkitAsFound {
    wrappers: Wrappers,
    /// By unit, the text of its vendored `.hpp`.
    headers: BTreeMap<String, String>,
    declarations: Vec<RustSource>,
    toolkit: Vec<RustSource>,
    /// The sources of the crates in `PRODUCT_ROOTS`, without their examples and tests.
    product: Vec<RustSource>,
    /// The files that `PRODUCT_ROOTS` names.
    roots: Vec<PathBuf>,
}

impl ToolkitAsFound {
    pub fn read(sys: &SysCrate) -> Result<Self, CommandFailure> {
        let repository = sys.root.parent().and_then(Path::parent).expect("the -sys crate is in crates/");
        let below = |directory: &Path| rust_files_below(directory)?.into_iter().map(RustSource::read).collect::<Result<Vec<_>, _>>();

        let wrappers = sys.wrappers()?;
        let mut headers = BTreeMap::new();
        for wrapper in &wrappers.units {
            headers.insert(wrapper.unit.clone(), read_text(&sys.vendored().join(wrapper.file("hpp")))?);
        }
        let roots: Vec<PathBuf> = PRODUCT_ROOTS.iter().map(|root| repository.join(root)).collect();
        let mut product = Vec::new();
        for root in &roots {
            product.extend(below(root.parent().expect("a crate's root is in its src/"))?);
        }
        Ok(ToolkitAsFound {
            wrappers,
            headers,
            declarations: DECLARATIONS.iter().map(|name| RustSource::read(sys.root.join("src").join(name))).collect::<Result<_, _>>()?,
            toolkit: below(&sys.toolkit_sources())?,
            product,
            roots,
        })
    }

    pub fn figures(&self) -> Result<ToolkitFigures, CommandFailure> {
        let declared = declared_functions(&self.declarations)?;
        let mut named = BTreeSet::new();
        let mut figures =
            ToolkitFigures { crossings: 0, units: self.wrappers.units.len(), code_lines: 0, comment_lines: 0, unsafe_blocks: 0 };
        for source in &self.toolkit {
            let tokens = source.tokens()?;
            figures.unsafe_blocks += unsafe_blocks(tokens.clone());
            each_name(tokens, &mut |name| {
                if declared.contains(&name.to_string()) {
                    named.insert(name.to_string());
                }
            });
            for line in source.text.lines().map(str::trim).filter(|line| !line.is_empty()) {
                if line.starts_with("//") {
                    figures.comment_lines += 1;
                } else {
                    figures.code_lines += 1;
                }
            }
        }
        figures.crossings = named.len();
        Ok(figures)
    }

    /// Every rule of 0038 that is broken, one sentence each.
    pub fn problems(&self) -> Result<Vec<String>, CommandFailure> {
        let mut problems = Vec::new();
        let units = self.wrappers.units.len();
        if units > UNITS_BEFORE_A_COMPARISON {
            problems.push(format!(
                "wrappers.toml has {units} units, over {UNITS_BEFORE_A_COMPARISON}: compare generated against hand-written for the class \
                 that needed the last ones, and record the result in 0004 with a new number or a new route (its \"Revisit if\"; 0038 item 1)"
            ));
        }
        problems.extend(self.what_may_be_kept()?);
        problems.extend(self.uncalled_wrappers()?.iter().map(UncalledWrapper::to_string));
        for root in &self.roots {
            let source = self.product.iter().find(|source| source.path == *root);
            if !source.map(RustSource::syntax).transpose()?.is_some_and(|file| forbids_unsafe_code(&file)) {
                problems.push(format!(
                    "{} does not begin with `#![forbid(unsafe_code)]`: what needs `unsafe` belongs into diogenes-kde-toolkit, behind a safe \
                     function (0038 item 5.1)",
                    root.display()
                ));
            }
        }
        Ok(problems)
    }

    /// 0004 D3 rule 8: no argument that C++ may keep, unless `not_kept` says why it does not.
    fn what_may_be_kept(&self) -> Result<Vec<String>, CommandFailure> {
        let mut named_at: BTreeMap<String, PathBuf> = BTreeMap::new();
        for source in &self.toolkit {
            each_name(source.tokens()?, &mut |name| {
                named_at.entry(name.to_string()).or_insert_with(|| source.path.clone());
            });
        }

        let mut problems = Vec::new();
        for wrapper in &self.wrappers.units {
            let suspects = parameters_without_const(&self.headers[&wrapper.unit]);
            for (function, parameters) in &suspects {
                if let Some(path) = named_at.get(function)
                    && !wrapper.not_kept.contains_key(function)
                {
                    problems.extend(parameters.iter().map(|parameter| {
                        MayKeepATemporary {
                            function: function.clone(),
                            parameter: parameter.clone(),
                            unit: wrapper.unit.clone(),
                            named_at: path.clone(),
                        }
                        .to_string()
                    }));
                }
            }
            problems.extend(needless_exceptions(wrapper, &suspects, &named_at));
        }
        Ok(problems)
    }

    /// 0038 item 5.2: nothing is wrapped in advance.
    fn uncalled_wrappers(&self) -> Result<Vec<UncalledWrapper>, CommandFailure> {
        let mut named = BTreeSet::new();
        let mut called = BTreeSet::new();
        for source in self.toolkit.iter().chain(&self.product) {
            each_use(source.tokens()?, &mut |name, is_a_call| {
                named.insert(name.to_string());
                if is_a_call {
                    called.insert(name.to_string());
                }
            });
        }
        // A function may be passed on by its bare name. A method cannot, and a field or a variable
        // is often called what a method is.
        let is_used = |wrapper: &OfferedWrapper| if wrapper.is_a_method { called.contains(&wrapper.name) } else { named.contains(&wrapper.name) };
        let mut uncalled = Vec::new();
        for source in &self.toolkit {
            let mut offered = OfferedWrappers::default();
            offered.visit_file(&source.syntax()?);
            uncalled.extend(offered.found.into_iter().filter(|wrapper| !wrapper.is_for_tests && !is_used(wrapper)).map(|wrapper| {
                UncalledWrapper { file: source.path.clone(), line: wrapper.line, name: wrapper.name }
            }));
        }
        Ok(uncalled)
    }
}

/// A generated function that the toolkit names, whose argument C++ may keep.
#[derive(Debug)]
struct MayKeepATemporary {
    function: String,
    parameter: String,
    unit: String,
    named_at: PathBuf,
}

impl fmt::Display for MayKeepATemporary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let MayKeepATemporary { function, parameter, unit, named_at } = self;
        write!(
            f,
            "{}: `{function}` takes `{parameter}` as something C++ may keep or write to, and the generated code gives it a variable that is \
             gone when the call returns. Use a function that takes a pointer to storage of ours, or say under `not_kept` of `{unit}` in \
             wrappers.toml why it is neither kept nor written (0038 item 3)",
            named_at.display()
        )
    }
}

/// A public function of the toolkit that no program of ours calls.
#[derive(Debug)]
struct UncalledWrapper {
    file: PathBuf,
    line: usize,
    name: String,
}

impl fmt::Display for UncalledWrapper {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let UncalledWrapper { file, line, name } = self;
        write!(
            f,
            "{}:{line}: `{name}` is called by neither the toolkit, the realiser, the gallery nor the app. Delete it, or write its caller; if a \
             test cannot do without it, begin a line of its documentation with `{FOR_TESTS}` and say what for (0038 item 5.2)",
            file.display()
        )
    }
}

/// `not_kept` rows that excuse nothing, or give no reason.
fn needless_exceptions(wrapper: &Wrapper, suspects: &BTreeMap<String, Vec<String>>, named_at: &BTreeMap<String, PathBuf>) -> Vec<String> {
    let unit = &wrapper.unit;
    let problem_with = |(function, why): (&String, &String)| {
        if !suspects.contains_key(function) {
            Some(format!(
                "wrappers.toml, `{unit}`: `not_kept` names `{function}`, but that unit declares no such function with a string, list or map \
                 that is not `const`. Remove the row, or put it on the unit that declares the function"
            ))
        } else if !named_at.contains_key(function) {
            Some(format!("wrappers.toml, `{unit}`: `not_kept` excuses `{function}`, which the toolkit does not name. Remove the row"))
        } else if why.trim().is_empty() {
            Some(format!("wrappers.toml, `{unit}`: `not_kept` gives no reason for `{function}`: say what C++ does with the argument"))
        } else {
            None
        }
    };
    wrapper.not_kept.iter().filter_map(problem_with).collect()
}

/// The functions a vendored header declares with a string, list or map parameter that is not
/// `const`, each with those parameters.
///
/// The generator writes `const QString&` as `const libqt_string` and `QString&` as plain
/// `libqt_string`. The Rust declarations cannot say which it was: bindgen drops `const` from an
/// argument passed by value.
fn parameters_without_const(header: &str) -> BTreeMap<String, Vec<String>> {
    let mut found = BTreeMap::new();
    for (function, parameters) in declarations_of_header(header) {
        let suspect: Vec<String> = parameters
            .iter()
            .filter(|parameter| ["libqt_string", "libqt_list", "libqt_map"].contains(&leading_name(parameter)))
            .map(|parameter| parameter[parameter.rfind(|c: char| !is_part_of_a_name(c)).map_or(0, |at| at + 1)..].to_owned())
            .collect();
        if !suspect.is_empty() {
            found.insert(function, suspect);
        }
    }
    found
}

/// Every function a vendored header declares, with its parameters as they are written.
fn declarations_of_header(header: &str) -> Vec<(String, Vec<String>)> {
    let code: String = without_comments(header).lines().filter(|line| !line.starts_with('#')).map(|line| format!("{line}\n")).collect();
    code.split(';')
        .filter_map(|declaration| {
            let (before, after) = declaration.split_once('(')?;
            let function = before.rsplit(|c| !is_part_of_a_name(c)).next().filter(|name| !name.is_empty())?;
            let parameters = after.rsplit_once(')')?.0;
            Some((function.to_owned(), parameters.split(',').map(|parameter| parameter.trim().to_owned()).collect()))
        })
        .collect()
}

fn is_part_of_a_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

fn leading_name(text: &str) -> &str {
    &text[..text.find(|c| !is_part_of_a_name(c)).unwrap_or(text.len())]
}

fn declared_functions(declarations: &[RustSource]) -> Result<BTreeSet<String>, CommandFailure> {
    #[derive(Debug, Default)]
    struct ForeignFunctions(BTreeSet<String>);

    impl Visit<'_> for ForeignFunctions {
        fn visit_foreign_item_fn(&mut self, function: &syn::ForeignItemFn) {
            self.0.insert(function.sig.ident.to_string());
        }
    }

    let mut functions = ForeignFunctions::default();
    for source in declarations {
        functions.visit_file(&source.syntax()?);
    }
    Ok(functions.0)
}

/// Every name in the code, macros' arguments included. Comments and documentation are none.
fn each_name(tokens: TokenStream, meet: &mut dyn FnMut(&proc_macro2::Ident)) {
    for token in tokens {
        match token {
            TokenTree::Ident(name) => meet(&name),
            TokenTree::Group(group) => each_name(group.stream(), meet),
            TokenTree::Punct(_) | TokenTree::Literal(_) => {}
        }
    }
}

/// The names in the code that may be uses of a function. Not among them: the name that a `fn`
/// defines, what `use` only brings in or passes on, and whatever is `#[cfg(test)]`.
///
/// Each is met with whether it is written as a method is when it is used: `x.name(…)`,
/// `x.name::<T>(…)` or `Class::name`.
fn each_use(tokens: TokenStream, meet: &mut dyn FnMut(&proc_macro2::Ident, bool)) {
    let mut tokens = tokens.into_iter().peekable();
    // How much of a `::` has just gone by; a lone `:` is before a value or a type.
    let mut colons = 0;
    while let Some(token) = tokens.next() {
        let is_in_a_path = colons == 2;
        colons = match &token {
            TokenTree::Punct(mark) if mark.as_char() == ':' && (colons == 1 || mark.spacing() == Spacing::Joint) => colons + 1,
            _ => 0,
        };
        match token {
            TokenTree::Punct(mark) if mark.as_char() == '#' => {
                let is_for_tests = |next: &TokenTree| matches!(next, TokenTree::Group(group) if is_cfg_test(group));
                if tokens.next_if(is_for_tests).is_some() {
                    // The item ends with its body, or without one at a semicolon.
                    for token in tokens.by_ref() {
                        match token {
                            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => break,
                            TokenTree::Punct(mark) if mark.as_char() == ';' => break,
                            _ => {}
                        }
                    }
                }
            }
            TokenTree::Ident(keyword) if keyword == "fn" => {
                tokens.next_if(|next| matches!(next, TokenTree::Ident(_)));
            }
            // `use<'a>` in a type is no import.
            TokenTree::Ident(keyword) if keyword == "use" && !matches!(tokens.peek(), Some(TokenTree::Punct(mark)) if mark.as_char() == '<') => {
                let imported = tokens.by_ref().take_while(|token| !matches!(token, TokenTree::Punct(mark) if mark.as_char() == ';'));
                each_renamed(imported.collect(), &mut |name| meet(name, true));
            }
            TokenTree::Ident(name) => {
                let is_a_call = match tokens.peek() {
                    Some(TokenTree::Group(group)) => group.delimiter() == Delimiter::Parenthesis,
                    Some(TokenTree::Punct(mark)) => mark.as_char() == ':' && mark.spacing() == Spacing::Joint,
                    _ => false,
                };
                meet(&name, is_a_call || is_in_a_path);
            }
            TokenTree::Group(group) => each_use(group.stream(), meet),
            TokenTree::Punct(_) | TokenTree::Literal(_) => {}
        }
    }
}

/// `use a::b as c`: from here on the code says `c`, so `b` counts as used.
fn each_renamed(imported: TokenStream, meet: &mut dyn FnMut(&proc_macro2::Ident)) {
    let mut before = None;
    for token in imported {
        match token {
            TokenTree::Ident(name) if name == "as" => {
                if let Some(original) = before.take() {
                    meet(&original);
                }
            }
            TokenTree::Ident(name) => before = Some(name),
            TokenTree::Group(group) => each_renamed(group.stream(), meet),
            TokenTree::Punct(_) | TokenTree::Literal(_) => before = None,
        }
    }
}

fn is_cfg_test(attribute: &proc_macro2::Group) -> bool {
    attribute.delimiter() == Delimiter::Bracket && attribute.stream().to_string().replace(' ', "") == "cfg(test)"
}

fn unsafe_blocks(tokens: TokenStream) -> usize {
    let mut blocks = 0;
    let mut after_unsafe = false;
    for token in tokens {
        if let TokenTree::Group(group) = &token {
            if after_unsafe && group.delimiter() == Delimiter::Brace {
                blocks += 1;
            }
            blocks += unsafe_blocks(group.stream());
        }
        after_unsafe = matches!(&token, TokenTree::Ident(name) if name == "unsafe");
    }
    blocks
}

fn forbids_unsafe_code(file: &syn::File) -> bool {
    file.attrs.iter().any(|attribute| {
        let syn::Meta::List(list) = &attribute.meta else { return false };
        let mut names_it = false;
        each_name(list.tokens.clone(), &mut |lint| names_it |= lint == "unsafe_code");
        list.path.is_ident("forbid") && names_it
    })
}

/// What a file offers to other crates: every `pub fn`, and every method of a `pub trait`.
#[derive(Debug, Default)]
struct OfferedWrappers {
    found: Vec<OfferedWrapper>,
}

#[derive(Debug)]
struct OfferedWrapper {
    name: String,
    line: usize,
    is_a_method: bool,
    is_for_tests: bool,
}

impl OfferedWrappers {
    fn offer(&mut self, signature: &syn::Signature, attributes: &[syn::Attribute]) {
        self.found.push(OfferedWrapper {
            name: signature.ident.to_string(),
            line: signature.ident.span().start().line,
            is_a_method: signature.receiver().is_some(),
            is_for_tests: attributes.iter().any(says_it_is_for_tests),
        });
    }
}

impl Visit<'_> for OfferedWrappers {
    fn visit_item_fn(&mut self, function: &syn::ItemFn) {
        if matches!(function.vis, syn::Visibility::Public(_)) {
            self.offer(&function.sig, &function.attrs);
        }
    }

    fn visit_impl_item_fn(&mut self, function: &syn::ImplItemFn) {
        if matches!(function.vis, syn::Visibility::Public(_)) {
            self.offer(&function.sig, &function.attrs);
        }
    }

    fn visit_item_trait(&mut self, item: &syn::ItemTrait) {
        if matches!(item.vis, syn::Visibility::Public(_)) {
            for method in &item.items {
                if let syn::TraitItem::Fn(method) = method {
                    self.offer(&method.sig, &method.attrs);
                }
            }
        }
    }
}

fn says_it_is_for_tests(attribute: &syn::Attribute) -> bool {
    let syn::Meta::NameValue(documentation) = &attribute.meta else { return false };
    let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(text), .. }) = &documentation.value else { return false };
    documentation.path.is_ident("doc")
        && text.value().lines().any(|line| line.trim_start().strip_prefix(FOR_TESTS).is_some_and(|why| !why.trim().is_empty()))
}

/// The tree as it is, with one rule broken in memory: each test shows that the check it is
/// named after fails, on the real toolkit and not on a likeness of it.
#[cfg(test)]
mod tests {
    use super::*;

    fn as_found() -> ToolkitAsFound {
        ToolkitAsFound::read(&SysCrate::locate()).unwrap_or_else(|failure| panic!("{failure}"))
    }

    fn problems(tree: &ToolkitAsFound) -> Vec<String> {
        tree.problems().unwrap_or_else(|failure| panic!("{failure}"))
    }

    /// The one problem there is, which must be about `what`.
    #[track_caller]
    fn assert_one_problem(tree: &ToolkitAsFound, what: &[&str]) {
        let problems = problems(tree);
        assert_eq!(problems.len(), 1, "{problems:#?}");
        for part in what {
            assert!(problems[0].contains(part), "`{part}` is not in: {}", problems[0]);
        }
    }

    fn add_to_the_toolkit(tree: &mut ToolkitAsFound, code: &str) {
        tree.toolkit.push(RustSource { path: PathBuf::from("added.rs"), text: code.to_owned() });
    }

    fn unit_of<'a>(tree: &'a mut ToolkitAsFound, unit: &str) -> &'a mut Wrapper {
        tree.wrappers.units.iter_mut().find(|wrapper| wrapper.unit == unit).expect("the unit is in wrappers.toml")
    }

    #[test]
    fn the_toolkit_keeps_its_rules() {
        assert_eq!(problems(&as_found()), Vec::<String>::new());
    }

    #[test]
    fn unit_151_asks_for_a_comparison_and_unit_150_does_not() {
        let mut tree = as_found();
        let add = |tree: &mut ToolkitAsFound| {
            let unit = format!("invented/lib{}", tree.wrappers.units.len());
            let entry = format!("unit = \"{unit}\"\nlinks = [\"Qt6Core\"]\nfeature = \"core\"\nbecause = \"a test\"");
            tree.headers.insert(unit, String::new());
            tree.wrappers.units.push(toml::from_str(&entry).expect("a valid entry"));
        };
        while tree.wrappers.units.len() < UNITS_BEFORE_A_COMPARISON {
            add(&mut tree);
        }
        assert_eq!(problems(&tree), Vec::<String>::new());
        add(&mut tree);
        assert_one_problem(&tree, &["151 units", "compare"]);
    }

    /// `QVariant(QLatin1String)`, whose parameter is written without `const`.
    const TAKES_WITHOUT_CONST: &str = "fn f(text: sys::libqt_string) { unsafe { sys::QVariant_New42(text) }; }";

    #[test]
    fn naming_a_function_that_may_keep_its_argument_needs_a_reason() {
        let mut tree = as_found();
        add_to_the_toolkit(&mut tree, TAKES_WITHOUT_CONST);
        assert_one_problem(&tree, &["`QVariant_New42` takes `string`", "`libqvariant`", "added.rs", "not_kept"]);

        let reasons = &mut unit_of(&mut tree, "libqvariant").not_kept;
        reasons.insert("QVariant_New42".to_owned(), "the constructor copies the bytes".to_owned());
        assert_eq!(problems(&tree), Vec::<String>::new());

        unit_of(&mut tree, "libqvariant").not_kept.insert("QVariant_New42".to_owned(), " ".to_owned());
        assert_one_problem(&tree, &["gives no reason for `QVariant_New42`"]);
    }

    #[test]
    fn an_import_under_another_name_does_not_hide_it() {
        let mut tree = as_found();
        add_to_the_toolkit(&mut tree, "use diogenes_kde_qt6c_sys::QVariant_New42 as new_text;");
        assert_one_problem(&tree, &["`QVariant_New42`"]);
    }

    #[test]
    fn an_exception_that_excuses_nothing_is_refused() {
        let mut tree = as_found();
        unit_of(&mut tree, "libqvariant").not_kept.insert("QVariant_New42".to_owned(), "copied".to_owned());
        assert_one_problem(&tree, &["`QVariant_New42`, which the toolkit does not name"]);

        let mut tree = as_found();
        unit_of(&mut tree, "libqvariant").not_kept.insert("QVariant_ToInt".to_owned(), "copied".to_owned());
        assert_one_problem(&tree, &["`QVariant_ToInt`", "declares no such function"]);
    }

    /// The function that 0038 found: KConfig keeps `reference`, and the ABI gives it a local.
    #[test]
    fn a_reference_is_told_from_a_value_by_its_const() {
        let header = "\
#ifdef __cplusplus
extern \"C\" {
#endif
KCoreConfigSkeleton__ItemPath* KCoreConfigSkeleton_AddItemPath(KCoreConfigSkeleton* self, const libqt_string name, libqt_string reference);
void KCoreConfigSkeleton__ItemPathList_New(const libqt_string group, libqt_list /* of libqt_string */ reference, const libqt_map /* of int to QVariant* */ m);
libqt_string KCoreConfigSkeleton_CurrentGroup(const KCoreConfigSkeleton* self);
";
        let found = parameters_without_const(header);
        let expected = [("KCoreConfigSkeleton_AddItemPath", "reference"), ("KCoreConfigSkeleton__ItemPathList_New", "reference")];
        assert_eq!(found, expected.map(|(function, parameter)| (function.to_owned(), vec![parameter.to_owned()])).into());
    }

    /// If upstream lays a declaration out in a way that the reader of headers does not know, the
    /// check above would look past it. bindgen reads the same headers with a real parser.
    #[test]
    fn no_declared_function_escapes_the_reader_of_headers() {
        let tree = as_found();
        let read: BTreeSet<String> = tree.headers.values().flat_map(|header| declarations_of_header(header)).map(|(function, _)| function).collect();
        let bindings = tree.declarations.iter().filter(|source| !source.path.ends_with("supplement.rs"));
        for source in bindings {
            let mut declared = declared_functions(std::slice::from_ref(source)).unwrap_or_else(|failure| panic!("{failure}"));
            assert!(!declared.is_empty(), "{} declares nothing", source.path.display());
            declared.retain(|function| !read.contains(function));
            assert_eq!(declared, BTreeSet::new(), "{}", source.path.display());
        }
    }

    #[test]
    fn a_wrapper_nothing_calls_is_refused() {
        let mut tree = as_found();
        // The definition, a re-export, a test and a comment are no call.
        add_to_the_toolkit(
            &mut tree,
            "pub use here::invented_wrapper;\npub fn invented_wrapper() {}\n// invented_wrapper()\n#[cfg(test)]\nmod tests { fn t() { invented_wrapper(); } }",
        );
        assert_one_problem(&tree, &["added.rs:2: `invented_wrapper`", FOR_TESTS]);

        tree.product.push(RustSource { path: PathBuf::from("caller.rs"), text: "fn f() { toolkit::invented_wrapper() }".to_owned() });
        assert_eq!(problems(&tree), Vec::<String>::new());
    }

    #[test]
    fn a_method_of_a_trait_or_a_type_is_a_wrapper_too() {
        let mut tree = as_found();
        add_to_the_toolkit(
            &mut tree,
            "pub trait T { fn invented_method(&self); }\nimpl T for X { fn invented_method(&self) {} }\nimpl X { pub fn invented_inherent(&self) {} pub(crate) fn of_ours(&self) {} }",
        );
        let problems = problems(&tree);
        assert_eq!(problems.len(), 2, "{problems:#?}");
        assert!(problems[0].contains("`invented_method`") && problems[1].contains("`invented_inherent`"), "{problems:#?}");
    }

    #[test]
    fn a_field_or_a_variable_of_its_name_is_no_call_of_a_method() {
        let mut tree = as_found();
        add_to_the_toolkit(&mut tree, "impl X { pub fn invented_method(&self) {} }");
        let calls = |tree: &mut ToolkitAsFound, code: &str| {
            tree.product.push(RustSource { path: PathBuf::from("caller.rs"), text: code.to_owned() });
            let is_enough = problems(tree).is_empty();
            tree.product.pop();
            is_enough
        };
        assert!(!calls(&mut tree, "fn f(x: Y) { let invented_method: u8 = x.invented_method; g(invented_method) }"));
        assert!(!calls(&mut tree, "fn f(invented_method: u8) -> Y { Y { size: invented_method } }"));
        assert!(calls(&mut tree, "fn f(x: X) { x.invented_method() }"));
        assert!(calls(&mut tree, "fn f(x: Option<X>) { x.as_ref().map(X::invented_method); }"));
    }

    #[test]
    fn a_wrapper_for_tests_says_what_for() {
        let mut tree = as_found();
        add_to_the_toolkit(&mut tree, "/// Does it.\n///\n/// For tests: nobody clicks there.\npub fn invented_wrapper() {}");
        assert_eq!(problems(&tree), Vec::<String>::new());

        let mut tree = as_found();
        add_to_the_toolkit(&mut tree, "/// For tests:\npub fn invented_wrapper() {}");
        assert_one_problem(&tree, &["`invented_wrapper`"]);
    }

    #[test]
    fn a_program_that_allows_unsafe_is_refused() {
        for root in PRODUCT_ROOTS {
            let mut tree = as_found();
            let source = tree.product.iter_mut().find(|source| source.path.ends_with(root)).expect("the root is read");
            source.text = source.text.replace("#![forbid(unsafe_code)]", "// #![forbid(unsafe_code)]");
            assert_one_problem(&tree, &[root, "forbid(unsafe_code)"]);
        }
    }

    #[test]
    fn figures_count_what_they_say() {
        let mut tree = as_found();
        let before = tree.figures().unwrap();
        add_to_the_toolkit(
            &mut tree,
            "// QVariant_New42 in a comment\n\n/// `QVariant_New43`\nunsafe fn f() {\n    unsafe { sys::QVariant_New42(t) };\n    m!(unsafe { sys::QVariant_New42(t) });\n}\n",
        );
        let after = tree.figures().unwrap();
        assert_eq!(after.crossings, before.crossings + 1);
        assert_eq!(after.unsafe_blocks, before.unsafe_blocks + 2);
        assert_eq!((after.code_lines, after.comment_lines), (before.code_lines + 4, before.comment_lines + 2));
    }

    /// Who deletes an object is part of the contract, whether or not we write the call.
    #[test]
    fn a_destructor_that_only_the_class_table_names_is_a_crossing() {
        let mut tree = as_found();
        let before = tree.figures().unwrap().crossings;
        let table = tree.toolkit.iter_mut().find(|source| source.path.ends_with("class.rs")).expect("the table is in class.rs");
        let without = table.text.replace("KFormat, delete_value KFormat_Delete;", "KFormat;");
        assert_ne!(table.text, without, "class.rs names no destructor of KFormat any more: use another class here");
        table.text = without;
        assert_eq!(tree.figures().unwrap().crossings, before - 1);
    }
}
