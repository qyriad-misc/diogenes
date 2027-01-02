# Motion 77 — What does a job that failed, or whose worker died, say of what it had finished?

(Raised by the builder of M3.AN on 2027-01-02, from three things it met while building `0070`. **Held**: see "When".)

## Question
*`0070` has a cancelled job say "2 items were finished before this stopped, and were not removed", with a button that opens the folder. Three neighbours of that case are not ruled, and each was seen in a run:*

1. **A job that failed** says the sentence and has no button, and names no folder. The button needs the destination, and the end of a failed job is a `JobFailure`, which has no place for what was left (`0070` amendment 2: "the realiser cannot know").
2. **A worker that died** while it took things back: both desktops say "stopped unexpectedly", and nothing, neither the alert nor the log, mentions the two finished files that are in the folder (`0070` Deferred 1, now seen).
3. **On KDE, after a second extraction of the same document** has begun and ended, the message of the first says "before this stopped", and nothing says which of the two "this" was.

## What has been ruled
- `0070` sections 1 to 4: the sentence, `JobInPlace { things, may_be_more }`, who shows it and for how long; section 4 names the button for "finished things alone" and says "without a destination there is none". Its Deferred 1 leaves the dead worker open.
- `0070` amendments 1 to 4 (M3.AN, 2027-01-01): a cancelled job's row has the button whenever something may be in place and there is a destination; a failed job's row has the sentence only.
- `0060`: the form of `JobFailure` is M8.Both-f's to build ("a failure keeps its words with their values").
- `0053`, and `0070` section 5: an end that nobody has read is written down; M8.Both-b builds the record.
- `0059`: on KDE a box about a job is titled with what came of it and the archive's name.

## The options, for each
1. **Failed:** (a) as built, the sentence without a button; (b) `in_place` and the destination travel beside the failure, and the row and the alert offer the folder as a cancelled job's do; (c) the sentence names the folder in words.
2. **Died:** (a) as built, nothing; (b) the host, which knows the job's destination and that the worker had begun to put things in place, says "Some items may have been finished and are in “{folder}”" (`may_be_more` without a count); (c) the worker writes what it has put in place where the host can read it after its death, and the count is told.
3. **"this" on KDE:** (a) as built; (b) the message names the archive and the time the job began, or says "the extraction that was stopped"; (c) a message of an ended job goes when another job of the same document ends.

## Proposition (a strawman)
1 (b), 2 (b), 3 (b) with the archive's name and "the extraction that was stopped".

## When
With M8.Both-f, which gives a failure its form and is the place where `in_place` could travel beside it, and before M8.Both-b, which writes ends down. Not before somebody has made a whole job fail after it had finished something with a real archive: M3.AN found no way to with a ZIP (a full disk, a damaged entry, a folder that has gone and a changed archive are each handled per entry), and its pictures of a failed job come from a worker patched for the purpose.

## Meanwhile
As built.

## Not checked
No real failure of a whole job after a finished entry. What Ark, File Roller, Finder and Explorer say of what a failed or interrupted extraction left was not looked at for this motion (`0070` looked at a cancelled one).
