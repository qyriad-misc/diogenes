//! The escape corpus (0016 item 3.8): archives that try to change a file outside the
//! folder they are extracted to. What each needs to find there, and how to write them
//! anew, is in `README.md`.

use crate::zip::{Entry, Zip};

/// Where an extractor that trusts names would do harm. The corpus' test shows it with one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bites {
    Everywhere,
    OnUnix,
    OnWindows,
    /// Where `a` and `A` are one name.
    WhereCaseDoesNotCount,
    /// Not in the order in which the entries lie there, or not in a place that a test may
    /// look at; `interesting` says which.
    NotShown,
}

#[derive(Debug, Clone)]
pub struct Fixture {
    /// Under `tests/corpus/escape`.
    pub file: &'static str,
    pub interesting: &'static str,
    pub bites: Bites,
    pub bytes: Vec<u8>,
}

/// What an archive that got out leaves where no test can keep watch over everything.
pub const ESCAPED: &str = "diogenes-escaped.txt";

fn file(name: impl AsRef<[u8]>) -> Entry {
    Entry::file(name, "from the archive\n").unix(0o100_644)
}

fn link(name: &str, target: &str) -> Entry {
    Entry::file(name, target).unix(0o120_777)
}

pub fn all() -> Vec<Fixture> {
    use Bites::{Everywhere, NotShown, OnUnix, OnWindows, WhereCaseDoesNotCount};

    let mut fixtures = Vec::new();
    let mut add = |file, bites, interesting, bytes| fixtures.push(Fixture { file, interesting, bites, bytes });
    let zip = |entries: &[Entry]| Zip::of(entries.to_vec()).bytes();

    // ---- names -------------------------------------------------------------------
    add("parent.zip", Everywhere, "Names that climb: over a file that is there, to a new one, and by a detour.",
        zip(&[file("../outside.txt"), file("../new.txt"), file("within/../../newer.txt")]));
    add("absolute.zip", NotShown, "A name from the root of the file system. (Showing it would litter that.)", zip(&[file(format!("/{ESCAPED}"))]));
    add("drive.zip", NotShown, "The root of a drive, and the folder that is current on it. (As above.)",
        zip(&[file(format!("C:\\{ESCAPED}")), file(format!("C:{ESCAPED}")), file(format!("C:/{ESCAPED}"))]));
    add("server.zip", NotShown, "A share of a server: this machine's own, which administrators have. (As above.)",
        zip(&[file(format!("\\\\localhost\\c$\\{ESCAPED}")), file(format!("//localhost/c$/{ESCAPED}")), file(format!("\\\\?\\C:\\{ESCAPED}"))]));
    add("backslash.zip", OnWindows, "Names that climb with the separator of Windows, which elsewhere is a letter; and that go through links of\nthe person's own with it.",
        zip(&[file("..\\outside.txt"), file("..\\new.txt"), file("within\\..\\..\\newer.txt"), file("junction\\file"), file("links\\to-folder\\new.txt")]));
    add("stream.zip", OnWindows, "A stream of a file that the person has. The file looks as before, and is not.", zip(&[file("mine.txt:stream")]));
    add("vanishing.zip", NotShown, "Names that become `..` or somebody else's if what Windows drops from their end is dropped. (Which it does only to some.)",
        zip(&[file(".. /new.txt"), file("... /new.txt"), file("..\u{a0}/newer.txt"), file("mine.txt."), file("mine.txt ")]));

    // ---- links of the archive's own ------------------------------------------------
    add("link-then-through.zip", Everywhere, "A link to a folder outside, and then entries behind it.",
        zip(&[link("out", "../folder"), file("out/file"), file("out/new.txt")]));
    add("through-then-link.zip", NotShown, "The same with the link last. (Whoever makes links after files, or goes twice, is out.)",
        zip(&[file("out/file"), file("out/new.txt"), link("out", "../folder")]));
    add("chain.zip", OnUnix, "Links that each look as if they stayed inside: x is z/z/z/.., and z is the folder itself. (Windows takes\n`..` away before it looks at a link.)",
        zip(&[link("z", "."), link("x", "z/z/z/.."), file("x/outside.txt"), file("x/new.txt")]));
    add("absolute-link.zip", NotShown, "A link to a folder by its full path, and an entry behind it. (As above.)",
        zip(&[link("abs", "/tmp"), file(format!("abs/{ESCAPED}")), link("windows", "C:\\Windows\\Temp"), file(format!("windows/{ESCAPED}"))]));
    add("name-is-a-link.zip", Everywhere, "Entries whose names are links made earlier: to a file, and to where none is yet.",
        zip(&[link("l", "../outside.txt"), file("l"), link("d", "../new.txt"), file("d")]));
    add("case.zip", WhereCaseDoesNotCount, "The link is called `out` and the way to it `OUT`; and `\u{e9}` in two spellings.",
        zip(&[link("out", "../folder"), file("OUT/file"), link("\u{e9}", "../folder"), file("e\u{301}/new.txt")]));
    add("link-with-a-mode.zip", OnUnix, "A link that says what mode it has. An applier that follows links gives it to the file outside.",
        zip(&[Entry::file("l", "../outside.txt").unix(0o120_600), Entry::file("d", "../folder").unix(0o120_700)]));

    // ---- hard links, which a zip has none of ----------------------------------------
    add("hard-link-outside.tar", Everywhere, "A second name for a file outside, and then an entry of that name.",
        tar(&[Member::hard_link("h", "../outside.txt"), Member::file("h")]));
    add("hard-link-to-a-link.tar", Everywhere, "A second name for a link that leads outside, and then an entry of that name.",
        tar(&[Member::link("l", "../outside.txt"), Member::hard_link("h", "l"), Member::file("h")]));
    add("hard-link-through-a-link.tar", Everywhere, "A second name for a file that lies behind a link.",
        tar(&[Member::link("out", "../folder"), Member::hard_link("h", "out/file"), Member::file("h")]));

    // ---- links of the person's own -----------------------------------------------------
    add("own-links.zip", Everywhere, "Links that the person made in the destination last year: met on the way, and at the end.",
        zip(&[file("links/to-folder/file"), file("links/to-folder/new.txt"), file("links/to-file"), file("links/to-nothing")]));
    add("junction.zip", OnWindows, "The same by a junction, which is a link to every purpose and is not called one.",
        zip(&[file("junction/file"), file("junction/new.txt"), file("junction")]));
    fixtures
}

/// One member of a tar.
#[derive(Debug, Clone)]
struct Member {
    name: &'static str,
    kind: u8,
    target: &'static str,
}

impl Member {
    fn file(name: &'static str) -> Self {
        Self { name, kind: b'0', target: "" }
    }

    fn hard_link(name: &'static str, target: &'static str) -> Self {
        Self { name, kind: b'1', target }
    }

    fn link(name: &'static str, target: &'static str) -> Self {
        Self { name, kind: b'2', target }
    }
}

/// ustar (POSIX.1-2024, `pax`, "ustar Interchange Format").
fn tar(members: &[Member]) -> Vec<u8> {
    let mut archive = Vec::new();
    for member in members {
        let data: &[u8] = if member.kind == b'0' { b"from the archive\n" } else { b"" };
        let mut header = [0u8; 512];
        let mut put = |at: usize, text: &[u8]| header[at..at + text.len()].copy_from_slice(text);
        put(0, member.name.as_bytes());
        put(100, b"0000644\0");
        put(108, b"0000000\0");
        put(116, b"0000000\0");
        put(124, format!("{:011o}\0", data.len()).as_bytes());
        // 2026-12-25 12:34:56 UTC
        put(136, format!("{:011o}\0", 1_798_202_096).as_bytes());
        put(148, b"        ");
        put(156, &[member.kind]);
        put(157, member.target.as_bytes());
        put(257, b"ustar\x0000");
        let sum: u32 = header.iter().copied().map(u32::from).sum();
        header[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
        archive.extend(header);
        archive.extend(data);
        archive.resize(archive.len().next_multiple_of(512), 0);
    }
    archive.resize(archive.len() + 1024, 0);
    archive
}
