# Motion 29 — What may a definition say of a default, and does an operation have a bare verb?

(Referred by `0040` "Referred to litigation" row 2, with `0015` Deferred 2; it touches `0002` D2 and
D8. `0041` item 7 has ruled that a phrase for the verb is needed, and not its form. Due before M5.D,
which declares the next operations; the phrase before M3.C.)

## Question
*"Everything", and "the folder that the archive is in", are plain facts about `extract`. The
definition can say neither, so no plan, dialog or script's dictionary can either. How much may it
say without the app's code?*

What the code does on 2026-12-26 (read):

- `ParamDefault` is `Required`, `Fixed(ParamConstant)`, `FromSetting` or `Computed`
  (`crates/diogenes-ui-model/src/operation.rs`). Of `ParamConstant` its documentation says: "files, folders, items and secrets cannot,
  since none is known when the app is compiled."
- Both parameters of `extract` are `Computed`, one with the comment "Everything. No constant can say
  so." The app answers in `ArchiverApplication::compute_param`: `JobWorkEntries::All`, and `beside`,
  which refuses for an archive in an archive and for a single granted file.
- No idiom crate reads `Computed`, and no outline under `plans/` has the word. A plan cannot say
  what happens if a parameter is left out.
- **The verb.** An operation has a phrase for what goes on, `activity` ("Extracting"). An action has a
  phrase of its own ("Extract To", "Extract All", "Extract Here"). None has "Extract". So on GNOME, KDE and
  Windows the folder dialog's button reads "Extract To" or "Extract All" (`accept_label` in
  `plans/{gnome,kde,windows}/outline.txt`; seen on GNOME and KDE). Ark's says "Extract"
  (`docs/research/kde.md`, "The folder dialog").
- **What M5.D will meet** (`0015` Deferred 2): a parameter that is absent, and one that depends on
  another. `0013` C10.4 has already had to invent a choice called "automatic" for want of the first.

Fixed and not to be reargued: smart extract's destination is app logic, `Computed`, overridable,
with its reasoning written down (`0002` D2.1); a script that omits a parameter gets its default and
is never asked (`0002` D2.3); the definition is a `static` and has no code in it (`0001` D1).

## Proposition (a strawman, written to be attacked)
**Two constants and one phrase, and nothing that can be combined.**

```rust
pub enum ParamConstant { /* … */
    /// For `Entries`: all of them.
    Everything,
    /// For `DestinationDirectory`: the folder of the document's file. Refused, in the library's words, where it has none.
    BesideTheDocument,
}
pub struct OperationDeclaration { /* … */
    /// The bare verb, for a button in a dialog that asks for the rest: "Extract".
    pub verb: PhraseKey,
}
```

1. The library works both out and refuses in its own words. `compute_param` goes from the archiver
   until M5.B, which makes the destination `Computed` again, in earnest.
2. A plan names a dialog's button by `verb`, on all four platforms. A script's dictionary says "by default everything", from a phrase that the platform's rules have for each constant.
3. A parameter that is absent, or depends on another, stays `Computed`.

## What a ruling must decide
1. Whether there are such constants, which, and who refuses where one has no value.
2. Whether they are worth it if M5.B takes one of the two away again a milestone later.
3. The verb: on every operation, only on those an action asks parameters for, or as a third form
   of the action's own phrase.
4. Whether absence and dependence are said in the definition, and if not, where a reader finds them.
5. What a plan and a script's description say of a default that is `Computed`.

## Things the advocates should weigh
- "Beside the document" is `DocumentLocation`, `DocumentReach` and a sentence with a remedy.
  In the library every app that has documents gets it right once; in the app it can say "archive".
- A small language of defaults ("the document's folder, or the setting, or ask") is what each
  constant grows into. `0035` has just made the same choice for selections: small, and strict.
- The other way: `Computed` gains a `described: MessageKey`, and stays the only way out. Then the
  words are there for scripts and dialogs, and nothing can go wrong that the app did not write.
- A required `verb` on each operation makes "Open" and "About" say it too. An optional one is
  forgotten by the author whose button then reads "Extract To".
- macOS names an open panel's button by its `prompt`, and Windows has the like. Neither was looked up
  for this motion; `docs/research/macos.md` §9 and `windows.md` §7.1 have what was found.
