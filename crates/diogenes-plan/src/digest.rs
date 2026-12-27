//! The digest that ties an installed artifact to the binary it belongs to.

use std::borrow::Cow;
use std::fmt;

/// Identifies the text of one artifact emitted from a plan, so that a binary can
/// notice an installed file (a KXMLGUI `.rc`, a GSettings schema) that is not the
/// one it was built with (0001 D4.5; 0018 item 5).
///
/// It covers the *artifact's own text* and not the plan. So it changes exactly
/// when the file does: a corrected citation, or a change to something the file
/// does not say, leaves it alone. And it depends on nothing but bytes we wrote
/// ourselves: not on `Debug`, whose derived form "may change with future Rust
/// versions" (<https://doc.rust-lang.org/std/fmt/trait.Debug.html#stability>),
/// nor on `Hash`, which promises as little.
///
/// It is no protection against somebody who wants a file to look right.
///
/// 16 hexadecimal digits, a form every artifact can carry: an XML comment
/// ([`XML_COMMENT`](Self::XML_COMMENT)) or, in a GSettings schema, the default of
/// the key [`GSETTINGS_KEY`](Self::GSETTINGS_KEY).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub struct PlanDigest(pub Cow<'static, str>);

/// An emitted artifact that carries its own digest: what the emitter of a file
/// that a realiser loads returns.
///
/// `cargo xtask plan` writes the text beside `plan.rs`, and the digest into
/// `plan.rs` as a constant, from which the binary knows what to expect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanSealedArtifact {
    /// The file, complete.
    pub text: String,
    /// The digest that is in it.
    pub digest: PlanDigest,
}

const XML_COMMENT_START: &str = "<!-- plan-digest: ";
const XML_COMMENT_END: &str = " -->";

impl PlanDigest {
    /// What an emitter writes where the digest will be.
    pub const BLANK: &'static str = "0000000000000000";

    /// The XML comment that carries a digest, still [`BLANK`](Self::BLANK).
    pub const XML_COMMENT: &'static str = "<!-- plan-digest: 0000000000000000 -->";

    /// The key of a GSettings schema whose default is the digest, and which nobody sets. A key and not a comment: a comment does not survive
    /// `glib-compile-schemas`, and the compiled file is what is installed (0010 D6.2). It is read with
    /// `g_settings_get_default_value`.
    pub const GSETTINGS_KEY: &'static str = "plan-digest";

    /// Digests `text`, in which the digest is still [`BLANK`](Self::BLANK), and
    /// puts it there.
    ///
    /// FNV-1a, 64 bits (<https://datatracker.ietf.org/doc/html/draft-eastlake-fnv>),
    /// over the UTF-8 bytes. Written out here, because `std`'s hasher may change
    /// between compiler releases.
    ///
    /// # Panics
    ///
    /// Unless the blank occurs exactly once: the emitter that wrote the text is
    /// then wrong, and its file would never be recognised.
    pub fn seal(text: &str) -> PlanSealedArtifact {
        const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
        const PRIME: u64 = 0x0000_0100_0000_01b3;

        let blanks = text.matches(Self::BLANK).count();
        assert!(blanks == 1, "an artifact must have one place for its digest, written `{}`; this one has {blanks}", Self::BLANK);

        let hash = text.bytes().fold(OFFSET_BASIS, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(PRIME));
        let digits = format!("{hash:016x}");
        PlanSealedArtifact { text: text.replacen(Self::BLANK, &digits, 1), digest: Self(Cow::Owned(digits)) }
    }

    /// The digest an XML file carries in a comment, for the realiser that loads
    /// the file. `None` if it has none, as a file not written by us.
    pub fn found_in_xml(text: &str) -> Option<Self> {
        let (_, after) = text.split_once(XML_COMMENT_START)?;
        let (digits, _) = after.split_once(XML_COMMENT_END)?;
        let is_digest = digits.len() == Self::BLANK.len() && digits.bytes().all(|digit| digit.is_ascii_hexdigit());
        is_digest.then(|| Self(Cow::Owned(digits.to_owned())))
    }
}

/// The digits.
impl fmt::Display for PlanDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::PlanDigest;

    fn file(body: &str) -> String {
        format!("{}\n<gui>{body}</gui>\n", PlanDigest::XML_COMMENT)
    }

    /// Pinned: artifacts are checked in with their digest, so the algorithm may
    /// not change by accident.
    #[test]
    fn the_digest_of_a_text_is_stable() {
        assert_eq!(PlanDigest::seal(PlanDigest::BLANK).digest.to_string(), "c291d5fb48650465");
    }

    #[test]
    fn a_reader_finds_the_digest_that_was_sealed_in() {
        let sealed = PlanDigest::seal(&file("Open"));
        assert_eq!(PlanDigest::found_in_xml(&sealed.text), Some(sealed.digest.clone()));
        assert_ne!(sealed.digest, PlanDigest::seal(&file("Quit")).digest);

        assert_eq!(PlanDigest::found_in_xml("<gui/>"), None);
        assert_eq!(PlanDigest::found_in_xml("<!-- plan-digest: by hand -->"), None);
    }

    #[test]
    #[should_panic(expected = "this one has 0")]
    fn a_text_without_a_place_for_it_is_refused() {
        let _ = PlanDigest::seal("<gui/>");
    }
}
