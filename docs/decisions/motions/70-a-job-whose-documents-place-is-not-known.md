# Motion 70 — What does a job do if nobody knows the place of its document when it starts?

Due before: M4.L (a document is a place)

**Finding: mend, no litigation.** `0066` and `0068` have a rule for each half, and one type that cannot say which half it is. The words of the amendments are below. The proposition is there in case somebody disagrees.

(Found while `0068` was put into the roadmap. Written on 2026-12-31 from the texts and the code; nothing was run. M4.L is not built, so there is no fault in the app yet that is not there today.)

## Question
*Somebody opens an archive on a slow share by the link `latest.zip`, and presses "Extract Here" at once. Where the link leads is still being asked for, or was asked and never answered. `0068` says that the job is held to the document's place. There is none. Does the job wait, stop, or go on, and who hears of it?*

It fixes a field on the wire between app and worker, and what "held" may be taken to promise.

## What has been ruled
- **`0068` section 2, the rule:** "A job that belongs to an open document reads only what is at that document's place. If the path it was given leads elsewhere when the job opens it, the job stops before it reads an entry, and says that." "This holds for *every* extraction with a document".
- **The same section, the types:** `StoreView::place`: "`None`: still being asked for, or not found (0066)." `held_to: Option<JobWireOsString>`: "`None`: it belongs to no open document, or that one's place is not known."
- **The same section, of the engine:** "If the system does not resolve the path, though it opened it, the job goes on, with the diagnostic `GuaranteeDegraded`: "whether the archive is still the one that is open could not be found out". The fingerprint is then the guard, where there is one."
- **`0066` section 3:** a first open is served at once and its place asked for afterwards (item 1). Requests that name *files* are held "until the places of open documents that are *still being asked for* are in" (item 4). "Each of those has its own limit already": `place_patience`, one second. A place is not asked for again but after a move (item 7). `NoAnswerInTime` and `Refused` write a diagnostic, that the file "may be shown in a second window" (item 8).
- **`0068` "Why":** "The owner's rule is that errors are not swallowed, and here the app has established which file is meant and could know that it is reading another."
- `CLAUDE.md`: "Never swallow an error into a fallback without recording that it happened."
- The owner has said nothing of this case.

**So `None` is three things:**

| | How long | What is said of it by the texts |
|---|---|---|
| there is no document: a file that is not open, or `diogenes-job` | for good | nothing to hold; right |
| **still being asked for** | a second at most | nothing |
| **asked and not found** | for the life of the window | that a *second window* may appear. **Not that its jobs are not held** |

In the last two the job runs as before `0068`. If it was listed to its end the fingerprint is the guard; if not, another archive can be extracted and reported as a success. The engine cannot say so: it does not know that there was a document.

## What the code does today (read)
- `JobKind::Extract` has no `held_to`; `DocumentPlace` and `PlacesFound` are not there (M4.L). `start` in `apps/archiver/core/src/job_preparation.rs:48` makes the specification, and is where `place` will be copied.
- `JobDiagnostic::GuaranteeDegraded { because }` (`crates/diogenes-job-proto/src/diagnostic.rs:22`) is there, and is what the engine says when a promise does not hold, for instance for files that cannot be staged (`pipeline/extract/mod.rs:375`).

## What the platforms do
Nothing that bears on it. No first-party app that was looked at for `0066` and `0068` holds a job to a document.

## The options
**(a) Wait while it is being asked for; go on and say so if it was not found.** The request to extract is held for the place of its own document, as `0066` item 4 holds those that name files. After that second there is a place or a reason. With a reason the job runs, and the engine says `GuaranteeDegraded`.
*Cost:* one more case of a waiting request in the store; an enum in place of an `Option` on the wire. *Gives:* the rule holds wherever it can, and where it cannot, the log says so.
*Against:* a press of the button does nothing for up to a second, on a slow disk just after an open. And the log is not a person: nobody is *told*.

**(b) Do not wait; go on and say so in both cases.**
*Cost:* the enum alone. *Against:* the window in which the job is not held is there for every quick hand, though the answer was on its way. The rule says "every".

**(c) Refuse where the place was not found.**
*Gives:* the rule without an exception. *Against:* an archive on a share that answers slowly could be looked at and never extracted, since the place is not asked for again. `0068` lets the job go on in the like case of its own engine.

**(d) Ask the person.** *Against:* a question that hardly anybody could answer, about a danger that is probably not there.

**The texts choose (a).** The first half is `0066` item 4 and the word "every". The second is `0068`'s own sentence about a path that the system does not resolve: the same ignorance, found out one step earlier.

## The words of the amendments
- **`0066`, to section 3, item 3:** "An action about an open document that starts a job which is held to its place (0068) waits for *that* document's place, if it is still being asked for, when it is about to be performed. It has the limit of item 4 and waits for no other. The question that "Extract To…" asks first does not wait."
- **`0066`, to item 8:** "It says as well that the jobs of that document cannot be held to its place."
- **`0068`, to section 2, in place of `held_to: Option<JobWireOsString>`:**

  ```rust
  /// What `archive` has to lead to when the job opens it (0068).
  pub enum JobArchiveHold {
      /// It belongs to no open document.
      NoDocument,
      /// Where the document is, as the system resolves it. Compared, never opened.
      To(JobWireOsString),
      /// It belongs to a document whose place could not be found out, and why. The job goes on and says so.
      PlaceNotFound { because: String },
  }
  ```

  "With `PlaceNotFound` the engine goes on after it has opened the archive, with the diagnostic `GuaranteeDegraded` that it has for a path that the system does not resolve, and the reason after it. `StoreView::place` gives which of the three it is, *still being asked for* among them, and not an `Option`. A specification is never made while it is still being asked for."
- **`0068`, to section 5:** "In the store, with `PlacesFound` given by hand: an extraction from the window while the place is asked for starts when it is in, and is held; with no answer it starts and has `PlaceNotFound`; a second request, for another document whose place is known, does not wait. The engine: `PlaceNotFound` leaves one diagnostic, `NoDocument` none."
- **`docs/roadmap.md`, M4.L:** "Not said there" goes, and `(held_to: None)` of `diogenes-job` becomes `NoDocument`.

## Proposition (a strawman, written to be attacked)
**A job of an open document waits for that document's place, for no longer than the second that finding it may take, and is held to it. If it could not be found the job goes on, and says in the log that it is not held.** The type on the wire tells "no document" from "a document whose place is not known", so that the second can never pass for the first.

## What a ruling must decide
Only if this is litigated: (a) to (d); whether a person is told, and not the log alone, that a job was not held; and whether a place that was not found is asked for once more when a job needs it.

## Things the advocates should weigh
- **Asking once more** is the best addition that this finding leaves out. A share that was asleep at the open is awake when somebody extracts. `0066` item 7 says "only after `MovedTo`", for a reason that is about saves. It would be one more search of a second at most, and it is a change and no mend.
- A person's own case: the job that is not held is on a slow disk, by a link that has just moved, and of an archive that is not listed to its end. All three together are rare. The mend costs little for that reason, and litigation would cost more than it is worth.
- The wait is not felt on a disk that answers. Where it is, the list is not there yet either.

## Meanwhile
M4.L can be built with these amendments. Without them it is to have the enum at least: a wire type is dearer to change later.

## Not checked
How often a place is not found within a second on a real share; `0066` asks that itself ("Revisit if"). Whether Files' and Explorer's own mounts answer sooner than they list.
