# Fuzz targets

For what reads input that somebody hostile may have written. Not part of the workspace, and nothing
runs them by itself: they find things in minutes or not for hours, which is no use to a push.

| Target | What it is given | What must hold |
|---|---|---|
| `zip` | a file | if it is disputed, every reading that is offered opens and nothing asked of it is refused; opened under every choice of reading, listed, its own headers compared, read by a clone in small pieces and in one pass: no panic; the seal counts what came; what the comparison says of an entry's own header is what reading the entry says; nothing that ends well differs from what was listed; both ways agree; all of it together stays within the bound for shared data |
| `wire` | what the other end of a pipe sends | no panic; what is understood comes back the same when it is written again |
| `extract` | a zip, for a whole job into a folder with others beside it | it ends; nothing outside changes; no staging stays; nothing is left out without a word. A third of the jobs are told to stop on the way, and then what is said to be there and what is said to be left out are together no more than was asked for |

```sh
cargo install cargo-fuzz
mkdir -p tools/fuzz/corpus/zip && cp tests/corpus/zip/*.zip tests/corpus/escape/*.zip tools/fuzz/corpus/zip/
cargo fuzz run --fuzz-dir tools/fuzz -s none -a zip -- -max_len=6000 -max_total_time=600
```

`-a` has overflows found. `-s none` because a sanitizer wants a nightly compiler; without one it works on the pinned one. `extract`
writes below `$TMPDIR`, which should be a `tmpfs`. It has the same seeds as `zip`.

If something is found, make it a fixture or a test beside the code it is about, and write in
`docs/research/` how long was run and on what.
