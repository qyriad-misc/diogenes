//! An entry's name: as stored, as shown, and how one became the other
//! (0007 D6).

use serde::{Deserialize, Serialize};

use crate::ArchiveReported;

/// What an entry is called (0007 D6).
///
/// Raw bytes *and* a decoded form, because neither can stand in for the other.
/// Old archives hold names in encodings they do not state; decoding is a guess
/// that a person may need to correct, and correcting it needs the bytes. And
/// only the bytes identify the entry: two different names can decode to one
/// string. `decoded` is what people see and filters match.
///
/// It is not a file name. Where an entry lands on disk is decided by
/// `destination_name`, from this and the destination's rules.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntryPath {
    /// Exactly as archived.
    pub stored: ArchiveReported<EntryStoredName>,
    /// Other names the archive gives the same entry.
    pub alternates: Vec<EntryAlternateName>,
    /// For display and matching; '/'-separated; NEVER fed back to a backend.
    pub decoded: String,
    pub decoding: EntryNameDecoding,
    /// What about this name could write outside the destination, or not be
    /// writable at all. From [`entry_path_hazards`]; judged by
    /// `destination_name`.
    pub hazards: Vec<EntryPathHazard>,
}

/// A name in the units the archive stores (0007 D6).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntryStoredName {
    /// In an encoding the archive may not state.
    Bytes(Vec<u8>),
    /// UTF-16 code units, possibly ill-formed: 7z stores UTF-16LE.
    Wide(Vec<u16>),
    /// The stored bytes are the UTF-8 of `decoded`. A lossless shorthand, so
    /// that the ordinary case does not hold each name twice.
    Utf8SameAsDecoded,
}

/// A stored name with the shorthand undone: the units themselves, which is what
/// decoding, and `EntryCheck::stored_name_hash`, work on (0014 item 3).
///
/// A view, made where it is used. It cannot cross the job boundary and does not
/// need to: the [`EntryStoredName`] it is made from does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryNameUnits<'a> {
    Bytes(&'a [u8]),
    Wide(&'a [u16]),
}

impl EntryStoredName {
    /// The stored units. `decoded` is the `EntryPath::decoded` beside this
    /// name, which holds them if this is [`Self::Utf8SameAsDecoded`].
    pub fn units<'a>(&'a self, decoded: &'a str) -> EntryNameUnits<'a> {
        match self {
            Self::Bytes(bytes) => EntryNameUnits::Bytes(bytes),
            Self::Wide(units) => EntryNameUnits::Wide(units),
            Self::Utf8SameAsDecoded => EntryNameUnits::Bytes(decoded.as_bytes()),
        }
    }
}

impl EntryPath {
    /// The stored units, or `None` if the backend did not hand them over: then
    /// this name cannot be decoded again without listing again (0007 D6).
    pub fn stored_units(&self) -> Option<EntryNameUnits<'_>> {
        match &self.stored {
            ArchiveReported::Reported(stored) => Some(stored.units(&self.decoded)),
            ArchiveReported::NotStored | ArchiveReported::NotReportedByBackend => None,
        }
    }
}

/// A second name for one entry (0007 D6). Kept even when unused: names that
/// disagree are how two programs extract different files.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntryAlternateName {
    pub source: EntryAlternateNameSource,
    pub stored: EntryStoredName,
    /// Whether `decoded` came from this one.
    pub used: bool,
}

/// Where a second name was found: the two 0007 D6 names. No ruling fixes the
/// variants' names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntryAlternateNameSource {
    /// Zip's Unicode Path extra field, 0x7075.
    ZipUnicodePath,
    /// The `path` record of a pax extended header.
    PaxPath,
}

/// How `decoded` was arrived at (0007 D6), so that a guess can be shown as a
/// guess and offered for correction.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntryNameDecoding {
    pub encoding: EntryNameEncoding,
    pub basis: EntryNameDecodingBasis,
    /// Some of the stored name could not be decoded and was replaced.
    pub lossy: bool,
}

/// The name of a text encoding: "UTF-8", "Shift_JIS", "CP437". Text, because
/// which detector and which table of encodings are used is still open (0007
/// Deferred 5), and it is something a person can choose. No ruling fixes this
/// shape.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntryNameEncoding(pub String);

/// The evidence a decoding rests on (0007 D6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntryNameDecodingBasis {
    FormatMandates,
    FlagSaysUtf8,
    ExtraField,
    /// Not declared, but valid UTF-8, which text in another encoding seldom is.
    ValidUtf8,
    /// `confidence` is on the detector's scale, which is not settled (0007
    /// Deferred 5).
    Guessed { confidence: u8 },
    UserOverride,
    /// The backend gave only a string, and does not say how it got it.
    DecodedByBackend,
}

/// A property of a name that matters when a file is made from it (0007 D6).
///
/// Found by [`entry_path_hazards`] and by nothing else, so that an archive is
/// flagged alike whichever backend listed it. It is for showing: what may be
/// written is decided when it is written, by the engine, from the name itself
/// (0016 item 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntryPathHazard {
    /// It starts with a separator.
    Absolute,
    /// A `..` component.
    ParentRef,
    /// A separator on Windows, a letter elsewhere.
    Backslash,
    /// It starts with `C:`, or another letter.
    DriveLetter,
    Nul,
    /// Two separators together, or no name at all. The separator that ends a
    /// folder's name is not one of these.
    EmptyComponent,
}

/// What [`EntryPath::hazards`] holds for a name (0007 D6; 0016 item 7), in the
/// variants' order. Of `decoded`, because that is what people see and what a
/// name on disk is made from; whoever decodes a name again calls this again.
///
/// It does not know the destination, so it takes the wider reading everywhere:
/// `\` separates as `/` does, and `..\x` is a [`ParentRef`](EntryPathHazard::ParentRef)
/// on Linux too, where it is one odd file name.
pub fn entry_path_hazards(decoded: &str) -> Vec<EntryPathHazard> {
    let separator = ['/', '\\'];
    let absolute = decoded.starts_with(separator);
    let inside = decoded.strip_prefix(separator).unwrap_or(decoded);
    let inside = inside.strip_suffix(separator).unwrap_or(inside);

    [
        (absolute, EntryPathHazard::Absolute),
        (inside.split(separator).any(|component| component == ".."), EntryPathHazard::ParentRef),
        (decoded.contains('\\'), EntryPathHazard::Backslash),
        (matches!(decoded.as_bytes(), [letter, b':', ..] if letter.is_ascii_alphabetic()), EntryPathHazard::DriveLetter),
        (decoded.contains('\0'), EntryPathHazard::Nul),
        (inside.split(separator).any(str::is_empty), EntryPathHazard::EmptyComponent),
    ]
    .into_iter()
    .filter_map(|(found, hazard)| found.then_some(hazard))
    .collect()
}

/// What an archive says, or suggests, about how its names are encoded: the
/// evidence `decode_entry_name` weighs (0014 item 3). `Default` is an archive
/// that says nothing.
///
/// Evidence and not a conclusion: a field here is set because the archive or a
/// detector said so, and which of them wins is that function's to decide.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryNameDeclaration {
    /// The format allows only one encoding.
    pub mandated: Option<EntryNameEncoding>,
    /// Zip 0x7075, already checked against the CRC of the basic name it
    /// belongs to; `None` if absent or stale.
    pub unicode_path: Option<String>,
    /// Zip's general purpose bit 11.
    pub utf8_flag: bool,
    /// What a detector made of all the archive's names together. One name is
    /// too little text to guess from.
    pub archive_guess: Option<EntryNameEncodingGuess>,
}

/// A detector's opinion. No ruling fixes this shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryNameEncodingGuess {
    pub encoding: EntryNameEncoding,
    /// As in [`EntryNameDecodingBasis::Guessed`].
    pub confidence: u8,
}

/// Turns a stored name into the one people see (0007 D6). One shared function,
/// not each backend's habit, so that an archive reads the same whichever
/// backend opened it, and so that "Reopen names as…" needs no I/O: the store
/// calls it again with [`EntryPath::stored_units`].
///
/// `stored` is the units and not an [`EntryStoredName`], one of whose variants
/// says "the same as `decoded`", which is what this function is asked for (0014
/// item 3).
///
/// `override_encoding` (0007 calls it `override`, which Rust reserves) wins
/// over all evidence. Otherwise, for a zip: a valid 0x7075 field; the UTF-8
/// flag; bytes that are valid non-ASCII UTF-8; the archive-wide guess; CP437.
///
/// # What the answer says about itself
///
/// The basis is what the answer *rests on*, so it is also how a caller learns
/// that a wish was not granted. Two encodings can be decoded here, UTF-8 and
/// CP437 (also written `IBM437`), in any case; which others, and from what
/// table, is open (0007 Deferred 5). An override or a guess that names another
/// is passed over, and the basis is then not `UserOverride` or that guess's.
///
/// The last step has two answers. A name of ASCII alone reads the same whatever
/// was meant, so CP437, which APPNOTE.TXT D.2 has every zip without the flag
/// use, is `FormatMandates`. With other bytes in it the same sentence is what
/// zip tools have always ignored, so it is `Guessed { confidence: 0 }`: nothing
/// but the rule speaks for it, and it should be shown as a guess.
///
/// UTF-16 units leave nothing to decide: they are decoded as such, and an
/// override, which is about bytes, does not apply.
///
/// No character is replaced for being awkward: a `\` or a NUL stays what it is,
/// and [`entry_path_hazards`] says so.
pub fn decode_entry_name(
    stored: EntryNameUnits<'_>,
    declared: &EntryNameDeclaration,
    override_encoding: Option<&EntryNameEncoding>,
) -> (String, EntryNameDecoding) {
    use EntryNameDecodingBasis as Basis;

    let bytes = match stored {
        EntryNameUnits::Bytes(bytes) => bytes,
        EntryNameUnits::Wide(units) => {
            let (name, lossy) = match String::from_utf16(units) {
                Ok(name) => (name, false),
                Err(_) => (String::from_utf16_lossy(units), true),
            };
            return (name, EntryNameDecoding { encoding: EntryNameEncoding("UTF-16".to_owned()), basis: Basis::FormatMandates, lossy });
        }
    };

    let asked_for = |encoding: Option<&EntryNameEncoding>, basis| Some((DecodableEncoding::named(encoding?)?, basis));
    if let Some((encoding, basis)) = asked_for(override_encoding, Basis::UserOverride) {
        return encoding.decode(bytes, basis);
    }
    if let Some((encoding, basis)) = asked_for(declared.mandated.as_ref(), Basis::FormatMandates) {
        return encoding.decode(bytes, basis);
    }
    if let Some(name) = &declared.unicode_path {
        return (name.clone(), EntryNameDecoding { encoding: DecodableEncoding::Utf8.name(), basis: Basis::ExtraField, lossy: false });
    }
    if declared.utf8_flag {
        return DecodableEncoding::Utf8.decode(bytes, Basis::FlagSaysUtf8);
    }
    if !bytes.is_ascii() && std::str::from_utf8(bytes).is_ok() {
        return DecodableEncoding::Utf8.decode(bytes, Basis::ValidUtf8);
    }
    if let Some(guess) = &declared.archive_guess
        && let Some((encoding, basis)) = asked_for(Some(&guess.encoding), Basis::Guessed { confidence: guess.confidence })
    {
        return encoding.decode(bytes, basis);
    }
    DecodableEncoding::Cp437.decode(bytes, if bytes.is_ascii() { Basis::FormatMandates } else { Basis::Guessed { confidence: 0 } })
}

/// The encodings [`decode_entry_name`] has a table for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DecodableEncoding {
    Utf8,
    Cp437,
}

impl DecodableEncoding {
    fn named(encoding: &EntryNameEncoding) -> Option<Self> {
        let is = |name: &str| encoding.0.eq_ignore_ascii_case(name);
        match () {
            () if is("UTF-8") || is("UTF8") => Some(Self::Utf8),
            () if is("CP437") || is("IBM437") => Some(Self::Cp437),
            () => None,
        }
    }

    fn name(self) -> EntryNameEncoding {
        EntryNameEncoding(match self { Self::Utf8 => "UTF-8", Self::Cp437 => "CP437" }.to_owned())
    }

    fn decode(self, bytes: &[u8], basis: EntryNameDecodingBasis) -> (String, EntryNameDecoding) {
        let (name, lossy) = match self {
            Self::Utf8 => (String::from_utf8_lossy(bytes).into_owned(), std::str::from_utf8(bytes).is_err()),
            // The same, and a listing may decode a million of these.
            Self::Cp437 if bytes.is_ascii() => (String::from_utf8_lossy(bytes).into_owned(), false),
            // Every byte is a character, so nothing is ever lost.
            Self::Cp437 => (bytes.iter().map(|byte| cp437_character(*byte)).collect(), false),
        };
        (name, EntryNameDecoding { encoding: self.name(), basis, lossy })
    }
}

/// As Unicode's own table has it, control characters included:
/// <https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP437.TXT>. The
/// pictures DOS drew for those are not used: a NUL has to stay one, to be seen
/// as the hazard it is.
fn cp437_character(byte: u8) -> char {
    const FROM_0X80: [char; 128] = [
        'Ç', 'ü', 'é', 'â', 'ä', 'à', 'å', 'ç', 'ê', 'ë', 'è', 'ï', 'î', 'ì', 'Ä', 'Å',
        'É', 'æ', 'Æ', 'ô', 'ö', 'ò', 'û', 'ù', 'ÿ', 'Ö', 'Ü', '¢', '£', '¥', '₧', 'ƒ',
        'á', 'í', 'ó', 'ú', 'ñ', 'Ñ', 'ª', 'º', '¿', '⌐', '¬', '½', '¼', '¡', '«', '»',
        '░', '▒', '▓', '│', '┤', '╡', '╢', '╖', '╕', '╣', '║', '╗', '╝', '╜', '╛', '┐',
        '└', '┴', '┬', '├', '─', '┼', '╞', '╟', '╚', '╔', '╩', '╦', '╠', '═', '╬', '╧',
        '╨', '╤', '╥', '╙', '╘', '╒', '╓', '╫', '╪', '┘', '┌', '█', '▄', '▌', '▐', '▀',
        'α', 'ß', 'Γ', 'π', 'Σ', 'σ', 'µ', 'τ', 'Φ', 'Θ', 'Ω', 'δ', '∞', 'φ', 'ε', '∩',
        '≡', '±', '≥', '≤', '⌠', '⌡', '÷', '≈', '°', '∙', '·', '√', 'ⁿ', '²', '■', '\u{a0}',
    ];
    match byte.checked_sub(0x80) {
        None => char::from(byte),
        Some(index) => FROM_0X80[usize::from(index)],
    }
}

/// What an entry is *to another entry*: metadata that macOS stores as files
/// beside the ones it describes (0007 D6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntryCompanionRole {
    /// Content in its own right.
    None,
    /// Under `__MACOSX/`.
    AppleDoubleSequestered,
    /// `._name` beside `name`.
    AppleDoubleInline,
    DsStore,
}

/// Says whether an entry is macOS's bookkeeping, by its name (0007 D6).
///
/// Companions are classified, not hidden: a backend lists them like anything
/// else, and whether to show them is the store's decision per platform.
///
/// By its name alone, so `._x` is a companion whether or not there is an `x`
/// beside it. Because a companion may be left out of what people see, anything
/// in doubt is content: a file under `__MACOSX/` that is not called `._…` holds
/// no AppleDouble, and is [`None`](EntryCompanionRole::None). The folders in
/// there have the role of what they were made to hold. Upper and lower case
/// count, as they do for macOS's own tools' output.
pub fn classify_entry_companion(path: &EntryPath) -> EntryCompanionRole {
    let name = path.decoded.as_str();
    let is_folder = name.ends_with('/');
    let last = name.rsplit('/').next().unwrap_or(name);
    let is_apple_double = last.len() > "._".len() && last.starts_with("._");

    match name.starts_with("__MACOSX/") {
        true if is_folder || is_apple_double => EntryCompanionRole::AppleDoubleSequestered,
        false if is_apple_double => EntryCompanionRole::AppleDoubleInline,
        _ if last == ".DS_Store" => EntryCompanionRole::DsStore,
        _ => EntryCompanionRole::None,
    }
}
