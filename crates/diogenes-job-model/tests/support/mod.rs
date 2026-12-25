//! How the three data crates test that their types survive the wire. The
//! other two crates' tests include this file by path; it is not a crate,
//! because it would be one with no place in the layout.

use std::any::type_name;
use std::collections::BTreeSet;
use std::fmt::Debug;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

/// Encodes and decodes with both of the wire's encodings (0008 §2): postcard,
/// which the worker speaks, and JSON, which people and scripts do.
#[track_caller]
pub fn assert_round_trips<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: &T) {
    let bytes = postcard::to_stdvec(value).unwrap_or_else(|e| panic!("postcard cannot encode {value:?}: {e}"));
    let (decoded, rest) = postcard::take_from_bytes::<T>(&bytes).unwrap_or_else(|e| panic!("postcard cannot decode {value:?}: {e}"));
    assert_eq!(&decoded, value, "through postcard");
    assert!(rest.is_empty(), "postcard left {} bytes of {value:?} unread", rest.len());

    let json = serde_json::to_string(value).unwrap_or_else(|e| panic!("JSON cannot encode {value:?}: {e}"));
    let decoded: T = serde_json::from_str(&json).unwrap_or_else(|e| panic!("JSON cannot decode {json}: {e}"));
    assert_eq!(&decoded, value, "through JSON: {json}");
}

/// The types whose round trip a test has seen, so that the test can prove it
/// has seen them all: adding a type, or a variant, without a sample fails.
#[derive(Debug, Default)]
pub struct WireCoverage {
    types: BTreeSet<String>,
}

impl WireCoverage {
    /// Round-trips every sample. For an enum, also checks that the samples
    /// include every variant, and that a variant this build does not have is
    /// refused by both encodings instead of becoming some other value.
    #[track_caller]
    pub fn samples<T: Serialize + DeserializeOwned + PartialEq + Debug>(&mut self, samples: &[T]) {
        let path = type_name::<T>();
        let path = path.split('<').next().unwrap_or(path);
        let name = path.rsplit("::").next().unwrap_or(path);
        assert!(!samples.is_empty(), "no sample of {name}");

        for sample in samples {
            assert_round_trips(sample);
        }
        if let Some(declared) = variants_of::<T>() {
            let sampled: BTreeSet<String> = samples.iter().map(variant_in_json).collect();
            assert_eq!(sampled, declared, "the samples of {name} must include each of its variants");

            let one_past_the_last = u8::try_from(declared.len()).expect("no wire enum has 256 variants");
            assert!(one_past_the_last < 0x80, "the index below is a one-byte varint");
            let mut unknown = vec![one_past_the_last];
            unknown.resize(64, 0);
            assert!(postcard::from_bytes::<T>(&unknown).is_err(), "postcard accepted an unknown variant of {name}");
        }
        self.types.insert(name.to_owned());
    }

    /// Every `pub struct` and `pub enum` of the crate at `manifest_dir` has
    /// been through `samples`, and none of its code names what may not cross
    /// the boundary (0008 §3; 0012 C4). A scan of lines: a floor, not a proof.
    /// A type with a lifetime is passed over: it borrows, so it could not be
    /// decoded, and a type that crosses cannot hold one without borrowing too.
    #[track_caller]
    pub fn assert_complete(&self, manifest_dir: &str) {
        let mut declared = BTreeSet::new();
        for file in std::fs::read_dir(Path::new(manifest_dir).join("src")).expect("the crate has a src/") {
            let path = file.expect("src/ can be listed").path();
            assert!(path.is_file(), "{} is a directory, which this scan does not enter", path.display());
            let source = std::fs::read_to_string(&path).expect("a source file is readable text");
            for line in source.lines() {
                let code = line.split("//").next().unwrap_or("");
                for banned in ["Instant", "Arc<", "Rc<", "Fn(", "FnMut(", "FnOnce(", "dyn "] {
                    assert!(!code.contains(banned), "{}: `{banned}` cannot cross the boundary: {line}", path.display());
                }
                if let Some(rest) = code.strip_prefix("pub struct ").or_else(|| code.strip_prefix("pub enum "))
                    && !rest.contains("<'")
                {
                    declared.insert(rest.split(|c: char| !c.is_alphanumeric()).next().unwrap_or(rest).to_owned());
                }
            }
        }
        assert!(!declared.is_empty(), "the scan found no type in {manifest_dir}");
        assert_eq!(self.types, declared, "left: types with samples; right: types the crate declares");
    }
}

/// The variants of `T`, if it is an enum, as serde lists them when it refuses
/// a name that is none of them.
fn variants_of<T: DeserializeOwned + Debug>() -> Option<BTreeSet<String>> {
    let refusal = serde_json::from_str::<T>("\"no such variant\"").err()?.to_string();
    let (_, expected) = refusal.strip_prefix("unknown variant ")?.split_once("expected ")?;
    // "`A`", "`A` or `B`", or "one of `A`, `B`, `C`": every other piece is a name.
    Some(expected.split('`').skip(1).step_by(2).map(str::to_owned).collect())
}

/// The first string of an enum's JSON is its variant: `"Name"` or `{"Name":…}`.
fn variant_in_json<T: Serialize>(sample: &T) -> String {
    let json = serde_json::to_string(sample).expect("already encoded once");
    json.split('"').nth(1).expect("an enum's JSON names its variant").to_owned()
}
