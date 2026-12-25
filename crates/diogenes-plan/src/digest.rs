//! The digest that ties an installed artifact to the plan it came from.

use std::borrow::Cow;
use std::fmt;

/// Identifies one plan, so that a binary can notice an installed file (a
/// KXMLGUI `.rc`, a GSettings schema) that was made from another one
/// (0001 D4.5, D6.3).
///
/// It answers "did these come from the same resolution?" and is no protection
/// against somebody who wants them to look as if they did.
///
/// **No ruling fixes this shape, or what is digested.** It is 16 hexadecimal
/// digits, a form every artifact can carry: an XML comment, or, in a GSettings
/// schema, the default of the key `plan-digest` (0010 D6.2).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "databake", derive(databake::Bake), databake(path = diogenes_plan))]
pub struct PlanDigest(pub Cow<'static, str>);

impl PlanDigest {
    /// The digest of `plan`: FNV-1a, 64 bits
    /// (<https://datatracker.ietf.org/doc/html/draft-eastlake-fnv>), over the
    /// value's `Debug` form.
    ///
    /// `Debug`, because that shows every field and shows a borrowed and an owned
    /// `Cow` alike, so the resolver's value and the checked-in `static` have one
    /// digest. Written out here, because `std`'s hasher may change between
    /// compiler releases. An emitter calls this itself and therefore needs no
    /// argument besides the plan and the definition (0001 D6.1).
    ///
    /// Reasons are part of a plan, so a corrected citation changes the digest.
    pub fn of<P: fmt::Debug>(plan: &P) -> Self {
        const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
        const PRIME: u64 = 0x0000_0100_0000_01b3;

        let mut hash = OFFSET_BASIS;
        for byte in format!("{plan:?}").bytes() {
            hash = (hash ^ u64::from(byte)).wrapping_mul(PRIME);
        }
        Self(Cow::Owned(format!("{hash:016x}")))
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

    /// Pinned: artifacts are checked in with their digest, so the algorithm may
    /// not change by accident. FNV-1a of `"a"`, quotes included, since `Debug`
    /// of a string has them.
    #[test]
    fn the_digest_of_a_value_is_stable() {
        assert_eq!(PlanDigest::of(&"a").to_string(), "d4272417d7c77eea");
        assert_ne!(PlanDigest::of(&"a"), PlanDigest::of(&"b"));
    }
}
