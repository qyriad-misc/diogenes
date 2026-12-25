//! How a typed value reads on KDE (0003 D5.5). For visible cells only.
//!
//! Ark 26.12.0 is followed (`part/archivemodel.cpp`, `ArchiveModel::data`), being the
//! platform's archive manager:
//!
//! - **Text** is an entry's name, or something else out of an archive, and shows what
//!   would be invisible or turn it round (0020 item 6).
//! - **A size** is `KIO::convertSize`, which is `KFormat::formatByteSize`: "4.0 KiB",
//!   or in powers of ten for who has set that in `kdeglobals`. Dolphin does the same.
//! - **A time** is `QLocale::toString(…, QLocale::ShortFormat)`: date and time as the
//!   locale writes them short. Dolphin's default is relative ("3 days ago") and is
//!   not used, as Ark does not: what an archive says is a fixed fact, and such a cell
//!   would go stale while shown.
//! - **A ratio** is a whole percentage and a space before the sign: "33 %".
//! - **A kind** is the MIME database's description of it, as in Dolphin's Type column.
//! - **A count** is grouped as the locale does.
//! - **A flag** is a check mark or nothing. No list of KDE's with one was found.
//! - **Nothing known** is an empty cell; so is a device, a pipe or a socket, of which
//!   an archive's reader does not say which it is.

use diogenes_kde_toolkit::{KdeLocaleFormat, KdeMimeDatabase, KdeMimeType, KdeUiThread};
use diogenes_store::{CellKind, CellValue, legible_text};

/// As the Icon Naming Specification has it.
const LINK_EMBLEM: &str = "emblem-symbolic-link";

/// How values are written. The module says why like this.
#[derive(Debug)]
pub struct KdeCellFormat {
    locale: KdeLocaleFormat,
    types: KdeMimeDatabase,
}

impl KdeCellFormat {
    /// As the user has set it now.
    pub fn new(ui: KdeUiThread) -> Self {
        Self { locale: KdeLocaleFormat::new(ui), types: KdeMimeDatabase::new(ui) }
    }

    /// The text of one cell.
    pub fn text(&self, value: CellValue<'_>) -> String {
        match value {
            CellValue::Text(text) => legible_text(text).into_owned(),
            CellValue::ByteCount(bytes) => self.locale.byte_size(bytes),
            // Beyond what QDateTime can hold: say what the archive said, as `date` takes it.
            CellValue::Timestamp(instant) => self.locale.short_date_time(instant.seconds).unwrap_or_else(|| format!("@{}", instant.seconds)),
            CellValue::Kind(kind) => self.type_of(kind).map(|kind| kind.comment).unwrap_or_default(),
            CellValue::Count(count) => self.locale.count(count),
            CellValue::Ratio { whole: 0, .. } | CellValue::Flag(false) | CellValue::Absent => String::new(),
            // Rounded to the nearest; in u128 because an archive may say anything.
            CellValue::Ratio { part, whole } => {
                let (part, whole) = (u128::from(part), u128::from(whole));
                format!("{} %", (part * 100 + whole / 2) / whole)
            }
            CellValue::Flag(true) => "✓".to_owned(),
        }
    }

    /// The icon theme's names for the picture of this, the better first.
    pub(super) fn icon_of(&self, kind: CellKind<'_>) -> (String, String) {
        match (self.type_of(kind), kind) {
            // The emblem first, which Breeze has. It has no picture for the type, and to
            // find that out KIconLoader tries 9,500 file names, in the middle of a paint
            // (docs/research/kde-collections-at-scale.md).
            (Some(link), CellKind::Symlink) => (LINK_EMBLEM.to_owned(), link.icon),
            (Some(found), _) => (found.icon, found.generic_icon),
            (None, _) => self.icon_of_anything(),
        }
    }

    /// What is shown for a file of which nothing is known.
    pub(super) fn icon_of_anything(&self) -> (String, String) {
        let unknown = self.types.type_of_name("");
        (unknown.icon, unknown.generic_icon)
    }

    /// `None`: a device, a pipe or a socket, and which is not known.
    fn type_of(&self, kind: CellKind<'_>) -> Option<KdeMimeType> {
        match kind {
            CellKind::Directory => self.types.type_called("inode/directory"),
            CellKind::Symlink => self.types.type_called("inode/symlink"),
            // By name alone. There is no such file.
            CellKind::File { name } => Some(self.types.type_of_name(name)),
            CellKind::Special => None,
        }
    }
}
