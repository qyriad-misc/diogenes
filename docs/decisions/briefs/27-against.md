# Brief 27, against: the question is a window, and not a sheet on a window made to hold it

**Position.** Without a window of its document, a job's question on macOS should be an ordinary, non-modal titled `NSWindow` of
ours with standard controls, ordered to the front without becoming key, while the job's row and its Cancel stay in the common
progress window. That is what `0027` item 4.5 already ruled ("a window without a parent … not asking for the focus"), so nothing has
to be amended, whereas the proposition amends it and then breaks its second half, because a sheet takes the keyboard by definition.
`NSAlert` stays for sheets on a document's window; the same window also gives Escape a documented route and lets `0030`'s
refusal stop freezing the app.

Nothing here was run on a Mac. Apple's pages were read on 2026-12-26; inferences are marked.

## What the proposition gets right

- A sheet on the *common* window is wrong. One question would cover every job's Cancel.
- `NSAlert`'s own window shown by `orderFront` is not a design. Only a sheet and `runModal` are documented
  ([`NSAlert`](https://developer.apple.com/documentation/appkit/nsalert)). Qt, which wraps `NSAlert`, refuses to use it for a non-modal
  dialog: "We can only do application and window modal dialogs"
  ([qcocoamessagedialog.mm, 83](https://github.com/qt/qtbase/blob/dev/src/plugins/platforms/cocoa/qcocoamessagedialog.mm)).
- The app is not activated, and the Dock icon asks once. I keep both.
- A sheet leaves other windows usable, and a real `NSAlert` gets each release's look for nothing. That is its best point, and my main cost.

## Where it goes wrong

**1. It takes the keyboard.** `beginSheet` "displays the specified sheet, *makes it key*"
([Apple](https://developer.apple.com/documentation/appkit/nswindow/beginsheet(_:completionhandler:))), and
`beginSheetModal` "uses the NSWindow sheet methods"
([Apple](https://developer.apple.com/documentation/appkit/nsalert/beginsheetmodal(for:completionhandler:))). "There can be only one
key window onscreen at a time" ([windows](https://developer.apple.com/design/human-interface-guidelines/windows)).
Item 2 accepts this because "the app is not activated". That covers only the case in which another app is in front. If *ours* is in front,
the sheet takes the keys from whichever of our windows the person is typing in (my inference from those two sentences). The motion
asks for a form that "takes nobody's keyboard", and `0027` item 4.5 binds: "not asking for the focus".
By contrast `orderFrontRegardless` moves a window to the front "even if its application isn't active, *without
changing either the key window or the main window*" ([Apple](https://developer.apple.com/documentation/appkit/nswindow/orderfrontregardless())).

**2. It covers the one Cancel it was invented to protect.** The motion objects that a sheet on the common window would keep a person
"from stopping this one". The proposition frees the *other* jobs, and leaves this job's row dimmed under its own sheet. The parent of a
sheet is there to be used again afterwards. This one holds nothing but the row that the sheet disables. Item 3's way out, Escape and then the
row, depends on the unproved catching of Escape. For a password it does not leave the question at all: Escape there *answers* "Keep
Locked" (`0028` item 1). `0028` tolerates stopping only after an answer. `0027` item 4.2 is met better if one never has to.

**3. Two questions of one job queue.** A job can have a name, a password and a failure open at once, precisely "so that [they]
can be asked about at once" (`0008` amendment 55). A second sheet on one window is *queued* (`beginSheet`, above). So the password, which may unblock
most of the archive, is invisible behind a taken name. And item 1's "when it is answered or left, the row goes back"
does not say what happens to the window while a sheet is still queued on it.

**4. A sheet stands in the way of Quit and logout.** "Usually, application termination is prevented when a modal window or sheet is open,
*without consulting the application delegate*"
([Apple](https://developer.apple.com/documentation/appkit/nswindow/preventsapplicationterminationwhenmodal), default `true`). `0027` items 5
and 6 rest on `applicationShouldTerminate:` being asked. This is curable: set the property to `false` on the alert's window, and sheets on
documents need that under either design. But the proposition does not mention it, and a non-modal window does not have the problem.

**5. Its fallback breaks a guideline.** If Escape cannot be caught, item 4 adds "Later" to alerts that have three buttons already. Alerts have
"up to three buttons" ([alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)).

**6. The chosen API has a warning on it.** Qt's current source declines a sheet `NSAlert` on macOS 26 and later:
"Tahoe has issues with window-modal alert buttons not responding to mouse" (same file, line 92). I did not find the
bug report, and the fault may be Qt's own. Still, it names our API and our runner's OS, and the spike must click with a pointer and not
only through accessibility. My form does not depend on it here; sheets on documents still do.

## The alternative: a question window

1. **Form.** Each open question whose document has no window has one `NSWindow`: titled, not minimisable, with text fields, the
   accessory view that the plan already describes (`NSGridView` and checkbox, or `NSSecureTextField`), and `NSButton`s. It uses no modal loop, no
   sheet and no custom drawing. It is an `NSWindow` and not an `NSPanel`: `hidesOnDeactivate` is `false` by default for the first and `true` for the second
   ([Apple](https://developer.apple.com/documentation/appkit/nswindow/hidesondeactivate)).
2. **It does not pretend to be an alert.** Its title is the job, "Extracting “backup.zip”", which says whose question it is. It has no app icon and no copied
   metrics. So "subject to change" does not touch it: that warning is for those who rearrange `NSAlert`'s layout.
3. **Arrival.** `orderFrontRegardless`, never `makeKey`; then `requestUserAttention(informational)`, which does nothing if the app is active
   ([Apple](https://developer.apple.com/documentation/appkit/nsapplication/requestuserattention(_:))). A click makes it key, as with any window.
4. **Stopping.** The row stays where it was, in the common window, with Cancel enabled and "Waiting for an answer". No row moves.
5. **Several.** Each has its own window, cascaded. "You never want to display more than one alert at the same time" stands in the page on
   *modality*, about modal views stacked on each other. These block nothing. The number of windows is at most the proposition's plus one for each further
   kind that a job asks at once, and those are the ones it would hide.
6. **Escape.** "To handle the default binding of the Escape key, the responder would override the `cancelOperation:` method"
   ([Event Handling Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/EventOverview/HandlingKeyEvents/HandlingKeyEvents.html)).
   The window class is ours, so the override is ordinary. `NSAlert` "doesn't support subclassing". With `SetsAside` the window also has
   a close button, which does the same (`0028` item 1 counts it as Escape). For a password, "Keep Locked" has the key and there is no close button.
7. **If `NSAlert` cannot do Escape as a sheet** (`0028` Deferred 1), the same window can be passed to `beginSheet` on a document's window. So the
   failure of that spike costs neither a fourth button nor a dead key.
8. **`0030` follows**, as its table provides ("if `0027` amendment 22 finds a better form …, this takes it too"). Its refusal answers a gesture, so
   it is made key, but it runs no modal loop.

```rust
// diogenes-plan/src/macos.rs
/// A window of ours with standard controls, for what has no window to be a sheet on.
/// It blocks nothing: no modal loop, no parent.
pub struct MacosOwnWindowPlan {
    /// "{activity} “{archive}”". Whose question it is, since no parent says it.
    pub title: PlanLabel,
    pub width: u32,
    pub arrives: MacosOwnWindowArrival,
    pub because: Because,        // rule macos.job.question-is-a-window
}
pub enum MacosOwnWindowArrival {
    /// `orderFrontRegardless`, and the Dock icon asks once. Never key by itself.
    InFrontWithoutTheKeyboard,
    /// `makeKeyAndOrderFront`: it answers a gesture that was just made.
    WithTheKeyboard,
}

pub struct MacosJobQuestionsPlan {
    pub name_taken: MacosNameTakenPlan,        // each alert keeps `presented: Sheet`:
    pub password: MacosJobPasswordPlan,        // how it is put on a document's window
    pub entry_failed: MacosEntryFailedPlan,
    /// How all three are put without one. Required, so it is no longer a comment.
    pub without_window: MacosOwnWindowPlan,
}
// MacosRefusalsPlan gains the same field, `WithTheKeyboard`.
// `MacosPresentation` does not change; ApplicationModal remains for Quit, which really is about the app.
```

```rust
// diogenes-realise-macos/src/prompt/
/// The part both forms share: the grid and checkbox, or the password field. It becomes
/// `NSAlert::accessoryView` or a row of the question window.
struct MacosQuestionBody { view: Retained<NSView>, read: MacosQuestionReader }

enum MacosShownQuestion {
    Sheet { alert: Retained<NSAlert>, over: DocumentId },
    OwnWindow(Retained<DiogenesMacosQuestionWindow>),   // NSWindow subclass; overrides cancelOperation:
}

fn place(question: JobId, view: &StoreView<'_>) -> MacosQuestionPlace;  // the document's window, else its own
```

Both forms take texts, order, keys and answers from the same `MacosAlertPlan`. New checks in C12: `without_window.title` contains
`{archive}`, and for job questions `arrives` is `InFrontWithoutTheKeyboard`.

## Three failures

**A. macOS, our app in front.** Somebody closed `photos.zip`'s window during its extraction and is typing in another field of ours, say
`letters.zip`'s search field. `photos.zip` meets a locked entry. *Proposition:* a window comes forward and its sheet becomes key. The alert's
initial first responder is its `NSSecureTextField`, so the rest of the search text goes into a password field, and Return, "Unlock", submits it as a wrong
password. *Alternative:* the window appears, and the search field keeps the keys until the person clicks the question.

**B. macOS, Finder in front.** "Extract Here" on `backup.zip`, into a folder that has some of the same names. The person sees "Something named “report.pdf”
is already there", realises that it is the wrong folder, and wants to stop. *Proposition:* the job's Cancel is visible under the sheet, dimmed. "Replace",
"Keep Both" and "Skip" are all wrong, and the only way out is an Escape that no text mentions and nobody has proved. *Alternative:* Cancel in the Activity window works at once, and
the store withdraws the question (`0028` item 2).

**C. macOS, a refusal among jobs.** "Extract Here" on `a.zip`, `b.zip` and `c.zip`; `b.zip` is refused, and `a.zip` has a question open.
*Proposition, item 5:* the refusal stays app-modal, so the app "does not respond to any other events … unless they are associated with the window"
([Apple](https://developer.apple.com/documentation/appkit/nsapplication/runmodal(for:))). `a.zip`'s sheet cannot be answered, nor `c.zip` cancelled, until somebody
presses OK on a sentence that needs no decision. `0030` lists exactly this among its reasons to revisit. *Alternative:* three windows, each usable.

## What it costs

- **A layout of our own** of some rows, to be looked at on each major macOS. It will not inherit the look of a new release's alert.
- **Two presentations of each question.** The texts, body and answers are shared. The proposition has one, but also the moving of rows
  between windows and a second kind of progress window, which mine has not.
- **It can be overlooked**: it does not dim anything. The Dock's request, the row's "Waiting for an answer" and the Window menu
  ([`isExcludedFromWindowsMenu`](https://developer.apple.com/documentation/appkit/nswindow/isexcludedfromwindowsmenu) is `false` by default) are the ways back.
  A sheet in an app that is not in front is overlooked just as easily.
- **VoiceOver** does not learn by itself that a window which is not key has appeared. The realiser must announce it. That is work, and is in the spike.

## The spike, on `macos-latest` (macOS 26)

1. Finder in front: the question window is seen above Finder's in a screenshot, Finder is still the active app, and our window is not key.
2. Our app in front with a text field being typed in: the field keeps the keys. Do the same with a sheet on a second window, which tests my claim 1.
3. Escape and ⌘. each reach `cancelOperation:` once, with the focus on a button, the checkbox and none.
4. Cancel in the progress window works with two questions open; ⌘Q reaches `applicationShouldTerminate:`.
5. The accessibility tree has title, texts and buttons, and the announcement is posted.
6. For documents: an `NSAlert` sheet answers to real pointer clicks, and `0028` Deferred 1.

**If 1 fails** (the system keeps us behind Finder), the proposition fails with it, since it needs the same call; the Dock's request and the
row remain. **If 3 fails**, the close button still sets the question aside. No outcome needs a fourth button, or an app that stops.

## What I ask for

Rule the question window; keep `0027` item 4.5 unamended and close its amendment 22; let `0030`'s refusal without a window take the same form;
put `without_window` in the plan; and give the spike to M8.Mac-d as its first step.
