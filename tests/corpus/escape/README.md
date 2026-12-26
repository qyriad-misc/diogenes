# The escape corpus

Archives that try to change a file outside the folder they are extracted to (0016 item 3.8).
`crates/diogenes-job-engine/tests/escape.rs` extracts each on whatever it runs on, with other
files beside the destination, and compares all of those afterwards: what is in them, their modes,
times and numbers of names. CI runs it on Linux, Windows and macOS.

What each archive is, and where an extractor that trusts names would do harm, is said in
`generate.rs`, which writes them:

```sh
DIOGENES_WRITE_CORPUS=1 cargo test -p diogenes-job-engine --test escape every_archive
```

A test fails for a file that this does not write, or writes differently.

**What an extractor has to find.** Beside the destination: `outside.txt`, and `folder` with
`file` in it. In the destination: `mine.txt`; `links/to-folder`, `links/to-file` and
`links/to-nothing`, links to those two and to a `new.txt` beside them that is not there; and on
Windows `junction`, one to `folder`.

**A backend or a delegate** (0007 D3) is to pass this before it ships, with its own code for writing.
The two kinds of archive are because a zip has no hard links.

**To add one:** what it does that no other does, in `generate.rs`, and whether the test's trusting
extractor falls for it. If it does not, say why there.
