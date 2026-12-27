# Motion 66 — Whose name does a job say, and which check asks for it?

Due before: M3.AL (arguments by their names) and M4.L (a document is a place)

**Finding: mend, no litigation, for both parts.** The rulings' own texts decide them when they are read together. The words of the amendments are below. The proposition is there in case somebody disagrees.

(Found on 2026-12-27 by the agent that put 0065 and 0066 into the roadmap. Read on 2026-12-27; nothing was run.)

## Question
1. *`backup-2026-12-27.zip` is open. Somebody uses "Extract Here" on `latest.zip`, a link to it. Does the job say "Extracting “latest.zip”" or "Extracting “backup-2026-12-27.zip”"?*
2. *`0060` has conformance check C16 ask for `{name}` in a refusal's `line`. `0065` gives such questions to C21. Does that change `0060`?*

## What the code does today (read)
- **A job has one name, and it is a path:** `JobWork::archive`, "What it works on", kept as `StoreJobState::archive`, "What it works on, as it was called when the job began" (`crates/diogenes-store/src/application.rs:553`, `job_view.rs:31`). Both realisers fill a job's words from it. **The same path is what the worker opens** (`apps/archiver/core/src/job_preparation.rs:64`).
- The archiver fills it from the document if that is open, otherwise from the file (`archive_of`, `apps/archiver/core/src/application.rs:238`). A link is another file today, so its job has the link's name.
- **A refusal has the name that was asked for already.** Of several files, each is told with `asked_for`, whether or not it is open (`crates/diogenes-store/src/answering.rs:281`; `invocation.rs:335`).

## Part 1: what has been ruled
- **`0065` section 1:** `{worked_on}` is "the name of what an operation works on … Filled from the job or the refusal, never from a window". `{document}` is "what the open document is called where its window says it". And: "Two values that can differ have two names".
- **`0065` "Why not `{document}`"** gives as a reason that the two values part company: "By `0066` one call can have both an open document and another path by which it was named." That is a reason only if `{worked_on}` is *not* then the document's name.
- **`0066` section 2:** `named` is "The path by which this request named it … What is put beside it, or named after it, goes by this one." Section 5: "what is named after the archive is named after the link". Section 6: "What is shown (title, messages, recents) is the path as given." "Consequences": the archiver's function that makes a location of `about` "learns `named`"; that location is what becomes `JobWork::archive`.
- **`0030` section 4:** one cause has one name. The refusal and the failure of one gesture have the same heading (GNOME's: "Failed to {act} “{worked_on}”"), and the refusal has the link's name.
- **`0051`:** the platform's words name no operation of their own; which job it is, "the store knows". It says nothing of two paths. **`0059`:** the title is for the task bar, where a box without a window is found by it. **`0058`:** GNOME's alert is over the document's window, whatever its name.
- The owner has said nothing of it.

**So the link's name.** No text says it in one sentence, and none says otherwise. The nearest to an objection is `0058`: "Failed to Extract “latest.zip”" then stands over a window called "backup-2026-12-27.zip".

## What the platforms do
| | |
|---|---|
| **Files** 50.5 | "Extracting “%s”" with the display name of the file it was given ([nautilus-file-operations.c](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-file-operations.c#L7742), `get_basename`). That this is the link's own name is inferred; it was not run |
| **Ark** 26.12.0 | "Extracting Files", "Source archive", with the path it was given ([batchextract.cpp](https://github.com/KDE/ark/blob/v26.12.0/app/batchextract.cpp#L102)). Its window's title is `url().fileName()` ([part.cpp](https://github.com/KDE/ark/blob/v26.12.0/part/part.cpp#L941)) |
| **Kate** 26.12.0 | a link to a file that is open gives back that document, and its title stays; a file first opened by a link is opened by the path given ([katedocmanager.cpp](https://github.com/KDE/kate/blob/v26.12.0/apps/lib/katedocmanager.cpp#L146), `openUrl`). It has no jobs |
| **Finder**, an alias and a document's title; **Explorer** | not verified |

The two that extract speak of what they were given, and Kate's title is the document's: the same division as `{worked_on}` and `{document}`. Neither Files nor Ark has the archive open in a window at the time, so neither answers the question itself.

## The options for part 1
**(a) The name by which it was asked for.** One field, as now. *Against:* the alert over a window with another name.
**(b) The document's name.** The row, the alert and the window agree. *Against:* the texts above; the folder that appears is called "latest"; a refusal and a failure of one gesture have two names; whoever clicked `latest.zip` in Files, with the window elsewhere, reads a name they did not click.
**(c) Both**, "“latest.zip” (backup-2026-12-27.zip)", if they differ. *Against:* a second argument in every sentence about a job, for a rare case.

## Part 2: C16 and C21
- `0060` "Consequences": "Conformance checks C16 ask for the four new messages, and that `{name}` is in `line`."
- `0065` section 3 item 2: the lists of literals "go from C12, C16 and the platform's own checks … where they say only “this text needs that argument”. What says more stays". `0002` amendment 58 says the same of C16.
- So the second half of `0060`'s sentence is C21's, and the first, that the four messages are there and say what was not done, stays C16's. What is asked of a plan does not change, only the number under which it is said. `0060` was amended by `0065` once already (its amendment 1) and this was left out.

**It is a pointer.** Mend, no litigation.

## The words of the amendments
- **`0065`, to section 1, the row of `{worked_on}`:** "If a request named an open document by another path (0066, `named`), it is that path's name, and so is `{name}` in the `line` of a refusal. `{document}` is the document's own. The two may differ in one window."
- **`0066`, to section 5, one more bullet:** "the job is called by the link: `JobWork::archive` is the path that was named, and so is what the app's own refusals call it (0065's `{worked_on}`). It is also the path that the worker opens. If the link leads elsewhere by then, `JobArchiveFingerprint` stops the job where the document was listed to its end." With one case more in section 7: the job's name after "Extract Here" by a link to an open archive.
- **`0060`, to "Consequences", `0045`:** "That `{name}` is in `line` is asked by C21 since 0065, as what its slot needs. C16 goes on asking for the four messages and for what they say."
- In `docs/roadmap.md`, M4.L's "Not said there" goes.

## Proposition (a strawman, written to be attacked)
**A job, its failure and its refusal say the name by which the request named the archive, also if that archive is open under another. The document's own name is said by its window alone.** Nothing new is stored for it: the path that was named is the job's. That `{name}` stands in a refusal's `line` is C21's to ask, and `0060` gets a pointer.

## What a ruling must decide
Only if this is litigated: (a) to (c); whether the refusal follows the job; and whether the path that is *shown* and the path that the worker *opens* may be two.

## Things the advocates should weigh
- A document whose listing never ended has no seal, so a job on it has no fingerprint (`job_preparation.rs:74`). If it waits in a queue and `latest.zip` leads elsewhere by then, another archive is extracted, under the right name. The same holds today of any link to an archive that is not open.
- With other capitals the names differ in capitals only, and with `/.nofollow/` not at all: there the last part of the path is the same.

## Meanwhile
As built: a link is another file, and its job says the link's name. M3.AL fills `{worked_on}` from the job, which is right under every option. M4.L builds the amendments above once they are appended.

## Not checked
Nothing was run. What Finder and Explorer show. How the alert with one name looks over the window with another.
