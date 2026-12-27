# Motion 54 — How is KDE told where a file comes from that is in no archive?

Due before: the first app other than the archiver ships on KDE

(Found by M4.K, which built `0052` and looked at it: `0052` amendment 7, "*For litigation*". Ruled as built by `0052` section 5. **Held.** Facts read on 2026-12-27.)

## Question
*A cabinet lends a photograph, and at the destination something has its name. KDE's dialog shows the two side by side: of the one that is there its size and date, of the one that comes nothing, and it may say "The files are different" without having looked at either. By which address do we tell KDE about a file that lies under a document and in no folder?*

It needs a little lasting shape: `KdeNameTakenSource` in the plan. If the ruling is a change of one word in the realiser, it is a mend with this as its reason.

## What the code does today
- **Read:** `KdeNameTakenPlan::source` is `InTheArchive` if every kind of document of the app is an archive, else `UnderTheDocument` (`crates/diogenes-idiom-kde/src/resolve/asking.rs:299`). The realiser makes the address `file:` and the document's path with the item's label after it (`crates/diogenes-realise-kde/src/prompt/job.rs:127-140`), and gives the size as `sizeSrc`.
- **Seen in a capture** (`docs/milestones/m4/kde-gallery-job-asks-name.png`, KF 6.33.0): under "Source" "/var/tmp/diogenes…/periwinkle 2.jpg", a picture of the type, **no size, no date**, and "The files are **different**." With `archive:` the same dialog had the size (`docs/milestones/m3/kde-gallery-job-asks-name.png`). `docs/milestones/m4/job-end.md` says so too.
- **The archiver never gets there.** Only the gallery does, and it does not ship.

**Why, read in [renamedialog.cpp, KIO 6.33.0](https://github.com/KDE/kio/blob/v6.33.0/src/widgets/renamedialog.cpp#L353):**

| | The source is `file:` | It has another scheme |
|---|---|---|
| what is known of it (353-374) | `KFileItem(src)`: whatever the disk says of that path. `sizeSrc` and the times **are not used** | a record made of the name, `sizeSrc` and the times that were given |
| the size on the left (445, `sizeLabelText`) | only if the disk has one. There is nothing below a file, so none | the one we gave |
| "smaller by", "bigger by" (468) | never, for want of a size | yes |
| a comparison (484) | made if both are local and the sizes are equal; of what is not there `size()` is 0. So with a destination that is empty, or not there, `compareFiles` runs, cannot open the source, warns in the log, and returns `Different` | never |

So the false sentence comes only with an empty destination (or, in the gallery, one that is not there). The missing size comes always.

## What has been ruled
- **`0041` item 1**: in an archive, the scheme by which KDE goes into it (`zip:`), else `archive`: "an English word and nobody's name".
- **`0052` section 5**: not for a document that is no archive. "It is **not** the document's address alone: KDE would look that file up and show its date and preview as those of the incoming one."
- **`0018`** and its amendments, `docs/research/kde.md`: the plan gives no times, for with one alone the dialog says "more recent". Motion 33 asks about times and stands on its own.
- **`0052` Deferred 4**: an app with both kinds has `UnderTheDocument` for all of it.
- The owner has said nothing of it.

## What KDE does
- **Ark** gives `ark:` and the path, if KIO has no worker for the type ([queries.cpp](https://invent.kde.org/utilities/ark/-/blob/master/kerfuffle/queries.cpp)): a word of its own, which no worker has. So a scheme without a worker is a first-party app's way.
- **What such a scheme costs:** KIO looks for a worker to make a preview, finds none, and prints "Unknown protocol 'ark'"; the picture is then the type's (`docs/research/kde.md`, seen on 2026-12-26). `verify` fails on lines that it does not know, so the line has to be on its list.
- The address is **shown**: `src.toDisplayString(QUrl::PreferLocalFile)` (435). A `file:` address loses its scheme there and reads as a path; another keeps it: "document:/home/…/north shore.csv/periwinkle 2.jpg".
- The guidelines say nothing of it. No KDE app was found that copies out of a document that is no archive.

The other three platforms are not touched: their dialogs are ours, and have the size.

## The options
**(a) As built.** *Gives* a path that reads as one, without a strange word. *Against:* the person decides whether to overwrite without the size of what comes, and may be told something that nobody found out.

**(b) A scheme that no worker has, one for all apps**, say `document:`. *Gives* the size back, "bigger by", and no comparison. *Against:* a word that nobody knows stands before the path; if a worker of that name ever comes, KDE asks it.

**(c) The app's own scheme**, from the definition: `DocumentContents::ItsOwn { scheme }`, "cabinet:". *Gives* a word that the person knows, as Ark's is its own. *Against:* one more thing for every app to declare, for one dialog on one platform; a scheme takes no space and no capital, so it is no noun.

**(d) KIO changed**: `sizeSrc` used for a local source that is not there, and no verdict if a file could not be opened. A few lines, offered upstream; until a floor has them, (a) or (b).
*Gives* what is right for everybody. *Against:* years until our oldest KIO has it.

## Proposition (a strawman, written to be attacked)
**Option (b).** `UnderTheDocument` is written with the scheme `document`, in the plan and not in the realiser, with the document's path and the item's label after it as today. The size is given, no time is. The line that KIO prints is on `verify`'s list with this as its reason. The fault in `RenameDialog` is reported to KDE, and the ruling is looked at again when it is mended.

## What a ruling must decide
1. (a) to (d), and if (b) the word.
2. Whether a strange word before the path is worth the size.
3. Whether the word is in the plan (`UnderTheDocument { scheme }`) or in its documentation.
4. An app with archives *and* other documents (`0052` Deferred 4): the same word for both?
5. Whether KDE is told of the fault, and by whom. That is a message to the outside and the owner's to allow.

## Things the advocates should weigh
- What decides whether somebody overwrites? Mostly the size and the date, and the date is given for neither kind.
- With (b) the destination's size is known too, so KDE says "The source is **bigger by** …", which is true.
- The gallery is the only witness. Is a better one near?

## Meanwhile
As built, in a program that does not ship.

## Not checked
Nothing was run for this motion. That a scheme like `document:` behaves as `archive:` and `ark:` did is read from the branch above.
Whether some worker is called `document` was looked for among the plugins of KIO 6.33.0 and kio-extras 26.12.0 on this machine, by their file names and strings: none was found. Other packages may bring one. KDE's `master` has the same lines on 2026-12-27.
