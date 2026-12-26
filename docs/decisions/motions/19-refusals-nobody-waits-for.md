# Motion 19 — How an application says that it refused something nobody is waiting for

(Referred by `0026` "Referred to litigation" row 3; it touches the seam of
`0011` D2 and D5 and `0011` Deferred 1. Due before roadmap package M5.B,
whose extracting opens are the first that a file manager's verb can have
refused.)

## Question
*An input arrives that no caller is parked on: a file manager's verb, a drop,
a file given at launch. The application, in `notice`, finds that it must
refuse. How does it say so, who hears it, and what does a person see?*

Today `StoreApplication::notice` returns nothing, and `StoreUpdateScope` has
no way to write a diagnostic or raise a message. The archiver keeps the last
such refusal in `ArchiverApplication::refused_open`, a field that nothing
reads (`0026`): a file manager's "Extract Here" that is refused leaves no
trace anywhere. `0011` item 3 says "The library shows a person nothing for a
refusal (Deferred 1)", which was tolerable while every refusal answered a
gesture that a person had just made in a window.

Fixed and not to be reargued: the `StoreApplication` trait is the seam and
has four methods (`0011`), though this motion may change a signature; `update`
is pure and within its budget (`0003`); an unattended origin never raises a
*prompt* (`0012` C8), which is not the same as never being told anything;
errors are never swallowed into a fallback without a record (CLAUDE.md);
messages a person sees are declared (`MessageDeclaration`, `0015`).

## Proposition (a strawman, written to be attacked)
**A refusal is an outcome, and every outcome has a hearer.**

- `notice` returns `NoticeOutcome { Heard, Refused(OperationRefusal) }`. The
  store, not the app, decides who hears a `Refused`:
  - a parked reply, if there is one (as now);
  - otherwise the diagnostic log, always (`StoreDiagnostic::NoticeRefused`);
  - and, where the input's `RequestOrigin` is one a person stands behind (a
    file manager's verb, a drop, a launch argument) and the definition
    declares a message for it, that message, shown where the plan puts
    messages that belong to no window (a notification on GNOME and KDE, an
    alert on macOS, a toast on Windows).
- `ArchiverApplication::refused_open` is deleted. State that nothing reads
  states no intent.
- `StoreUpdateScope` gains nothing: an app that wants to tell a person
  something outside a refusal still raises a declared message through the
  existing effects.

## What a ruling must decide
1. The mechanism: `notice` returns an outcome; or
   `StoreUpdateScope::refuse(OperationRefusal)`; or an event that a person
   sees (`0011` Deferred 1); or another. With the signatures.
2. Who hears a refusal for each `RequestOrigin`, as a table, and what "a
   person sees" means when the app has no window (see also motion 16, if it
   has been ruled by then: read `docs/decisions/0027-*.md` if it exists).
3. Whether the words are the app's declared message, the refusal's own
   `message` string, or both; and what a plan says about where they go.
4. What is built now and what waits for M5.B.

## Things the advocates should weigh
- What Files, Dolphin, Finder and Explorer show when a context-menu verb
  handed to another app fails: usually that app's own dialog or
  notification, sometimes nothing. Cite what you can find.
- A message with no window is a new place for each plan; `0015` Deferred 1
  (a failed transfer has no declared words) is the same shape of gap.
- The cheapest answer (log it and move on) honours "never swallowed" in the
  letter. Does it in the spirit, for a person who pressed "Extract Here" and
  saw nothing happen?
