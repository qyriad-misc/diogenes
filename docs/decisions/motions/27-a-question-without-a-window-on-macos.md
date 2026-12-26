# Motion 27 — A job's question when its document has no window, on macOS

(Raised by M2.K as `0027` amendment 22, on item 4.5; with `0028` Deferred 1, which
is about the same alert. `0030` item 4 waits for the answer too. Due before roadmap
package M8.Mac-d, "Prompts and jobs".)

## Question
*Finder's menu started an extraction, or its window was closed. The job finds a
name taken, a password missing or an entry that fails. In what does macOS ask, so
that it is seen, takes nobody's keyboard, and stops neither the other windows nor
the other jobs?*

`0027` item 4.5 rules for all four platforms: without a window of the document the
question "is a window without a parent, … shown at once and not asking for the
focus". Amendment 22 says that `NSAlert` does not do that. Apple's documentation,
read for this motion:

- "To display an alert as a sheet, call the `beginSheetModal(for:completionHandler:)`
  method; to display one as an app-modal dialog, use the `runModal()` method", and
  the class "doesn't support subclassing"
  ([`NSAlert`](https://developer.apple.com/documentation/appkit/nsalert)). No third
  way is documented there.
- App-modal: the app "does not respond to any other events (including mouse,
  keyboard, or window-close events) unless they are associated with the window"
  ([`runModal(for:)`](https://developer.apple.com/documentation/appkit/nsapplication/runmodal(for:))).
  If the app is not active, "the modal panel is not brought to the front"
  ([`requestUserAttention`](https://developer.apple.com/documentation/appkit/nsapplication/requestuserattention(_:))).
- A sheet: `beginSheet` "displays the specified sheet, makes it key"; a second one on
  the same window is queued; "the runloop does not enter any special mode"
  ([`beginSheet`](https://developer.apple.com/documentation/appkit/nswindow/beginsheet(_:completionhandler:))).
  The parent "is dimmed …, signaling that people can't interact with it"
  ([sheets](https://developer.apple.com/design/human-interface-guidelines/sheets)).
- The alert's `window` is an `NSPanel`
  ([`window`](https://developer.apple.com/documentation/appkit/nsalert/window)), and by
  default a panel is removed from the screen when its app is no longer active
  ([`hidesOnDeactivate`](https://developer.apple.com/documentation/appkit/nswindow/hidesondeactivate)).
  When Finder started the job, ours may well not be.

**The form that amendment 22 calls "the platform's own" has a cost it does not
name.** A sheet on the `ProgressWindow` dims that window. There is one for all jobs
(`MacosProgressWindowPlan`: "One for all of them"), and it holds each job's Cancel
and "Answer…". So one job's question would keep a person from stopping any other,
and from stopping this one: the alert for a taken name has "Replace", "Keep Both"
and "Skip". `0027` item 4.2 wants every surface to lead to Cancel.

**The plan does not say what happens.** Each of the three alerts has
`presented: Sheet`. That it is a window without a parent otherwise stands in a
comment on `MacosJobQuestionsPlan`. `MacosPresentation` has `Sheet` and
`ApplicationModal`, and no word for what was ruled.

**Escape** (`0028`): in two of the three alerts it is to leave the question open. No
button has the key, so the realiser must catch it and end the sheet. Whether an
`NSAlert` allows that is not known; if not, the key does nothing there, and never
presses "Skip". There is no macOS frontend, and nothing in this motion was run on
a Mac.

Fixed and not to be reargued: the question outlives its document's window and is
not answered by its closing (`0027` items 2.3, 4.5); what Escape means (`0028`);
the progress window exists, has no close button and does not activate the app
(`0027` items 3, 4.4); the store and the job never wait for a modal loop; no
custom-drawn control.

## Proposition (a strawman, written to be attacked)
**A sheet, on a window that is that job's alone.**

```rust
// diogenes-plan/src/macos.rs, beside `presented`
pub enum MacosQuestionWithoutWindow {
    /// The job's row moves to a progress window of its own, and the alert is a sheet on that.
    SheetOnItsOwnProgressWindow,
    /// `ApplicationModal`, by the alert's own `runModal`.
    ApplicationModal,
}
```

1. A job without a window that asks gets a progress window for itself, ordered to
   the front without activating the app. The alert is a sheet on it. The other jobs
   stay in the common window, which stays usable. When it is answered or left, the
   row goes back.
2. That a sheet becomes key in its own window is accepted. The app is not
   activated, and the Dock icon asks for attention once.
3. The alert for a taken name gains nothing. Whoever wants to stop the job leaves
   the question by Escape and cancels in the row.
4. If Escape cannot be caught, these alerts get a fourth way out, a "Later" button,
   and the plan says so.
5. `0027` item 4.5 is amended: on macOS the question has a parent, the job's own
   progress window. `0030`'s alert without a window stays app-modal: it answers a
   gesture that was just made.
6. Before M8, a spike on the hosted runner shows items 1, 2 and 4.

## What a ruling must decide
1. The form: a sheet on the common window, on one of its own, the alert's window
   shown by itself, a window of ours with standard controls, or app-modal.
2. How the job, and every other one, is stopped while the question is open.
3. What happens with several questions at once: a job can have one of each kind
   open (`0008` amendment 55), and there may be several jobs.
4. How a person learns of it when another app is in front, without its taking the
   keyboard.
5. What Escape does if it cannot be caught, and whether a button may take its place.
6. How the plan says it, so that it is not in a comment.
7. Whether `0030`'s alert without a window follows.
8. What a spike must show, on which runner, and what holds if it fails.

## Things the advocates should weigh
- Apple: "you never want to display more than one alert at the same time"
  ([modality](https://developer.apple.com/design/human-interface-guidelines/modality)),
  and people "expect to interact with other app windows before dismissing a sheet"
  (sheets, above).
- Showing the alert's own window with `orderFront` is not described in the pages
  above, and Apple says that an alert's layout "is subject to change"
  ([`layout()`](https://developer.apple.com/documentation/appkit/nsalert/layout())).
  A window of ours that imitates an alert has the same trouble from the other side.
- What Finder does when a copy meets a taken name: a panel of its own, by memory,
  not looked up. `docs/research/macos.md` §9.3 has only users' reports. A hosted
  runner can show it.
- The password's alert has a field and needs the keyboard sooner or later. The
  other two can be answered with a pointer.
- Must every platform have the same shape? `0027` wanted one sentence for four. Its
  aim was that the question is seen and nothing else stops.
