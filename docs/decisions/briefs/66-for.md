# Brief for motion 66: a job is called what the request called it

**Position.** A job, its failure and its refusal say the name by which the request named the archive; if the request named no path, because it was made in the archive's own window or serves that document, that name is the document's.
The path that is shown is also the path that the worker opens, and `JobWork::archive` holds both facts in one field, so nothing new is stored and no realiser chooses between names.
That `{name}` stands in a refusal's `line` is asked by C21, C16 keeps everything it asks beyond that, and `0060` gets a pointer.

## What I changed in the proposition

| Strawman | Here | Why |
|---|---|---|
| "The name by which the request named the archive" | plus: *a request that names no path has the document's name* | Most jobs start in a window, and there nothing was named. The strawman left them out |
| Silent about listings | A job that serves the document itself is called by the document's path | A listing reads what the window shows. The store does this already when it lists again: `archive: document.location.clone()` (`crates/diogenes-store/src/job_flow/relisting.rs:35`) |
| "The document's own name is said by its window **alone**" | struck | It is false. A job begun in the window says that name too, and `0061` has "Elsewhere in “{document}”" |
| Silent about the path that is opened | The shown path and the opened path are one | Below: with two, a failure can say something false |

I also narrow one argument of the motion. "The folder that appears is called “latest”" is not so today: "Extract Here" puts the files beside the archive, and a folder named after it comes with M5.B. `0066` section 5 rules what it will be called; the argument is about that ruling, not about what is on the screen now.

## The design

No new type. `0066` gives the app `named`; one function turns it into a location, and that location is the job's.

```rust
// apps/archiver/core/src/application.rs (sketch, not compiled)
fn archive_of(about: OperationThing<'_>, view: StoreView<'_>)
    -> Option<(Option<DocumentId>, DocumentLocation, Option<DocumentReach>)>
{
    match about {
        // Named by another path: the job is called by it, opens it, and stands beside it (0066, motion 66).
        // The document's reach is about the document's own folder, so it is not handed on.
        OperationThing::Document { document, named: Some(path) } =>
            Some((Some(document), DocumentLocation::File(path.to_owned()), None)),
        OperationThing::Document { document, named: None } =>
            Some((Some(document), view.location(document)?.clone(), view.reach(document))),
        OperationThing::File(file) => Some((None, DocumentLocation::File(file.to_owned()), None)),
        OperationThing::Application => None,
    }
}

// crates/diogenes-store/src/application.rs
pub struct JobWork {
    /// The open document it belongs to: whose listing it is held to, and over whose window it speaks.
    pub document: Option<DocumentId>,
    /// What it works on, by the path that the request named; the document's own if it named none.
    /// It is what the worker opens and what a person is told. In a plan's words: `{worked_on}`.
    pub archive: DocumentLocation,
    /* … */
}
```

The two fields answer two questions. `document` says *which archive this is*: it carries the seal, the way it was opened, and the window for the alert. `archive` says *how the person called it*. `0065` states the principle: "Two values that can differ have two names".

## Worked example 1: "Extract Here" on a link, and it fails

`backup-2026-12-27.zip` is open. In `~/Downloads`, somebody uses "Extract Here" on `latest.zip`, a symbolic link to it. The folder cannot be written to. (The words are those of the four plans, with `0059` applied for KDE. macOS and Windows have no working realiser yet, so theirs is what the plan says and not what was seen.)

| | While it runs | When it fails |
|---|---|---|
| **GNOME** | the row: "Extracting “latest.zip”" | an alert over the backup's window, "Failed to Extract “latest.zip”", and, since that window is not the one in front, a notification as well (`0058` section 3) |
| **KDE** | Plasma's job gets the archive's **whole path** (`job/mod.rs`, `introduce`, passes `.location`): `~/Downloads/latest.zip`, beside the destination `~/Downloads` | a box titled "Could Not Extract latest.zip" |
| **macOS** | "Extracting “latest.zip”" | "Extracting “latest.zip” Has Failed" |
| **Windows** | "Extracting “latest.zip”" | "Extracting “latest.zip” has failed" |

The person is in the file manager. What reaches them there is GNOME's notification or Plasma's job, and in those **the name is all there is**: no window beside it explains "backup-2026-12-27.zip". On KDE the box opens over the backup's window, because the job has that document (`job/ending.rs`, `put`), so there both names can be seen together, as in cost 1. If the backup's window is closed before the job fails, the box stands alone, and `0059` says of such a box that it "is found by its title". It can only be found by a name that the person has seen, and `latest.zip` is what they clicked.

Now let the same gesture be *refused* instead. The store already tells it with `asked_for`, open or not (`answering.rs:281`), and a script gets that same `asked_for` in its answer. On GNOME, macOS and Windows C16 fails a plan whose refusal and failure have different headings: "one cause would have two names". Under option (b) the heading's template would be the same and its content different: "Failed to Extract “latest.zip”" if it is refused, "Failed to Extract “backup-2026-12-27.zip”" if it fails a moment later. That is the fault C16 exists to prevent, moved to where C16 cannot see it.

## Worked example 2: both names in one selection

Somebody selects `latest.zip` *and* `backup-2026-12-27.zip` and extracts both. `0044` section 3 item 5: "One file named twice is two items and two jobs."

| | (a) as named | (b) the document's name |
|---|---|---|
| Rows, on all four platforms (KDE's has the activity and the name as two values) | "Extracting “latest.zip”", "Extracting “backup-2026-12-27.zip”" | the same sentence twice |
| Cancelling one of them | one can tell which | one cannot |
| From M5.B on, where a folder is made | `latest/` and `backup-2026-12-27/`, each from the row of that name | the same two folders (`0066` section 5 names them), from two rows that both say "backup-2026-12-27.zip" |

It also has to hold the other way round. Let the window have been opened by the *link*, so that it is called `latest.zip`, and let somebody extract `backup-2026-12-27.zip`. Under (b) the job says "latest.zip" to a person who chose the dated file, perhaps because they wanted no doubt about which one it is.

## Why the shown path and the opened path are one

The tempting refinement is to *show* the link and *open* the document's path, so that a link that is changed while the job waits does no harm. I looked for a reason to want it, and there is a small one (cost 2). It loses for three reasons.

1. **A failure would speak of a file that was not touched.** `JobError::ArchiveChangedSinceListed` carries the path that was opened, and `JobFailure::to` is made from it (`crates/diogenes-job-proto/src/failure.rs:105`). With two paths the heading says one file and the typed error, which a script reads, says another.
2. **The document's path is no firmer.** `DocumentLocation::File` "stays the path as given" (`0066` section 2). If the window was opened by the link, it is the *document's* path that may lead elsewhere, and the named one that is fixed. `DocumentPlace` would be firm, but it is "Never opened".
3. **The guard exists already.** The job takes the seal from `document`, whatever path it opens (`job_preparation.rs:80`). The engine compares size and modification time before it reads an entry, and later, for a zip, where the directory is (`pipeline/extract/mod.rs`, `is_as_listed`). A link that leads elsewhere by then stops the job.

## What the platforms do

- **Files 50.5** says "Extracting “%s”" with `get_basename` of the file it was given, and "There was an error while extracting “%s”." in its alert ([nautilus-file-operations.c, L7744 and L7879](https://github.com/GNOME/nautilus/blob/50.5/src/nautilus-file-operations.c#L7742)). `get_basename` asks for `standard::display-name` with flags 0, so it *does* follow links, and the motion could only infer which name comes back. **I ran that query** (`gio info -a standard::display-name,id::file`, GLib 2.80.0, ext4): for the link the display name is `latest.zip`, for its target `backup-2026-12-27.zip`, with one and the same `id::file`. So Files speaks of the link by the link's name. Files itself was not run.
- **Ark 26.12.0** stores `url.toLocalFile()` of what it was given, and shows that as "Source archive" ([batchextract.cpp, L53 and L104](https://github.com/KDE/ark/blob/v26.12.0/app/batchextract.cpp#L102)).
- **Kate 26.12.0** returns the document that is open and does not rename it ([katedocmanager.cpp, `openUrl`](https://github.com/KDE/kate/blob/v26.12.0/apps/lib/katedocmanager.cpp#L146)).

Neither Files nor Ark has the archive open in a window at the time, so they are no precedent for the conflict itself. They show what a user of each desktop is used to: a job that began in the file manager has the file manager's name for it. **Finder and Explorer: not verified.** The case for those two rests on the principle and on our rulings.

## What it costs

1. **An alert may stand over a window with another name.** "Failed to Extract “latest.zip”" over "backup-2026-12-27.zip" is a moment's puzzle, and the same goes for a password asked for there. It needs a link, an open document, and a failure or question. In that case the person made the gesture on `latest.zip` themselves, seconds or minutes ago. The other options put the puzzle in the notification, which has no window to solve it.
2. **A job without a seal can extract another archive.** If the document was not listed to its end there is no fingerprint, and a link changed while the job waits is followed. Then the archive that `latest.zip` leads to is extracted, and the job says "latest.zip". That is what happens today to every link that is not open. The name stays true of what was opened.
3. **When the fingerprint stops a job, the remedy fits badly.** It says "Close the archive, open it again, and try once more", and the open window is not at fault. The heading at least names the right file: `latest.zip` *has* changed. Better words are a separate, small matter of `failure.rs`.
4. **Two failures by two names are two lines** in GNOME's collected alert, where (b) would count them once (`0058` section 3 item 4). They were two jobs.

## Objections

**"The person looks at the window, so the window's name should win."** If they do, they start the job there, and it has the window's name. The conflict arises only for somebody who used another name somewhere else.

**"Then say both: “latest.zip” (backup-2026-12-27.zip)."** It is the honest runner-up. But the title that `0059` wants for the task bar "may be cut", and this lengthens it. Each sentence about a job on four platforms would need a second argument, a second slot for C21 and a form for when the two are equal. And it answers a question that is asked only in cost 1. If somebody is seen to be puzzled there, one line in *that alert's* body is the place for it, and it can be added without changing what a job is called.

**"`0066` says that the document is one, so it should have one name."** `0066` separates the two on purpose. The document says what is meant, and `named` is the path by which "what is put beside it, or named after it, goes". Section 6 has messages say "the path as given". And `0065` gives as a reason against `{document}` that "one call can have both an open document and another path by which it was named". If the job took the document's name, that reason would be empty.

**"An app can forget `named` and fill in the document's path."** Yes; `JobWork` is the app's to state. That is why the test belongs to the package: *extract by a link while the target is open; the job's `archive` is the link, its `document` the open one.*

## Part 2: C16 and C21

`0060` has two demands in one sentence. "The four new messages" are there and say what was not done: that stays C16's, as do its other questions (it does not ask, "Cancel" is not its button, one cause has one heading). "`{name}` is in `line`" is "this text needs that argument", which `0065` section 3 item 2 moves to C21 by name, C16 included. No plan is judged differently; only the number in the message changes. A pointer, as the motion has it.

## The amendments, as I would have them

- **`0065` section 1, `{worked_on}`:** "It is the path that the request named, and the document's own if it named none (0066, `named`). So is `{name}` in the `line` of a refusal that is about a file. `{document}` is the document's own. The two may differ in one window."
- **`0066` section 5:** "The job is called by the link: `JobWork::archive` is the path that was named, and it is also what the worker opens. A job that serves the document itself, such as its listing, has the document's path. If the link leads elsewhere by then, `JobArchiveFingerprint` stops the job, if the document was listed to its end." Section 7 gains the test above, and the same with the two names exchanged.
- **`0060` "Consequences", `0045`:** the motion's words.
- **`docs/roadmap.md`, M4.L:** "Not said there" goes.

## What would change my mind

Somebody at an alert as in cost 1 who takes it to be about another archive than the one behind it. Or a finding that Finder or Explorer calls a running operation by a link's target: then that platform's words, and not the job, are the place to look again.
