# Decision 0039: On macOS a job's question without a window is a window of ours, which blocks nothing

## Status

Decided 2026-12-26; litigated (motion `27-a-question-without-a-window-on-macos.md`, briefs `27-for.md` and `27-against.md`).

The opposing brief's form, with the proposing brief's findings about Quit and Escape, and four rules that neither had (items 2.2, 3.2, 3.4, 3.5).
It closes `0027` amendment 22 and leaves `0027` item 4.5 as it is. It takes up the offer in `0030` item 4 (the macOS row, "By itself") and amends the fallback in `0028` item 4 for macOS.

| Point | Outcome | From |
|---|---|---|
| Form | a titled, non-modal `NSWindow` with standard controls | against |
| The job's row | stays in the common progress window, with Cancel | against |
| Keyboard | never taken by a job's question | against |
| Quit with a question's sheet open | `preventsApplicationTerminationWhenModal = false` | for |
| Escape in a document's sheet | a local event monitor | for |
| Refusals without a window (`0030`) | the same window, but key | against |

**Nothing here was run on a Mac.** Item 7 is the first step of M8.Mac-d.

## Decision

### 1. The form

> **A question whose job has no window for its document gets an `NSWindow` of its own: titled, non-modal, without a parent. It runs no modal loop and is no sheet. It
> contains AppKit's own controls and nothing drawn by us.** On a document's window the question stays an `NSAlert` sheet.

1. The class is `DiogenesMacosQuestionWindow`, a subclass of `NSWindow` and not of `NSPanel`, which would hide when the app is not active and would close itself on Escape.
2. Content, by Auto Layout, top to bottom: the message text as a wrapping label in the `headline` text style; the informative text, if any, in `body`; the accessory view that the plan describes; the buttons
   in a row at the trailing end, the first of `MacosAlertPlan::buttons` outermost, with `keyEquivalent` and `hasDestructiveAction` as the plan has them. It does not copy the app icon, the metrics or the material of an `NSAlert`.
3. `styleMask`: `titled`, and `closable` exactly if closing means something (item 4). Neither resizable nor miniaturizable. `isReleasedWhenClosed = false`, `isRestorable = false`, `tabbingMode = disallowed`. It stays in the Window menu, which is a way back to it.
4. Its title is the job's name, `MacosJobPresentationPlan::one` ("Extracting “backup.zip”"): the alerts' own texts do not name the archive. The accessibility subrole is `NSAccessibilityDialogSubrole`.

### 2. Where, and how the job is stopped

1. The job's row stays in the common `ProgressWindow` and says "Waiting for an answer". Its Cancel stays enabled, and so does every other job's. Cancel withdraws the question, as built (`0028` item 2). No row moves, and there is no second kind of progress window.
2. **The question must not cover the Cancel.** The progress window is ordered to the front first and the question after it. The question stands directly under the progress window, leading edges aligned, or beside it where there is no room below.
   A further question is offset by `cascadeTopLeft(from:)`.

### 3. How it arrives

1. `orderFrontRegardless`. Never `makeKey`, and never an activation of the app. A click makes it key, as with any window.
2. **When it becomes key, no button has the focus**: the first responder is the window itself, and Tab goes to the first control. So a Space or Return typed for something else chooses nothing. The password's window is the exception: its field has the focus.
3. **Attention.** One `requestUserAttention(informationalRequest)` when a question arrives and no other own-window question is waiting. It has no effect if the app is active. It is cancelled when no question waits.
4. **The next question of a series keeps the place.** If a person answered in an own window, and the same job puts another question within `succession_ms`, that one appears at the same origin. It is made key if and only if the answered one was key, the app is still active and the
   person has not clicked in another window since. Otherwise ten taken names would need twenty clicks, and a wrong password a click before the next attempt. This takes nobody's keyboard: it was already here.
5. **VoiceOver** is not told of a window that is not key. The realiser posts `NSAccessibilityAnnouncementRequestedNotification` with the title and the message text.

**Several.** Each open question has a window of its own: a job may have one of each kind (`0008` amendment 55), and the password may be what unblocks the rest. Nothing queues.

**If the document has a window again** while its question stands in an own window, the question stays where it is until it is answered or left. What is put afterwards, also by "Answer…", is a sheet there.
After "Answer…" without such a window, the own window is made key, since a person has just asked for it.

### 4. Escape

| | In the own window | In a document's sheet |
|---|---|---|
| `SetsAside` (name taken, entry failed) | `cancelOperation:`, overridden in our class, dispatches `JobQuestionSetAside`; `super` is not called. The close button does the same | a local monitor, below |
| `PressesItsButton` (password) | the button's key equivalent; no close button. `cancelOperation:` presses that button too, for when the field has the key first | the button's key equivalent |

- **In the sheet** (`0028` Deferred 1): while such a sheet is up, `NSEvent.addLocalMonitorForEvents(matching: .keyDown)` takes Escape and ⌘. if the event's window is the alert's, returns `nil`, calls `endSheet(_:returnCode:)` with a code that no button has, and
  dispatches `JobQuestionSetAside`. The monitor is removed in the completion handler.
- **If item 7 shows that this does not work,** the body of item 1 is put on the document's window with `beginSheet`, for these two questions, in place of the `NSAlert`. This replaces "Escape does nothing" in `0028` item 4 as the final fallback.
- **There is no "Later" button** in either form, and Escape never presses "Skip".

### 5. Quit and logout

The realiser sets `preventsApplicationTerminationWhenModal = false` on the window of **every `NSAlert` sheet of a job's question or a refusal**. The default, `true`, ends a Quit "without consulting the application delegate", so `0027` items 5 and 6 would not be reached.
The own window is not modal and needs nothing.

### 6. The plan and the realiser

```rust
// diogenes-plan/src/macos.rs
/// A window of ours with standard controls, for what has no window to be a sheet on. It blocks nothing:
/// no modal loop, no parent.
pub struct MacosOwnWindowPlan {
    /// Of its content, in points.
    pub width: u32,
    pub arrives: MacosOwnWindowArrival,
    /// Within this time after an answer, the next question of the same job takes the place of the
    /// answered one, and is key if that was.
    pub succession_ms: u32,
    pub because: Because,
}
pub enum MacosOwnWindowArrival {
    /// `orderFrontRegardless`, and the Dock icon asks once. Not key by itself.
    InFrontWithoutTheKeyboard,
    /// `makeKeyAndOrderFront`, and the app is asked to activate: it answers a gesture just made.
    WithTheKeyboard,
}

pub struct MacosJobQuestionsPlan {
    pub name_taken: MacosNameTakenPlan,
    pub password: MacosJobPasswordPlan,
    pub entry_failed: MacosEntryFailedPlan,
    /// How each of them is put when no window has the job's document. Then the alert's `presented` does
    /// not apply; its texts, buttons, keys and accessory do.
    pub without_window: MacosOwnWindowPlan,
}
pub struct MacosRefusalsPlan { /* as now, and: */ pub without_window: MacosOwnWindowPlan }
```

| | Rule | `arrives` | `width` | `succession_ms` |
|---|---|---|---|---|
| Job questions | `macos.job.question-is-a-window` | `InFrontWithoutTheKeyboard` | 400, as the progress window | 1000 |
| Refusals | `macos.refusal.is-a-window` | `WithTheKeyboard` | 400 | 0 |

`MacosPresentation` does not change. `ApplicationModal` stays for what is about the whole app, such as Quit. The comments on `MacosJobQuestionsPlan` and `MacosRefusalsPlan` that describe the parentless form now point to the field.

**C12** gains: `job_questions.without_window.arrives` is `InFrontWithoutTheKeyboard`, and the text of `job_presentation.one` contains `{archive}`. **C16** gains: the refusals' is `WithTheKeyboard`. Both: `width > 0`.

```rust
// diogenes-realise-macos/src/prompt/
/// The accessory and how it is read: the grid and checkbox, or the password field. One builder for both forms.
struct MacosQuestionBody { view: Retained<NSView>, read: MacosQuestionReader }

enum MacosShownQuestion {
    Sheet { alert: Retained<NSAlert>, over: DocumentId, escape: Option<MacosEscapeMonitor> },
    OwnWindow(Retained<DiogenesMacosQuestionWindow>),
}
```

Which of the two is decided by `StoreView::prompt_document` and nothing else. Every type implements `Debug`, by hand where a `Retained` object needs it.

**Refusals (`0030`).** The alert without a window takes this form too: heading, text and the one button, which Return and Escape both press; closable, which does the same. The window's title is the app's name, since the heading already names the job.
It is not modal, so "one at a time, others wait" no longer applies: each report has its window. It stays out of `ChangeSink::apply`'s way without a run-loop detour, since showing it does not block.

### 7. The spike: first step of M8.Mac-d, on `macos-latest` (macOS 26; it says nothing about 27)

Each with a screenshot and a log of the active app and the key window.

| | Shows | If it fails |
|---|---|---|
| 1 | TextEdit in front and typed into: our window is visible above it, all text is in TextEdit, and our app is not active | the window stays where the system puts it; the Dock's request and the row are the notice. Record it; the form stands |
| 2 | our app in front, a text field typed into while the question arrives: all text in the field | reopen the motion |
| 3 | Escape and ⌘. in the own window: heard once, with the focus on nothing, a button, the checkbox and the password field | the monitor of item 4 for this window too. The close button works regardless |
| 4 | with two questions open, Cancel in the progress window works, and ⌘Q reaches `applicationShouldTerminate:` | reopen the motion |
| 5 | item 3.4: three taken names answered in a row, by pointer and by keyboard | raise `succession_ms`, or keep the answered window up, disabled, for that time |
| 6 | the accessibility tree has title, subrole, texts and buttons; the announcement is posted | record it |
| 7 | an `NSAlert` sheet on a document: its buttons answer **real pointer clicks**; Escape through the monitor runs the completion handler once and presses nothing; ⌘Q reaches the delegate | item 4's fallback; for ⌘Q, end the sheets before replying |
| 8 | in passing: what Finder shows for a taken name while another copy runs, and what Escape does there | recorded in `macos.md` §9.3 |

## Why

**A sheet takes the keyboard by definition, and the ruling says that it may not.** `beginSheet` "makes it key". If our app is not in front that does no harm. If it is, the search text that a person types in one window lands in another job's password field. The proposing brief saw this and gives
the key status back in the same turn. Its own words on whether AppKit then leaves it there after the animation are "**not documented**", and its fallback is not to show the question at once, which `0027` item 4.5 also forbids. The window needs neither: `orderFrontRegardless` is documented to change
neither the key nor the main window.

**A sheet covers the one Cancel that matters most.** Giving the job a progress window of its own frees the *others*. The job that asks still has its Cancel dimmed under the question. "Wrong folder, stop" is an ordinary reaction to "Something named “report.pdf” is already there", and there it would take an
Escape that no text mentions. `0027` item 4.2 wants every surface to lead to Cancel. Here it does, always.

**The proposition's form exists to satisfy an API.** Rows that move between windows, a second kind of progress window and a queue between jobs all follow from `NSAlert` needing a parent. Non-modal is what we mean, and AppKit has a non-modal window.

**Is it an imitation of an alert?** It would be if it copied one. Copying is what goes stale with each release, so item 1.2 forbids it. `VISION.md` excludes custom-drawn lookalikes and generic toolkits, not a window with the platform's own controls, which is what the progress window already is.

**Why several windows, when Apple wants one alert at a time.** The reason Apple gives is that a modal view hides another and makes people lose their context. These windows are not modal, each says which job it is, and none covers another's controls. The alternative hides a question that could be answered. This is a
departure in spirit all the same, and is among the triggers below.

**Why refusals follow.** `0030` said they would, and its own costs name the reason: one app-modal alert is enough to stop an extraction's question from being answered.

## What was checked

2026-12-26, all read; nothing run on a Mac.

| Claim | Found |
|---|---|
| A sheet becomes key; a second is queued; no special run-loop mode; it never shows a title | **True** ([`beginSheet`](https://developer.apple.com/documentation/appkit/nswindow/beginsheet(_:completionhandler:))). An alert uses these methods, and one of the critical style goes on top of others instead of queueing ([`beginSheetModal`](https://developer.apple.com/documentation/appkit/nsalert/beginsheetmodal(for:completionhandler:))); neither brief mentions that |
| `NSAlert`: two ways to show it, no subclassing; `window` documented only for dismissal | **True** ([`NSAlert`](https://developer.apple.com/documentation/appkit/nsalert), [`window`](https://developer.apple.com/documentation/appkit/nsalert/window)) |
| `orderFrontRegardless` moves neither key nor main | **True**. The same page says "You should rarely need to invoke this method", and that it is meant for cooperating apps. Neither brief quotes that. Both designs need the call ([Apple](https://developer.apple.com/documentation/appkit/nswindow/orderfrontregardless())) |
| An open sheet stops Quit without asking the delegate | **True**, "usually"; default `true`; `false` allows it "after consulting the application delegate" ([Apple](https://developer.apple.com/documentation/appkit/nswindow/preventsapplicationterminationwhenmodal)). `objc2-app-kit` has the setter, and `orderFrontRegardless` ([docs.rs](https://docs.rs/objc2-app-kit/latest/objc2_app_kit/struct.NSWindow.html)) |
| `hidesOnDeactivate` is `false` for `NSWindow`, `true` for `NSPanel` | **True** ([Apple](https://developer.apple.com/documentation/appkit/nswindow/hidesondeactivate)) |
| Attention: no effect if active; a modal panel of an inactive app is not brought to the front and makes a critical request | **True** ([Apple](https://developer.apple.com/documentation/appkit/nsapplication/requestuserattention(_:))) |
| Local monitors see keys before dispatch, and may swallow them | **True**, except in nested tracking loops ([Apple](https://developer.apple.com/documentation/appkit/nsevent/addlocalmonitorforevents(matching:handler:))) |
| `cancelOperation:` is the way for Escape | **True** by Apple's guide: "the responder would override the `cancelOperation:` method" ([guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/EventOverview/HandlingKeyEvents/HandlingKeyEvents.html)). By search summaries of the cocoa-dev list, a subclass of `NSWindow` is the place where it works and a delegate is not ([thread](https://lists.apple.com/archives/cocoa-dev/2007/Dec/msg00839.html)); hence item 1.1. Old reports, so the spike has it |
| Qt declines sheet `NSAlert`s on macOS 26 | **True, but narrower than the brief against says.** The commit explains it: the alert *together with* `exec()`, "a nested `[NSApp run]`", makes the buttons deaf to the mouse; other sheets are not affected ([commit](https://github.com/qt/qtbase/commit/012cd9e488451d9cb376cd51e83250523519ed8d), QTBUG-141689). We run no nested loop, so it probably does not concern us. The spike clicks with a pointer all the same |
| Guidelines | "you never want to display more than one alert at the same time", in the paragraph on several modal views ([modality](https://developer.apple.com/design/human-interface-guidelines/modality)); "up to three buttons"; a Cancel button beside a destructive action ([alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)); people "expect to interact with other app windows before dismissing a sheet" ([sheets](https://developer.apple.com/design/human-interface-guidelines/sheets)) |
| Our alerts do not name the archive; the plan has words for the title | **True**: `diogenes-idiom-macos/src/standard.rs`. `MacosJobPresentationPlan::one` is already documented as "the title of a question of the job that is put without a parent", so the `title` field that both briefs add is not needed |
| What Finder shows for a taken name | **Not found** beyond its buttons, in one search ([thread](https://discussions.apple.com/thread/255040709)). Nothing here rests on it |

**Statements found wrong or too strong.**
- *Motion:* item 2 calls the sheet's keyboard "accepted", against `0027` item 4.5, which it lists as fixed.
- *For:* a sheet is "the only documented form that meets the ruling". An ordinary `NSWindow` is documented too, and the ruling asks for a window without a parent.
- *Against:* "The chosen API has a warning on it" (see Qt, above). And the sentence about one alert at a time is about alerts as such, though its reasons are those of modal views.

## What the losing side got right

- **A real `NSAlert` gets each release's look, its spacing and its behaviour for nothing.** We now owe a look at one small layout on each major macOS. This is the strongest point against the ruling.
- **One presentation, not two.** With the sheet there is one path to put a question, take it down and handle Escape. The shared body and plan keep the second one small, but it is there.
- **A sheet cannot be mistaken for an idle window.** It dims its parent and says that something waits. Ours can sit behind others unnoticed; the row, the Window menu and the Dock are what remains.
- **Quit.** Without this brief every sheet on a *document's* window would have made ⌘Q fail in silence. Adopted.
- **The event monitor** for Escape, documented and small. Adopted for the document's sheets.
- **A question must say whose it is.** Adopted, as the title.
- If item 7's second row should fail, `AtOnceUnlessTyping` from this brief is the next thing to try.

## Consequences for other areas

- **`0027`:** item 4.5 stands for all four platforms. Amendment 22 is closed.
- **`0028`:** Deferred 1 now has a method (the monitor) and a fallback that works. A close button on the own window counts as Escape, by its item 1.
- **`0030`:** item 4's macOS cell "By itself" becomes "a window of ours, key, not modal (0039)". Its cost "an app-modal alert on macOS stops the app's other windows" and the trigger that goes with it are gone.
- **Who changes the plan:** `diogenes-plan`, `diogenes-idiom-macos` (rules, C12, C16, `undeclared.rs`) and `plans/macos/plan.rs`, as one small package before M8.Mac-d. The realiser and the spike are M8.Mac-d's. `docs/research/macos.md` §9.3 is changed with them.
- **While the Quit alert is up,** which is app-modal, question windows do not respond. That is right: `Proceed` withdraws them and `Dismissed` gives them back.
- **Windows** is not touched. Its prompt frame without an owner is the same idea.
- **Any later question about something without a window on macOS** takes `MacosOwnWindowPlan`, unless it is about the app as a whole.

## Deferred / open

1. **All of item 7.** *Settled by* the runner. *Until then:* as ruled; no other package waits for it.
2. **Another app in full screen.** Whether the window then appears on that space, on another, or not at all is not known. *Settled by* the owner's Mac, or the runner if it can put an app in full screen. *Until then:* the default `collectionBehavior`.
3. **Whether a refusal's window may take the focus from Finder.** Activation is cooperative, and the system may decline. *Settled by* spike row 1 repeated with `WithTheKeyboard`. *Until then:* the app asks, and it is in front either way.
4. **macOS 27.** No runner was found. *Settled by* the owner's Mac, or a newer label.

## Revisit if

- People do not notice the window, or find a job that waited for hours. Then the sheet's dimming is worth its price.
- Several question windows at once are common and felt as clutter. Then one window for each job, with its questions one after the other, comes before a return to sheets.
- The window looks foreign beside a real alert on some release and needs repair more than once.
- Apple documents a non-modal way to show an `NSAlert`. Then take it: the plan stays as it is and the layout goes.
- Spike rows 2 or 4 fail.

## Amendments

Nothing above this heading was changed.

### 2026-12-26: the roadmap's letter

1. **"One small package before M8.Mac-d"** is roadmap package **M8.Mac-g**. What is about refusals (`MacosRefusalsPlan::without_window`, its rule and the flag of item 5) is in the plan already, by commit ec8b6aa (0030 amendment 15). Item 7 stays the first step of M8.Mac-d.

### 2026-12-27: item 6 is in the plan (M3.F)

2. **Roadmap package M8.Mac-g is done** with M3.F: `MacosJobQuestionsPlan::without_window` and its rule `macos.job.question-is-a-window` are there, 400 points wide, in front without the keyboard, and C12 fails for one that arrives with it. Nothing was tried; item 7 is still the first step of M8.Mac-d.
