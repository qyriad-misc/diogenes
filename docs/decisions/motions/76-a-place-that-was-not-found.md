# Motion 76 — Is a document's place asked for again, if it was not found when the document was opened?

(Raised by the builder of M4.L and the third reading at the end of M3, share E, on 2027-01-02: `0066` amendments 8 and 17. **Held**: see "When".)

## Question
*An archive is opened from a share that does not answer within a second. It gets a window all the same; its place is not known, so it is compared by its path alone, and its jobs are not held to its place (`JobArchiveHold::PlaceNotFound`; the log says so). The share comes back. Nothing asks again: the document stays without a place until it is closed. Should something ask?*

## What happens today
- `0066` section 3: a place is asked for once, off the UI thread, for a second at most; at most four paths may be stuck at once, and then nothing waits (a local file opened meanwhile is compared by its path alone as well).
- `0066` amendment 8 (by motion 70's mend): "Left as it is, and named so that nobody takes it for decided: item 7, "only after `MovedTo`". Asking for a place once more when a job needs it would be a change and not a mend."
- `0066` amendment 17 (M4.L): names what was left as it was. A document opened before its file exists stays unheld for good.
- Measured by M4.L with a file system over FUSE that stops answering: 1.00 s for the first open, 0.6 ms for the next; no real NFS or SMB share was tried (`docs/milestones/m4/one-document.md`).

## The options
**(a) Never, as now.** The log says that the document is not held. *Against:* the protection that `0068` gives an extraction (it stops if a link leads elsewhere by then) is silently absent for the rest of the window's life, for a cause that lasted a second.
**(b) When the document is read again** (its file changed, or somebody asks for it to be read again). *Costs* little: a reread touches the file anyway.
**(c) Whenever a job or another open needs the place,** within the same second that an open has. *Against:* `0066` amendment 8 called this a change and not a mend; every job on a dead share then waits a second before it starts.

## Proposition (a strawman)
**(b), and (c) for a job alone if the last asking was longer ago than a minute.**

## Things the advocates should weigh
- "Four stuck paths stop uniting local files too" is ruled (`0066` section 3 item 4) and logged. The reader of the third reading says to weigh it here and not as a motion of its own: if places are asked for again, the four are freed again too.
- What the person sees: for that second nothing is on screen (`0066` Deferred 4), and nothing says afterwards that the window is not held.
- `0066` Deferred 1 and 2 (what Shortcuts hands over on macOS; capitals on exFAT, FAT32 and a share) are open and touch the same function.

## When
Before M4.A, which is the store's remote path and the first package in which a share is an ordinary case; and not before a real share (NFS or SMB) has been made to stop answering under the app, since the FUSE imitation is what every number here rests on.

## Meanwhile
As built: never.

## Not checked
No real share. What KIO, GVfs, Finder and Explorer do when a share comes back under an open document was not looked at.
