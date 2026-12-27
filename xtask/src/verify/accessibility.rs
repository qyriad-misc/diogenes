//! The accessibility tree, read back from the text that `tools/headless-run --a11y-dump`
//! writes, so that what is compared is what a person can open and read.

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
    pub children: Vec<AccessibleNode>,
    /// What the dump says it left out, or could not read, below this one.
    pub not_dumped: Vec<String>,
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

    /// This one and everything below it, in the order of the tree.
    pub fn walk(&self) -> impl Iterator<Item = &AccessibleNode> {
        let mut to_visit = vec![self];
        std::iter::from_fn(move || {
            let node = to_visit.pop()?;
            to_visit.extend(node.children.iter().rev());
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
        self.walk().flat_map(|node| node.not_dumped.iter().map(String::as_str)).collect()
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
                Some(parent) => parent.children.push(done),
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
                Some(parent) => parent.not_dumped.push(content.to_owned()),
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
            assert_eq!(tree.children.len(), roots);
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
    fn what_the_dump_left_out_is_kept_and_what_it_garbled_is_an_error() {
        let tree = read_dump("application \"a\"\n  list\n    <60 more children not shown; raise --max-children>\n").unwrap();
        assert_eq!(tree.everything_not_dumped().len(), 1);
        let broken = read_dump("application \"a\"\n  row \"one\ntwo\" @0,0 1x1\n").unwrap_err();
        assert!(broken.contains("line 2"), "{broken}");
    }
}
