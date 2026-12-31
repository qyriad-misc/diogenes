//! The accessibility tree, read back from the text that `tools/headless-run --a11y-dump`
//! writes, so that what is compared is what a person can open and read.
//!
//! The dump prints forty children of a list and says how many it left out. So whoever looks through all of such a tree and does not find something
//! has not learnt that it is not there. That is noted here, and the comparison that it was for is then none
//! ([`VerifyReport::compared`](super::report::VerifyReport::compared)): it does not pass, and does not differ either.

use std::cell::RefCell;

/// One accessible.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AccessibleNode {
    /// AT-SPI's name of the role: `button`, `menu item`.
    pub role: String,
    pub name: String,
    pub description: String,
    /// What invokes it from the keyboard, where the toolkit says: `Control+O Alt+o`. `None`: it says nothing.
    pub keys: Option<String>,
    pub states: Vec<String>,
    /// Within the window, where the toolkit says.
    pub extents: Option<AccessibleExtents>,
    pub children: DumpedChildren,
}

/// The children of an accessible that the dump has, and what it says of the others.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DumpedChildren {
    there: Vec<AccessibleNode>,
    /// What the dump says it left out, or could not read.
    not_dumped: Vec<String>,
}

thread_local! {
    /// The first thing that was left out of a list, or of a tree, that somebody has gone through to its end since this was taken last.
    static PASSED_OVER: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// What was left out where somebody has looked for something up to the end, since the last call. `None`: every such search saw all there was.
pub fn take_what_was_passed_over() -> Option<String> {
    PASSED_OVER.take()
}

/// Puts back what a search had noted before something else was allowed to take it: what was noted first is what is told, so this goes before
/// whatever has been noted since. `None` leaves what is there.
pub fn put_back_what_was_passed_over(earlier: Option<String>) {
    if let Some(earlier) = earlier {
        PASSED_OVER.set(Some(earlier));
    }
}

/// Whether there was something where the dump has only this. A child that is null is a place whose accessible has gone while the tree was read.
fn may_be_something(left_out: &str) -> bool {
    !(left_out.starts_with("<child ") && left_out.ends_with(" is null>"))
}

/// `things`, and a note at their end if there were more that the dump does not have.
fn noting_the_end<'a, I: Iterator<Item = &'a AccessibleNode>>(mut things: I, not_dumped: impl Fn() -> Option<String>) -> impl Iterator<Item = &'a AccessibleNode> {
    std::iter::from_fn(move || {
        let next = things.next();
        if next.is_none()
            && let Some(left_out) = not_dumped()
        {
            PASSED_OVER.with_borrow_mut(|passed_over| {
                passed_over.get_or_insert(left_out);
            });
        }
        next
    })
}

impl DumpedChildren {
    /// In order. Whoever comes to the end of a list of which not all is there has passed something over.
    pub fn iter(&self) -> impl Iterator<Item = &AccessibleNode> {
        noting_the_end(self.there.iter(), || self.not_dumped.iter().find(|left_out| may_be_something(left_out)).cloned())
    }

    pub fn is_empty(&self) -> bool {
        self.there.is_empty() && self.not_dumped.is_empty()
    }
}

/// All there are.
impl From<Vec<AccessibleNode>> for DumpedChildren {
    fn from(there: Vec<AccessibleNode>) -> Self {
        Self { there, not_dumped: Vec::new() }
    }
}

impl<'a> IntoIterator for &'a DumpedChildren {
    type Item = &'a AccessibleNode;
    type IntoIter = Box<dyn Iterator<Item = &'a AccessibleNode> + 'a>;

    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.iter())
    }
}

/// Without a note: this is for what is directly below an application, which are windows.
impl IntoIterator for DumpedChildren {
    type Item = AccessibleNode;
    type IntoIter = std::vec::IntoIter<AccessibleNode>;

    fn into_iter(self) -> Self::IntoIter {
        self.there.into_iter()
    }
}

impl std::ops::Index<usize> for DumpedChildren {
    type Output = AccessibleNode;

    fn index(&self, at: usize) -> &AccessibleNode {
        &self.there[at]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccessibleExtents {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl AccessibleNode {
    pub fn is_showing(&self) -> bool {
        !self.has_state("not-showing")
    }

    pub fn has_state(&self, state: &str) -> bool {
        self.states.iter().any(|own| own == state)
    }

    /// This one and everything below it, in the order of the tree. At the end as [`DumpedChildren::iter`].
    pub fn walk(&self) -> impl Iterator<Item = &AccessibleNode> {
        noting_the_end(self.all_dumped(), || self.everything_not_dumped().into_iter().find(|left_out| may_be_something(left_out)).map(str::to_owned))
    }

    fn all_dumped(&self) -> impl Iterator<Item = &AccessibleNode> {
        let mut to_visit = vec![self];
        std::iter::from_fn(move || {
            let node = to_visit.pop()?;
            to_visit.extend(node.children.there.iter().rev());
            Some(node)
        })
    }

    pub fn find(&self, matches: impl Fn(&AccessibleNode) -> bool) -> Option<&AccessibleNode> {
        self.walk().find(|node| matches(node))
    }

    /// The innermost one below which both are found.
    pub fn smallest_holding(&self, one: &impl Fn(&AccessibleNode) -> bool, other: &impl Fn(&AccessibleNode) -> bool) -> Option<&AccessibleNode> {
        if self.find(one).is_none() || self.find(other).is_none() {
            return None;
        }
        Some(self.children.iter().find_map(|child| child.smallest_holding(one, other)).unwrap_or(self))
    }

    /// What the dump left out anywhere below. A comparison that rests on "there is no
    /// such thing" cannot be made while there is any.
    pub fn everything_not_dumped(&self) -> Vec<&str> {
        self.all_dumped().flat_map(|node| node.children.not_dumped.iter().map(String::as_str)).collect()
    }
}

/// The nested compositor of a KDE session, which now and then is on the accessibility
/// bus itself.
const COMPOSITOR: &str = "kwin";

/// Reads a dump. Its one application, since a session has one and the helpers of the
/// session are not dumped.
pub fn read_dump(text: &str) -> Result<AccessibleNode, String> {
    let mut applications = read_applications(text)?;
    match applications.len() {
        1 => Ok(applications.remove(0)),
        0 => Err("the accessibility dump has no application in it".to_owned()),
        several => Err(format!("the accessibility dump has {several} applications in it, and it does not say which is ours")),
    }
}

/// Reads a dump of a whole session: each application but the compositor.
pub fn read_applications(text: &str) -> Result<Vec<AccessibleNode>, String> {
    let mut applications: Vec<AccessibleNode> = Vec::new();
    // The nodes from the application down to the one last read.
    let mut open: Vec<AccessibleNode> = Vec::new();

    fn close_to(open: &mut Vec<AccessibleNode>, depth: usize, applications: &mut Vec<AccessibleNode>) {
        while open.len() > depth {
            let done = open.pop().expect("there are more than `depth`");
            match open.last_mut() {
                Some(parent) => parent.children.there.push(done),
                None => applications.push(done),
            }
        }
    }

    for (index, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let content = line.trim_start_matches(' ');
        let depth = (line.len() - content.len()) / 2;
        if depth > open.len() {
            return Err(not_understood(index, line));
        }
        close_to(&mut open, depth, &mut applications);
        if content.starts_with('<') {
            match open.last_mut() {
                Some(parent) => parent.children.not_dumped.push(content.to_owned()),
                None => return Err(not_understood(index, line)),
            }
            continue;
        }
        open.push(read_line(content).ok_or_else(|| not_understood(index, line))?);
    }
    close_to(&mut open, 0, &mut applications);

    applications.retain(|application| application.name != COMPOSITOR);
    Ok(applications)
}

fn not_understood(index: usize, line: &str) -> String {
    format!(
        "line {} of the accessibility dump cannot be read: `{line}`. \
         tools/headless/a11y-dump.py and xtask/src/verify/accessibility.rs have come apart",
        index + 1
    )
}

/// `role "name" desc='…' keys='…' [states] (actions) {interfaces} @x,y WxH`, all but the role optional.
fn read_line(line: &str) -> Option<AccessibleNode> {
    let role_ends = [" \"", " desc=", " keys=", " [", " (", " {", " @"].iter().filter_map(|start| line.find(start)).min().unwrap_or(line.len());
    let (role, rest) = line.split_at(role_ends);
    let node = AccessibleNode { role: role.to_owned(), ..AccessibleNode::default() };

    let Some(quoted) = rest.strip_prefix(" \"") else { return read_attributes(rest, node) };
    // Nothing is escaped, so the name ends at the first quote after which the rest makes sense.
    quoted
        .match_indices('"')
        .find_map(|(end, _)| read_attributes(&quoted[end + 1..], AccessibleNode { name: quoted[..end].to_owned(), ..node.clone() }))
}

fn read_attributes(mut rest: &str, mut node: AccessibleNode) -> Option<AccessibleNode> {
    if let Some((description, after)) = quoted_by_python(rest, " desc=") {
        node.description = description;
        rest = after;
    }
    if let Some((keys, after)) = quoted_by_python(rest, " keys=") {
        node.keys = Some(keys);
        rest = after;
    }
    if let Some((states, after)) = bracketed(rest, " [", ']') {
        node.states = states.split(',').map(str::to_owned).collect();
        rest = after;
    }
    for (open, close) in [(" (", ')'), (" {", '}')] {
        if let Some((_, after)) = bracketed(rest, open, close) {
            rest = after;
        }
    }
    if let Some(extents) = rest.strip_prefix(" @") {
        let (position, size) = extents.split_once(' ')?;
        let ((x, y), (width, height)) = (position.split_once(',')?, size.split_once('x')?);
        node.extents = Some(AccessibleExtents { x: x.parse().ok()?, y: y.parse().ok()?, width: width.parse().ok()?, height: height.parse().ok()? });
        rest = "";
    }
    rest.is_empty().then_some(node)
}

/// Python's repr: in one kind of quote, its own kind escaped.
fn quoted_by_python<'a>(text: &'a str, name: &str) -> Option<(String, &'a str)> {
    let quoted = text.strip_prefix(name)?;
    let quote = quoted.chars().next().filter(|quote| matches!(quote, '\'' | '"'))?;
    let mut escaped = false;
    let end = quoted[1..].char_indices().find_map(|(at, character)| {
        let is_end = character == quote && !escaped;
        escaped = character == '\\' && !escaped;
        is_end.then_some(at + 1)
    })?;
    // A line break as in a name.
    let text = quoted[1..end].replace("\\n", "⏎").replace("\\'", "'").replace("\\\\", "\\");
    Some((text, &quoted[end + 1..]))
}

fn bracketed<'a>(text: &'a str, open: &str, close: char) -> Option<(&'a str, &'a str)> {
    let inside = text.strip_prefix(open)?;
    let end = inside.find(close)?;
    Some((&inside[..end], &inside[end + 1..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_checked_in_dumps_are_read_whole() {
        for (text, roots, names) in [
            (include_str!("../../../docs/milestones/m1/gnome-archive-a11y.txt"), 1, ["Main Menu", "folder/stored.txt"]),
            (include_str!("../../../docs/milestones/m1/kde-xmlgui-rc-close-a11y.txt"), 1, ["Configure Toolbars…", "Main Toolbar"]),
        ] {
            let tree = read_dump(text).unwrap();
            assert_eq!(tree.children.iter().count(), roots);
            assert_eq!(tree.walk().count(), text.lines().filter(|line| !line.is_empty() && !line.starts_with('#')).count());
            for name in names {
                assert!(tree.find(|node| node.name == name).is_some(), "{name}");
            }
        }
    }

    #[test]
    fn a_name_may_hold_quotes_and_brackets() {
        let node = read_line(r#"table row "a "b" [c] (d)" desc='it\'s' keys='Control+O Alt+o' [focusable,not-showing] (click) {Text} @-1,2 30x4"#).unwrap();
        assert_eq!(node.name, r#"a "b" [c] (d)"#);
        assert_eq!(node.description, "it's");
        assert_eq!(node.keys.as_deref(), Some("Control+O Alt+o"));
        assert_eq!(node.states, ["focusable", "not-showing"]);
        assert_eq!(node.extents, Some(AccessibleExtents { x: -1, y: 2, width: 30, height: 4 }));
    }

    #[test]
    fn whoever_does_not_find_a_thing_hears_that_not_all_was_there() {
        let shows = |dump: &str, name: &str| {
            let tree = read_dump(dump).unwrap();
            (tree.find(|node| node.name == name).is_some(), take_what_was_passed_over())
        };
        let left_out = "<2 more children not shown; raise --max-children>";
        let cut = format!("application \"a\"\n  tree\n    table cell \"one\"\n    {left_out}\n  button \"Close\"\n");
        assert_eq!(shows(&cut, "one"), (true, None), "it is there, whatever else is");
        assert_eq!(shows(&cut, "two"), (false, Some(left_out.to_owned())));
        assert_eq!(shows(&cut.replace(&format!("    {left_out}\n"), ""), "two"), (false, None), "and it is not there");
        assert_eq!(shows(&cut.replace(left_out, "<child 1 is null>"), "two"), (false, None), "it went as the tree was read");

        // The same for whoever goes through the rows by themselves.
        let tree = read_dump(&cut).unwrap();
        let list = tree.find(|node| node.role == "tree").unwrap();
        assert_eq!(list.children.iter().filter(|cell| cell.role == "table cell").count(), 1);
        assert_eq!(take_what_was_passed_over().as_deref(), Some(left_out));
        assert_eq!(take_what_was_passed_over(), None, "it is told once");
    }

    #[test]
    fn what_the_dump_left_out_is_kept_and_what_it_garbled_is_an_error() {
        let tree = read_dump("application \"a\"\n  list\n    <60 more children not shown; raise --max-children>\n").unwrap();
        assert_eq!(tree.everything_not_dumped().len(), 1);
        let broken = read_dump("application \"a\"\n  row \"one\ntwo\" @0,0 1x1\n").unwrap_err();
        assert!(broken.contains("line 2"), "{broken}");
    }
}
