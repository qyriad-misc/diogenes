# The corpus

Small archives, each of which some reader gets wrong, or could. Every backend is
tested on them on every platform it exists on, and every `true` in what it offers
has one here (0007 D8, "Corpus rule").

- `zip/`, `tar/`: the archives. **None is made by hand or found somewhere**: each is
  written by the program in `generate/`, whose list (`generate/fixtures/mod.rs`) says
  what makes it interesting. A test fails for a file that differs from what the
  program writes, or that it does not write.
- `expected/<backend id>.txt`: what that backend makes of each. One file per backend,
  because they disagree; comparing two of these files is how to see on what.

```sh
cargo run -p diogenes-backend-rust-zip --example generate-corpus             # what each is for
cargo run -p diogenes-backend-rust-zip --example generate-corpus -- --write
```

The program is an example of that crate only because it has to belong to some
crate. It shares no code with any backend: a mistaken idea of the format, made on
both sides, would pass.

**To add a fixture**, add it to the list with what is interesting about it, run
`--write`, and then have each backend's test write its expected file anew
(`DIOGENES_WRITE_EXPECTED=1 cargo test -p diogenes-backend-rust-zip --test corpus`).
Read the diff: that file is a claim about what is right, and the test only repeats it.

## Where backends are known to disagree

From 0007, "What was checked" (2026-12-24: libarchive 3.8.10, KArchive 6.33.0), whose
four fixtures these are, made anew. The columns for backends that do not exist yet are
what their own `expected/` file should be compared with when they do.

| | `rust-zip` / `rust-tar` | `libarchive` | `kde-kio-archive` |
|---|---|---|---|
| `tar/dup.tar` | 2 entries, at 0 and 1024 | 2 entries | 1 entry: `old` |
| `zip/dup.zip` | 2 entries, `DuplicateNames` | 2 entries | refused |
| `zip/cdlh.zip` | `safe.txt`, and its own header has another name | `evil.txt` | `safe.txt`, and its data is wrong |
| `zip/rev.zip` | 4 entries, in the directory's order | 4 entries, in the order of their data (3 with `zip:mac-ext`) | 4 entries, the Shift-JIS name already decoded wrongly |
