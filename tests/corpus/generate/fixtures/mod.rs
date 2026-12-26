//! The corpus: every fixture, and what makes it interesting.
//!
//! What a backend makes of one is not here but in `expected/<backend id>.txt`,
//! because backends disagree, which is the point of most of them (0007 "What was
//! checked", D8).

mod tar;
mod zip;

use zip::{End, Entry, FLAG_DATA_DESCRIPTOR, FLAG_ENCRYPTED, FLAG_LOCAL_HEADER_MASKED, FLAG_STRONG_ENCRYPTION, FLAG_UTF8, Zip, end_record};

/// One generated file.
#[derive(Debug, Clone)]
pub struct Fixture {
    /// Under `tests/corpus`.
    pub path: &'static str,
    pub interesting: &'static str,
    pub bytes: Vec<u8>,
}

/// "表.txt" in Shift-JIS. Its second byte is ASCII's `\`.
const SHIFT_JIS_NAME: &[u8] = b"\x95\x5c.txt";

pub fn all() -> Vec<Fixture> {
    let mut fixtures = Vec::new();
    let mut add = |path, interesting, bytes| fixtures.push(Fixture { path, interesting, bytes });

    // ---- Where readers disagree: 0007's four --------------------------------

    add(
        "zip/dup.zip",
        "Two entries called notes.txt. A reader that keeps one entry per name shows one, and which one is\nits own affair.",
        Zip::of([Entry::file("notes.txt", "old\n"), Entry::file("notes.txt", "new\n")]).bytes(),
    );
    add(
        "zip/cdlh.zip",
        "The directory calls the entry safe.txt, its own header evil.txt. A reader that lists by one and\nextracts by the other makes a file that nobody was shown.",
        Zip::of([Entry { local_name: Some(b"evil.txt".to_vec()), ..Entry::file("safe.txt", "payload\n") }]).bytes(),
    );
    add(
        "zip/rev.zip",
        "The directory lists the entries in the reverse of their order in the file, so readers number them\ndifferently. One is macOS's metadata of another, which some readers fold into it. One has a\nShift-JIS name and nothing that says so.",
        Zip {
            directory: vec![3, 2, 1, 0],
            ..Zip::of([
                Entry::file("a.txt", "a\n"),
                Entry::file("__MACOSX/._a.txt", "\0\x05\x16\x07\0\x02\0\0Mac OS X        \0\0"),
                Entry::file("b.txt", "b\n"),
                Entry::file(SHIFT_JIS_NAME, "table\n"),
            ])
        }
        .bytes(),
    );
    add(
        "tar/dup.tar",
        "Two members called notes.txt, which in a tar means that the second replaces the first. For the tar\nbackends; it is here because 0007 checked it together with the other three.",
        tar::ustar(&[("notes.txt", b"old\n"), ("notes.txt", b"new\n")]),
    );

    // ---- Ordinary things ----------------------------------------------------

    add(
        "zip/plain.zip",
        "What Info-ZIP writes on Linux: a folder, a stored and a deflated file, modes, owners and times, a\ncomment on an entry and one on the archive. Nothing here may be remarked on.",
        plain().bytes(),
    );
    add("zip/empty.zip", "No entries: an end record and nothing else.", Zip::of([]).bytes());
    add(
        "zip/zip64.zip",
        "Small, and written as if it were not: every size, offset and count is in its zip64 place.",
        Zip { zip64: true, ..Zip::of([Entry::file("a.txt", "a\n"), Entry::file("b.txt", "b\n")]) }.bytes(),
    );
    add(
        "zip/links.zip",
        "Unix file types: a symlink stored as it is, a symlink that is deflated, one that points outside,\na named pipe, a folder whose name lacks the slash, devices, a socket. A mode in an entry that a FAT system\nmade, where it means nothing; DOS attributes in one that Unix made.",
        Zip::of([
            Entry::file("link", "folder/target.txt").unix(0o120_777),
            Entry::file("deflated-link", "folder/target.txt").deflated().unix(0o120_777),
            Entry::file("link-outside", "../../etc/passwd").unix(0o120_777),
            Entry::file("pipe", "").unix(0o010_644),
            Entry::file("folder-by-mode", "").unix(0o040_755),
            Entry::file("block-device", "").unix(0o060_644),
            Entry::file("character-device", "").unix(0o020_644),
            Entry::file("socket", "").unix(0o140_644),
            Entry::file("locked-link", "folder/target.txt").unix(0o120_777).flags(FLAG_ENCRYPTED),
            Entry { size: 5, ..Entry::file("link-with-two-lengths", "folder/target.txt").unix(0o120_777) },
            Entry { crc32: 1, ..Entry::file("link-with-a-wrong-checksum", "folder/target.txt").unix(0o120_777) },
            Entry { external_attributes: 0o120_777 << 16, ..Entry::file("no-link-on-fat", "folder/target.txt") },
            Entry { external_attributes: 0x10, ..Entry::file("folder-by-attribute", "") },
            Entry { external_attributes: 0o100_644 << 16 | 0x01, ..Entry::file("read-only-from-unix", "").unix(0) },
        ])
        .bytes(),
    );
    add(
        "zip/times.zip",
        "Each way of saying when: DOS time alone; Unix time, whose access and creation times are only in the\nentry's own header; the same before 1970; NTFS's three; a DOS date of zeros, which is no date; a Unix\ntime only in the entry's own header, where a reader of the directory cannot see it, and the same of a Unix\nowner; NTFS's field, cut short.",
        Zip::of(times()).bytes(),
    );
    add(
        "zip/methods.zip",
        "Compression methods and kinds of encryption, by their numbers and flags alone: the data is not really\ncompressed or encrypted, so this is for listing and not for reading.",
        Zip::of(methods()).bytes(),
    );

    add(
        "zip/deflate.zip",
        "Compressed by a real compressor, zlib: with the codes that deflate has fixed, and in two blocks with codes\nof their own and an empty block between them. Then what is odd and whole: a block that is stored; nothing,\ncompressed; nothing, called compressed; bytes after the end of the compressed data that belong to nobody;\nand data whose last bits, that say it is the last, are cut off.",
        Zip::of(deflate()).bytes(),
    );
    add(
        "zip/contents-not-as-listed.zip",
        "Entries whose data is not what the directory says it is: it ends too early or too late, makes no sense, has\nanother checksum, or goes on beyond the end of the file. In the last three the entry's own header has it\nright, and a reader that goes by that one gets the data out.",
        Zip::of(not_as_listed()).bytes(),
    );

    // ---- Names ---------------------------------------------------------------

    add(
        "zip/name-encodings.zip",
        "One entry for each way a name says, or fails to say, how it is encoded.",
        Zip::of([
            Entry::file("plain.txt", ""),
            // The same word in three encodings, the first two without a word on which.
            Entry::file(b"cp437-\x81ber.txt", ""),
            Entry::file("undeclared-utf-8-über.txt", ""),
            Entry::file("declared-utf-8-über.txt", "").flags(FLAG_UTF8),
            Entry::file(SHIFT_JIS_NAME, ""),
            // Python, 7-Zip and Info-ZIP disagree on what to do with this one.
            Entry::file(b"flag-lies-\x81ber.txt", "").flags(FLAG_UTF8),
            Entry::file(b"field-\x95\x5c.txt", "").unicode_path("field-表.txt", b"field-\x95\x5c.txt"),
            // Renamed by a tool that did not know the field.
            Entry::file("renamed.txt", "").unicode_path("before-表.txt", b"before-\x95\x5c.txt"),
            Entry { comment: b"\x81ber".to_vec(), ..Entry::file("commented.txt", "") },
        ])
        .bytes(),
    );
    add(
        "zip/name-hazards.zip",
        "Names that write outside the destination or cannot be written, and some that only look odd. The last\nfew are harmless on Linux and names of devices, or not names, on Windows.",
        Zip::of(
            [
                "/absolute.txt",
                "../parent.txt",
                "in/../../parent.txt",
                "C:\\drive.txt",
                "C:relative-to-drive.txt",
                "\\\\server\\share\\unc.txt",
                "folder\\by-windows-tool.txt",
                "..\\parent-on-windows.txt",
                "nul\0hidden.exe",
                "double//slash.txt",
                "./dot.txt",
                "",
                "/",
                "CON",
                "aux.txt",
                "trailing-dot.",
                "trailing-space ",
                "stream.txt:hidden",
                "line\nbreak",
                "right-to-left-\u{202e}txt.exe",
            ]
            .map(|name| Entry::file(name, "").flags(FLAG_UTF8)),
        )
        .bytes(),
    );
    add(
        "zip/names-alike.zip",
        "No two entries have one name, and on macOS and Windows most of them collide: they differ by case, by\nUnicode normalisation, or by being a folder.",
        Zip::of(
            ["Readme.txt", "README.TXT", "caf\u{e9}", "cafe\u{301}", "straße", "STRASSE", "thing", "thing/"]
                .map(|name| Entry::file(name, "").flags(FLAG_UTF8)),
        )
        .bytes(),
    );
    add(
        "zip/flag-disagrees.zip",
        "Both headers have the same bytes, and only one of them says that they are UTF-8. So the entry has two\nnames after all.",
        Zip::of([Entry { local_flags: Some(FLAG_UTF8), ..Entry::file("über.txt", "") }]).bytes(),
    );
    add(
        "zip/field-disagrees.zip",
        "Both headers have the same basic name. The entry's own header has another in its Unicode Path field,\nand the directory has no such field.",
        {
            let mut entry = Entry::file("safe.txt", "");
            entry.local_extra = Entry::file("", "").unicode_path("evil.txt", b"safe.txt").local_extra;
            Zip::of([entry]).bytes()
        },
    );
    add(
        "zip/masked-name.zip",
        "Two names for one entry, and the flag that says that the one before the data is masked. The flag is for\narchives with an encrypted directory, which this is not (APPNOTE.TXT 4.4.4, bit 13).",
        Zip::of([Entry { local_name: Some(b"evil.txt".to_vec()), ..Entry::file("safe.txt", "").flags(FLAG_LOCAL_HEADER_MASKED) }]).bytes(),
    );
    add(
        "zip/own-headers-disagree.zip",
        "Headers in front of the data that differ from the directory in something other than the name: the size,\nthe packed size, the method, the checksum. Then three that were written before the data was: with zeros,\nwhich say nothing; with a checksum that is a wrong one; and with zeros in a zip64 field. Then one with its\ntrue sizes in such a field, and one of WinZip's AES whose two fields name different methods inside.",
        Zip::of(own_headers()).bytes(),
    );
    add(
        "zip/headers-longer-than-file.zip",
        "The first of two entries has a header of its own that claims to reach to the end of the file, over its data,\nthe other entry and the directory. By the directory nothing lies on anything. Whoever opens it from there\nlists both, and cannot read the first.",
        {
            let mut bytes = Zip::of([Entry::file("claims-it-all.txt", "one\n"), Entry::file("sound.txt", "two\n")]).bytes();
            let claimed = bytes.len() - 30 - "claims-it-all.txt".len();
            bytes[28..30].copy_from_slice(&(claimed as u16).to_le_bytes());
            bytes
        },
    );
    add(
        "zip/apple-inline.zip",
        "macOS's metadata beside the files, as other tools leave it, and a file that hides under __MACOSX/\nwithout being metadata.",
        Zip::of([
            Entry::file("album/photo.jpg", "jpg"),
            Entry::file("album/._photo.jpg", "\0\x05\x16\x07"),
            Entry::file("album/.DS_Store", "\0\0\0\x01Bud1"),
            Entry::file("__MACOSX/setup.exe", "MZ"),
        ])
        .bytes(),
    );

    // ---- More, or less, than an archive ---------------------------------------

    let stub = b"MZ, and then a program that unpacks what follows.\n";
    add(
        "zip/prepended.zip",
        "A program in front of a zip that does not know about it, as `cat stub archive.zip` makes a\nself-extractor: every offset in it is too small by the program's length.",
        Zip { before: stub.to_vec(), ..plain() }.bytes(),
    );
    add(
        "zip/prepended-zip64.zip",
        "The same with zip64, whose end record is then not where its locator says.",
        Zip { before: stub.to_vec(), zip64: true, ..plain() }.bytes(),
    );
    add("zip/prepended-known.zip", "The same with offsets that count the program, as `zip -A` makes them.", {
        let mut entries = plain().entries;
        // An entry that the directory leaves out stands for the program.
        entries.insert(0, Entry::file("not-in-the-directory", stub));
        Zip { directory: vec![1, 2, 3], ..Zip::of(entries) }.bytes()
    });
    add(
        "zip/appended.zip",
        "Bytes after the zip's end, which its comment does not account for.",
        Zip { after: b"\0\0\0\0and something else".to_vec(), ..plain() }.bytes(),
    );
    add("zip/end-in-comment.zip", "The archive's comment holds something like an end record, which comes later in the file than the true\none and leads nowhere.", {
        let end = End { disk: 0, entries: 1, directory_len: 46, directory_at: 0 };
        Zip { comment: end_record(&end, b""), ..plain() }.bytes()
    });

    add(
        "zip/two-ends.zip",
        "The archive's comment is another archive. A reader that looks for the last end record finds the one\nin the comment, and a reader that wants the comment to reach the end of the file finds either.",
        Zip { comment: Zip::of([Entry::file("the-other-archive.txt", "")]).bytes(), ..plain() }.bytes(),
    );
    add(
        "zip/two-ends-one-split.zip",
        "The same, and the one in the comment says that it is the last of two parts. A reader that does not look\nat that number shows its entry; one that does must not go on to the other archive without a word.",
        Zip {
            comment: Zip { claim: |end| (end.disk, end.directory_at) = (1, end.directory_at + THE_OTHER_AT), ..Zip::of([Entry::file("the-other-archive.txt", "")]) }.bytes(),
            ..plain()
        }
        .bytes(),
    );
    // One long header in front of the data, and four records that all point at it: 0022 item 1's
    // bound, broken in little.
    let piled_up = || Zip { directory: vec![0; 4], ..Zip::of([Entry::file("piled-up.txt", "").with_a_long_header(1000)]) };
    add(
        "zip/two-ends-last-piled-up.zip",
        "Two archives as in two-ends.zip, and the one in the comment is a trick: its four entries lie on top of each\nother and are together longer than the file. The other one is sound, so there is one way to open this.",
        Zip { comment: piled_up().bytes(), ..plain() }.bytes(),
    );
    add(
        "zip/two-ends-both-piled-up.zip",
        "The same, and both of the two are that trick: it is disputed, and there is no way to open it.",
        Zip { comment: piled_up().bytes(), ..piled_up() }.bytes(),
    );
    add(
        "zip/two-directories.zip",
        "Two zips, one after the other, and the end record says where the directory of the first one is and how\nlong that of the second one is. Go goes by the place, Python by the length.",
        Zip {
            before: Zip::of([Entry::file("first.txt", "")]).bytes(),
            claim: |end| end.directory_at = 39,
            ..Zip::of([Entry::file("second-archive.txt", "")])
        }
        .bytes(),
    );
    add(
        "zip/length-of-the-last-record.zip",
        "The directory's place is right, and its length is that of its last record alone. Go goes by the place and\nshows two entries, Python by the length and shows one. The shape of Go's test-badbase.zip.",
        Zip { claim: |end| end.directory_len = 46 + 5, ..Zip::of([Entry::file("a.txt", "a"), Entry::file("b.txt", "b")]) }.bytes(),
    );
    add(
        "zip/zip64-and-old-directory.zip",
        "The zip64 end record gives the place and length of a directory of two records, the old one those of the\nsecond record alone. Neither is false by itself. Go believes the old one, Python the other.",
        Zip {
            zip64: true,
            claim: |end| {
                // One record: a name of five, and the three numbers in zip64.
                let first = 46 + 5 + (4 + 24);
                *end = End { entries: 1, directory_len: end.directory_len - first, directory_at: end.directory_at + first, ..*end };
            },
            ..Zip::of([Entry::file("a.txt", "a"), Entry::file("b.txt", "b")])
        }
        .bytes(),
    );
    add("zip/cut-comment-after-another-end.zip", "The end record's comment is cut off, and before the directory is another archive with its own end. A reader\nthat wants a comment to be whole goes back to that one. The shape of Go's comment-truncated.zip.", {
        let another = Entry::file("not-in-the-directory", Zip::of([Entry::file("the-other-archive.txt", "")]).bytes());
        let zip = Zip { directory: vec![0], comment: b"?".to_vec(), ..Zip::of([Entry::file("a.txt", ""), another]) };
        let mut bytes = zip.bytes();
        bytes.pop();
        bytes
    });
    add("zip/zip64-two-ends.zip", "A zip64 end record that is longer than it needs to be and holds another at its end. A reader finds the\nlong one by the locator, the short one by looking straight before it.", {
        let two = Zip::of([Entry::file("a.txt", ""), Entry::file("b.txt", "")]);
        let mut bytes = Zip { zip64: true, ..two }.bytes();
        let at = bytes.windows(4).position(|bytes| bytes == b"PK\x06\x06").expect("it is zip64");
        let short = bytes[at..at + 56].to_vec();
        bytes[at + 4..at + 12].copy_from_slice(&(44 + 56u64).to_le_bytes());
        bytes.splice(at + 56..at + 56, short);
        bytes
    });
    add("zip/zip-inside.zip", "The last entry is a zip, stored as it is, whose end record is near this one's.", {
        let inside = Entry::file("inside.zip", Zip::of([Entry::file("inside.txt", "")]).bytes());
        Zip::of([Entry::file("outside.txt", ""), inside]).bytes()
    });

    // ---- Damaged, or lying -----------------------------------------------------

    add("zip/cut-short.zip", "A download that stopped: the directory, which is at the end, never arrived.", {
        let mut bytes = plain().bytes();
        bytes.truncate(100);
        bytes
    });
    add("zip/cut-comment.zip", "The archive's comment is longer than what is left of the file, by one byte.", {
        let mut bytes = plain().bytes();
        bytes.pop();
        bytes
    });
    add("zip/cut-directory.zip", "The second record of the directory says that its name is 65535 bytes long.", {
        let mut bytes = plain().bytes();
        let second = nth_record(&bytes, 1);
        bytes[second + 28..second + 30].copy_from_slice(&[0xff, 0xff]);
        bytes
    });
    add(
        "zip/count-too-large.zip",
        "Says that it has 60000 entries and has three.",
        Zip { claim: |end| end.entries = 60_000, ..plain() }.bytes(),
    );
    add(
        "zip/count-too-small.zip",
        "Says that it has one entry and has three. A reader that counts shows one, and a reader that reads to\nthe end shows three.",
        Zip { claim: |end| end.entries = 1, ..plain() }.bytes(),
    );
    add(
        "zip/signed.zip",
        "The directory ends with a digital signature (APPNOTE.TXT 4.3.13), which is not checked, and is no entry.",
        with_signature_after(plain(), 3),
    );
    add(
        "zip/entry-after-signature.zip",
        "The same signature before the third entry, and a count of two. A reader that stops at a signature shows\ntwo entries and never says that there is a third.",
        with_signature_after(Zip { claim: |end| end.entries = 2, ..plain() }, 2),
    );
    add(
        "zip/directory-too-short.zip",
        "The directory is said to be ten bytes long. They are the end of the last entry's comment, and begin like\na record.",
        Zip {
            claim: |end| (end.directory_at, end.directory_len) = (end.directory_at + end.directory_len - 10, 10),
            ..Zip::of([Entry { comment: b"PK\x01\x02 is it".to_vec(), ..Entry::file("a.txt", "") }])
        }
        .bytes(),
    );
    add(
        "zip/directory-a-little-short.zip",
        "The directory is said to be sixteen bytes shorter than it is, which leads into the middle of a record. The\nshape of Go's test-baddirsz.zip.",
        Zip { claim: |end| end.directory_len -= 16, ..plain() }.bytes(),
    );
    add(
        "zip/zip64-lies.zip",
        "Its zip64 end record says that there are 2^64 - 1 entries, in a directory of almost as many bytes.",
        Zip {
            zip64: true,
            claim: |end| (end.entries, end.directory_len) = (u64::MAX, u64::MAX),
            claim_zip64: |end| (end.entries, end.directory_len) = (u64::MAX, u64::MAX - 1),
            ..plain()
        }
        .bytes(),
    );
    add(
        "zip/zip64-disagrees.zip",
        "The old end record says three entries and the zip64 one says two, so that the third is there for some\nreaders only.",
        Zip { zip64: true, claim_zip64: |end| end.entries = 2, ..plain() }.bytes(),
    );
    add(
        "zip/directory-outside.zip",
        "The directory is said to begin beyond the end of the file.",
        Zip { claim: |end| end.directory_at = 0x7000_0000, ..plain() }.bytes(),
    );
    add(
        "zip/directory-too-long.zip",
        "The directory is said to be almost 4 GiB long. A reader that believes it allocates that much.",
        Zip { claim: |end| end.directory_len = 0xffff_fff0, ..plain() }.bytes(),
    );
    add(
        "zip/header-outside.zip",
        "The first entry's data is said to be beyond the end of the file, the second's in the middle of\nanother's. The third is sound, and so is the directory.",
        Zip::of([
            Entry { claimed_header: Some(0x7000_0000), ..Entry::file("beyond-the-end.txt", "one") },
            Entry { claimed_header: Some(7), ..Entry::file("in-the-middle.txt", "two") },
            Entry::file("sound.txt", "three"),
        ])
        .bytes(),
    );
    add("zip/overlap.zip", "Two entries of different names share one header and its data. Made a million times over, this is how\na small zip unpacks to petabytes (<https://www.bamsoftware.com/hacks/zipbomb/>).", {
        let first = Entry::file("first.txt", "shared");
        let second = Entry { name: b"second.txt".to_vec(), claimed_header: Some(0), ..first.clone() };
        // The second one's own header is there and nothing points to it.
        Zip::of([first, second]).bytes()
    });
    add(
        "zip/split.zip",
        "The last part of an archive that is split over several files.",
        Zip { claim: |end| end.disk = 2, ..plain() }.bytes(),
    );
    add("zip/not-a-zip.zip", "Text, whatever its name says.", b"This is not a zip. PK is only mentioned.\n".to_vec());

    fixtures
}

/// Where a zip that is the comment of [`plain`] begins.
const THE_OTHER_AT: u64 = 513 - 20;

/// `zip` with a digital signature of four bytes after so many records of its
/// directory, whose length counts it.
fn with_signature_after(zip: Zip, records: usize) -> Vec<u8> {
    const SIGNATURE: &[u8] = b"PK\x05\x05\x04\0sign";
    let mut bytes = zip.bytes();
    let end = bytes.windows(4).rposition(|bytes| bytes == b"PK\x05\x06").expect("a zip has an end");
    let at = if records == zip.directory.len() { end } else { nth_record(&bytes, records) };
    let len = u32::from_le_bytes(bytes[end + 12..end + 16].try_into().expect("four bytes")) + SIGNATURE.len() as u32;
    bytes[end + 12..end + 16].copy_from_slice(&len.to_le_bytes());
    bytes.splice(at..at, SIGNATURE.iter().copied());
    bytes
}

fn plain() -> Zip {
    // Info-ZIP: version 1, and two ids of four bytes; both 1000.
    let owner = [&[1, 4][..], &1000u32.to_le_bytes(), &[4], &1000u32.to_le_bytes()].concat();
    let time = |bits: u8| [&[bits][..], &1_798_202_096i32.to_le_bytes()].concat();
    let like_info_zip = |entry: Entry, mode| entry.extra(0x5455, &time(1)).extra(0x7875, &owner).unix(mode);
    Zip {
        comment: b"An ordinary archive.".to_vec(),
        ..Zip::of([
            like_info_zip(Entry::file("folder/", ""), 0o040_755),
            like_info_zip(Entry { comment: b"stored".to_vec(), ..Entry::file("folder/stored.txt", "stored\n") }, 0o100_644),
            like_info_zip(Entry::file("deflated.txt", "deflated\n").deflated(), 0o100_600),
        ])
    }
}

const SHORT: &str = "so so so so so short\n";

/// [`SHORT`], in raw deflate, by zlib 1.3 with `Z_FIXED`.
const SHORT_DEFLATED: &[u8] = b"+\xceW(FF\x19\xf9E%\x5c\x00";

/// Sixty lines, no two alike.
fn long_text() -> String {
    (0..60).map(|number| format!("line {number} of the text, squared {}\n", number * number)).collect()
}

/// [`long_text`], in raw deflate, by zlib 1.3 at level 9, with `Z_FULL_FLUSH` after 1000
/// bytes.
const LONG_DEFLATED: &[u8] = b"\
    t\xd2M\x0a\x021\x0c\x86\xe1\xbd\xa7\xe8\x01\x5c4\xe9\xffq\x04;(\x0c\x8aZ\xc1\xe3\xcb\xd0\xa4\xab|\xeb\x17c\xf2\
    L\xf7\xfb\xa3;\xef\x9e\x9b\x1b\xb7\xeeF\xff\x8d\xb3\xfb\xbc\xbe\x97w\xbf:\x7f\xda\x8fJv\xa5Y\xd9\xaeq\xd6`\xd7\
    6k\x04\x93\xf3\xcc\xc9\xce\x9cf\xcev\x0e\xf2\xeb\x02\x16\x93\xff\xaev\xce\xb2x\xb3s\x95\xab\x09\x90\x91W4\xa4\
    \xc6:\x01\xc0Q\x94\x0d( \x1d\xb9\x80\x10_\x13\x01B\x80*H\x19\x09\xeb\x04\x80\xc8Uw\x00\x8c\x81\xf5\x8a\x86\xbe\
    \x92\xbe\x1f \x19U\x92\x81d\x8c:\x01=\xc1*;0\x90L,W0\x90LE\x1c\x18Hf\x95d \x99\xd7\x04 Y\xd6\x0e@\xb2\xac+\xd0\
    \x93T\x87\x00$\xdb!\xf9\x07\x00\x00\xff\xffu\xd2A\x0a\x021\x0c\x85\xe1\xbd\xa7\xe8\x01\x5c\xa4/I\xa7=\x8e\xe0\
    \x88\x03\xa2\xa8#x|\x15\x92Y\xf9\xf6?!\xf9\xda\xe5:\x17\xad\xe5v*\xeby.\xeb\xfc^\xf7\xe5y\x7f\x1d\x1e\xf3\xb1\
    \x8cVw\x97\xe5\x17\xe0\x7fP\x05\x16\x85\xb2\xa2\x8f(\x8c\x14\xd5[\x14N\x0a\xc0\xa3h\xac\x189c\x22\x85\xb6\xdc\
    \xa3\x93\xc2,o\x19\xa4p\x84\x87\x09)\x9aH\x14\x95\x15=g0\xd3\xa9\xc5\x1e\xc6L\xbb\xc5-\xc6L\x87\x86\x87\x11SH\
    \x9a\x1a1E\xad9\x83\x98\x02\x92{\x10S\xa8\xe4-\xc4\x14&\xe1\xe1\xc4\x14\x9e\xa6NL\xd1\xb6\x19\xc4\x14S\xee\xe1\
    \xc4\x14=oqb\x8a\x91\x1eNLu3ub\xaa5\xdf\xc5\x89\xa9\x22\xdf\xd6\x89\xa9j\xfe\x0f'\xa6j\xdf?\xf6\x01";

fn deflate() -> Vec<Entry> {
    let cut = &LONG_DEFLATED[..LONG_DEFLATED.len() - 1];
    vec![
        Entry::file("fixed-codes.txt", SHORT).deflated_as(SHORT_DEFLATED),
        Entry::file("two-blocks.txt", long_text()).deflated_as(LONG_DEFLATED),
        Entry::file("stored-block.txt", SHORT).deflated(),
        Entry::file("empty.txt", "").deflated_as(b"\x03\0"),
        Entry::file("empty-of-no-bytes.txt", "").deflated_as(b""),
        Entry::file("with-more-after-it.txt", SHORT).deflated_as(&[SHORT_DEFLATED, b"nobody's"].concat()),
        Entry::file("without-its-end.txt", long_text()).deflated_as(cut),
    ]
}

fn not_as_listed() -> Vec<Entry> {
    let short = |name: &str| Entry::file(name, SHORT);
    let deflated = |name: &str| short(name).deflated_as(SHORT_DEFLATED);
    let len = SHORT.len() as u32;
    let (crc, packed) = (zip::crc32(SHORT.as_bytes()), SHORT_DEFLATED.len() as u32);
    vec![
        Entry { size: len + 1, ..short("stored-too-short.txt") },
        Entry { size: len - 1, ..short("stored-too-long.txt") },
        Entry { size: len + 1, ..deflated("deflated-too-short.txt") },
        Entry { size: len - 1, ..deflated("deflated-too-long.txt") },
        short("cut-in-the-middle.txt").deflated_as(&SHORT_DEFLATED[..5]),
        // The kind of block that there is not (RFC 1951, 3.2.3).
        short("nonsense.txt").deflated_as(b"\x07nonsense"),
        Entry { crc32: !crc, ..deflated("wrong-checksum.txt") },
        Entry { claimed_packed_size: Some(0x7000_0000), size: 0x7000_0000, ..short("beyond-the-end.txt") },
        Entry { size: len - 1, local_numbers: Some([crc, packed, len]), ..deflated("own-header-knows-the-size.txt") },
        Entry { local_method: Some(zip::DEFLATE), method: zip::STORED, size: packed, ..deflated("own-header-knows-the-method.txt") },
        Entry { crc32: !crc, local_numbers: Some([crc, len, len]), ..short("own-header-knows-the-checksum.txt") },
    ]
}

fn own_headers() -> Vec<Entry> {
    let data = "ten bytes.";
    let crc = zip::crc32(data.as_bytes());
    let with = |name: &str, numbers| Entry { local_numbers: Some(numbers), ..Entry::file(name, data) };
    let in_zip64 = |mut entry: Entry, sizes: [u64; 2]| {
        entry.local_extra = Entry::file("", "").extra(0x0001, &sizes.map(u64::to_le_bytes).concat()).local_extra;
        entry
    };
    vec![
        with("size.txt", [crc, 10, 11]),
        with("packed-size.txt", [crc, 9, 10]),
        Entry { local_method: Some(zip::DEFLATE), ..Entry::file("method.txt", data) },
        with("checksum.txt", [!crc, 10, 10]),
        with("said-later.txt", [0, 0, 0]).flags(FLAG_DATA_DESCRIPTOR),
        with("said-later-and-wrongly-before.txt", [!crc, 0, 0]).flags(FLAG_DATA_DESCRIPTOR),
        in_zip64(with("said-later-in-zip64.txt", [0, u32::MAX, u32::MAX]).flags(FLAG_DATA_DESCRIPTOR), [0, 0]),
        in_zip64(with("in-zip64.txt", [crc, u32::MAX, u32::MAX]), [10, 10]),
        {
            let aes = |method: u8| [1, 0, b'A', b'E', 3, method, 0];
            let mut entry = Entry { method: 99, ..Entry::file("method-inside-aes.txt", data) }.flags(FLAG_ENCRYPTED).central_extra(0x9901, &aes(8));
            entry.local_extra = Entry::file("", "").extra(0x9901, &aes(0)).local_extra;
            entry
        },
    ]
}

fn times() -> Vec<Entry> {
    let unix = |present: u8, times: &[i32]| [vec![present], times.iter().flat_map(|time| time.to_le_bytes()).collect()].concat();
    // 100 ns steps from 1601 to 2026-12-25 12:34:56 UTC, and a bit.
    let ntfs = (1_798_202_096u64 + 11_644_473_600) * 10_000_000 + 1_234_567;
    let ntfs = [&[0; 4][..], &[1, 0, 24, 0], &ntfs.to_le_bytes(), &(ntfs + 1).to_le_bytes(), &(ntfs + 2).to_le_bytes()].concat();

    let mut all_three = Entry::file("unix-time.txt", "").central_extra(0x5455, &unix(7, &[1_798_202_096]));
    all_three.local_extra = Entry::file("", "").extra(0x5455, &unix(7, &[1_798_202_096, 1_798_202_097, 1_798_202_098])).local_extra;
    let mut only_local = Entry::file("unix-time-only-in-its-own-header.txt", "");
    only_local.local_extra = Entry::file("", "").extra(0x5455, &unix(1, &[1_798_202_096])).local_extra;
    // Info-ZIP's second Unix field: two ids of two bytes, and none in the directory.
    let mut only_local_owner = Entry::file("owner-only-in-its-own-header.txt", "").central_extra(0x7855, &[]);
    only_local_owner.local_extra = Entry::file("", "").extra(0x7855, &[0xe8, 3, 0xe8, 3]).local_extra;
    vec![
        Entry::file("dos-time.txt", ""),
        all_three,
        Entry::file("before-1970.txt", "").extra(0x5455, &unix(1, &[-1])),
        Entry::file("ntfs-time.txt", "").extra(0x000a, &ntfs),
        Entry { dos_date: 0, dos_time: 0, ..Entry::file("no-time.txt", "") },
        only_local,
        only_local_owner,
        Entry::file("ntfs-time-cut-short.txt", "").extra(0x000a, &[&[0; 4][..], &[1, 0, 8, 0], &[0xff; 8]].concat()),
    ]
}

fn methods() -> Vec<Entry> {
    let numbered = [("store", 0), ("shrink", 1), ("reduce", 2), ("implode", 6), ("deflate", 8), ("deflate64", 9), ("bzip2", 12), ("lzma", 14), ("zstd-once", 20), ("zstd", 93), ("mp3", 94), ("xz", 95), ("jpeg", 96), ("wavpack", 97), ("ppmd", 98), ("unknown", 1234)];
    let mut entries: Vec<Entry> = numbered.map(|(name, method)| Entry { method, ..Entry::file(name, "") }).into();

    // WinZip's field: the version, "AE", the strength, and the method inside.
    let aes = |version: u8| [version, 0, b'A', b'E', 3, 8, 0];
    entries.extend([
        Entry::file("locked-zipcrypto", "").flags(FLAG_ENCRYPTED),
        Entry { method: 99, crc32: 0x1234_5678, ..Entry::file("locked-aes-1", "").flags(FLAG_ENCRYPTED) }.extra(0x9901, &aes(1)),
        // This version leaves the checksum out.
        Entry { method: 99, crc32: 0, ..Entry::file("locked-aes-2", "").flags(FLAG_ENCRYPTED) }.extra(0x9901, &aes(2)),
        // Or should. A version that is there all the same is told.
        Entry { method: 99, crc32: 0x1234_5678, ..Entry::file("locked-aes-2-with-checksum", "").flags(FLAG_ENCRYPTED) }.extra(0x9901, &aes(2)),
        Entry { method: 99, ..Entry::file("locked-aes-field-cut-short", "").flags(FLAG_ENCRYPTED) }.extra(0x9901, &aes(2)[..5]),
        Entry::file("stored-with-a-stray-aes-field", "").extra(0x9901, &aes(2)),
        Entry::file("locked-pkware", "").flags(FLAG_ENCRYPTED | FLAG_STRONG_ENCRYPTION),
    ]);
    entries
}

/// Where record `index` of the directory of `zip` begins.
fn nth_record(zip: &[u8], index: usize) -> usize {
    (0..zip.len()).filter(|at| zip[*at..].starts_with(b"PK\x01\x02")).nth(index).expect("the fixture has that many entries")
}
