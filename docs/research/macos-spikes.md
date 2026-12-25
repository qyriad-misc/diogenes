# macOS spikes S1–S3: what a real Mac did

As of 2026-12-25. **Interim**: written after the first of the runs below; the
second is in progress. macOS 26.7.3 (25G342), arm64, Xcode 26.6, SDK 26.5,
`objc2` 0.6.5, `objc2-app-kit` / `objc2-foundation` 0.3.2. Evidence: workflow
`spike-macos`, run 51663004404 (2026-12-24, 16 minutes).

- S1: the `NSDocument` shell opens, follows renames and trashing done in
  Finder, keeps its binding when the file is replaced by `rename(2)`, fills
  Open Recent with no nib, and is never asked to write. File-presenter
  callbacks run off the main thread. A cross-volume `moveToURL:` of 700 MB
  blocked the main thread for 3.9 s. Restoration crashed on a nil identifier
  the header calls nonnull (our bug, now fixed). Close order not yet seen.
- S2: names, counts, `whose`, ids, errors all work from `define_class!`
  classes. Verbs aimed at a document fail with -1708 without `responds-to`.
  A `whose` over 100,000 entries did not finish in 120 s.
- S3: `appintentsmetadataprocessor` run by hand produced metadata, `linkd`
  indexed it, and both actions are in Shortcuts' own tool database.
- Consent: the first Apple event to our app hangs on a prompt; System Events
  can press Allow.
